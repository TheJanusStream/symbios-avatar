//! Tails.
//!
//! A tail is a curve out of the tail bone, on a chain of joints: the first
//! stands on the pelvis and is only stirred, the others are springs, so the
//! whole of it trails behind a walk where springs are stepped and sways a
//! little by itself where they are not. Every tail leaves the body backward
//! and is well behind the calves by the time it is down there.

use glam::{Vec2, Vec3};

use super::make::{blade, chance, cut, horn, plate, ramp, ring, scale, settle, sheet, turned};
use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::{Influence, Moving, Role};

const SMOOTH: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Curl of the end"),
    (Slider::Twist, "Winding to the side"),
    (Slider::Lean, "Carried high"),
    (Slider::Place, "Place"),
    (Slider::Detail, "Size of the tip"),
];

const FURRY: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Curl of the end"),
    (Slider::Twist, "Winding to the side"),
    (Slider::Lean, "Carried high"),
    (Slider::Place, "Place"),
    (Slider::Detail, "Shaggy"),
];

const SPIKED: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Curl of the end"),
    (Slider::Twist, "Winding to the side"),
    (Slider::Spread, "Size of the spikes"),
    (Slider::Lean, "Carried high"),
    (Slider::Place, "Place"),
    (Slider::Detail, "Number of spikes"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    glow: f32,
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow,
        sliders,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "tail",
        label: "Tail",
        group: "Back",
        styles: &[
            style(
                "devil",
                "Devil",
                [[0.46, 0.07, 0.06], [0.14, 0.05, 0.05]],
                0.0,
                SMOOTH,
            ),
            style(
                "forked",
                "Forked demon",
                [[0.17, 0.09, 0.11], [0.60, 0.10, 0.08]],
                0.0,
                SPIKED,
            ),
            style(
                "cat",
                "Cat",
                [[0.42, 0.30, 0.20], [0.12, 0.085, 0.07]],
                0.0,
                FURRY,
            ),
            style(
                "fox",
                "Fox",
                [[0.78, 0.34, 0.10], [0.95, 0.91, 0.84]],
                0.0,
                FURRY,
            ),
            style(
                "wolf",
                "Wolf",
                [[0.42, 0.41, 0.41], [0.14, 0.135, 0.14]],
                0.0,
                FURRY,
            ),
            style(
                "lion",
                "Lion",
                [[0.66, 0.50, 0.33], [0.22, 0.13, 0.08]],
                0.0,
                FURRY,
            ),
            style(
                "monkey",
                "Monkey",
                [[0.32, 0.21, 0.14], [0.52, 0.38, 0.26]],
                0.0,
                FURRY,
            ),
            style(
                "horse",
                "Horse",
                [[0.17, 0.10, 0.065], [0.32, 0.20, 0.12]],
                0.0,
                FURRY,
            ),
            style(
                "dragon",
                "Dragon",
                [[0.13, 0.24, 0.18], [0.72, 0.52, 0.26]],
                0.0,
                SPIKED,
            ),
            style(
                "lizard",
                "Lizard",
                [[0.17, 0.30, 0.15], [0.62, 0.60, 0.33]],
                0.0,
                SMOOTH,
            ),
            style(
                "scorpion",
                "Scorpion",
                [[0.15, 0.10, 0.085], [0.62, 0.24, 0.07]],
                0.0,
                SPIKED,
            ),
            style(
                "mechanical",
                "Mechanical",
                [[0.58, 0.60, 0.64], [0.20, 0.80, 1.0]],
                0.9,
                SMOOTH,
            ),
        ],
    },
    grow,
};

/// The joint a tail hangs from: the pelvis.
const PELVIS: usize = 0;

/// How many bones the chain has.
const LINKS: usize = 5;

/// How many steps the curve is drawn in.
const STEPS: usize = 24;

/// How a style of tail is carried: its length, how thick its root is, and how
/// steeply it goes, as angles up from straight back, at the root, along its
/// middle and at its end.
struct Carriage {
    long: f32,
    thick: f32,
    pitch: [f32; 3],
    /// How far it winds to one side by its end.
    aside: f32,
    /// How often in a second it sways, and how far each joint turns.
    sway: [f32; 2],
}

fn carriage(name: &str) -> Carriage {
    let of = |long, thick, pitch, aside, sway| Carriage {
        long,
        thick,
        pitch,
        aside,
        sway,
    };
    match name {
        "devil" => of(1.02, 0.0165, [-0.30, -1.02, 1.05], 0.55, [0.22, 0.070]),
        "forked" => of(1.05, 0.0240, [-0.25, -0.92, 0.75], 0.35, [0.18, 0.055]),
        "cat" => of(0.92, 0.0185, [-0.35, -0.98, 1.20], 0.50, [0.26, 0.085]),
        "fox" => of(0.80, 0.0230, [-0.40, -0.92, 0.05], 0.20, [0.20, 0.050]),
        "wolf" => of(0.70, 0.0230, [-0.60, -1.16, -0.70], 0.12, [0.18, 0.040]),
        "lion" => of(0.98, 0.0175, [-0.45, -1.08, 0.55], 0.35, [0.18, 0.060]),
        "monkey" => of(1.20, 0.0170, [-0.15, -0.75, 2.90], 0.60, [0.24, 0.070]),
        "horse" => of(0.92, 0.0240, [0.10, -1.30, -1.46], 0.0, [0.16, 0.040]),
        "dragon" => of(1.22, 0.0720, [-0.42, -0.92, 0.42], 0.42, [0.13, 0.040]),
        "lizard" => of(1.10, 0.0560, [-0.45, -0.95, 0.35], 0.62, [0.17, 0.055]),
        "scorpion" => of(1.32, 0.0600, [-0.10, 0.95, 2.75], 0.0, [0.14, 0.030]),
        _ => of(1.06, 0.0360, [-0.25, -0.90, 0.95], 0.30, [0.20, 0.060]),
    }
}

/// A tail's curve, with the joints that carry it.
struct Tail {
    path: Vec<Vec3>,
    /// Which way its upper side faces at each of those, carried along from the
    /// root without a twist.
    above: Vec<Vec3>,
    joints: Vec<usize>,
    /// What everything about it is measured by.
    size: f32,
    /// Its length.
    long: f32,
    thick: f32,
}

impl Tail {
    fn new(piece: &Piece, body: &mut Body, grown: &mut Grown) -> Option<Self> {
        let how = carriage(piece.style.name);
        let extra = piece.extra;
        let size = body.scale * piece.grown(Slider::Size, 1.0, 0.28);
        let long = size * piece.grown(Slider::Length, how.long, 0.25);
        let thick = size * piece.grown(Slider::Width, how.thick, 0.32);
        let seat = body.on_body(Vec3::new(0.0, 0.968 + 0.018 * extra.place, -0.11));
        // It may stand up far more than it may drop toward the legs.
        let high = if extra.lean < 0.0 { 0.17 } else { 0.34 } * extra.lean;
        let pitch = [
            how.pitch[0] + high * 0.6,
            how.pitch[1] + high,
            how.pitch[2] + high * 0.4 + 0.62 * extra.curve,
        ];
        let aside = how.aside + 0.45 * extra.twist;
        // It starts under the skin and widens into it.
        let out = Vec3::new(0.0, seat.out.y, seat.out.z).normalize_or(Vec3::NEG_Z);
        let leaves = out.y.det_atan2(-out.z);
        let start = Vec3::new(0.0, seat.at.y, seat.at.z) - out * (0.35 * thick + 0.022 * size);
        let step = long / STEPS as f32;
        let mut at = start;
        let mut path = vec![at];
        for index in 0..STEPS {
            let along = (index as f32 + 0.5) / STEPS as f32;
            // Square out of the skin, then into its own line.
            let up = leaves
                + (pitch[0] - leaves) * ramp(0.0, 0.13, along)
                + (pitch[1] - pitch[0]) * ramp(0.02, 0.38, along)
                + (pitch[2] - pitch[1]) * ramp(0.40, 1.0, along);
            let turn = aside * ramp(0.10, 0.9, along);
            at += Vec3::new(
                up.det_cos() * turn.det_sin(),
                up.det_sin(),
                -up.det_cos() * turn.det_cos(),
            ) * step;
            path.push(at);
        }
        // It lies along the ground rather than in it.
        for (index, at) in path.iter_mut().enumerate() {
            let floor = (thick * (1.0 - 0.7 * index as f32 / STEPS as f32) + 0.012 * size)
                .min(0.4 * start.y);
            let over = at.y - floor;
            let soft = 0.05 * size;
            let lifted = floor + 0.5 * (over + (over * over + soft * soft).sqrt());
            at.y += (lifted - at.y) * ramp(0.05, 0.3, index as f32 / STEPS as f32);
        }

        let mut above = vec![Vec3::Y];
        for index in 1..=STEPS {
            let ahead = (path[index] - path[index - 1]).normalize_or(Vec3::NEG_Z);
            let was = above[index - 1];
            above.push((was - ahead * was.dot(ahead)).normalize_or(was));
        }

        let mut joints = Vec::with_capacity(LINKS + 1);
        let mut parent = PELVIS;
        for link in 0..=LINKS {
            let role = if link == 0 {
                Role::Helper
            } else {
                Role::Spring
            };
            parent = body.attach(parent, path[link * STEPS / LINKS], role)?;
            joints.push(parent);
            if link < LINKS {
                let [rate, swing] = how.sway;
                let far = 0.6 + 0.22 * link as f32;
                // One wave runs down it, joint after joint.
                let phase = 1.0 - 0.13 * link as f32;
                grown
                    .moving
                    .push(Moving::swinging(parent, Vec3::Y, rate, swing * far, phase));
            }
        }
        Some(Self {
            path,
            above,
            joints,
            size,
            long,
            thick,
        })
    }

    /// The place at a share of its length, the way it runs there, and its
    /// upper side.
    fn at(&self, along: f32) -> (Vec3, Vec3, Vec3) {
        let place = along.clamp(0.0, 1.0) * STEPS as f32;
        let from = (place as usize).min(STEPS - 1);
        let (a, b) = (self.path[from], self.path[from + 1]);
        let ahead = (b - a).normalize_or(Vec3::NEG_Z);
        let above = self.above[from].lerp(self.above[from + 1], place - from as f32);
        (
            a.lerp(b, place - from as f32),
            ahead,
            (above - ahead * above.dot(ahead)).normalize_or(Vec3::Y),
        )
    }

    /// How a point at a share of its length is carried.
    fn skin(&self, along: f32) -> VertexSkin {
        let place = (along.clamp(0.0, 1.0) * LINKS as f32 - 0.5).max(0.0);
        let from = (place as usize).min(LINKS - 1);
        let share = if along * (LINKS as f32) < 0.5 {
            0.0
        } else {
            place - from as f32
        };
        let mut skin = [Influence {
            joint: self.joints[from] as u16,
            weight: 0.0,
        }; 4];
        skin[0].weight = 1.0 - share;
        skin[1] = Influence {
            joint: self.joints[from + 1] as u16,
            weight: share,
        };
        skin
    }

    fn whole(&self, mesh: &PolyMesh, along: f32) -> Hold {
        Hold::Each(vec![self.skin(along); mesh.vertex_count()])
    }

    /// Its body: round, by its radius and its colour at a share of its length
    /// and an angle round it, `1` its upper side and `-1` its lower.
    fn tube(
        &self,
        sides: usize,
        stations: &[f32],
        radius: impl Fn(f32, f32) -> f32,
        shade: impl Fn(f32, f32) -> Vec3,
    ) -> (PolyMesh, Hold) {
        let mut mesh = PolyMesh::new();
        let (mut colours, mut skins) = (Vec::new(), Vec::new());
        for &along in stations {
            let (at, ahead, above) = self.at(along);
            let side = above.cross(ahead);
            for step in 0..sides {
                let turn = std::f32::consts::TAU * step as f32 / sides as f32;
                let out = above * turn.det_cos() + side * turn.det_sin();
                mesh.push_vertex(at + out * radius(along, turn.det_cos()).max(1.0e-5));
                colours.push(shade(along, turn.det_cos()));
                skins.push(self.skin(along));
            }
        }
        let of = |row: usize, step: usize| (row * sides + step % sides) as u32;
        for row in 1..stations.len() {
            for step in 0..sides {
                mesh.push_face([
                    of(row - 1, step),
                    of(row, step),
                    of(row, step + 1),
                    of(row - 1, step + 1),
                ]);
            }
        }
        mesh.push_face((0..sides).map(|step| of(0, step)).collect::<Vec<_>>());
        mesh.push_face(
            (0..sides)
                .rev()
                .map(|step| of(stations.len() - 1, step))
                .collect::<Vec<_>>(),
        );
        mesh.set_colours(colours);
        (mesh, Hold::Each(skins))
    }

    /// Fur round it: pointed locks in rings, each over the roots of the next.
    /// They are lit as the round body under them is, so they read as one soft
    /// coat with a broken outline and not as so many blades.
    fn fur(
        &self,
        grown: &mut Grown,
        [rings, around]: [usize; 2],
        [from, to]: [f32; 2],
        shape: impl Fn(f32) -> Coat,
        shade: impl Fn(f32, f32) -> Vec3,
    ) {
        let mut coat = PolyMesh::new();
        let (mut colours, mut normals, mut skins) = (Vec::new(), Vec::new(), Vec::new());
        for row in 0..rings {
            let base = from + (to - from) * row as f32 / (rings - 1).max(1) as f32;
            for step in 0..around {
                let which = row * around + step;
                let along = (base + 0.6 * (to - from) / rings as f32 * (chance(which + 300) - 0.5))
                    .clamp(0.0, 1.0);
                let (at, ahead, above) = self.at(along);
                let side = above.cross(ahead);
                let Coat {
                    radius,
                    long,
                    stand,
                } = shape(along);
                let turn = std::f32::consts::TAU
                    * (step as f32 + 0.5 * (row % 2) as f32 + 0.5 * chance(which))
                    / around as f32;
                let out = above * turn.det_cos() + side * turn.det_sin();
                let long = long * (0.75 + 0.50 * chance(which + 70));
                let wide =
                    (std::f32::consts::TAU * radius / around as f32 * 1.10).max(0.008 * self.size);
                let flat = ahead.cross(out);
                let root = at + out * radius * 0.90;
                // It follows the bend of the tail, a little off it at its end.
                let far = along + long / self.long;
                let (beyond, onward, over) = self.at(far);
                let around = over * turn.det_cos() + over.cross(onward) * turn.det_sin();
                let lie = shape(far.min(1.0)).radius * if far > 1.0 { 0.35 } else { 0.95 };
                let end = beyond
                    + onward * (far - 1.0).max(0.0) * self.long
                    + around * (lie + long * stand);
                let middle = root.lerp(end, 0.45) + out * long * stand * 0.3;
                let tone = shade(along, turn.det_cos());
                let own = 0.92 + 0.18 * chance(which + 11);
                let far = shade((along + 0.6 * long / self.long).min(1.0), turn.det_cos());
                let corners = [
                    (root, tone * own),
                    (middle + flat * wide * 0.5, tone * own * 1.04),
                    (end, far * own * 1.14),
                    (middle - flat * wide * 0.5, tone * own * 1.04),
                ];
                let first = coat.vertex_count() as u32;
                for (point, tone) in corners {
                    coat.push_vertex(point);
                    colours.push(tone);
                    normals.push((out + ahead * 0.25).normalize_or(out));
                    skins.push(self.skin(along));
                }
                coat.push_face([first, first + 1, first + 2, first + 3]);
            }
        }
        coat.set_colours(colours);
        coat.set_normals(normals);
        grown.add(coat, Finish::FEATHER, &Hold::Each(skins));
    }
}

/// Fur at one place of a tail: how thick the body under it is, how long the
/// locks are and how far they stand off.
struct Coat {
    radius: f32,
    long: f32,
    stand: f32,
}

/// Even shares from `from` to `to`.
fn even(count: usize, from: f32, to: f32) -> Vec<f32> {
    (0..count)
        .map(|at| from + (to - from) * at as f32 / (count - 1) as f32)
        .collect()
}

/// How a tail thins from its root to its end, spreading where it leaves the
/// body.
fn taper(along: f32, end: f32, spread: f32) -> f32 {
    (end + (1.0 - end) * (1.0 - along).det_powf(0.85)) * (1.0 + spread * ramp(0.13, 0.0, along))
}

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let Some(tail) = Tail::new(piece, body, grown) else {
        return;
    };
    let first = grown.solid.vertex_count();
    match piece.style.name {
        "devil" => devil(piece, &tail, grown),
        "forked" => forked(piece, &tail, grown),
        "fox" | "wolf" => brush(piece, &tail, grown),
        "cat" | "monkey" | "lion" => slender(piece, &tail, grown),
        "horse" => horse(piece, &tail, grown),
        "dragon" | "lizard" => reptile(piece, &tail, grown),
        "scorpion" => scorpion(piece, &tail, grown),
        _ => machine(piece, &tail, grown),
    }
    settle(
        &mut grown.solid.positions[first..],
        0.045 * tail.size.min(1.0),
    );
}

const SPADE: &[[f32; 2]] = &[
    [0.0, 0.05],
    [0.05, 0.36],
    [0.16, 0.44],
    [0.36, 0.33],
    [0.64, 0.17],
    [0.86, 0.06],
    [1.0, 0.002],
];

fn devil(piece: &Piece, tail: &Tail, grown: &mut Grown) {
    let skin = Finish::SKIN;
    let (mesh, hold) = tail.tube(
        8,
        &even(20, 0.0, 1.0),
        |along, _| tail.thick * taper(along, 0.42, 1.0),
        |along, above| piece.shade((along * 1.3 - 0.45).max(0.0)) * (1.0 + 0.10 * above),
    );
    grown.add(mesh, skin, &hold);
    let (end, ahead, above) = tail.at(1.0);
    let across = above.cross(ahead).normalize_or(Vec3::X);
    let long = 0.135 * tail.size * piece.grown(Slider::Detail, 1.0, 0.30);
    let tones = [piece.tip * 1.15, piece.tip.lerp(piece.colour, 0.35)];
    let mesh = blade(
        end - ahead * 0.006 * tail.size,
        ahead,
        across,
        long,
        SPADE,
        0.013 * tail.size,
        tones,
    );
    let hold = tail.whole(&mesh, 1.0);
    grown.add(mesh, Finish::SHELL, &hold);
}

fn forked(piece: &Piece, tail: &Tail, grown: &mut Grown) {
    let (mesh, hold) = tail.tube(
        8,
        &even(14, 0.0, 0.86),
        |along, _| tail.thick * taper(along, 0.44, 1.2) * (1.0 + 0.04 * (along * 60.0).det_sin()),
        |along, above| piece.shade((along - 0.55).max(0.0)) * (0.92 + 0.14 * above),
    );
    grown.add(mesh, Finish::SKIN, &hold);
    let dark = Vec3::new(0.12, 0.10, 0.095);
    let (end, ahead, above) = tail.at(0.85);
    let across = above.cross(ahead).normalize_or(Vec3::X);
    for side in [1.0f32, -1.0] {
        // Each prong bends out and comes in again to a hooked blade.
        let long = 0.21 * tail.size;
        let out = across * side;
        let path = super::make::through(
            &[
                end - ahead * 0.02 * tail.size,
                end + (ahead * 0.35 + out * 0.22) * long,
                end + (ahead * 0.72 + out * 0.36 + above * 0.05) * long,
                end + (ahead * 1.05 + out * 0.32 + above * 0.10) * long,
            ],
            2,
        );
        let thick = tail.thick * 0.48;
        let mesh = horn(
            &path,
            6,
            |on| thick * (1.0 - 0.45 * on),
            |_, _| 0.0,
            |on, _| piece.shade(0.35 + 0.5 * on),
        );
        let hold = tail.whole(&mesh, 0.97);
        grown.add(mesh, Finish::SKIN, &hold);
        let last = path.len() - 1;
        let way = (path[last] - path[last - 1]).normalize_or(ahead);
        let long = 0.115 * tail.size * piece.grown(Slider::Spread, 1.0, 0.28);
        let mesh = blade(
            path[last] - way * 0.005 * tail.size,
            way,
            out,
            long,
            SPADE,
            0.010 * tail.size,
            [dark, piece.tip],
        );
        let hold = tail.whole(&mesh, 1.0);
        grown.add(mesh, Finish::HORN, &hold);
    }
    thorns(piece, tail, grown, 0.80, dark, 0.050);
}

/// A row of thorns down its upper side.
fn thorns(piece: &Piece, tail: &Tail, grown: &mut Grown, to: f32, tone: Vec3, long: f32) {
    let many = (9.0 * piece.grown(Slider::Detail, 1.0, 0.22))
        .round()
        .clamp(2.0, 18.0) as usize;
    for at in 0..many {
        let along = 0.07 + (to - 0.07) * at as f32 / (many - 1) as f32;
        let (root, ahead, above) = tail.at(along);
        let long = tail.size * long * piece.grown(Slider::Spread, 1.0, 0.30) * (1.0 - 0.50 * along);
        let thick = tail.thick * taper(along, 0.44, 0.0);
        let path = [
            Vec3::ZERO,
            above * 0.55 + ahead * 0.15,
            above * 0.95 + ahead * 0.55,
        ]
        .map(|at| root + above * thick * 0.75 + at * long);
        let mesh = horn(
            &path,
            4,
            |on| long * 0.21 * (1.0 - on),
            |_, _| 0.0,
            |on, _| piece.colour.lerp(tone, on * 1.4) * (0.9 + 0.8 * on),
        );
        let hold = tail.whole(&mesh, along);
        grown.add(mesh, Finish::HORN, &hold);
    }
}

fn brush(piece: &Piece, tail: &Tail, grown: &mut Grown) {
    let fox = piece.style.name == "fox";
    let full = tail.thick * if fox { 3.7 } else { 2.5 };
    let radius = |along: f32| {
        let swell = ramp(0.02, 0.52, along) * ramp(1.02, 0.60, along);
        tail.thick * (1.05 - 0.75 * along) + (full - tail.thick) * swell
    };
    let tone = |along: f32, above: f32| {
        if fox {
            // Darker down the back of it, a white tip.
            let coat = piece.colour
                * (1.0 - 0.30 * ramp(0.2, 1.0, above))
                * (1.0 - 0.25 * ramp(0.14, 0.0, along));
            coat.lerp(piece.tip, ramp(0.68, 0.82, along))
        } else {
            let saddle = 0.60 * ramp(-0.1, 1.0, above) + 0.45 * ramp(0.72, 0.95, along);
            piece.colour.lerp(piece.tip, saddle.min(1.0)) * (1.0 + 0.35 * ramp(0.1, -1.0, above))
        }
    };
    let (mesh, hold) = tail.tube(
        9,
        &even(11, 0.0, 1.0),
        |along, _| radius(along) * 0.93,
        tone,
    );
    grown.add(mesh, Finish::FEATHER, &hold);
    let long = 0.150 * tail.size * piece.grown(Slider::Detail, 1.0, 0.28);
    let stand = (0.085 + 0.022 * piece.extra.detail).max(0.02);
    let coat = |along: f32| Coat {
        radius: radius(along) * 0.95,
        long: long * (0.45 + 0.60 * ramp(0.0, 0.5, along)),
        stand: stand * (1.0 - 0.5 * ramp(0.7, 1.0, along)),
    };
    tail.fur(grown, [16, 15], [0.075, 0.99], coat, tone);
}

fn slender(piece: &Piece, tail: &Tail, grown: &mut Grown) {
    let name = piece.style.name;
    let end = match name {
        "cat" => 0.62,
        "lion" => 0.42,
        _ => 0.50,
    };
    // A cat's is ringed; its rows come in pairs at every edge of a ring.
    let stations: Vec<f32> = if name == "cat" {
        let mut rows = vec![0.0, 0.06];
        for ring in 0..7 {
            let at = 0.12 + 0.105 * ring as f32;
            rows.extend([at, at + 0.012, at + 0.042, at + 0.054]);
        }
        rows.extend([0.86, 0.94, 0.98, 1.0]);
        rows
    } else {
        even(22, 0.0, 1.0)
    };
    let dark = |along: f32| {
        if name == "cat" {
            if along >= 0.86 {
                return 1.0;
            }
            let ring = ((along - 0.12 + 0.001) / 0.105).fract();
            return if along > 0.11 && ring > 0.08 && ring < 0.45 {
                0.85
            } else {
                0.0
            };
        }
        if name == "monkey" { along } else { 0.0 }
    };
    let puff = 1.0 + 0.25 * (piece.extra.detail).max(-2.0);
    let sides = 8;
    let (mesh, hold) = tail.tube(
        sides,
        &stations,
        |along, _| {
            let round = if along > 0.955 {
                (1.0 - ((along - 0.955) / 0.045).det_powf(2.0))
                    .max(0.0)
                    .sqrt()
            } else {
                1.0
            };
            tail.thick
                * taper(along, end, 0.8)
                * round
                * if name == "cat" {
                    1.0 + 0.25 * (puff - 1.0) * ramp(0.1, 0.8, along)
                } else {
                    1.0
                }
        },
        |along, above| {
            piece.shade(dark(along)) * (0.96 + 0.12 * above) * (1.0 - 0.12 * ramp(0.0, -1.0, above))
        },
    );
    grown.add(mesh, Finish::FEATHER, &hold);
    if name == "lion" {
        // The tuft.
        let long = 0.105 * tail.size * piece.grown(Slider::Detail, 1.0, 0.32);
        let coat = |along: f32| Coat {
            radius: tail.thick * (0.50 + 1.05 * ramp(0.78, 0.93, along) * ramp(1.10, 0.95, along)),
            long: long * (0.6 + 0.6 * ramp(0.80, 1.0, along)),
            stand: 0.14,
        };
        let tone = |along: f32, above: f32| {
            piece.colour.lerp(piece.tip, ramp(0.76, 0.86, along)) * (1.05 + 0.25 * above)
        };
        let (mesh, hold) = tail.tube(
            8,
            &even(5, 0.80, 1.0),
            |along, _| coat(along).radius * 0.9 * (1.0 - 0.6 * ramp(0.95, 1.0, along)),
            tone,
        );
        grown.add(mesh, Finish::FEATHER, &hold);
        tail.fur(grown, [9, 13], [0.79, 1.0], coat, tone);
    } else {
        // A down of short hair along the outline.
        let long = 0.024 * tail.size * piece.grown(Slider::Detail, 1.0, 0.38);
        let coat = |along: f32| Coat {
            radius: tail.thick * taper(along, end, 0.3),
            long,
            stand: 0.10,
        };
        tail.fur(grown, [15, 8], [0.09, 0.97], coat, |along, above| {
            piece.shade(dark(along)) * (0.96 + 0.12 * above)
        });
    }
}

fn horse(piece: &Piece, tail: &Tail, grown: &mut Grown) {
    let (mesh, hold) = tail.tube(
        8,
        &even(7, 0.0, 0.34),
        |along, _| tail.thick * taper(along / 0.34, 0.45, 0.7),
        |_, _| piece.colour * 0.8,
    );
    grown.add(mesh, Finish::dull(0.55), &hold);
    // Locks, each from its own place on the dock, falling with the curve and
    // fanning out a little.
    let many = (24.0 * piece.grown(Slider::Detail, 1.0, 0.20))
        .round()
        .clamp(10.0, 44.0) as usize;
    for lock in 0..many {
        let from = 0.02 + 0.24 * chance(lock);
        let round = std::f32::consts::TAU * (lock as f32 * 0.381_966).fract();
        let (rise, wide) = (round.det_cos(), round.det_sin());
        let reach = 0.80 + 0.20 * chance(lock + 100);
        let full = tail.thick * (1.2 + 2.3 * chance(lock + 31));
        let half = 0.017 * tail.size * (0.8 + 0.5 * chance(lock + 57));
        let tone =
            piece.colour.lerp(piece.tip, chance(lock + 11) * 0.7) * (0.85 + 0.25 * rise.max(0.0));
        const ROWS: usize = 7;
        let mut skins = Vec::new();
        let place = |row: usize| {
            let on = row as f32 / (ROWS - 1) as f32;
            let along = from + (reach - from) * on;
            (on, along)
        };
        let mesh = sheet([ROWS, 3], |row, column| {
            let (on, along) = place(row);
            let (at, ahead, above) = tail.at(along);
            let side = above.cross(ahead);
            let fan =
                full * (0.45 + 0.75 * ramp(0.0, 0.45, on)) * (1.0 - 0.45 * ramp(0.65, 1.0, on));
            let wave = 0.22 * full * ramp(0.2, 0.7, on) * (on * 6.5 + 0.35 * lock as f32).det_sin();
            let out = above * rise + side * wide;
            let across = column as f32 - 1.0;
            let flat = out.cross(ahead);
            let thin = half * (0.45 + 0.55 * ramp(0.0, 0.3, on)) * (1.0 - on.det_powf(3.0));
            let point =
                at + out * (fan + if column == 1 { half * 0.45 } else { 0.0 }) + side * wave
                    - flat * across * thin;
            (
                point,
                tone * (0.72 + 0.45 * on) * if column == 1 { 1.12 } else { 0.9 },
            )
        });
        for row in 0..ROWS {
            let (_, along) = place(row);
            skins.extend(std::iter::repeat_n(tail.skin(along), 3));
        }
        skins.truncate(mesh.vertex_count());
        grown.add(mesh, Finish::dull(0.42), &Hold::Each(skins));
    }
}

fn reptile(piece: &Piece, tail: &Tail, grown: &mut Grown) {
    let dragon = piece.style.name == "dragon";
    let stations = even(
        if dragon { 17 } else { 26 },
        0.0,
        if dragon { 0.97 } else { 1.0 },
    );
    let radius = |along: f32, above: f32| {
        let flat = 1.0 - 0.14 * ramp(-0.3, -1.0, above);
        // Rings like a crocodile's.
        let ring = if dragon {
            1.0
        } else {
            1.0 + 0.030 * (along * 90.0).det_sin() * (1.0 - along)
        };
        tail.thick * taper(along, 0.06, 0.55) * flat * ring
    };
    let belly = |above: f32| ramp(-0.35, -0.75, above);
    let count = stations.len();
    let (mesh, hold) = tail.tube(
        if dragon { 8 } else { 10 },
        &stations,
        radius,
        |along, above| {
            let row = (along * (count - 1) as f32).round() as usize;
            if dragon {
                let plates = if row.is_multiple_of(2) { 0.82 } else { 1.05 };
                (piece.colour * (0.80 + 0.25 * above)).lerp(piece.tip * plates, belly(above))
            } else {
                // Bands across the back, a pale belly.
                let band = if row % 4 < 2 { 0.0 } else { 0.55 };
                let back = piece.colour.lerp(piece.tip, band * ramp(-0.4, 0.3, above))
                    * (0.9 + 0.12 * above);
                back.lerp(piece.tip * 1.05, 0.8 * belly(above))
            }
        },
    );
    grown.add(mesh, Finish::dull(if dragon { 0.42 } else { 0.36 }), &hold);
    if !dragon {
        return;
    }
    // Scales over its back and sides.
    for row in 0..7 {
        let along = 0.10 + 0.70 * row as f32 / 6.0;
        let (at, ahead, above) = tail.at(along);
        let side = above.cross(ahead);
        for step in 0..4 {
            let turn = (step as f32 - 1.5 + 0.25 * if row % 2 == 0 { 1.0 } else { -1.0 }) * 0.62;
            let out = above * turn.det_cos() + side * turn.det_sin();
            let thick = radius(along, 1.0);
            let own = 0.85 + 0.30 * chance(row * 7 + step);
            let mesh = scale(
                at + out * thick * 0.97,
                [ahead, out],
                [
                    thick * 1.35 + 0.018 * tail.size,
                    thick * 0.84,
                    thick * 0.10,
                    thick * 0.12,
                ],
                [
                    piece.colour * 0.72 * own,
                    piece.colour.lerp(piece.tip, 0.30) * own,
                ],
            );
            let hold = tail.whole(&mesh, along);
            grown.add(mesh, Finish::dull(0.38), &hold);
        }
    }
    // The ridge: plates that stand like a flame, smaller and smaller.
    let many = (10.0 * piece.grown(Slider::Detail, 1.0, 0.20))
        .round()
        .clamp(3.0, 24.0) as usize;
    for at in 0..many {
        let along = 0.035 + 0.88 * at as f32 / (many - 1) as f32;
        let (root, ahead, above) = tail.at(along);
        let thick = radius(along, 1.0);
        let high = tail.size
            * 0.100
            * piece.grown(Slider::Spread, 1.0, 0.30)
            * (0.55 + 0.45 * ramp(0.0, 0.2, along))
            * (1.0 - 0.72 * along);
        let wide = high * 0.95;
        let widths: [[f32; 2]; 4] = [[0.0, 0.42], [0.30, 0.36], [0.68, 0.15], [1.0, 0.004]];
        let mesh = blade(
            root + above * thick * 0.80,
            (above + ahead * 0.60).normalize_or(above),
            ahead,
            high * 1.15,
            &widths,
            wide * 0.13,
            [piece.colour * 1.1, piece.tip],
        );
        let hold = tail.whole(&mesh, along);
        grown.add(mesh, Finish::HORN, &hold);
    }
    // And a spear's head at the end.
    let (end, ahead, above) = tail.at(0.96);
    let long = 0.170 * tail.size * piece.grown(Slider::Spread, 1.0, 0.25);
    let mesh = blade(
        end,
        ahead,
        above.cross(ahead).normalize_or(Vec3::X),
        long,
        SPADE,
        0.017 * tail.size,
        [piece.colour, piece.tip],
    );
    let hold = tail.whole(&mesh, 1.0);
    grown.add(mesh, Finish::HORN, &hold);
}

fn scorpion(piece: &Piece, tail: &Tail, grown: &mut Grown) {
    const PARTS: usize = 6;
    let shell = Finish::SHELL;
    for part in 0..PARTS {
        let from = 0.90 * part as f32 / PARTS as f32;
        let to = 0.90 * (part + 1) as f32 / PARTS as f32;
        let own = 1.0 - 0.07 * part as f32;
        // Drawn in at both ends, with a rim, and keeled along its back.
        let rows = [0.0, 0.18, 0.60, 0.88, 1.0].map(|on| from + (to - from) * on);
        let radius = |along: f32, above: f32| {
            let on = (along - from) / (to - from);
            let swell = 0.78 + 0.50 * ramp(0.0, 0.58, on) * ramp(1.18, 0.70, on);
            let keel = 1.0 + 0.14 * ramp(0.55, 1.0, above) - 0.12 * ramp(-0.6, -1.0, above);
            tail.thick
                * own
                * swell
                * keel
                * if part == 0 {
                    1.0 + 0.5 * ramp(0.4, 0.0, on)
                } else {
                    1.0
                }
        };
        let (mesh, hold) = tail.tube(8, &rows, radius, |along, above| {
            let on = (along - from) / (to - from);
            let edge = ramp(0.70, 1.0, on) + 0.6 * ramp(-0.2, -0.9, above);
            piece.colour.lerp(piece.tip, 0.55 * edge.min(1.0)) * (0.9 + 0.2 * above)
        });
        grown.add(mesh, shell, &hold);
    }
    // The bulb and its sting.
    let (at, ahead, above) = tail.at(0.90);
    let long = 0.115 * tail.size * piece.grown(Slider::Spread, 1.0, 0.30);
    let knots = [
        at - ahead * 0.10 * long,
        at + ahead * 0.55 * long - above * 0.10 * long,
        at + ahead * 1.05 * long - above * 0.45 * long,
        at + ahead * 1.25 * long - above * 1.05 * long,
    ];
    let path = super::make::through(&knots, 3);
    let mesh = horn(
        &path,
        7,
        |on| {
            long * (0.18 + 0.24 * ramp(0.0, 0.26, on))
                * (1.0 - ramp(0.28, 0.66, on) * 0.80)
                * (1.0 - ramp(0.62, 1.0, on)).max(0.0)
        },
        |_, _| 0.0,
        |on, _| {
            piece
                .colour
                .lerp(piece.tip, ramp(0.0, 0.4, on))
                .lerp(Vec3::new(0.07, 0.04, 0.04), ramp(0.5, 0.8, on))
        },
    );
    let hold = tail.whole(&mesh, 1.0);
    grown.add(mesh, shell, &hold);
    // Small spines along both edges.
    let many = (4.0 * piece.grown(Slider::Detail, 1.0, 0.25))
        .round()
        .clamp(0.0, 12.0) as usize;
    for at in 0..many {
        let along = 0.10 + 0.74 * at as f32 / (many.max(2) - 1) as f32;
        let (root, ahead, above) = tail.at(along);
        let side = above.cross(ahead);
        for hand in [1.0f32, -1.0] {
            let out = (above * 0.7 + side * hand).normalize_or(above);
            let long = 0.026 * tail.size * piece.grown(Slider::Spread, 1.0, 0.30);
            let path = [0.0, 0.55, 1.0].map(|on| {
                root + out * (tail.thick * 0.85 * (1.0 - 0.35 * along) + long * on)
                    + ahead * long * 0.5 * on * on
            });
            let mesh = horn(
                &path,
                4,
                |on| long * 0.24 * (1.0 - on),
                |_, _| 0.0,
                |on, _| piece.shade(on),
            );
            let hold = tail.whole(&mesh, along);
            grown.add(mesh, shell, &hold);
        }
    }
}

fn machine(piece: &Piece, tail: &Tail, grown: &mut Grown) {
    const PARTS: usize = 9;
    let steel = Finish::STEEL;
    let dark = Finish {
        roughness: 0.45,
        ..Finish::STEEL
    };
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    // The cable inside.
    let (mesh, hold) = tail.tube(
        5,
        &even(10, 0.0, 0.96),
        |along, _| tail.thick * 0.50 * taper(along, 0.40, 0.8),
        |_, _| Vec3::splat(0.10),
    );
    grown.add(mesh, Finish::dull(0.6), &hold);
    for part in 0..PARTS {
        let along = 0.045 + 0.90 * (part as f32 + 0.5) / PARTS as f32;
        let (at, ahead, above) = tail.at(along);
        let side = above.cross(ahead);
        let thick = tail.thick * taper(along, 0.40, 0.25);
        let long = 0.40 * tail.long / PARTS as f32;
        // A collar with a flat back and two flat sides.
        let outline = [
            [0.0f32, 1.0],
            [-0.62, 0.84],
            [-1.0, 0.30],
            [-0.86, -0.55],
            [0.0, -0.90],
            [0.86, -0.55],
            [1.0, 0.30],
            [0.62, 0.84],
        ]
        .map(|[x, y]| Vec2::new(x, y) * thick);
        let place = |of: Vec3| at + side * -of.x + above * of.y + ahead * -of.z;
        let shade = |of: Vec2, front: bool| {
            let top = 0.72 + 0.28 * (of.y / thick).clamp(-1.0, 1.0);
            piece.colour * top * if front { 0.75 } else { 1.05 }
        };
        let mesh = plate(&outline, long * 1.7, thick * 0.22, place, shade);
        let hold = tail.whole(&mesh, along);
        grown.add(mesh, steel, &hold);
        // The lit joint behind it.
        let next = 0.045 + 0.90 * (part as f32 + 1.0) / PARTS as f32;
        if part + 1 < PARTS {
            let (at, ahead, _) = tail.at(next);
            let mut glow = ring(
                at,
                ahead,
                [8, 3],
                |_| thick * 0.60,
                |_| Vec2::splat(thick * 0.13),
            );
            glow.paint(piece.tip);
            let hold = tail.whole(&glow, next);
            grown.add(glow, lamp, &hold);
        }
    }
    // Three claws round a lens.
    let (end, ahead, above) = tail.at(0.965);
    let side = above.cross(ahead);
    let grip = 0.075 * tail.size * piece.grown(Slider::Detail, 1.0, 0.30);
    let hub = tail.thick * 0.52;
    let mesh = cut(&turned(
        end - ahead * hub * 0.8,
        ahead,
        8,
        &[
            (0.0, hub * 0.8, piece.colour * 0.6),
            (hub, hub * 1.1, piece.colour),
            (hub * 1.7, hub * 0.8, piece.colour * 0.7),
        ],
    ));
    let hold = tail.whole(&mesh, 1.0);
    grown.add(mesh, dark, &hold);
    let mesh = turned(
        end + ahead * hub * 0.8,
        ahead,
        8,
        &[
            (0.0, hub * 0.55, piece.tip),
            (hub * 0.35, hub * 0.25, piece.tip),
        ],
    );
    let hold = tail.whole(&mesh, 1.0);
    grown.add(mesh, lamp, &hold);
    for claw in 0..3 {
        let turn = std::f32::consts::TAU * claw as f32 / 3.0;
        let out = above * turn.det_cos() + side * turn.det_sin();
        let knots = [(0.0, 0.0), (0.45, 0.42), (0.95, 0.40), (1.35, 0.08)]
            .map(|(on, off)| end + ahead * on * grip + out * (hub * 0.75 + off * grip));
        let mesh = cut(&horn(
            &knots,
            4,
            |on| grip * 0.13 * (1.0 - 0.75 * on),
            |_, _| 0.0,
            |on, _| piece.colour * (0.75 + 0.35 * on),
        ));
        let hold = tail.whole(&mesh, 1.0);
        grown.add(mesh, steel, &hold);
    }
}
