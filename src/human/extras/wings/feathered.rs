//! Wings of feathers: an arm under small coverts, two layers of longer ones,
//! and the flight feathers fanned out below, each with its shaft.

use glam::Vec3;

use super::{AT_ROOT, Frame, Pair, Shares, Stir, along_arm, as_open, open, way};
use crate::det::DetMath;
use crate::extras::Slider;
use crate::human::extras::make::{chance, horn, ramp, scale, sheet, through};
use crate::human::extras::seat::Body;
use crate::human::extras::{Finish, Grown, Piece};
use crate::mesh::PolyMesh;

/// One feather, flat in its wing's frame.
#[derive(Clone, Copy, Debug)]
pub(in crate::human::extras) struct Feather {
    pub root: Vec3,
    /// Which way it points, in radians from outward, up above zero.
    pub heading: f32,
    pub length: f32,
    /// Its whole breadth.
    pub wide: f32,
    /// How far it turns in toward its trailing edge by its tip.
    pub bend: f32,
    /// How far toward the front its tip lies from its root.
    pub slope: f32,
    /// How far toward the front its leading edge stands for its breadth: every
    /// feather lies aslant, over the next one and under the last.
    pub aslant: f32,
    /// The share of its breadth before the shaft.
    pub lead: f32,
    /// How round its tip is: `1` a point, `3` nearly square.
    pub round: f32,
}

/// The rows a flight feather is drawn in, as shares of its length.
const LONG: &[f32] = &[0.0, 0.14, 0.50, 0.80, 0.95, 1.0];
/// The same with a row at each edge of every bar.
const BARRED: &[f32] = &[0.0, 0.40, 0.46, 0.60, 0.66, 0.82, 0.89, 1.0];
/// The rows of a covert.
const SHORT: &[f32] = &[0.0, 0.40, 0.80, 1.0];

impl Feather {
    /// Where a point of it lies: `along` its length and `across` it, `-1` at
    /// the trailing edge, `0` on the shaft, `1` at the leading one.
    fn at(&self, along: f32, across: f32) -> Vec3 {
        // A curve of even bend, by its chord.
        let turn = -self.bend * along;
        let middle = self.root + way(self.heading + turn * 0.5) * self.length * along;
        let side = way(self.heading + turn + std::f32::consts::FRAC_PI_2);
        let half = self.breadth(along) * self.wide;
        let reach = half
            * if across > 0.0 {
                self.lead
            } else {
                1.0 - self.lead
            };
        let aside = across * reach;
        let ridge = 0.10 * half * (1.0 - across.abs());
        middle + side * aside + Vec3::Z * (self.slope * along + self.aslant * aside - ridge)
    }

    /// Its breadth at a share of its length, over its greatest.
    fn breadth(&self, along: f32) -> f32 {
        let quill = 0.22 + 0.78 * ramp(0.0, 0.38, along);
        let last = ((along - 0.50) / 0.50).max(0.0);
        let tip = (1.0 - last.det_powf(self.round)).max(0.0).det_powf(0.55);
        quill * tip
    }

    /// The vane, facing back.
    pub(in crate::human::extras) fn vane(
        &self,
        rows: &[f32],
        shade: impl Fn(f32, f32) -> Vec3,
    ) -> PolyMesh {
        sheet([rows.len(), 3], |row, column| {
            let across = column as f32 - 1.0;
            (self.at(rows[row], across), shade(rows[row], across))
        })
    }

    /// The shaft, a thin keel on its back.
    fn shaft(&self, rows: &[f32], shade: impl Fn(f32) -> Vec3) -> PolyMesh {
        let thin = 0.030 * self.wide;
        sheet([rows.len(), 2], |row, column| {
            let along = rows[row] * 0.95;
            let across = (column as f32 - 0.5) * 2.0;
            let at = self.at(along, 0.0) - Vec3::Z * (0.014 * self.wide + 0.0004);
            let side = way(self.heading - self.bend * along + std::f32::consts::FRAC_PI_2);
            (
                at + side * across * thin * (1.0 - 0.8 * along),
                shade(along),
            )
        })
    }
}

/// How a style of feathers looks.
struct Look {
    /// How deep the flight feathers are coloured where the coverts shade them.
    shadow: f32,
    /// The shaft's colour over the vane's.
    shaft: f32,
    /// How far each feather's shade may differ from its neighbour's.
    motley: f32,
    round: f32,
    /// How far the longest feathers stand apart, like fingers.
    fingers: f32,
    finish: Finish,
    /// Dark bars across the flight feathers, in place of their shafts.
    barred: bool,
    /// How long the flight feathers are.
    long: f32,
    /// How far they bow.
    bow: f32,
}

fn look(piece: &Piece) -> Look {
    let plain = Look {
        shadow: 0.58,
        shaft: 0.80,
        motley: 0.07,
        round: 3.0,
        fingers: 0.0,
        finish: Finish::FEATHER,
        barred: false,
        long: 1.06,
        bow: 1.0,
    };
    match piece.style.name {
        "raven" => Look {
            shadow: 0.6,
            shaft: 1.9,
            motley: 0.25,
            round: 1.7,
            fingers: 0.5,
            finish: Finish::dull(0.52),
            ..plain
        },
        "hawk" => Look {
            shadow: 0.62,
            shaft: 0.5,
            motley: 0.16,
            fingers: 0.35,
            barred: true,
            ..plain
        },
        "phoenix" => Look {
            shadow: 0.55,
            shaft: 1.7,
            motley: 0.18,
            round: 1.5,
            fingers: 0.6,
            finish: Finish::dull(0.70),
            long: 1.16,
            bow: -0.55,
            ..plain
        },
        _ => plain,
    }
}

/// The arm of a wing in its flat frame: a curve from the back through elbow and
/// wrist to the last finger, and how thick it is.
struct Bone {
    path: Vec<Vec3>,
    thick: f32,
}

/// How many steps the arm's curve takes from one joint to the next.
const STEPS: usize = 6;

impl Bone {
    fn new(knots: [Vec3; 4], thick: f32) -> Self {
        Self {
            path: through(&knots, STEPS),
            thick,
        }
    }

    /// The place `along` it: `0` the shoulder, `1` the elbow, `2` the wrist,
    /// `3` the end of the hand; and the way it runs there.
    fn at(&self, along: f32) -> (Vec3, Vec3) {
        let place = along.clamp(0.0, 3.0) * STEPS as f32;
        let from = (place as usize).min(self.path.len() - 2);
        let (a, b) = (self.path[from], self.path[from + 1]);
        (
            a.lerp(b, place - from as f32),
            (b - a).normalize_or(Vec3::X),
        )
    }

    fn radius(&self, along: f32) -> f32 {
        self.thick * (0.30 + 0.70 * (1.0 - along / 3.0).max(0.0).det_powf(0.8))
    }
}

pub(super) fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let look = look(piece);
    let open = open(piece, body);
    let frame = Frame::new(piece, body, open);
    let size = body.scale * piece.grown(Slider::Size, 1.08, 0.30);
    let reach = size * piece.grown(Slider::Length, look.long, 0.28);
    let broad = piece.grown(Slider::Width, 1.0, 0.25);
    let arch = 0.16 * piece.extra.twist;
    let tips = piece.moved(
        Slider::Curve,
        as_open(open, [0.10, 0.42, 0.36]) * look.bow,
        0.22,
    );
    let count = |plain: f32| {
        (plain * piece.grown(Slider::Detail, 1.0, 0.20))
            .round()
            .max(3.0) as usize
    };

    // The arm.
    let bones = [0.155, 0.340, 0.190].map(|length| length * size);
    let ways = [
        as_open(open, [0.95, 0.42, 0.10]) + arch,
        as_open(open, [1.42, 1.16, 0.66]) + arch,
        as_open(open, [-1.05, 0.02, 0.42]) + arch * 0.6,
    ];
    let elbow = way(ways[0]) * bones[0];
    let wrist = elbow + way(ways[1]) * bones[1];
    let finger = wrist + way(ways[2]) * bones[2];
    let bone = Bone::new([Vec3::ZERO, elbow, wrist, finger], 0.034 * size);

    // Which way a feather rooted `along` the arm points, and how long it is.
    let fan = [
        as_open(open, [-1.66, -1.72, -1.68]),
        as_open(open, [-1.62, -1.58, -1.52]),
        as_open(open, [-1.57, -1.36, -1.10]),
        as_open(open, [-1.50, -0.74, 0.22]),
    ];
    let heading = |along: f32| {
        let from = (along.clamp(0.0, 2.999)) as usize;
        let share = along - from as f32;
        // The hand's own feathers fan out more and more toward its end.
        let share = if from == 2 {
            share * (0.55 + 0.45 * share)
        } else {
            share
        };
        fan[from] + (fan[from + 1] - fan[from]) * share
    };
    let long = |along: f32| {
        let hand = ramp(1.5, 2.75, along);
        reach * (0.37 + 0.15 * ramp(0.2, 1.7, along) + 0.46 * hand - 0.07 * ramp(2.7, 3.0, along))
    };

    let mut pair = Pair::new(frame);
    let tint = |of: usize| 1.0 + look.motley * (chance(of) * 2.0 - 1.0);

    // The flight feathers, from the last finger in to the back.
    let hand = count(9.0);
    let forearm = count(8.0);
    let inner = count(if look.barred { 2.0 } else { 3.0 }).min(6);
    let mut flight = Vec::new();
    for at in 0..hand {
        flight.push(3.0 - at as f32 / hand as f32);
    }
    for at in 0..forearm {
        flight.push(2.0 - at as f32 / forearm as f32);
    }
    for at in 0..inner {
        flight.push(1.0 - 0.85 * at as f32 / inner as f32);
    }
    // What shines of a feather is its shaft.
    let glowing = look.finish.lit(piece.tip, piece.glow);
    for (which, &along) in flight.iter().enumerate() {
        let (root, _) = bone.at(along);
        let last = ramp(1.7, 2.4, along);
        let gap = if along > 2.0 {
            bones[2] / hand as f32
        } else {
            bones[1] / forearm as f32
        };
        let feather = Feather {
            root: root + Vec3::Z * 0.002 * size,
            heading: heading(along) + 0.03 * (chance(which + 40) - 0.5),
            length: long(along) * (1.0 + 0.05 * (chance(which) - 0.5)),
            wide: (gap * 1.75 + (0.030 - 0.006 * last) * size)
                * broad
                * (1.0 - 0.22 * look.fingers * last),
            bend: tips * (0.35 + 0.65 * last),
            slope: -0.03 * size,
            aslant: 0.16,
            lead: 0.5 - 0.17 * last,
            round: look.round,
        };
        let own = tint(which);
        let shade = |along: f32, across: f32| {
            let base = piece.shade(ramp(0.35, 1.0, along));
            let deep = look.shadow + (1.0 - look.shadow) * ramp(0.15, 0.62, along);
            // One pair of rows is dark, the next is pale.
            let row = BARRED.iter().position(|&row| row == along).unwrap_or(0);
            let bar = if look.barred && row > 0 && row % 2 == 0 {
                0.52
            } else {
                1.0
            };
            base * (deep * own * bar * (1.0 + 0.05 * across.abs()))
        };
        let shares = along_arm(along);
        let rows = if look.barred { BARRED } else { LONG };
        pair.flat(feather.vane(rows, shade), look.finish, false, |_| shares);
        if look.barred {
            continue;
        }
        let shaft = |along: f32| {
            piece.shade(ramp(0.35, 1.0, along)) * (own * look.shaft * (0.8 + 0.2 * along))
        };
        pair.flat(
            feather.shaft(&[0.0, 0.5, 1.0], shaft),
            if piece.glow > 0.0 {
                glowing
            } else {
                look.finish
            },
            false,
            |_| shares,
        );
    }

    // The coverts, layer over layer: long, middling, and under the wing.
    let layers: [(f32, f32, f32, f32, f32, f32); 3] = [
        // how many, over what of the arm (from, to), how long for the feathers
        // they lie on, how far behind the arm, how far before its root
        (15.0, 0.12, 2.96, 0.40, -0.80, 0.0),
        (13.0, 0.10, 2.90, 0.22, -1.05, 0.012),
        (9.0, 0.35, 2.90, 0.30, 0.55, 0.0),
    ];
    for (layer, &(many, from, to, share, behind, up)) in layers.iter().enumerate() {
        let many = count(many);
        for at in 0..many {
            let along = to + (from - to) * at as f32 / (many - 1) as f32;
            let (root, ahead) = bone.at(along);
            let lead = Vec3::new(-ahead.y, ahead.x, 0.0);
            let which = 100 * (layer + 1) + at;
            let thick = bone.radius(along);
            let gap = (bones[0] + bones[1] + bones[2]) / many as f32;
            let feather = Feather {
                root: root + lead * (up * size + thick * 0.2) + Vec3::Z * behind * thick,
                heading: heading(along)
                    + 0.05 * (chance(which) - 0.5)
                    + 0.10 * (layer == 1) as u8 as f32,
                length: long(along) * share * (0.95 + 0.10 * chance(which + 7)),
                wide: (gap * 1.65 + 0.012 * size) * broad.det_powf(0.5),
                bend: tips * 0.4,
                slope: -behind * thick - behind.signum() * -0.004 * size,
                aslant: 0.15,
                lead: 0.48,
                round: 2.4,
            };
            let own = tint(which);
            let shade = |along: f32, across: f32| {
                let base = piece.shade(0.25 * along);
                let deep = 0.74 + 0.26 * ramp(0.1, 0.75, along);
                base * (deep * own * (1.0 + 0.04 * across.abs() - 0.05 * (1.0 - across.abs())))
            };
            let shares = along_arm(along);
            pair.flat(feather.vane(SHORT, shade), look.finish, false, |_| shares);
        }
    }

    // The small ones that dress the arm itself, all the way round its leading
    // edge from the back of the wing to its front.
    for (row, &(angle, many)) in [(0.30f32, 11.0f32), (1.05, 12.0), (1.85, 12.0), (2.65, 11.0)]
        .iter()
        .enumerate()
    {
        let many = count(many);
        for at in 0..many {
            let along = 0.02 + 2.95 * (at as f32 + 0.5 * (row % 2) as f32) / many as f32;
            let (root, ahead) = bone.at(along);
            let lead = Vec3::new(-ahead.y, ahead.x, 0.0);
            let thick = bone.radius(along);
            let which = 500 + 50 * row + at;
            let outward = lead * angle.det_sin() - Vec3::Z * angle.det_cos();
            // Along the arm, and round it toward the trailing edge.
            let round =
                -lead * angle.det_sin().max(0.35) + Vec3::Z * -angle.det_cos().signum() * 0.2;
            let own = tint(which);
            let mesh = scale(
                root + outward * thick * 1.0,
                [ahead + round * 0.55, outward],
                [
                    (0.098 - 0.014 * along) * size * (0.9 + 0.2 * chance(which)),
                    (0.062 - 0.008 * along) * size * broad.det_powf(0.4),
                    0.004 * size,
                    0.010 * size,
                ],
                [piece.colour * (0.80 * own), piece.colour * (1.02 * own)],
            );
            let shares = along_arm(along);
            pair.flat(mesh, look.finish, false, |_| shares);
        }
    }

    // The arm underneath, out of the back.
    let mut path: Vec<Vec3> = bone
        .path
        .iter()
        .step_by(2)
        .map(|&at| frame.place(at))
        .collect();
    let buried = frame.at - frame.out * 0.045 * frame.scale;
    path.insert(0, buried);
    let last = (path.len() - 1) as f32;
    let radius = |along: f32| {
        let on = (along * last - 1.0) / (last - 1.0) * 3.0;
        // It spreads into the back like the root of a limb.
        bone.radius(on.max(0.0)) * (1.0 + 0.75 * ramp(0.55, -0.45, on))
    };
    let mesh = horn(&path, 6, radius, |_, _| 0.0, |_, _| piece.colour * 0.86);
    let shares: Vec<Shares> = (0..mesh.vertex_count())
        .map(|at| {
            let ring = (at / 6).min(path.len() - 1) as f32;
            let on = (ring - 1.0) / (last - 1.0) * 3.0;
            if on <= 0.0 { AT_ROOT } else { along_arm(on) }
        })
        .collect();
    pair.placed(mesh, look.finish, false, shares);

    pair.finish(body, grown, [elbow, wrist], &Stir::SLOW);
}
