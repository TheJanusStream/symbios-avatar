//! Leather wings a scaled animal folds: long fingers out of one wrist with skin
//! between them.
//!
//! They hang as every wing on a four-legged animal does (`animal/pinions.rs`):
//! built closed, because closed is where a wing has to fit something, each joint
//! with one turn that takes it to its place in the open wing ([`Rig::folds`]),
//! and the whole beating about a joint of its own over the shoulder.
//!
//! **Closed it is a fan pushed together.** The wrist stands high over the
//! shoulder, the elbow lies back on the flank, and the fingers run from the wrist
//! back along the body and down. The skin between two fingers is held by both, a
//! share each, so it opens with them by itself, and where it leaves the last
//! finger it runs to the elbow and onto the back.

use glam::{Mat3, Quat, Vec2, Vec3};

use super::super::hide::pairs;
use super::super::page::Page;
use super::body::Joints;
use super::net::shared;
use super::shape::Shape;
use crate::det::{self, DetMath, Rot};
use crate::extras::Slider;
use crate::human::extras::make::{chance, horn, mirrored, ramp, through};
use crate::human::extras::{Finish, Grown, Hold, Piece};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::plan::Zone;
use crate::rig::{Moving, Rig, Role};
use crate::wing::Drive;

/// How many fingers hold the skin.
const FINGERS: usize = 4;
/// Upper arm, forearm and the fingers: how each stands in the open wing, from
/// straight out, forward counting up, in radians.
const OPEN: [f32; 2 + FINGERS] = [-0.42, 0.62, 0.02, -0.52, -1.02, -1.46];
/// How far the open wing is raised over the level, in radians.
const RAISED: f32 = 0.24;
/// How steeply down each finger of the closed wing leaves the wrist, in radians,
/// and how long it is in withers' heights.
const CLOSED: [(f32, f32); FINGERS] = [(0.04, 2.15), (0.14, 1.92), (0.25, 1.62), (0.37, 1.30)];
/// How far down each bends on its way.
const DROOP: f32 = 0.52;

/// Strokes a second, and how far to either side the wing, the forearm and the
/// hand go, with how late each comes. Provenance: **chosen by render**.
const BEATS: f32 = 0.95;
const STROKE: [(f32, f32); 3] = [(0.55, 0.5), (0.20, 0.38), (0.24, 0.28)];

/// The turn that takes one way and the way out of it to another pair.
pub(super) fn turned(from: (Vec3, Vec3), to: (Vec3, Vec3)) -> Quat {
    let frame = |(way, out): (Vec3, Vec3)| {
        let way = way.normalize_or(Vec3::Z);
        let out = (out - way * out.dot(way)).normalize_or(Vec3::Y);
        Mat3::from_cols(way, out, way.cross(out))
    };
    let turn = Quat::from_mat3(&(frame(to) * frame(from).transpose())).normalize();
    if turn.w < 0.0 { -turn } else { turn }
}

/// A turn of the left side, or the same on the right.
pub(super) fn across(turn: Quat, side: usize) -> Quat {
    if side == 0 {
        turn
    } else {
        Quat::from_xyzw(turn.x, -turn.y, -turn.z, turn.w)
    }
}

/// Where the bones of the legs, the neck and the tail point in the air, up and
/// ahead: the fore legs folded at the breast, the hind ones trailing, the neck
/// stretched and the head level on it. Provenance: **chosen by render**.
const FORE_ALOFT: [[f32; 2]; 4] = [[-0.60, -0.80], [0.05, 1.0], [-0.80, 0.30], [-0.75, -0.30]];
const HIND_ALOFT: [[f32; 2]; 4] = [[-0.72, -0.40], [-0.22, -1.0], [-0.16, -1.0], [-0.50, -0.80]];
const NECK_ALOFT: [[f32; 2]; 3] = [[0.55, 0.84], [0.38, 0.92], [-0.12, 1.0]];
const TAIL_ALOFT: [f32; 2] = [-0.06, -1.0];
/// From which share of the way into the air on the legs go: they are down again
/// well before the wings are folded.
const LEGS_FROM: f32 = 0.55;

/// How the rig carries itself in the air: see [`Rig::tucks`].
pub(super) fn tucks(rig: &Rig, joints: &Joints) -> Vec<Drive> {
    let mut all: Vec<Drive> = Vec::new();
    let mut chain = |own: &[usize], to: &[[f32; 2]], from: f32| {
        let mut above = None;
        for (pair, to) in own.windows(2).zip(to) {
            let lies = rig.joints[pair[1]].position - rig.joints[pair[0]].position;
            // Every bone turns in the plane it swings in and stays as far aside.
            let turn = lies.z.det_atan2(lies.y) - to[1].det_atan2(to[0]);
            let turn = (turn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            all.push(Drive {
                joint: pair[0],
                spread: Rot::x(-turn),
                anchor: above,
                from,
                to: 1.0,
            });
            above = Some(pair[0]);
        }
    };
    let pairs = pairs();
    let across = |own: &[usize]| -> Vec<usize> {
        own.iter().map(|&joint| usize::from(pairs[joint])).collect()
    };
    for (leg, to) in [
        (&joints.fore[1..], &FORE_ALOFT),
        (&joints.hind[..], &HIND_ALOFT),
    ] {
        chain(leg, to, LEGS_FROM);
        chain(&across(leg), to, LEGS_FROM);
    }
    let [low, high] = joints.neck;
    chain(&[low, high, joints.nape, 33], &NECK_ALOFT, 0.0);
    chain(&joints.tail, &[TAIL_ALOFT; 4], 0.0);
    all
}

/// How one without wings winds through the air, a wave from the head to the tail's
/// tip: see [`Rig::waves`].
pub(super) fn waves(joints: &Joints) -> Vec<Moving> {
    /// Waves a second, how far a joint of the back and one of the tail turns, and
    /// how much of a wave lies between two joints. Provenance: **chosen by render**.
    const RATE: f32 = 0.6;
    const TURNS: [f32; 2] = [0.26, 0.30];
    const LATE: f32 = 0.105;
    // A swing by how far it goes at the wave's nought and a quarter round later.
    let swing = |turn: f32, late: f32| {
        let (sin, cos) = det::sin_cos(-late * std::f32::consts::TAU);
        Vec2::new(cos, sin) * turn
    };
    let moving = |joint: usize, own: Vec2| {
        let phase = (own.y.det_atan2(own.x) / std::f32::consts::TAU).rem_euclid(1.0);
        Moving::beating(joint, Vec3::Y, RATE, own.length(), phase)
    };
    let mut all = Vec::new();
    // Ahead of the hips a joint turns what lies before it, behind them what lies
    // behind it, and so the other way about for the same bend.
    let [hips, back @ ..] = joints.spine;
    let ahead: Vec<usize> = back.into_iter().chain(joints.neck).collect();
    let (mut run, mut whole) = (Vec2::ZERO, Vec2::ZERO);
    for (k, &joint) in ahead.iter().enumerate() {
        let own = swing(TURNS[0], LATE * (ahead.len() - 1 - k) as f32);
        run += own;
        whole += run;
        all.push(moving(joint, own));
    }
    // The head looks where it goes.
    all.push(moving(joints.nape, run * -0.8));
    let mut run = Vec2::ZERO;
    for (k, &joint) in joints.tail.iter().enumerate() {
        let own = -swing(TURNS[1], LATE * (ahead.len() + 1 + k) as f32);
        run += own;
        whole += run;
        all.push(moving(joint, own));
    }
    // And the hips turn against it all, or the body would swing about them.
    let count = (ahead.len() + joints.tail.len() + 1) as f32;
    all.push(moving(hips, whole / -count));
    all
}

/// Holds the hips level in the air, the shoulders a little higher.
pub(super) fn level(hips: usize) -> Drive {
    Drive {
        joint: hips,
        spread: Rot::x(-0.07),
        anchor: None,
        from: 0.0,
        to: 1.0,
    }
}

/// The styles of wings it folds.
pub(super) fn folds(style: &str) -> bool {
    matches!(style, "dragon" | "demon" | "bat")
}

/// A closed left wing, its places in withers' heights.
struct Folded {
    /// Shoulder, elbow, wrist, and where the skin is grown onto the back.
    arm: [Vec3; 3],
    flank: Vec3,
    fingers: [Vec<Vec3>; FINGERS],
}

const STEPS: usize = 8;

impl Folded {
    fn of(page: &Page, shape: &Shape, piece: &Piece, size: f32) -> Self {
        // Nothing of it lies closer to the body than this.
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
        let z = blade[1] - 0.02 + 0.08 * piece.extra.lean;
        let [_, top, _, wide, _] = page.trunk_at(z);
        let place = 0.10 - 0.04 * piece.extra.place;
        let shoulder = Vec3::new(wide * 0.46, top - place - 0.02, z);
        let elbow = clear(
            Vec3::new(wide * 0.8, top - place - 0.10 * size, z - 0.46 * size),
            0.075,
        );
        let wrist = Vec3::new(
            wide * 1.02 + 0.03,
            top + (0.34 + 0.06 * piece.extra.twist) * size,
            z + 0.05 * size,
        );
        let wrist = clear(wrist, 0.05);
        let long = size * piece.grown(Slider::Length, 1.0, 0.16);
        let fingers = std::array::from_fn(|k| {
            let (down, reach) = CLOSED[k];
            let step = reach * long / STEPS as f32;
            let mut at = wrist;
            let mut path = vec![wrist];
            for i in 0..STEPS {
                let turn = down + DROOP * ((i as f32 + 0.5) / STEPS as f32).det_powf(0.8);
                let (sin, cos) = det::sin_cos(turn);
                at += Vec3::new(0.0, -sin, -cos) * step;
                // In toward the tail as the body narrows, but never into it.
                let along = (i + 1) as f32 / STEPS as f32;
                at.x = (wrist.x * (1.0 - 0.45 * along)).max(0.05);
                let bent = clear(at, 0.045 + 0.012 * (FINGERS - k) as f32);
                path.push(bent);
            }
            path
        });
        // On the side, no higher than the last finger lies: seen from the wrist the
        // skin's edge has to come after it, or open it would cross it.
        let back = page.trunk_at(z - 0.78);
        let flank = clear(Vec3::new(back[3] * 0.80, back[1] - 0.30, z - 0.78), 0.0);
        Self {
            arm: [shoulder, elbow, wrist],
            flank,
            fingers,
        }
    }
}

fn on_path(path: &[Vec3], along: f32) -> Vec3 {
    let place = along.clamp(0.0, 1.0) * (path.len() - 1) as f32;
    let from = (place as usize).min(path.len() - 2);
    path[from].lerp(path[from + 1], place - from as f32)
}

/// A sheet of skin with two sides, `rows` from the arm to the free edge.
fn skin(
    [rows, columns]: [usize; 2],
    thick: f32,
    point: impl Fn(usize, usize) -> (Vec3, VertexSkin, Vec3),
) -> (PolyMesh, Vec<VertexSkin>) {
    let mut one = PolyMesh::new();
    let mut holds = Vec::with_capacity(rows * columns);
    let mut colours = Vec::with_capacity(rows * columns);
    for row in 0..rows {
        for column in 0..columns {
            let (at, hold, colour) = point(row, column);
            one.push_vertex(at);
            holds.push(hold);
            colours.push(colour);
        }
    }
    let of = |row: usize, column: usize| (row * columns + column) as u32;
    for row in 1..rows {
        for column in 1..columns {
            one.push_face(vec![
                of(row - 1, column - 1),
                of(row, column - 1),
                of(row, column),
                of(row - 1, column),
            ]);
        }
    }
    // Closed, the last panel lies folded over itself in places, so which side is
    // the upper one is said and not measured: open, it is the one that looks to
    // the body now.
    let normals: Vec<Vec3> = one
        .vertex_normals()
        .into_iter()
        .map(|own| Vec3::new(-own.x.abs().max(0.6), own.y, own.z).normalize())
        .collect();
    let count = one.vertex_count() as u32;
    let mut both = one.clone();
    // Both sides meet in the free edge, or one could look in between them.
    let edge = (rows - 1) * columns;
    for (point, at) in one.positions.iter().enumerate() {
        let apart = if point < edge { thick } else { 0.0 };
        both.push_vertex(*at + Vec3::X * apart);
    }
    for face in &one.faces {
        // Cut along the same way as above, or the two sides would cross.
        let [a, b, c, d] = [0, 1, 2, 3].map(|k| face[k] + count);
        both.push_face(vec![a, d, c, b]);
    }
    both.set_normals(
        normals
            .iter()
            .copied()
            .chain(normals.iter().map(|normal| -*normal))
            .collect(),
    );
    let under = colours.iter().map(|colour| *colour * 0.86);
    both.set_colours(colours.iter().copied().chain(under).collect());
    holds.extend_from_within(..);
    (both, holds)
}

/// How thick an arm is along a bone, from its nearer end.
type Thick<'a> = &'a dyn Fn(f32) -> f32;

/// Folds a pair of leather wings on the back of an animal, `tall` at its
/// withers and this `young`, in whose own colour `own_tone` they begin and whose flank lies on the
/// sheet between the corners `flank`. Gives how the rig is to open them, and the
/// arms, which are the skin's own.
pub(super) fn grow(
    piece: &Piece,
    page: &Page,
    shape: &Shape,
    (tall, young): (f32, f32),
    (own_tone, flank): (Vec3, [Vec2; 2]),
    rig: &mut Rig,
    grown: &mut Grown,
) -> Option<(Vec<Drive>, PolyMesh)> {
    // A hatchling cannot fly yet.
    let size = piece.grown(Slider::Size, 1.0, 0.22) * (1.0 - 0.45 * young.clamp(0.0, 1.0));
    let wing = Folded::of(page, shape, piece, size);
    let chest = rig.in_zone(Zone::Chest).first().copied()?;
    let mirror = [1.0f32, -1.0];
    let own = |at: Vec3, side: usize| Vec3::new(at.x * mirror[side], at.y, at.z) * tall;

    // The joints: the one it beats about, shoulder, elbow, wrist, the fingers.
    let [shoulder, elbow, wrist] = wing.arm;
    let mut arms = [[0usize; 2 + FINGERS]; 2];
    let (sin, cos) = det::sin_cos(RAISED);
    let (aside, up) = (Vec3::new(cos, sin, 0.0), Vec3::new(-sin, cos, 0.0));
    let open = |turn: f32| {
        let (sin, cos) = det::sin_cos(turn);
        aside * cos + Vec3::Z * sin
    };
    let lies: [Vec3; 2 + FINGERS] = std::array::from_fn(|k| match k {
        0 => elbow - shoulder,
        1 => wrist - elbow,
        _ => {
            let path = &wing.fingers[k - 2];
            path[STEPS / 2 + 1] - path[0]
        }
    });
    let turns: [Quat; 2 + FINGERS] =
        std::array::from_fn(|k| turned((lies[k], Vec3::NEG_X), (open(OPEN[k]), up)));
    let mut folds = Vec::with_capacity(2 * (2 + FINGERS));
    for (side, arm) in arms.iter_mut().enumerate() {
        let root = Vec3::new(shoulder.x * 0.5, shoulder.y, shoulder.z);
        let beats = rig.attach(chest, own(root, side), Role::Helper)?;
        let (far, phase) = STROKE[0];
        grown.moving.push(Moving::beating(
            beats,
            Vec3::Z * mirror[side],
            BEATS,
            far,
            phase,
        ));
        for k in 0..arm.len() {
            let (above, at) = match k {
                0 => (beats, shoulder),
                1 => (arm[0], elbow),
                _ => (arm[1], wrist),
            };
            let role = if k < 2 { Role::Helper } else { Role::Digit };
            arm[k] = rig.attach(above, own(at, side), role)?;
            folds.push(Drive {
                joint: arm[k],
                spread: across(turns[k], side),
                anchor: match k {
                    0 => None,
                    1 => Some(arm[0]),
                    _ => Some(arm[1]),
                },
                from: [0.0, 0.0, 0.06, 0.06, 0.06, 0.06][k],
                to: 1.0,
            });
            // The forearm and the hand follow the stroke late.
            if k > 0 {
                let (far, phase) = STROKE[k.min(2)];
                let axis = across(turns[k], side).inverse() * (Vec3::Z * mirror[side]);
                grown
                    .moving
                    .push(Moving::beating(arm[k], axis, BEATS, far, phase));
            }
        }
    }

    let [arm, right] = arms;
    let twin = |hold: &VertexSkin| {
        hold.map(|mut own| {
            if let Some(k) = arm
                .iter()
                .position(|&joint| joint == usize::from(own.joint))
            {
                own.joint = right[k] as u16;
            }
            own
        })
    };
    let mut put = |mesh: PolyMesh, holds: Vec<VertexSkin>, finish: Finish| {
        let mut mesh = mesh;
        for at in &mut mesh.positions {
            *at *= tall;
        }
        let across: Vec<VertexSkin> = holds.iter().map(twin).collect();
        grown.add(mirrored(&mesh), finish, &Hold::Each(across));
        grown.add(mesh, finish, &Hold::Each(holds));
    };

    // The skin, a panel from each finger to the next and one onto the back.
    const LEATHER: Finish = Finish::dull(0.62);
    const ROWS: [f32; 8] = [0.02, 0.18, 0.36, 0.54, 0.71, 0.85, 0.95, 1.0];
    let scallop = (0.16 + 0.07 * piece.extra.curve).clamp(0.0, 0.4);
    let tone = |bone: f32, out: f32, seed: usize| {
        let blotch = 0.97 + 0.06 * chance(seed);
        let edge = 1.0 - 0.30 * ramp(0.86, 1.0, out);
        let near = 0.75 + 0.25 * ramp(0.0, 0.4, out);
        piece.tip.lerp(piece.colour, 0.72 * bone) * (blotch * edge * near)
    };
    const COLUMNS: usize = 6;
    for panel in 0..FINGERS - 1 {
        let (from, to) = (&wing.fingers[panel], &wing.fingers[panel + 1]);
        let (mesh, holds) = skin([ROWS.len(), COLUMNS], 0.010, |row, column| {
            let share = column as f32 / (COLUMNS - 1) as f32;
            let hollow = 4.0 * share * (1.0 - share);
            let out =
                ROWS[row] * (1.0 - scallop * hollow.det_powf(0.8) * ramp(0.2, 1.0, ROWS[row]));
            let mut at = on_path(from, out).lerp(on_path(to, out), share);
            // Pushed together it hangs in a pleat.
            at.x += 0.030 * hollow * ramp(0.0, 0.4, out);
            let hold = shared(&[(arm[2 + panel], 1.0 - share), (arm[3 + panel], share)]);
            let bone = 1.0 - hollow.det_powf(0.45);
            (
                at,
                hold,
                tone(bone, ROWS[row], panel * 91 + row * 13 + column),
            )
        });
        put(mesh, holds, LEATHER);
    }
    // The last one, from the innermost finger to the arm and the back.
    let last = &wing.fingers[FINGERS - 1];
    const WIDE: usize = 9;
    let (mesh, holds) = skin([ROWS.len(), WIDE], 0.010, |row, column| {
        let share = column as f32 / (WIDE - 1) as f32;
        let out = ROWS[row];
        // Along the arm from the wrist by the elbow to the shoulder.
        let (on_arm, by) = if share < 0.5 {
            (wrist.lerp(elbow, share * 2.0), 1.0)
        } else {
            (elbow.lerp(shoulder, share * 2.0 - 1.0), 2.0 - 2.0 * share)
        };
        let hollow = 4.0 * share * (1.0 - share);
        let edge = last[STEPS].lerp(wing.flank, share);
        let edge = edge.lerp(on_arm, scallop * 1.4 * hollow);
        let mut at = on_arm.lerp(edge, out);
        // Beside the finger it goes the finger's bent way.
        at = at.lerp(on_path(last, out), ramp(0.45, 0.0, share));
        at.x += 0.02 * hollow * out * (1.0 - out);
        let forearm = if share < 0.5 { 1.0 } else { by * 0.5 };
        let near = (1.0 - out) * (1.0 - ramp(0.0, 0.25, out) * 0.6);
        let hold = shared(&[
            (
                arm[2 + FINGERS - 1],
                (1.0 - share) * (1.0 - near) + if column == 0 { near } else { 0.0 },
            ),
            (chest, share * (1.0 - near)),
            (arm[1], if column == 0 { 0.0 } else { near * forearm }),
            (
                arm[0],
                if column == 0 {
                    0.0
                } else {
                    near * (1.0 - forearm)
                },
            ),
        ]);
        (at, hold, tone(0.35 * share, out, 700 + row * 13 + column))
    });
    put(mesh, holds, LEATHER);

    // The fingers, each to a claw past the skin.
    let bone_wide = piece.grown(Slider::Width, 0.030, 0.25) * size;
    let claw = Vec3::new(0.11, 0.10, 0.09);
    for (k, path) in wing.fingers.iter().enumerate() {
        let end = path[STEPS];
        let ahead = (end - path[STEPS - 1]).normalize_or(Vec3::NEG_Z);
        let mut path = path.clone();
        path.push(end + (ahead + Vec3::Y * 0.10) * 0.045 * size);
        path.push(end + (ahead * 0.9 - Vec3::Y * 0.25) * 0.085 * size);
        // It begins closed, within the wrist: spread, one sees where it comes from.
        path.insert(
            0,
            path[0] - (path[1] - path[0]).normalize_or(Vec3::NEG_Y) * (0.8 * bone_wide),
        );
        let steps = (path.len() - 1) as f32;
        let (base, tip) = (1.0 / steps, (STEPS + 1) as f32 / steps);
        let stout = bone_wide * (1.0 - 0.10 * k as f32);
        let mesh = horn(
            &path,
            5,
            |along| {
                if along > tip {
                    stout * 0.45 * ((1.0 - along) / (1.0 - tip)).max(0.0).det_powf(0.8)
                } else if along < 0.5 * base {
                    0.04 * stout
                } else {
                    let on = (along - base) / (tip - base);
                    let knuckle = (1.0 - ((on - 0.42) / 0.09).abs()).max(0.0);
                    stout * (1.0 - 0.52 * on + 0.35 * knuckle)
                }
            },
            |_, _| 0.0,
            |along, _| {
                if along > tip + 0.01 {
                    claw
                } else {
                    own_tone.lerp(piece.colour, ramp(0.0, 0.3, along)) * (1.0 - 0.12 * along)
                }
            },
        );
        let holds = vec![shared(&[(arm[2 + k], 1.0)]); mesh.vertex_count()];
        put(mesh, holds, LEATHER);
    }

    // The arm grows out of the shoulder and wears the flank's own scales, their
    // free edges down each bone.
    const ROUND: usize = 9;
    let root = Vec3::new(shoulder.x * 0.10, shoulder.y - 0.10, shoulder.z - 0.04);
    let upper = through(&[root, shoulder, elbow], 5);
    let lower = through(&[elbow, elbow.lerp(wrist, 0.5), wrist], 4);
    let bones: [(&[Vec3], Thick); 2] = [
        (&upper, &|t| {
            2.1 + 1.1 * ramp(0.80, 0.30, t) + 0.35 * ramp(0.55, 0.7, t) * ramp(1.0, 0.8, t)
        }),
        (&lower, &|t| {
            1.62 + 0.75 * ramp(0.0, 0.3, t) * ramp(0.85, 0.35, t) + 0.55 * ramp(0.8, 1.0, t)
        }),
    ];
    let mut arm_skin = PolyMesh::new();
    for (bone, (path, wide)) in bones.into_iter().enumerate() {
        // On past the joint, so the two bones lie in each other there.
        let mut path = path.to_vec();
        let last = path.len() - 1;
        let on = (path[last] - path[last - 1]).normalize_or(Vec3::Y) * bone_wide;
        path.push(path[last] + on);
        if bone == 1 {
            path.insert(
                0,
                path[0] - (path[1] - path[0]).normalize_or(Vec3::Y) * bone_wide,
            );
        }
        let steps = (path.len() - 1) as f32;
        let mut mesh = horn(
            &path,
            ROUND,
            |along| {
                let end = along >= 1.0 || (bone == 1 && along <= 0.0);
                bone_wide * wide(along) * if end { 0.04 } else { 1.0 }
            },
            |_, _| 0.0,
            |_, _| Vec3::ONE,
        );
        let ring = |at: usize| (at / ROUND).min(path.len() - 1) as f32 / steps;
        let uvs = (0..mesh.vertex_count())
            .map(|at| {
                let round = (at % ROUND) as f32 / ROUND as f32;
                let round = 1.0 - (2.0 * round - 1.0).abs();
                Vec2::new(
                    flank[0].x + (flank[1].x - flank[0].x) * ring(at),
                    flank[0].y + (flank[1].y - flank[0].y) * round,
                )
            })
            .collect();
        let holds: Vec<VertexSkin> = (0..mesh.vertex_count())
            .map(|at| {
                let t = ring(at);
                if bone == 0 {
                    let near = 0.85 * ramp(0.42, 0.10, t);
                    let past = 0.5 * ramp(0.75, 1.0, t);
                    shared(&[
                        (chest, near),
                        (arm[0], (1.0 - near) * (1.0 - past)),
                        (arm[1], (1.0 - near) * past),
                    ])
                } else {
                    let past = 0.5 + 0.5 * ramp(0.0, 0.3, t);
                    shared(&[(arm[0], 1.0 - past), (arm[1], past)])
                }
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
        arm_skin.append(&mesh);
        arm_skin.append(&image);
    }

    // The thumb, a hooked claw that stands up from the wrist.
    let long = 0.17 * size;
    let hook = [
        Vec2::new(0.0, 0.0),
        Vec2::new(0.10, 0.50),
        Vec2::new(0.42, 0.85),
        Vec2::new(0.95, 0.80),
    ]
    .map(|at| wrist + Vec3::new(0.0, at.y, at.x) * long);
    let horned = Vec3::new(0.16, 0.14, 0.12);
    let mesh = horn(
        &through(&hook, 3),
        6,
        |along| bone_wide * 0.95 * (1.0 - along).det_powf(0.7),
        |_, _| 0.0,
        |along, _| piece.colour.lerp(horned, ramp(0.1, 0.35, along)) * (1.0 + 0.6 * along),
    );
    let holds = vec![shared(&[(arm[1], 1.0)]); mesh.vertex_count()];
    put(mesh, holds, Finish::HORN);
    Some((folds, arm_skin))
}
