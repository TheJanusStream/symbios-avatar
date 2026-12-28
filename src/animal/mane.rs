//! Hair longer than a coat's: a mane along the neck, a lion's collar, the brush
//! on a tail.
//!
//! It is drawn as a person's hair is: tapering solid locks, through the image
//! of single hairs of `human::hair::strands`. Where a lock lies is
//! drawn on the neutral animal and found again on this one, point by point, so
//! it falls over whatever neck it is on; what carries the skin there carries
//! the lock.
//!
//! Unless its piece says otherwise a mane is as dark as the coat's dark ink: a
//! bay's is black, a palomino's flaxen.

use glam::{Vec2, Vec3};

use super::bones::TAILS;
use super::hide::NEUTRAL;
use super::page::{NECK, Page};
use super::sculpt::HeadFrame;
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::extras::Piece;
use crate::human::extras::make::chance;
use crate::human::extras::seat::Body;
use crate::human::hair::strands::LIFT;
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::Influence;
use crate::texture::shade::{linear, srgb};

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness of the locks"),
    (Slider::Size, "Fullness"),
    (Slider::Curve, "Waves"),
    (Slider::Detail, "Number of locks"),
];

const fn style(name: &'static str, label: &'static str) -> Style {
    Style {
        name,
        label,
        colour: [0.0; 3],
        tip: [0.0; 3],
        glow: 0.0,
        sliders: SLIDERS,
    }
}

/// The hair of the neck.
pub const MANE: Kind = Kind {
    name: "mane",
    label: "Mane",
    group: "Hair",
    styles: &[
        style("falling", "Falling to one side"),
        style("standing", "Standing"),
        style("collar", "Collar"),
    ],
};

/// The hair of the tail.
pub const BRUSH: Kind = Kind {
    name: "brush",
    label: "Tail hair",
    group: "Hair",
    styles: &[style("flowing", "Flowing"), style("tuft", "Tuft")],
};

/// The animal a mane is grown on.
pub(super) struct Bearer<'a> {
    /// Its hide, whose places are the neutral animal's own.
    pub body: Body<'a>,
    pub page: &'a Page,
    pub tall: f32,
    /// The colour of its mane by the coat, as light.
    pub ink: Vec3,
}

/// A point of a lock: where, the way out of the body there, half its width,
/// and what carries it.
struct Knot {
    at: Vec3,
    out: Vec3,
    half: f32,
    skin: VertexSkin,
}

/// How a lock's section is drawn: across, how high, how far the shading leans
/// out, how light.
type Section = &'static [(f32, f32, f32, f32)];

/// One that lies on others.
const LYING: Section = &[
    (-1.0, -0.15, 1.7, 0.42),
    (-0.50, 0.84, 0.34, 1.06),
    (0.0, 0.82, 0.0, 0.74),
    (0.50, 0.84, 0.34, 1.06),
    (1.0, -0.15, 1.7, 0.42),
];
/// One among very many.
const PLAIN: Section = &[
    (-1.0, -0.15, 1.4, 0.48),
    (0.0, 0.95, 0.0, 1.0),
    (1.0, -0.15, 1.4, 0.48),
];
/// One seen from both sides.
const FREE: Section = &[
    (-1.0, 0.0, 1.0, 0.62),
    (0.0, 1.0, 0.0, 1.0),
    (1.0, 0.0, 1.0, 0.62),
    (0.0, -1.0, 0.0, 1.0),
    (-1.0, 0.0, 1.0, 0.62),
];

struct Hair<'a, 'b> {
    of: &'b Bearer<'a>,
    /// As light, at the root and the tip.
    colours: [Vec3; 2],
    long: f32,
    wide: f32,
    full: f32,
    waves: f32,
    many: f32,
    mesh: PolyMesh,
    drawn: usize,
}

/// Grows what a piece asks for.
pub(super) fn grow(piece: &Piece, of: &Bearer) -> PolyMesh {
    let own = |colour: [f32; 3]| linear(colour.into());
    let root = piece.extra.colour.map_or(of.ink, own);
    let mut hair = Hair {
        of,
        colours: [root, piece.extra.tip.map_or(root * 1.35, own)],
        long: piece.grown(Slider::Length, of.tall, 0.45),
        wide: piece.grown(Slider::Width, of.tall, 0.30),
        full: piece.grown(Slider::Size, of.tall, 0.45),
        waves: piece.moved(Slider::Curve, 0.20, 0.17).max(0.0),
        many: piece.grown(Slider::Detail, 1.0, 0.25),
        mesh: PolyMesh::new(),
        drawn: 0,
    };
    match piece.style.name {
        "falling" => hair.falling(),
        "standing" => hair.standing(),
        "collar" => hair.collar(),
        "flowing" => hair.flowing(),
        "tuft" => hair.tuft(),
        _ => {}
    }
    crate::human::hair::faced(&mut hair.mesh);
    hair.mesh
}

/// The neutral neck, from the withers at `0` to the poll at `1`: a point of its
/// skin `round` it, in radians from the nape down one side to the throat.
struct Neck {
    head: HeadFrame,
}

impl Neck {
    fn new() -> Self {
        Self {
            head: HeadFrame::of(&NEUTRAL),
        }
    }

    /// Its middle, the way out of the nape, and its reach to the nape, to the
    /// throat and to a side.
    fn ring(&self, along: f32) -> (Vec3, Vec3, [f32; 3]) {
        let rows = &NEUTRAL.neck;
        let step = along.clamp(-0.3, 1.0) * (NECK - 1) as f32;
        let i = (step.max(0.0) as usize).min(NECK - 2);
        let share = step - i as f32;
        let row: [f32; 5] =
            std::array::from_fn(|c| rows[i][c] + (rows[i + 1][c] - rows[i][c]) * share);
        let run = Vec3::new(
            0.0,
            rows[i + 1][0] - rows[i][0],
            rows[i + 1][1] - rows[i][1],
        );
        let run = run.normalize();
        (
            Vec3::new(0.0, row[0], row[1]),
            Vec3::new(0.0, run.z, -run.y),
            [row[2], row[3], row[4]],
        )
    }

    fn at(&self, along: f32, round: f32) -> Vec3 {
        let (middle, nape, [up, down, side]) = self.ring(along);
        let (sin, cos) = (round.det_sin(), round.det_cos());
        middle + nape * (cos * if cos > 0.0 { up } else { down }) + Vec3::X * (sin * side)
    }
}

impl Hair<'_, '_> {
    /// A number from -1 to 1, another one each time.
    fn draw(&mut self) -> f32 {
        self.drawn += 1;
        chance(self.drawn * 7 + 3) * 2.0 - 1.0
    }

    /// How many of `many` locks the number of them comes to.
    fn count(&self, many: f32) -> usize {
        ((many * self.many).round() as usize).max(2)
    }

    /// A mane that lies on one side of the neck, and the lock between the ears.
    fn falling(&mut self) {
        let neck = Neck::new();
        for (layer, (many, tone, wide)) in [(17.0, 0.42, 0.034), (25.0, 0.78, 0.024)]
            .into_iter()
            .enumerate()
        {
            let many = self.count(many);
            for k in 0..many {
                let along = 0.99 - 1.02 * (k as f32 + 0.5 + 0.3 * self.draw()) / many as f32;
                // Shorter at both ends, and no two alike.
                let ends = (along * 9.0 + 0.35).clamp(0.35, 1.0) * (1.0 - 0.35 * along * along);
                let long = self.long * 0.27 * ends * (1.0 + 0.16 * self.draw());
                let over = if layer == 0 { 0.006 } else { 0.014 };
                let (wave, late) = (self.waves * 0.012 * self.full, 1.6 * self.draw());
                let half = self.wide * wide * (1.0 + 0.2 * self.draw());
                let mut knots = Vec::new();
                const STEPS: usize = 7;
                for step in 0..=STEPS {
                    let far = step as f32 / STEPS as f32;
                    let run = far * long / self.of.tall;
                    // Straight down is down the neck's side and back along it.
                    let round = (run - 0.02) * 0.86 / 0.15;
                    let seat = self
                        .of
                        .body
                        .on_body(neck.at(along - run * 0.62, round.min(2.2)));
                    let bulge = (far * 3.4).min(1.0) * (1.0 - 0.55 * far);
                    let off = self.full * (over + 0.020 * bulge);
                    let swings = (far * 5.2 + late).det_sin() * wave * far;
                    knots.push(Knot {
                        at: seat.at + seat.out * off + Vec3::Z * swings,
                        out: seat.out,
                        half: half * leaf(far),
                        skin: seat.skin,
                    });
                }
                let tone = tone + 0.12 * self.draw();
                // The first ones by the ears are seen from behind too.
                let section = if along > 0.90 { FREE } else { LYING };
                self.sweep(&knots, section, 0.36, tone);
            }
        }
        // Down over the brow.
        for k in 0..self.count(9.0) {
            let across = self.draw() * 0.6;
            let long = 0.42 * (1.0 + 0.2 * self.draw()) * self.long / self.of.tall;
            let mut knots = Vec::new();
            const STEPS: usize = 5;
            for step in 0..=STEPS {
                let far = step as f32 / STEPS as f32;
                let seat = self.of.body.on_body(neck.head.at(
                    across * (0.03 + 0.20 * far),
                    0.22,
                    0.10 + long * far,
                ));
                let off = 0.005 + 0.013 * (far * std::f32::consts::PI).det_sin();
                knots.push(Knot {
                    at: seat.at + seat.out * off * self.full,
                    out: seat.out,
                    half: self.wide * 0.020 * leaf(far),
                    skin: seat.skin,
                });
            }
            self.sweep(&knots, FREE, 0.42, 0.45 + 0.05 * k as f32);
        }
    }

    /// A crest, as a zebra's.
    fn standing(&mut self) {
        let neck = Neck::new();
        let many = self.count(34.0);
        for k in 0..many {
            let along = 1.0 - 1.04 * k as f32 / (many - 1) as f32;
            let seat = self.of.body.on_body(neck.at(along, 0.0));
            let before = self.of.body.on_body(neck.at(along + 0.05, 0.0));
            let run = (before.at - seat.at).with_x(0.0).normalize_or(Vec3::Z);
            let out = (seat.out - run * seat.out.dot(run)).with_x(0.0);
            let out = out.normalize_or(Vec3::Y);
            let ends = (along * 7.0 + 0.45).min(1.0) * ((1.04 - along) * 9.0 + 0.55).min(1.0);
            let long = self.long * 0.105 * ends * (1.0 + 0.10 * self.draw());
            let lean = 0.10 * self.draw();
            let knots: Vec<Knot> = (0..=3)
                .map(|step| {
                    let far = step as f32 / 3.0;
                    let way = out * far - run * (0.22 * far * far) + Vec3::X * (lean * far);
                    Knot {
                        at: seat.at - out * (0.012 * self.of.tall) + way * long,
                        out: Vec3::X,
                        half: self.wide * 0.026 * leaf(far * 0.92),
                        skin: seat.skin,
                    }
                })
                .collect();
            let tone = 0.72 + 0.16 * self.draw();
            self.sweep(&knots, FREE, 0.30, tone);
        }
    }

    /// A lion's: round the face, down the neck and over the chest.
    fn collar(&mut self) {
        let neck = Neck::new();
        for (row, (along, many, long)) in [
            (-0.14, 19.0, 0.27),
            (0.04, 25.0, 0.30),
            (0.22, 28.0, 0.31),
            (0.40, 30.0, 0.31),
            (0.57, 31.0, 0.29),
            (0.73, 31.0, 0.27),
            (0.88, 31.0, 0.23),
            (1.04, 29.0, 0.18),
        ]
        .into_iter()
        .enumerate()
        {
            let many = self.count(many);
            for k in 0..many {
                let turn = (k as f32 + 0.5 * (row % 2) as f32 + 0.3 * self.draw()) / many as f32;
                let round = (turn * 2.0 - 1.0) * std::f32::consts::PI;
                let from = if along > 1.0 {
                    // Behind the ears and the cheeks.
                    let (sin, cos) = (round.det_sin(), round.det_cos());
                    neck.head
                        .at(0.26 * sin, 0.24 * cos - 0.02, 0.13 - 0.03 * cos)
                } else {
                    neck.at(along + 0.05 * self.draw(), round)
                };
                let seat = self.of.body.on_body(from);
                let nose = neck.head.forward();
                let back = Vec3::new(0.0, -0.45, -nose.z);
                let long = self.long * long * (1.0 + 0.30 * self.draw());
                // It stands off the skin, then hangs.
                let below = (-round.det_cos()).max(0.0);
                let mut at = seat.at;
                let mut knots = Vec::new();
                const STEPS: usize = 6;
                let aside = 0.16 * self.draw();
                let half = self.wide * 0.0205 * (1.0 + 0.4 * self.draw());
                let wave = self.waves * (0.8 + 0.4 * self.draw());
                let late = 3.0 * self.draw();
                for step in 0..=STEPS {
                    let far = step as f32 / STEPS as f32;
                    knots.push(Knot {
                        at,
                        out: (seat.out + Vec3::Y * 0.25 * far).normalize_or(seat.out),
                        half: half * leaf(far),
                        skin: seat.skin,
                    });
                    let lifts = seat.out * (0.85 - 0.75 * far) * (self.full / self.of.tall);
                    let falls = Vec3::NEG_Y * (0.25 + 0.55 * far + 0.5 * below * far);
                    let swings = seat.out.cross(back).normalize_or(Vec3::X);
                    let way = lifts
                        + back * (0.75 - 0.4 * below)
                        + falls
                        + Vec3::X * aside
                        + swings * ((far * 6.3 + late).det_cos() * wave);
                    at += way.normalize_or(Vec3::NEG_Y) * (long / STEPS as f32);
                }
                let tone = 0.52 + 0.05 * row as f32 + 0.16 * self.draw();
                self.sweep(&knots, PLAIN, 0.40, tone);
            }
        }
    }

    /// The tail `along` itself, nought at its root and one at its tip, and on
    /// past it; and how thick it is there.
    fn tail(&self, along: f32) -> (Vec3, f32) {
        let last = (super::page::TAIL - 1) as f32;
        let point = |along: f32| {
            let [y, z, radius] = self.of.page.tail_at(along * last);
            (Vec3::new(0.0, y, z), radius)
        };
        let (at, radius) = point(along);
        let past = (along - 1.0).max(0.0);
        let run = point(1.0).0 - point(0.8).0;
        // What is past its end hangs.
        let hangs = (run.normalize_or(Vec3::NEG_Y) + Vec3::NEG_Y * 1.5).normalize();
        ((at + hangs * past) * self.of.tall, radius * self.of.tall)
    }

    /// What of the tail carries a lock there.
    fn carried(along: f32) -> VertexSkin {
        let step = along.clamp(0.0, 1.0) * TAILS.len() as f32 - 0.5;
        let i = (step.max(0.0) as usize).min(TAILS.len() - 2);
        let share = (step - i as f32).clamp(0.0, 1.0);
        let mut skin = VertexSkin::default();
        skin[0] = Influence {
            joint: TAILS[i] as u16,
            weight: 1.0 - share,
        };
        skin[1] = Influence {
            joint: TAILS[i + 1] as u16,
            weight: share,
        };
        skin
    }

    /// One lock of the tail, from one place along it to another, `round` it.
    fn hang(&mut self, [from, to]: [f32; 2], round: f32, stands: f32, half: f32, tone: f32) {
        const STEPS: usize = 8;
        let (wave, late) = (self.waves * 0.02 * self.of.tall, 3.0 * self.draw());
        let aside = Vec3::new(round.det_sin(), 0.0, round.det_cos());
        let knots: Vec<Knot> = (0..=STEPS)
            .map(|step| {
                let far = step as f32 / STEPS as f32;
                let along = from + (to - from) * far;
                let (at, radius) = self.tail(along);
                let (next, _) = self.tail(along + 0.02);
                let run = (next - at).normalize_or(Vec3::NEG_Y);
                let out = (aside - run * aside.dot(run)).normalize_or(Vec3::X);
                let swell = stands * self.full * (far * 2.6).min(1.0) * (1.0 - 0.72 * far * far);
                let swings = (far * 6.0 + late).det_sin() * wave * far;
                Knot {
                    at: at + out * (radius * 0.8 + swell) + run.cross(out) * swings,
                    out,
                    half: half * leaf(far),
                    skin: Self::carried(along),
                }
            })
            .collect();
        self.sweep(&knots, LYING, 0.40, tone);
    }

    /// A horse's tail.
    fn flowing(&mut self) {
        let long = self.long / self.of.tall;
        for (many, tone, stands, reach) in [(9.0, 0.40, 0.014, 1.0), (14.0, 0.76, 0.028, 0.93)] {
            let many = self.count(many);
            for k in 0..many {
                let round = (k as f32 + 0.3 * self.draw()) / many as f32 * std::f32::consts::TAU;
                let from = 0.02 + 0.30 * chance(k * 5 + 1);
                let to = (0.86 + 0.22 * long) * reach * (1.0 + 0.08 * self.draw());
                let half = self.wide * 0.032 * (1.0 + 0.2 * self.draw());
                let tone = tone + 0.12 * self.draw();
                self.hang([from, to], round, stands, half, tone);
            }
        }
    }

    /// A lion's, or a cow's.
    fn tuft(&mut self) {
        let long = self.long / self.of.tall;
        for k in 0..self.count(11.0) {
            let round = k as f32 * 2.399_963;
            let from = 0.80 + 0.10 * chance(k * 5 + 1);
            let to = 1.0 + 0.13 * long * (1.0 + 0.25 * self.draw());
            let half = self.wide * 0.022 * (1.0 + 0.2 * self.draw());
            let tone = 0.62 + 0.18 * self.draw();
            self.hang([from, to], round, 0.020, half, tone);
        }
    }

    /// The colour a share of the way along a lock of one tone.
    fn colour(&self, along: f32, tone: f32) -> Vec3 {
        let [root, tip] = self.colours;
        let own = root.lerp(tip, along * along * (3.0 - 2.0 * along));
        (own * (0.50 + 0.72 * tone) + Vec3::new(0.0035, 0.0026, 0.0020) * tone) * LIFT
    }

    /// Sweeps a section along a lock, `flat` as high as it is half wide.
    fn sweep(&mut self, knots: &[Knot], section: Section, flat: f32, tone: f32) {
        let last = knots.len() - 1;
        let lane = (chance(self.drawn * 3 + 1) * 4.0) as u32;
        let (from, to) = crate::hair::StrandMask::lane_span(lane);
        let mut before: Option<u32> = None;
        for (i, knot) in knots.iter().enumerate() {
            let along = i as f32 / last as f32;
            let run = knots[(i + 1).min(last)].at - knots[i.saturating_sub(1)].at;
            let run = run.normalize_or(Vec3::NEG_Y);
            let n = (knot.out - run * knot.out.dot(run)).normalize_or(run.any_orthonormal_vector());
            let b = run.cross(n);
            // Dark where it comes out from under the others.
            let root = 0.55 + 0.45 * (along * 3.4).min(1.0);
            let colour = self.colour(along, tone) * root;
            let v = 0.02 + 0.55 * along;
            let first = self.mesh.positions.len() as u32;
            let push = |mesh: &mut PolyMesh, at: Vec3, normal: Vec3, light: f32, u: f32| {
                mesh.positions.push(at);
                mesh.normals.push(normal);
                mesh.colours
                    .push(srgb((colour * light).clamp(Vec3::ZERO, Vec3::ONE)));
                mesh.uvs.push(Vec2::new(u, v));
                mesh.skin.push(knot.skin);
            };
            if i == last {
                push(&mut self.mesh, knot.at, n, 1.0, (from + to) * 0.5);
                if let Some(before) = before {
                    for strip in 0..section.len() as u32 - 1 {
                        let (a, b) = (before + strip, before + strip + 1);
                        self.mesh.faces.push(vec![a, first, b]);
                    }
                }
                break;
            }
            for &(across, high, lean, light) in section {
                let at = knot.at + (b * across + n * (high * flat)) * knot.half;
                let own = n * if high < -0.5 { -1.0 } else { 1.0 };
                let normal = (own + b * (lean * across)).normalize_or(n);
                let u = from + (to - from) * (0.5 + across * 0.38);
                push(&mut self.mesh, at, normal, light, u);
            }
            if let Some(before) = before {
                for strip in 0..section.len() as u32 - 1 {
                    let (a, b) = (before + strip, before + strip + 1);
                    let (c, d) = (first + strip, first + strip + 1);
                    self.mesh.faces.push(vec![a, c, b]);
                    self.mesh.faces.push(vec![b, c, d]);
                }
            }
            before = Some(first);
        }
    }
}

/// How wide a lock is along itself: a leaf, widest before its middle.
fn leaf(along: f32) -> f32 {
    let along = along.clamp(0.0, 1.0);
    (0.55 + 1.9 * along - 1.6 * along * along) * (1.0 - along * along * along * 0.8)
}
