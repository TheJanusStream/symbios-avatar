//! A trunk: a nose drawn out to the ground, on joints of its own.
//!
//! It is skin like a tail is, in the animal's own coat, and shares the tail's
//! part of the sheet with it. Every joint of it but the first is a spring, and
//! all of them sway a little by themselves, so it hangs, trails behind a turn of
//! the head and is never quite still.

use glam::{Vec2, Vec3};

use super::page::Page;
use super::parts::{Part, Piece, ease, on_strip, shared};
use super::sculpt::HeadFrame;
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::extras;
use crate::rig::{Moving, Rig, Role};

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Curl of the end"),
    (Slider::Lean, "Held out"),
];

const fn style(name: &'static str, label: &'static str) -> Style {
    Style {
        name,
        label,
        colour: [0.5, 0.5, 0.5],
        tip: [0.5, 0.5, 0.5],
        glow: 0.0,
        sliders: SLIDERS,
    }
}

/// A nose to take hold of things with. It has the coat's colours.
pub const TRUNK: Kind = Kind {
    name: "trunk",
    label: "Trunk",
    group: "Head",
    styles: &[style("long", "An elephant's"), style("short", "A tapir's")],
};

/// How many bones it has.
pub(super) const LINKS: usize = 6;
/// How many rings, and how many places round one.
const RINGS: usize = 20;
const SIDES: usize = 12;
/// The part of the sheet's strip it has when there is one, and the tail's then.
pub(super) const BOX: [f32; 2] = [864.0, 160.0];
pub(super) const TAIL_BESIDE: [f32; 2] = [768.0, 96.0];
/// How near the ground it comes, in withers' heights.
const CLEAR: f32 = 0.095;

/// How one hangs on a page: its middle at so many places from the root to the
/// tip, which way it runs there, and half how thick it is.
pub(super) struct Shape {
    at: [Vec3; RINGS],
    run: [Vec3; RINGS],
    half: [Vec2; RINGS],
}

/// What a record asks of one: length and thickness against the design's, and how
/// far its end is curled forward and how far it is held out, in radians.
#[derive(Clone, Copy)]
pub(super) struct Asked {
    long: f32,
    thick: f32,
    curl: f32,
    out: f32,
}

impl Asked {
    /// The one the neutral animal has, which coats are painted on.
    pub(super) const NEUTRAL: Self = Self {
        long: 1.0,
        thick: 1.0,
        curl: 0.6,
        out: 0.0,
    };

    pub(super) fn of(piece: &extras::Piece) -> Self {
        let short = piece.style.name == "short";
        Self {
            long: piece.grown(Slider::Length, if short { 0.26 } else { 1.0 }, 0.18),
            thick: piece.grown(Slider::Width, 1.0, 0.16),
            curl: piece.moved(Slider::Curve, if short { 0.0 } else { 0.95 }, 0.75),
            out: piece.moved(Slider::Lean, 0.10, 0.30),
        }
    }
}

impl Shape {
    pub(super) fn of(page: &Page, asked: Asked) -> Self {
        // It begins inside the muzzle and is as thick as that is there.
        const ROOT: f32 = 0.66;
        let head = HeadFrame::of(page);
        let size = head.long();
        let [_, middle, up, down, wide, _] = page.skull_at(ROOT);
        let deep = (up + down) * 0.5;
        // Over the mouth, which stays open to see under it.
        let root = head.at(0.0, middle + up - deep * 0.86, ROOT);
        let ahead = head.forward();
        let dips = (-ahead.y).det_atan2(ahead.z);
        let lies = std::f32::consts::FRAC_PI_2 - asked.out;
        let long = (root.y - CLEAR).max(0.2) * 1.12 * asked.long;
        let laid = |long: f32| {
            let mut at = [root; RINGS];
            let mut run = [ahead; RINGS];
            for ring in 1..RINGS {
                let share = (ring as f32 - 0.5) / (RINGS - 1) as f32;
                // Out of the face, down, and forward again at the end.
                let down = dips + (lies - dips) * ease(0.0, 0.34, share);
                let turn = down - asked.curl * ease(0.58, 1.05, share) * 1.25;
                let way = Vec3::new(0.0, -turn.det_sin(), turn.det_cos());
                at[ring] = at[ring - 1] + way * (long / (RINGS - 1) as f32);
                run[ring] = way;
            }
            (at, run)
        };
        let (mut at, mut run) = laid(long);
        // One that would lie on the ground is that much shorter.
        let low = |at: &[Vec3; RINGS]| at.iter().map(|at| at.y).fold(f32::MAX, f32::min);
        for _ in 0..4 {
            let under = CLEAR - low(&at);
            if under <= 0.0 {
                break;
            }
            let whole = (root.y - low(&at)).max(0.05);
            let reach = at[0].distance(at[1]) * (RINGS - 1) as f32;
            (at, run) = laid(reach * (1.0 - under / whole).max(0.2));
        }
        let thick = Vec2::new(wide * 0.98, deep * 0.94) * size * asked.thick;
        let half = std::array::from_fn(|ring| {
            let share = ring as f32 / (RINGS - 1) as f32;
            let left = 1.0 - share;
            // Broad where it leaves the face, and then long and even.
            let own = 0.27 + 0.30 * left + 0.43 * left * left * left;
            // It is round once it is out of the face.
            let round = (thick.x + thick.y) * 0.5;
            let out = ease(0.0, 0.30, share);
            (thick + (Vec2::splat(round) - thick) * out) * own
        });
        Self { at, run, half }
    }

    /// The middle at a share of its length.
    fn along(&self, share: f32) -> Vec3 {
        let on = share.clamp(0.0, 1.0) * (RINGS - 1) as f32;
        let first = (on as usize).min(RINGS - 2);
        self.at[first].lerp(self.at[first + 1], on - first as f32)
    }
}

/// Hangs its joints on the head: their indices, root first.
pub(super) fn hang(rig: &mut Rig, shape: &Shape, head: usize, tall: f32) -> Option<Vec<usize>> {
    let mut joints: Vec<usize> = Vec::with_capacity(LINKS + 1);
    for link in 0..=LINKS {
        let parent = joints.last().copied().unwrap_or(head);
        let role = if link == 0 {
            Role::Helper
        } else {
            Role::Spring
        };
        let at = shape.along(0.10 + 0.90 * link as f32 / LINKS as f32) * tall;
        joints.push(rig.attach(parent, at, role)?);
    }
    for (link, &joint) in joints[..LINKS].iter().enumerate() {
        let far = 0.3 + 0.18 * link as f32;
        // Slowly to and fro, and slower yet its end curls and opens.
        let late = 1.0 - 0.09 * link as f32;
        rig.moving
            .push(Moving::swinging(joint, Vec3::Z, 0.13, 0.050 * far, late));
        rig.moving
            .push(Moving::swinging(joint, Vec3::X, 0.083, 0.085 * far, late));
    }
    Some(joints)
}

/// Its skin. `joints` are those [`hang`] gave.
pub(super) fn piece(shape: &Shape, joints: &[usize]) -> Piece {
    let mut piece = Piece {
        part: Part::Trunk,
        points: Vec::new(),
        at: Vec::new(),
        holds: Vec::new(),
        corners: Vec::new(),
        triangles: Vec::new(),
        coarse: Vec::new(),
    };
    // Past the last ring it turns in: the rim of its end, and what is dark in it.
    const INTO: [[f32; 2]; 2] = [[0.62, 0.02], [0.45, -0.60]];
    for ring in 0..RINGS + INTO.len() {
        let on = ring.min(RINGS - 1);
        let (mut middle, run) = (shape.at[on], shape.run[on]);
        let mut half = shape.half[on];
        let mut within = 0.0;
        if ring >= RINGS {
            let [narrow, deep] = INTO[ring - RINGS];
            middle += run * (deep * half.x);
            half *= narrow;
            within = (ring + 1 - RINGS) as f32 / INTO.len() as f32;
        }
        let up = Vec3::new(0.0, run.z, -run.y);
        let share = on as f32 / (RINGS - 1) as f32;
        let link = ((share - 0.10) / 0.90 * LINKS as f32 - 0.35).clamp(0.0, LINKS as f32 - 0.001);
        let first = link as usize;
        let hold = shared([
            (joints[first], 1.0 - link.fract()),
            (joints[first + 1], link.fract()),
        ]);
        for side in 0..SIDES {
            let turn = (side as f32 / SIDES as f32 - 0.25) * std::f32::consts::TAU;
            let (cos, sin) = (turn.det_cos(), turn.det_sin());
            // Its end has a finger above.
            let finger = ease(0.90, 1.0, share) * ease(0.55, 1.0, sin) * 0.55 * half.y;
            let out = Vec3::X * (cos * half.x) + up * (sin * half.y);
            piece.points.push(middle + out + run * finger);
            piece.at.push(Vec3::new(share, sin, within));
            piece.holds.push(hold);
        }
        for side in 0..=SIDES {
            let v = ring as f32 / (RINGS + INTO.len() - 1) as f32;
            piece.corners.push(super::hide::Corner {
                point: (ring * SIDES + side % SIDES) as u16,
                uv: on_strip(
                    BOX,
                    Vec2::new(0.02 + 0.96 * side as f32 / SIDES as f32, 0.01 + 0.98 * v),
                ),
            });
        }
    }
    let net = |rings: &[usize]| {
        let mut out = Vec::new();
        for pair in rings.windows(2) {
            let [ring, next] = [pair[0], pair[1]].map(|ring| ring * (SIDES + 1));
            for side in 0..SIDES {
                let [a, b, c, d] =
                    [ring + side, ring + side + 1, next + side + 1, next + side].map(|k| k as u32);
                out.extend([[a, b, c], [a, c, d]]);
            }
        }
        out
    };
    let every: Vec<usize> = (0..RINGS + INTO.len()).collect();
    let second: Vec<usize> = every
        .iter()
        .copied()
        .step_by(2)
        .chain([RINGS + 1])
        .collect();
    piece.triangles = net(&every);
    piece.coarse = net(&second);
    piece
}
