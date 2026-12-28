//! Wings of skin: long fingers out of one wrist and a membrane between them,
//! down to the back. The bones alone make the skeletal ones.

use glam::Vec3;

use super::{AT_ROOT, AT_WRIST, Frame, Pair, Shares, Stir, along_arm, as_open, open, way};
use crate::det::DetMath;
use crate::extras::Slider;
use crate::human::extras::make::{bone, chance, horn, ramp, scale, sheet, through};
use crate::human::extras::seat::Body;
use crate::human::extras::{Finish, Grown, Piece};

/// How a style of leather looks.
struct Look {
    /// How thick the arm and the fingers are, against a bat's.
    stout: [f32; 2],
    fingers: f32,
    /// How deep the edge is cut in between two fingers.
    scallop: f32,
    /// How torn the edge is.
    ragged: f32,
    /// How far each finger's end stands past the skin, as a claw.
    claw: f32,
    /// The spines along the leading edge, and their size.
    spines: f32,
    /// Whether the arm is scaled.
    scaled: bool,
    /// How much of the membrane there is, from the wrist out.
    skin: f32,
    long: f32,
    bare: bool,
    finish: Finish,
}

fn look(piece: &Piece) -> Look {
    let bat = Look {
        stout: [1.0, 1.0],
        fingers: 4.0,
        scallop: 0.15,
        ragged: 0.0,
        claw: 0.012,
        spines: 0.0,
        scaled: false,
        skin: 1.0,
        long: 1.0,
        bare: false,
        finish: Finish::dull(0.52),
    };
    match piece.style.name {
        "demon" => Look {
            stout: [1.25, 1.25],
            fingers: 4.0,
            scallop: 0.27,
            ragged: 0.10,
            claw: 0.075,
            spines: 0.6,
            long: 1.08,
            finish: Finish::dull(0.40),
            ..bat
        },
        "dragon" => Look {
            stout: [1.75, 1.6],
            fingers: 4.0,
            scallop: 0.12,
            claw: 0.050,
            spines: 0.8,
            scaled: true,
            long: 1.12,
            finish: Finish::dull(0.38),
            ..bat
        },
        "skeletal" => Look {
            stout: [1.1, 1.0],
            fingers: 5.0,
            ragged: 0.55,
            skin: 0.62,
            claw: 0.0,
            bare: true,
            finish: Finish::dull(0.60),
            ..bat
        },
        _ => bat,
    }
}

pub(super) fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let look = look(piece);
    let open = open(piece, body);
    let frame = Frame::new(piece, body, open);
    let size = body.scale * piece.grown(Slider::Size, 1.08, 0.30);
    let reach = size * piece.grown(Slider::Length, look.long, 0.28);
    let thick = size * piece.grown(Slider::Width, 0.0215, 0.35) * look.stout[0];
    let thin = size * piece.grown(Slider::Width, 0.0088, 0.35) * look.stout[1];
    let arch = 0.16 * piece.extra.twist;
    let scallop = (look.scallop + 0.07 * piece.extra.curve).clamp(-0.12, 0.42);
    let many = (look.fingers + piece.extra.detail).round().clamp(2.0, 7.0) as usize;

    let bones = [0.165, 0.330].map(|length| length * size);
    let ways = [
        as_open(open, [0.95, 0.38, 0.10]) + arch,
        as_open(open, [1.45, 1.16, 0.70]) + arch,
    ];
    let elbow = way(ways[0]) * bones[0];
    let wrist = elbow + way(ways[1]) * bones[1];

    // The fingers, the leading one first. Each bows outward and comes down.
    let first = as_open(open, [-1.32, -0.36, 0.30]) + arch * 0.4;
    let last = as_open(open, [-1.62, -1.58, -1.40]);
    let finger = |which: f32| -> Vec<Vec3> {
        let share = which / (many - 1) as f32;
        let heading = first + (last - first) * share.det_powf(0.9);
        let long = reach * (0.86 - 0.20 * share);
        let bow = 0.50 * (1.0 - 0.75 * share);
        (0..=8)
            .map(|step| {
                let along = step as f32 / 8.0;
                let turn = bow * (0.45 - along * 0.55);
                wrist + way(heading + turn) * long * along
            })
            .collect()
    };
    let fingers: Vec<Vec<Vec3>> = (0..many).map(|which| finger(which as f32)).collect();
    let sample = |path: &[Vec3], along: f32| {
        let place = along.clamp(0.0, 1.0) * (path.len() - 1) as f32;
        let from = (place as usize).min(path.len() - 2);
        path[from].lerp(path[from + 1], place - from as f32)
    };
    // Where the membrane runs down onto the back, by way of the arm.
    let hip = Vec3::new(0.012 * size, -0.250 * size, 0.0);
    let inner = through(
        &[
            wrist,
            elbow.lerp(wrist, 0.3),
            elbow * 0.8 - Vec3::Y * 0.01 * size,
            hip * 0.35,
            hip,
        ],
        4,
    );

    let mut pair = Pair::new(frame);
    let skin = look.finish;
    let held = |at: Vec3, share: f32| -> Shares {
        // The hand's skin follows the hand; toward the back it follows the
        // forearm and then the back itself.
        let near = ramp(0.0, wrist.x.max(0.05), at.x);
        let along = 2.0 - share * (2.0 - 1.9 * near);
        along_arm(along)
    };

    // The membrane, a panel from each finger to the next and one to the back.
    for panel in 0..many {
        let whole = panel + 1 == many;
        let (from, to) = (
            &fingers[panel],
            if whole { &inner } else { &fingers[panel + 1] },
        );
        let columns = if whole {
            8
        } else if look.scaled {
            6
        } else {
            7
        };
        const ROWS: [f32; 8] = [0.03, 0.20, 0.38, 0.55, 0.72, 0.86, 0.96, 1.0];
        let point = |row: usize, column: usize| {
            let across = column as f32 / (columns - 1) as f32;
            let hollow = 4.0 * across * (1.0 - across);
            let out = ROWS[row];
            let tear = look.ragged * hollow.min(1.0) * chance(panel * 37 + column * 5 + 11);
            let cut = 1.0 - (scallop * hollow.det_powf(0.8) + tear) * ramp(0.15, 1.0, out);
            let end = look.skin * if whole { 1.0 } else { cut };
            let along = out * end;
            let a = sample(from, along);
            // The last edge keeps its hold on the back.
            let b = sample(to, if whole { out * look.skin } else { along });
            let mut at = a.lerp(b, across);
            if whole {
                let middle = a.lerp(b, 0.5);
                at = at.lerp(
                    middle + (wrist - middle) * 0.25,
                    scallop * hollow * 0.9 * ramp(0.3, 1.0, out),
                );
            }
            // It hangs full between the bones.
            at.z -= 0.045 * reach * hollow * ramp(0.0, 0.5, out) * (1.2 - 0.6 * out);
            let bone = 1.0 - hollow.det_powf(0.45);
            let vein = if column % 2 == 1 { 0.90 } else { 1.0 };
            let base = if look.bare {
                0.30 * bone
            } else {
                0.16 + 0.70 * bone
            };
            // Blotches, as on any hide.
            let blotch = 0.90 + 0.20 * chance(panel * 91 + row * 13 + column);
            let colour = piece.tip.lerp(piece.colour, base) * (vein * blotch);
            let edge = 1.0 - 0.38 * ramp(0.84, 1.0, out) - 0.22 * ramp(0.35, 0.0, out);
            (at, colour * edge)
        };
        let mesh = sheet([ROWS.len(), columns], point);
        let shares: Vec<Shares> = (0..mesh.vertex_count())
            .map(|at| {
                let column = at % columns;
                if whole {
                    held(mesh.positions[at], column as f32 / (columns - 1) as f32)
                } else {
                    AT_WRIST
                }
            })
            .collect();
        let mut placed = mesh;
        for at in &mut placed.positions {
            *at = frame.place(*at);
        }
        pair.placed(placed, skin, false, shares);
    }

    // The fingers.
    for (which, path) in fingers.iter().enumerate() {
        let end = path[path.len() - 1];
        let ahead = (end - path[path.len() - 2]).normalize_or(Vec3::NEG_Y);
        let stout = thin * (1.0 - 0.10 * which as f32).max(0.6);
        if look.bare {
            let ends = [piece.colour, piece.colour * 0.86];
            let joints = [0.02, 0.36, 0.70, 1.0].map(|along| sample(path, along));
            for (link, pair_of) in joints.windows(2).enumerate() {
                let thick = stout * (1.7 - 0.3 * link as f32);
                pair.flat(
                    bone(pair_of[0], pair_of[1], thick, 4, ends),
                    skin,
                    false,
                    |_| AT_WRIST,
                );
            }
            continue;
        }
        let mut path = path.clone();
        if look.claw > 0.0 {
            path.push(end + ahead * look.claw * 0.5 * size);
            path.push(end + (ahead + Vec3::NEG_X * 0.35).normalize() * look.claw * size);
        }
        let steps = (path.len() - 1) as f32;
        let tip = 8.0 / steps;
        let radius = |along: f32| {
            if along > tip {
                stout * 0.55 * ((1.0 - along) / (1.0 - tip)).max(0.0).det_powf(0.8)
            } else {
                // Knuckles, where a finger's bones meet.
                let on = along / tip;
                let knuckle = (1.0 - ((on - 0.40) / 0.07).abs()).max(0.0)
                    + (1.0 - ((on - 0.74) / 0.06).abs()).max(0.0);
                stout * (1.0 - 0.50 * on + 0.35 * knuckle)
            }
        };
        let claw = Vec3::new(0.10, 0.09, 0.085);
        let mesh = horn(
            &path,
            5,
            radius,
            |_, _| 0.0,
            |along, _| {
                if along > tip + 0.01 {
                    claw
                } else {
                    piece.colour * (1.05 - 0.15 * along)
                }
            },
        );
        pair.flat(mesh, skin, false, |_| AT_WRIST);
    }

    // The arm.
    let knots = [Vec3::ZERO, elbow, wrist];
    if look.bare {
        let ends = [piece.colour, piece.colour * 0.86];
        let root = Vec3::new(-0.004, -0.004, 0.0) * size;
        pair.flat(
            bone(root, elbow, thick * 1.25, 6, ends),
            skin,
            false,
            |_| AT_ROOT,
        );
        // Two bones side by side, as in any forearm.
        let aside = (wrist - elbow).normalize_or(Vec3::Y).cross(Vec3::Z) * thick * 0.62;
        for (side, stout) in [(1.0, 0.95), (-1.0, 0.7)] {
            let mesh = bone(
                elbow + aside * side,
                wrist + aside * side * 0.6,
                thick * stout,
                5,
                ends,
            );
            pair.flat(mesh, skin, false, |_| [0.0, 1.0, 0.0]);
        }
    } else {
        let curve = through(&knots, 6);
        let mut path = vec![frame.at - frame.out * 0.045 * frame.scale];
        path.extend(curve.iter().map(|&at| frame.place(at)));
        path.push(frame.place(wrist + (wrist - elbow).normalize_or(Vec3::Y) * thick * 0.6));
        let last = (path.len() - 1) as f32;
        let on = |along: f32| (along * last - 1.0) / 6.0;
        let radius = |along: f32| {
            let on = on(along);
            let muscle = 0.35 * ramp(0.1, 0.5, on) * ramp(1.0, 0.5, on)
                + 0.30 * ramp(1.0, 1.3, on) * ramp(1.9, 1.3, on);
            let knuckle = 0.28 * ramp(1.75, 2.0, on);
            let end = if along >= 1.0 { 0.45 } else { 1.0 };
            thick
                * (1.12 - 0.24 * on.clamp(0.0, 2.0) + muscle + knuckle + 0.9 * ramp(0.35, -0.2, on))
                * end
        };
        let mesh = horn(
            &path,
            7,
            radius,
            |_, _| 0.0,
            |along, _| piece.colour * (0.85 + 0.2 * ramp(0.0, 0.5, along)),
        );
        let rings = path.len();
        let shares: Vec<Shares> = (0..mesh.vertex_count())
            .map(|at| along_arm(on((at / 7).min(rings - 1) as f32 / last).max(0.0)))
            .collect();
        pair.placed(mesh, skin, false, shares);

        // The thumb, a hooked claw on the wrist.
        let ahead = (wrist - elbow).normalize_or(Vec3::Y);
        let long = (0.055 + 0.35 * look.claw) * size * (0.75 + 0.25 * look.stout[0]);
        let hook = [
            Vec3::ZERO,
            ahead * 0.55 + Vec3::NEG_X * 0.10,
            ahead * 0.95 + Vec3::X * 0.16,
            ahead * 1.05 + Vec3::X * 0.55,
        ]
        .map(|at| wrist + at * long + Vec3::Z * thick * 0.3);
        let horned = Vec3::new(0.13, 0.115, 0.105);
        let mesh = horn(
            &through(&hook, 3),
            6,
            |along| thick * 0.72 * (1.0 - along).det_powf(0.7),
            |_, _| 0.0,
            |along, _| piece.colour.lerp(horned, ramp(0.15, 0.4, along)) * (1.0 + 0.5 * along),
        );
        pair.flat(mesh, Finish::HORN, false, |_| AT_WRIST);

        let lead_at = |along: f32| {
            let place = along * 6.0;
            let from = (place as usize).min(curve.len() - 2);
            let ahead = (curve[from + 1] - curve[from]).normalize_or(Vec3::Y);
            (
                curve[from].lerp(curve[from + 1], place - from as f32),
                ahead,
                Vec3::new(-ahead.y, ahead.x, 0.0),
            )
        };
        if look.spines > 0.0 {
            for at in 0..5 {
                let along = 0.62 + 1.28 * at as f32 / 4.0;
                let (root, ahead, lead) = lead_at(along);
                let long =
                    look.spines * size * (0.055 + 0.050 * (along - 0.6) * (0.8 + 0.4 * chance(at)));
                let back = lead + ahead * -0.35;
                let path = [Vec3::ZERO, back * 0.6, back + ahead * 0.25]
                    .map(|step| root + lead * thick * 0.7 + step * long);
                let mesh = horn(
                    &path,
                    4,
                    |on| long * 0.20 * (1.0 - on),
                    |_, _| 0.0,
                    |on, _| piece.colour.lerp(horned, on) * (0.9 + 0.7 * on),
                );
                pair.flat(mesh, Finish::HORN, false, |_| along_arm(along));
            }
        }
        if look.scaled {
            for row in 0..3 {
                for at in 0..7 {
                    let along = 0.10 + 1.85 * (at as f32 + 0.5 * (row % 2) as f32) / 7.0;
                    let (root, ahead, lead) = lead_at(along);
                    let angle = 0.20 + 1.05 * row as f32;
                    let outward = lead * angle.det_sin() - Vec3::Z * angle.det_cos();
                    let own = 0.88 + 0.24 * chance(row * 20 + at);
                    let mesh = scale(
                        root + outward * thick * 1.12,
                        [ahead, outward],
                        [thick * 2.6, thick * 1.45, thick * 0.24, thick * 0.20],
                        [
                            piece.colour * 0.75 * own,
                            piece.colour.lerp(piece.tip, 0.35) * own,
                        ],
                    );
                    // A flat plate as polished as the arm turns white whole
                    // when the sun stands right for it.
                    pair.flat(mesh, Finish::dull(0.64), false, |_| along_arm(along));
                }
            }
        }
    }
    pair.finish(body, grown, [elbow, wrist], &Stir::SLOW);
}
