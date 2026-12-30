//! The wing of a flying reptile: skin behind an arm and behind one finger longer
//! than the arm.
//!
//! It is hung and driven as the leather wings of a dragon are ([`super::super::wings`]):
//! built closed, each joint with one turn that takes it to its place in the open wing
//! ([`Rig::folds`]), and the whole beating about a joint of its own over the shoulder.
//! What differs is how the skin closes. A dragon's lies in pleats between four
//! fingers; here there is one finger and nothing to pleat it against.
//!
//! **So it closes as a sheet of paper is sheared, not as a fan.** Lines run back from
//! the arm to the free edge, each on a joint of its own that turns against the bone it
//! stands on. Open they stand square to the arm. Closed they all lie back along the
//! finger, one beside the other, and the sheet between them is a narrow band. No line
//! ever crosses another on the way, so the skin never goes through itself, however far
//! the wing is open.

use glam::{Mat3, Quat, Vec2, Vec3};

use super::super::super::page::Page;
use super::super::body::Joints;
use super::super::net::{Held, by_one, mixed, shared};
use super::super::shape::Shape;
use super::super::wings::{across, turned};
use crate::det::{self, DetMath};
use crate::human::extras::make::{chance, horn, mirrored, ramp, through};
use crate::human::extras::{Finish, Grown, Hold};
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Rig, Role};
use crate::wing::Drive;

/// How a kind's wing is made, in withers' heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wing {
    /// Elbow, wrist and knuckle of the closed left one, each out, up and ahead of the
    /// shoulder.
    pub arm: [[f32; 3]; 3],
    /// How long the finger is.
    pub finger: f32,
    /// How steeply its two halves rise toward the tail, closed, in degrees.
    pub rises: [f32; 2],
    /// How deep the open wing is from the arm to its free edge: at the body, at the
    /// elbow, at the wrist and at the knuckle.
    pub deep: [f32; 4],
    /// How thick the arm is at the elbow, half through.
    pub thick: f32,
}

/// Its bones: upper arm, forearm, the long bone of the hand and the finger's halves.
const BONES: usize = 5;
/// How each stands in the open wing, from straight out, forward counting up, in
/// radians. Provenance: **chosen by render**.
const OPEN: [f32; BONES] = [-0.30, 0.42, 0.10, -0.26, -0.50];
/// How far the open wing is raised over the level, in radians.
const RAISED: f32 = 0.10;

/// Strokes a second and how far to either side: the wing, the forearm and the two
/// halves of the finger, with how late each comes; and how far the free edge gives.
const BEATS: f32 = 1.1;
const STROKE: [(f32, f32); BONES] = [
    (0.50, 0.50),
    (0.12, 0.40),
    (0.0, 0.0),
    (0.14, 0.32),
    (0.16, 0.24),
];
const GIVES: f32 = 0.13;

/// A line of the skin: which bone it stands on, how far along that, and how steeply it
/// runs up toward the tail when the wing is closed, in degrees: on the finger more
/// steeply than the finger itself, so that the skin lies between it and the back, and at
/// the shoulder down along the flank. The last has no length and stands at the tip: a
/// joint of the finger's there turns otherwise than the line before it, and the skin
/// between the two would open away from the finger.
const LINES: [(usize, f32, f32); 11] = [
    (0, 0.22, -14.0),
    (0, 0.62, -8.0),
    (0, 1.0, -1.0),
    (1, 0.5, 6.0),
    (1, 1.0, 13.0),
    (2, 0.5, 24.0),
    (2, 1.0, 34.0),
    (3, 0.5, 36.0),
    (3, 1.0, 36.0),
    (4, 0.5, 34.0),
    (4, 1.0, 34.0),
];
/// How many strips lie between two lines, and the rows from the arm to the edge.
const STRIPS: usize = 4;
const ROWS: [f32; 9] = [0.0, 0.10, 0.24, 0.40, 0.56, 0.72, 0.86, 0.95, 1.0];
/// Half of how thick the skin is.
const SHEET: f32 = 0.004;

/// Smooth leather.
const LEATHER: Finish = Finish::dull(0.62);

/// What it is coloured with: the skin's ground, its shade, its light and its second
/// colour, and where on the sheet the flank lies, whose scales the arm wears.
pub(in super::super) struct Inks {
    pub ground: Vec3,
    pub dark: Vec3,
    pub light: Vec3,
    pub warm: Vec3,
    pub claw: Vec3,
    pub flank: [Vec2; 2],
}

/// A closed left wing.
struct Closed {
    /// Shoulder, elbow, wrist, knuckle, the finger's middle and its tip.
    knots: [Vec3; BONES + 1],
}

impl Closed {
    fn of(page: &Page, shape: &Shape, own: &Wing, size: f32) -> Self {
        let clear = |mut at: Vec3, least: f32| {
            for _ in 0..6 {
                let off = shape.off(at);
                if off >= least {
                    break;
                }
                at.x += least - off;
            }
            at
        };
        let [_, blade, ..] = page.fore;
        let z = blade[1];
        let [_, top, bottom, wide, _] = page.trunk_at(z);
        let shoulder = Vec3::new(wide * 0.80, top - 0.30 * (top - bottom), z);
        let mut knots = [shoulder; BONES + 1];
        for (knot, at) in knots[1..4].iter_mut().zip(own.arm) {
            *knot = clear(shoulder + Vec3::from(at) * size, own.thick * 1.3);
            // A short-legged one has its hands no nearer to the ground.
            knot.y = knot.y.max(own.thick * 2.2);
        }
        for (half, rises) in own.rises.into_iter().enumerate() {
            let (sin, cos) = det::sin_cos(rises.to_radians());
            let long = own.finger * size * [0.52, 0.48][half];
            // In toward the tail as the body narrows.
            let way = Vec3::new([-0.02, -0.10][half], sin, -cos).normalize();
            knots[4 + half] = knots[3 + half] + way * long;
        }
        Self { knots }
    }

    fn bone(&self, k: usize) -> Vec3 {
        self.knots[k + 1] - self.knots[k]
    }

    fn on(&self, bone: usize, share: f32) -> Vec3 {
        self.knots[bone].lerp(self.knots[bone + 1], share)
    }
}

/// How deep the open wing is behind a place on a bone.
fn deep(own: &Wing, bone: usize, share: f32) -> f32 {
    let [body, elbow, wrist, knuckle] = own.deep;
    let mix = |a: f32, b: f32| a + (b - a) * share;
    match bone {
        0 => mix(body, elbow),
        1 => mix(elbow, wrist),
        2 => mix(wrist, knuckle),
        // Along the finger it runs out to nothing.
        _ => {
            let out = (bone as f32 - 3.0 + share) * 0.5;
            knuckle * (1.0 - out).max(0.0).det_powf(0.72)
        }
    }
}

/// Where the first line's joint stands closed and open, and how far it turns between.
struct Root {
    at: Vec3,
    to: Vec3,
    turn: Quat,
}

impl Root {
    /// Where the skin between the flank and the first line has to lie closed so that it
    /// runs straight from the one to the other when the wing is open, `share` of the way
    /// out. That line rolls by a quarter turn and the flank does not: laid out straight
    /// closed, the skin between them would open into a pocket.
    fn eased(&self, body: Vec3, line: Vec3, share: f32) -> Vec3 {
        let open = body.lerp(self.to + self.turn * (line - self.at), share);
        let held = Mat3::IDENTITY * (1.0 - share) + Mat3::from_quat(self.turn) * share;
        let from = open - (self.to - self.turn * self.at) * share;
        held.inverse() * from
    }
}

/// One line of the skin as the mesh is made of it: where it starts, how far and which
/// way it runs, which way the upper side looks there, and what holds it.
#[derive(Clone, Copy)]
struct Line {
    from: Vec3,
    run: Vec3,
    up: Vec3,
    hold: Held,
}

/// Folds a pair on an animal `tall` metres at its withers and this `young`. Gives how
/// the rig is to open them, and the arms, which are the skin's own.
#[expect(
    clippy::too_many_lines,
    reason = "one wing from its joints to its claws"
)]
pub(in super::super) fn grow(
    own: &Wing,
    (page, shape, joints): (&Page, &Shape, &Joints),
    (tall, young): (f32, f32),
    inks: &Inks,
    rig: &mut Rig,
    grown: &mut Grown,
) -> Option<(Vec<Drive>, PolyMesh)> {
    // A hatchling has yet to grow into them.
    let size = 1.0 - 0.42 * young.clamp(0.0, 1.0);
    let wing = Closed::of(page, shape, own, size);
    let mirror = [1.0f32, -1.0];
    let on = |at: Vec3, side: usize| Vec3::new(at.x * mirror[side], at.y, at.z) * tall;
    let chest = joints.spine[5];

    let (sin, cos) = det::sin_cos(RAISED);
    let (aside, up) = (Vec3::new(cos, sin, 0.0), Vec3::new(-sin, cos, 0.0));
    let open = |turn: f32| {
        let (sin, cos) = det::sin_cos(turn);
        aside * cos + Vec3::Z * sin
    };
    let run = |rises: f32| {
        let (sin, cos) = det::sin_cos(rises.to_radians());
        Vec3::new(0.0, sin, -cos)
    };
    let bones: [_; BONES] =
        std::array::from_fn(|k| turned((wing.bone(k), Vec3::X), (open(OPEN[k]), up)));
    let lines = LINES.map(|(.., rises)| turned((run(rises), Vec3::X), (Vec3::NEG_Z, up)));

    let mut folds = Vec::with_capacity(2 * (BONES + LINES.len()));
    let mut arm = [0usize; BONES];
    let mut line = [0usize; LINES.len()];
    let mut twins: Vec<(usize, usize)> = Vec::new();
    for (side, way) in mirror.into_iter().enumerate() {
        let shoulder = wing.knots[0];
        let root = Vec3::new(shoulder.x * 0.5, shoulder.y, shoulder.z);
        let beats = rig.attach(chest, on(root, side), Role::Helper)?;
        let (far, phase) = STROKE[0];
        let forward = Vec3::Z * way;
        let mut beat = |joint: usize, axis: Vec3, far: f32, phase: f32| {
            grown
                .moving
                .push(Moving::beating(joint, axis, BEATS, far, phase));
        };
        beat(beats, forward, far, phase);
        let mut above = beats;
        let mut limb = [0usize; BONES];
        for k in 0..BONES {
            let role = if k < 3 { Role::Helper } else { Role::Digit };
            let joint = rig.attach(above, on(wing.knots[k], side), role)?;
            let spread = across(bones[k], side);
            folds.push(Drive {
                joint,
                spread,
                anchor: (k > 0).then_some(above),
                from: 0.0,
                to: 1.0,
            });
            let (far, phase) = STROKE[k];
            if k > 0 && far > 0.0 {
                beat(joint, spread.inverse() * forward, far, phase);
            }
            (limb[k], above) = (joint, joint);
        }
        let mut backs = [0usize; LINES.len()];
        for (k, (bone, share, _)) in LINES.into_iter().enumerate() {
            let joint = rig.attach(limb[bone], on(wing.on(bone, share), side), Role::Helper)?;
            let spread = across(lines[k], side);
            folds.push(Drive {
                joint,
                spread,
                anchor: Some(limb[bone]),
                from: 0.0,
                to: 1.0,
            });
            // The free edge gives to the air, the more the further out it is.
            if bone > 0 {
                let out = Vec3::X * way;
                let far = GIVES * (0.4 + 0.15 * bone as f32);
                beat(joint, spread.inverse() * out, far * way, 0.25);
            }
            backs[k] = joint;
        }
        if side == 0 {
            (arm, line) = (limb, backs);
        } else {
            twins.extend(arm.into_iter().zip(limb));
            twins.extend(line.into_iter().zip(backs));
        }
    }
    let twin = |hold: &Held| {
        hold.map(|mut own| {
            let joint = usize::from(own.joint);
            if let Some(&(_, right)) = twins.iter().find(|pair| pair.0 == joint) {
                own.joint = right as u16;
            }
            own
        })
    };
    let mut put = |mut mesh: PolyMesh, holds: Vec<Held>, finish: Finish| {
        for at in &mut mesh.positions {
            *at *= tall;
        }
        let across: Vec<Held> = holds.iter().map(twin).collect();
        grown.add(mirrored(&mesh), finish, &Hold::Each(across));
        grown.add(mesh, finish, &Hold::Each(holds));
    };

    // The lines of the skin from the flank out to the tip.
    let at_body = |v: f32| body_line(page, shape, (wing.knots[0], own.deep[0]), v);
    let mut all: Vec<Line> = Vec::with_capacity(LINES.len());
    for (k, (bone, share, rises)) in LINES.into_iter().enumerate() {
        all.push(Line {
            from: wing.on(bone, share),
            run: run(rises) * (deep(own, bone, share) * size),
            up: Vec3::X,
            hold: by_one(line[k]),
        });
    }
    let from = all[0].from;
    let root = Root {
        at: from,
        to: wing.knots[0] + bones[0] * (from - wing.knots[0]),
        turn: lines[0],
    };
    let (mesh, holds) = sheet(
        &all,
        &root,
        &at_body,
        &|v| spine_hold(rig, joints, tall, at_body(v).0),
        inks,
    );
    put(mesh, holds, LEATHER);

    // The finger, thin and a little bent, over the edge of the skin.
    let stout = own.thick * size;
    // Straight from joint to joint, as the skin's edge is, or light would show between.
    let path: Vec<Vec3> = (0..=10)
        .map(|k| wing.on(3 + k / 6, (k - k / 6 * 5) as f32 / 5.0))
        .collect();
    let last = (path.len() - 1) as f32;
    let mesh = horn(
        &path,
        6,
        |t| {
            let joint = (1.0 - ((t - 0.52) / 0.07).abs()).max(0.0);
            stout * (0.62 * (1.0 - t).det_powf(0.6) + 0.10 + 0.12 * joint)
        },
        |_, _| 0.0,
        |t, _| inks.ground.lerp(inks.dark, ramp(0.05, 0.5, t)),
    );
    let holds = (0..mesh.vertex_count())
        .map(|at| {
            let t = (at / 6) as f32 / last;
            let past = ramp(0.46, 0.56, t);
            shared(&[(arm[3], 1.0 - past), (arm[4], past)])
        })
        .collect();
    put(mesh, holds, LEATHER);

    // Three small fingers at the knuckle, each a hooked claw.
    let hand = wing.bone(2).normalize_or(Vec3::NEG_Y);
    for finger in 0..3 {
        let turn = (finger as f32 - 1.0) * 0.45;
        let root = wing.knots[3] - hand * (0.5 * stout);
        let ahead = (Vec3::Z * 0.8 + hand * 0.5 + Vec3::X * turn).normalize();
        let long = 2.9 * stout;
        let path = [
            root,
            root + ahead * (0.45 * long),
            root + ahead * (0.80 * long) + Vec3::NEG_Y * (0.16 * long),
            root + ahead * (0.98 * long) + Vec3::NEG_Y * (0.48 * long),
        ];
        let mesh = horn(
            &through(&path, 3),
            5,
            |t| 0.40 * stout * (1.0 - 0.9 * t),
            |_, _| 0.0,
            |t, _| inks.ground.lerp(inks.claw, ramp(0.40, 0.55, t)),
        );
        let holds = vec![by_one(arm[2]); mesh.vertex_count()];
        put(mesh, holds, Finish::HORN);
    }

    Some((
        folds,
        limb(&wing, own, size, (tall, chest), &arm, inks, &twin),
    ))
}

/// Where the skin is grown onto the flank, `v` of the way from the shoulder to the hip,
/// and which way its upper side looks there: level behind the shoulder, as the open
/// wing is, and under the edge of the back where that comes down to meet it.
fn body_line(page: &Page, shape: &Shape, (from, deep): (Vec3, f32), v: f32) -> (Vec3, Vec3) {
    let z = from.z - deep * v;
    let [_, top, bottom, wide, _] = page.trunk_at(z);
    let up = from.y.min(top - 0.13 * (top - bottom));
    let mut at = Vec3::new(wide * 1.3, up, z);
    for _ in 0..8 {
        at.x -= shape.off(at) + 0.006;
    }
    at.x = at.x.max(0.0);
    (at, Vec3::new(0.35, 0.94, 0.0))
}

/// What holds a place of the flank: the two joints of the spine it lies between.
fn spine_hold(rig: &Rig, joints: &Joints, tall: f32, at: Vec3) -> Held {
    let z = |k: usize| rig.joints[joints.spine[k]].position.z / tall;
    let k = (0..4).take_while(|&k| z(k + 1) < at.z).count();
    let share = ((at.z - z(k)) / (z(k + 1) - z(k)).max(1e-4)).clamp(0.0, 1.0);
    shared(&[(joints.spine[k], 1.0 - share), (joints.spine[k + 1], share)])
}

/// The skin itself, both sides of it: from the flank by one line after another out to
/// the finger's tip.
fn sheet(
    lines: &[Line],
    root: &Root,
    at_body: &dyn Fn(f32) -> (Vec3, Vec3),
    held: &dyn Fn(f32) -> Held,
    inks: &Inks,
) -> (PolyMesh, Vec<Held>) {
    let columns = lines.len() * STRIPS + 1;
    let place = |column: usize, v: f32| -> (Vec3, Vec3, Held) {
        let line = |k: usize| {
            if k == 0 {
                let (at, out) = at_body(v);
                (at, out, held(v))
            } else {
                let own = &lines[k - 1];
                (own.from + own.run * v, own.up, own.hold)
            }
        };
        let (k, part) = (column / STRIPS, column % STRIPS);
        let a = line(k);
        if part == 0 {
            return a;
        }
        let (b, share) = (line(k + 1), part as f32 / STRIPS as f32);
        let at = if k == 0 {
            // Most of it: all of it stands over the back when the wing is closed.
            let straight = a.0.lerp(b.0, share);
            straight.lerp(root.eased(a.0, b.0, share), 0.75)
        } else {
            a.0.lerp(b.0, share)
        };
        (at, a.1.lerp(b.1, share), mixed(&a.2, &b.2, share))
    };
    let mut mesh = PolyMesh::new();
    let (mut holds, mut normals, mut colours) = (Vec::new(), Vec::new(), Vec::new());
    for side in [1.0f32, -1.0] {
        for (row, &v) in ROWS.iter().enumerate() {
            for column in 0..columns {
                let (at, out, hold) = place(column, v);
                let out = out.normalize_or(Vec3::X);
                let edge = row + 1 == ROWS.len() || column + 1 == columns;
                mesh.push_vertex(at + out * if edge { 0.0 } else { side * SHEET });
                normals.push(out * side);
                holds.push(hold);
                let u = column as f32 / (columns - 1) as f32;
                let own = tone(inks, u, v, column * 31 + row * 7);
                colours.push(if side > 0.0 {
                    own
                } else {
                    own.lerp(inks.light, 0.35)
                });
            }
        }
    }
    let of = |side: usize, row: usize, column: usize| {
        ((side * ROWS.len() + row) * columns + column) as u32
    };
    for row in 1..ROWS.len() {
        for column in 1..columns {
            let [a, b, c, d] = [
                (row - 1, column - 1),
                (row, column - 1),
                (row, column),
                (row - 1, column),
            ];
            let at = |side: usize| [a, b, c, d].map(|(row, column)| of(side, row, column));
            // Cut along the same way on both sides, or the two would cross.
            let [a, b, c, d] = at(0);
            mesh.push_face(vec![a, d, c, b]);
            let [a, b, c, d] = at(1);
            mesh.push_face(vec![a, b, c, d]);
        }
    }
    mesh.set_normals(normals);
    mesh.set_colours(colours);
    (mesh, holds)
}

/// The colour of the skin `u` of the way out to the tip and `v` of the way back to the
/// free edge: dark along the arm, its own colour behind it, faint rays, a dark hem.
fn tone(inks: &Inks, u: f32, v: f32, seed: usize) -> Vec3 {
    let sheet = inks.ground.lerp(inks.warm, 0.38);
    let near = ramp(0.30, 0.0, v);
    let hem = ramp(0.80, 0.98, v) * 0.75;
    let out = 0.85 * ramp(0.55, 0.92, u);
    let ray = 0.94 + 0.12 * chance(seed / 31);
    sheet.lerp(inks.ground, near).lerp(inks.dark, hem.max(out))
        * (ray * (0.985 + 0.03 * chance(seed)))
}

/// How thick an arm is along a bone, from its nearer end.
type Thick<'a> = &'a dyn Fn(f32) -> f32;

/// The arm to the knuckle, which grows out of the shoulder and wears the flank's own
/// scales.
fn limb(
    wing: &Closed,
    own: &Wing,
    size: f32,
    (tall, chest): (f32, usize),
    arm: &[usize; BONES],
    inks: &Inks,
    twin: &dyn Fn(&Held) -> Held,
) -> PolyMesh {
    const ROUND: usize = 10;
    let stout = own.thick * size;
    let [shoulder, elbow, wrist, knuckle, ..] = wing.knots;
    let root = shoulder - Vec3::new(shoulder.x * 0.85, 0.02, -0.02);
    let bones: [(Vec<Vec3>, Thick); 3] = [
        (through(&[root, shoulder, elbow], 5), &|t| {
            1.05 + 1.25 * ramp(0.85, 0.35, t)
        }),
        (through(&[elbow, elbow.lerp(wrist, 0.5), wrist], 4), &|t| {
            0.80 + 0.42 * ramp(0.0, 0.25, t) * ramp(0.75, 0.3, t) + 0.12 * ramp(0.85, 1.0, t)
        }),
        (
            through(&[wrist, wrist.lerp(knuckle, 0.5), knuckle], 3),
            &|t| 0.72 + 0.16 * ramp(0.75, 1.0, t) + 0.14 * ramp(0.2, 0.0, t),
        ),
    ];
    let mut skin = PolyMesh::new();
    for (bone, (mut path, wide)) in bones.into_iter().enumerate() {
        // On past both joints, so that the bones lie in each other there.
        let last = path.len() - 1;
        let on = (path[last] - path[last - 1]).normalize_or(Vec3::Y);
        path.push(path[last] + on * (0.75 * stout));
        if bone > 0 {
            let back = (path[0] - path[1]).normalize_or(Vec3::Y);
            path.insert(0, path[0] + back * (0.75 * stout));
        }
        let steps = (path.len() - 1) as f32;
        let mut mesh = horn(
            &path,
            ROUND,
            |t| {
                let end = t >= 1.0 || (bone > 0 && t <= 0.0);
                stout * wide(t) * if end { 0.10 } else { 1.0 }
            },
            |_, _| 0.0,
            |_, _| Vec3::ONE,
        );
        let ring = |at: usize| (at / ROUND).min(path.len() - 1) as f32 / steps;
        let [from, to] = inks.flank;
        let uvs = (0..mesh.vertex_count())
            .map(|at| {
                let round = (at % ROUND) as f32 / ROUND as f32;
                let round = 1.0 - (2.0 * round - 1.0).abs();
                Vec2::new(
                    from.x + (to.x - from.x) * ring(at),
                    from.y + (to.y - from.y) * round,
                )
            })
            .collect();
        let holds: Vec<Held> = (0..mesh.vertex_count())
            .map(|at| {
                let t = ring(at);
                if bone > 0 {
                    return by_one(arm[bone]);
                }
                let near = 0.90 * ramp(0.48, 0.12, t);
                shared(&[(chest, near), (arm[0], 1.0 - near)])
            })
            .collect();
        for at in &mut mesh.positions {
            *at *= tall;
        }
        mesh.set_uvs(uvs);
        mesh.set_normals(mesh.vertex_normals());
        let mut image = mirrored(&mesh);
        image.set_skin(holds.iter().map(twin).collect());
        mesh.set_skin(holds);
        skin.append(&mesh);
        skin.append(&image);
    }
    skin
}
