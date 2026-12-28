//! A bird's flight feathers on its skin's net: the wings of
//! [`super::super::pinion`] on its flanks and the fan of its tail.

use glam::Vec3;

use super::super::pinion::{Build, Card, FORE, HAND, INNER, Kind, Pinion};
use super::bones::{Arm, Joints};
use super::net::{Chart, Held, Net, Part, Point, by_one, shared};
use super::page::Page;
use super::shape::{Shape, tilted};
use crate::det::{self, Rot};
use crate::plan::{Limb, WingedFamily, Zone};
use crate::rig::{Rig, Role};
use crate::wing::{Drive, Gaits, Kinship, Vane, WingSide, Wings};

/// How many feathers either half of a tail has.
const HALF: usize = 6;

/// How thick a feather is, in trunk lengths.
const THIN: f32 = 0.0011;

/// The wing of a page, laid out on its flank.
pub(super) fn wing(page: &Page, shape: &Shape) -> Pinion {
    const ALONG: usize = 40;
    const ROUND: usize = 20;
    let end = shape.marks()[0] * 1.06;
    let at = |i: usize, k: usize| {
        shape.at(
            end * i as f32 / ALONG as f32,
            std::f32::consts::PI * k as f32 / ROUND as f32,
        )
    };
    let grid: Vec<Vec<Vec3>> = (0..=ALONG)
        .map(|i| (0..=ROUND).map(|k| at(i, k)).collect())
        .collect();
    let flank = (0..ALONG).flat_map(|i| {
        let grid = &grid;
        (0..ROUND).flat_map(move |k| {
            let (a, b) = (grid[i][k], grid[i + 1][k]);
            let (c, d) = (grid[i + 1][k + 1], grid[i][k + 1]);
            [[a, b, c], [a, c, d]]
        })
    });
    let [upper, fore, hand, finger, z, y, up, down, lean] = page.arm;
    let [longest, short, pointed, fingers, broad, rise] = page.quills;
    // The shoulder is on the skin at that height.
    let s = shape.along_trunk(page, z);
    let level = shape.stands(z, y);
    let shoulder = (0..=24)
        .map(|k| shape.at(s, std::f32::consts::PI * k as f32 / 24.0))
        .min_by(|a, b| {
            let far = |at: &Vec3| Vec3::new(0.0, at.y - level.y, at.z - level.z).length();
            far(a).total_cmp(&far(b))
        })
        .unwrap_or(level);
    let build = Build {
        along: shape.trunk[0],
        up: shape.trunk[1],
        shoulder,
        folds: [up.to_radians(), down.to_radians()],
        bones: [upper, fore, hand, finger],
        lean: lean.to_radians(),
        quills: [longest, short],
        pointed,
        fingers,
        broad,
        rise: rise.to_radians(),
        paddle: page.quills[1] <= 0.0,
        unit: 1.0,
    };
    let mut own = Pinion::of(build, flank);
    for _ in 0..24 {
        if lowest(&own.cards()) > CLEAR {
            break;
        }
        own.raise(0.05);
    }
    own
}

/// The arm as the wing has it closed.
pub(super) fn arm(wing: &Pinion) -> Arm {
    wing.joints()
}

/// The left half of the tail: its feathers from the middle out, and those over
/// and under their roots.
struct Fan {
    cards: Vec<Card>,
    roots: Vec<Vec3>,
    /// The way out of its upper side, which it opens about.
    up: Vec3,
    turns: Vec<f32>,
    /// How far it is carried up out of the back's line, in degrees.
    carried: f32,
}

/// The tail as the page has it, but carried as much higher as it takes to keep it
/// off the ground.
fn fan(page: &Page, shape: &Shape) -> Fan {
    let mut own = carried(page, shape, page.tail[5]);
    for more in 1..24 {
        if lowest(&own.cards) > CLEAR {
            break;
        }
        own = carried(page, shape, page.tail[5] + 3.0 * more as f32);
    }
    own
}

/// How far off the ground a standing bird keeps its feathers.
const CLEAR: f32 = 0.012;

fn lowest(cards: &[Card]) -> f32 {
    let all = cards.iter().flat_map(|card| &card.rows);
    all.flat_map(|row| row.1)
        .map(|at| at.y)
        .fold(f32::MAX, f32::min)
}

fn carried(page: &Page, shape: &Shape, carried: f32) -> Fan {
    let [middle, outer, wide, closed, open, _, bows, roof] = page.tail;
    let [back, up] = tilted(page.pitch - carried);
    let back = -back;
    let from = shape.section(shape.along_trunk(page, 0.05)).middle;
    let (closed, open) = (closed.to_radians() * 0.5, open.to_radians() * 0.5);
    let (falls, _) = det::sin_cos(roof.to_radians());
    let mut own = Fan {
        cards: Vec::new(),
        roots: Vec::new(),
        up,
        turns: Vec::new(),
        carried,
    };
    let lay =
        |kind, index, root: Vec3, turn: f32, long: f32, wide: f32, over: f32, quill, tip: f32| {
            let (sin, cos) = det::sin_cos(turn);
            let way = back * cos + Vec3::X * sin;
            let side = Vec3::X * cos - back * sin;
            let steps: &[f32] = if kind == Kind::Tail {
                &[0.0, 0.2, 0.45, 0.7, 0.88, 0.97, 1.0]
            } else {
                &[0.0, 0.5, 0.80, 0.94, 1.0]
            };
            let rows = steps
                .iter()
                .map(|&t| {
                    let round = ((1.0 - t) / tip).min(1.0).sqrt().max(0.05);
                    let half = wide * (0.45 + 0.55 * (t / 0.4).min(1.0)) * round;
                    let place = |across: f32| {
                        let mut at = root + way * (long * t) + side * across;
                        at.x = at.x.max(0.0006);
                        at + up * (over - bows * long * t * t - falls * at.x)
                    };
                    // The outer edge is the leading one: it lies under the next.
                    (t, [place(half), place(0.0), place(-half)])
                })
                .collect();
            Card {
                kind,
                index,
                rows,
                out: up,
                quill,
                both: kind == Kind::Tail,
            }
        };
    for k in 0..HALF {
        let share = k as f32 / (HALF - 1) as f32;
        let root = from + Vec3::X * 0.010 * share;
        let long = (middle + (outer - middle) * share) + 0.05;
        let over = 0.012 - 0.0035 * k as f32;
        let turn = closed * share;
        own.cards.push(lay(
            Kind::Tail,
            k,
            root,
            turn,
            long,
            wide * 0.5,
            over,
            Some(k),
            0.16,
        ));
        own.roots.push(root + up * over);
        own.turns.push((open - closed) * share);
    }
    // Over the roots two rows, and two under them.
    for (row, (size, before, above)) in [
        (0.42f32, 0.0f32, 0.020f32),
        (0.30, 0.06, 0.030),
        (0.46, 0.0, -0.022),
        (0.32, 0.06, -0.034),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..3 {
            let share = (k as f32 + 0.3) / 2.3;
            let root = from - back * before + Vec3::X * 0.045 * share;
            let over = above + 0.0024 * (2 - k) as f32 * above.signum();
            let long = middle.min(0.62) * size * (1.0 - 0.15 * share) + 0.10;
            let turn = closed * 0.9 * share + 0.10 * share;
            let mut card = lay(
                Kind::TailCovert,
                row * 3 + k,
                root,
                turn,
                long,
                wide * 0.62,
                over,
                None,
                0.5,
            );
            if above < 0.0 {
                card.out = -up;
                for (_, row) in &mut card.rows {
                    row.reverse();
                }
            }
            own.cards.push(card);
        }
    }
    own
}

/// What the wings and the tail need of a rig that has them hung on it.
pub(super) struct Hung {
    arm: [usize; 5],
    quills: Vec<usize>,
    tail: Vec<usize>,
    /// How far the tail is to come down in the air, in radians.
    pub rises: f32,
}

/// Hangs all quills on the rig and tells it how its wings open.
pub(super) fn hang(
    rig: &mut Rig,
    wing: &Pinion,
    page: &Page,
    shape: &Shape,
    long: f32,
    pairs: &mut Vec<u16>,
) -> Option<Hung> {
    let first = rig.len();
    let limbs = [Limb::ForeLeft, Limb::ForeRight];
    let arms = limbs.map(|limb| {
        [
            Zone::UpperLimb(limb),
            Zone::LowerLimb(limb),
            Zone::Extremity(limb),
        ]
        .into_iter()
        .flat_map(|zone| rig.in_zone(zone))
        .skip(1)
        .collect::<Vec<usize>>()
    });
    let [left, right] = arms;
    let arms: [[usize; 5]; 2] = [left.try_into().ok()?, right.try_into().ok()?];
    let (quills, drives) = wing.hang(rig, arms, long, pairs)?;
    for joint in first..rig.len() {
        // The motions look for an arm's own joints by zone, and take the hand's
        // that the wings added for what they are.
        rig.joints[joint].zone = Zone::Extremity(limbs[(joint - first) % 2]);
    }
    let fan = fan(page, shape);
    let stub = *rig.in_zone(Zone::Tail).first()?;
    let mut tail = Vec::with_capacity(HALF);
    let mut opens = Vec::with_capacity(HALF * 2);
    for (&root, &turn) in fan.roots.iter().zip(&fan.turns) {
        let at = root * long;
        for side in [1.0f32, -1.0] {
            let joint = rig.attach(stub, Vec3::new(at.x * side, at.y, at.z), Role::Digit)?;
            opens.push(Drive {
                joint,
                spread: Rot::axis_angle(fan.up, -side * turn),
                anchor: None,
                from: 0.0,
                to: 1.0,
            });
        }
        let own = opens[opens.len() - 2].joint;
        pairs.extend([own as u16 + 1, own as u16]);
        tail.push(own);
    }
    // What the motions keep out of the ground, and how low it hangs closed.
    let cards = wing.cards();
    let mut vanes = Vec::with_capacity(2 * (HAND + FORE + INNER));
    let mut low = f32::MAX;
    for card in cards
        .iter()
        .filter(|card| matches!(card.kind, Kind::Hand | Kind::Fore | Kind::Inner))
    {
        let own = quills[card.quill?];
        let rows: [usize; 6] = std::array::from_fn(|k| k * (card.rows.len() - 1) / 5);
        let mut corners = [Vec3::ZERO; 12];
        for (slot, k) in corners.iter_mut().zip(0..) {
            let edge = card.rows[rows[k / 2]].1[2 * (k % 2)] * long;
            low = low.min(edge.y);
            *slot = edge;
        }
        for (side, joint) in [(1.0f32, own), (-1.0, own + 1)] {
            let from = rig.joints[joint].position;
            vanes.push(Vane {
                joint,
                corners: corners.map(|at| Vec3::new(at.x * side, at.y, at.z) - from),
            });
        }
    }
    let mut sides = drives
        .into_iter()
        .zip(limbs)
        .map(|(drives, limb)| WingSide { limb, drives });
    rig.wings = Some(Wings {
        sides: [sides.next()?, sides.next()?].into(),
        tail: opens,
        joints: (first..rig.len()).collect(),
        kinship: Some(Kinship::pure(WingedFamily::Bird)),
        gaits: Gaits::default(),
        low: (low < f32::MAX).then_some(low),
        quills: vanes,
        shown: Vec::new(),
        aloft: None,
        beak: None,
    });
    Some(Hung {
        arm: arms[0],
        quills,
        tail,
        rises: fan.carried.clamp(0.0, 40.0).to_radians(),
    })
}

/// Puts the left side's feathers on the net.
pub(super) fn weave(
    net: &mut Net,
    wing: &Pinion,
    page: &Page,
    shape: &Shape,
    joints: &Joints,
    hung: &Hung,
) {
    let chest = joints.trunk[joints.trunk.len() - 2];
    for card in wing.cards() {
        let hold = by_one(card.quill.map_or(chest, |k| hung.quills[k]));
        put(net, &card, |_| hold);
    }
    if wing.is_paddle() {
        paddle(net, wing, &hung.arm);
    }
    for card in fan(page, shape).cards {
        let hold = by_one(card.quill.map_or(joints.tail[0], |k| hung.tail[k]));
        put(net, &card, |_| hold);
    }
}

/// A penguin's wing, a flat board with a round edge.
fn paddle(net: &mut Net, wing: &Pinion, arm: &[usize; 5]) {
    const ROWS: usize = 12;
    const COLUMNS: usize = 6;
    let sheets = [Chart([0.5, 0.0, 0.5, 0.32]), Chart([0.5, 0.32, 0.5, 0.18])];
    let grids = [false, true].map(|inner| {
        let grid: Vec<Vec<u32>> = (0..=ROWS)
            .map(|row| {
                let t = row as f32 / ROWS as f32;
                (0..=COLUMNS)
                    .map(|k| {
                        let across = 2.0 * k as f32 / COLUMNS as f32 - 1.0;
                        let thick = 0.026 * (1.0 - 0.6 * t);
                        let bulge = (1.0 - across * across).sqrt() * thick;
                        let over = 0.012 + if inner { -bulge * 0.4 } else { bulge };
                        let (at, on) = wing.paddle(t, across, over);
                        let bone = (on as usize).min(3);
                        // Half way over a joint it is held by both.
                        let near = (on - bone as f32 - 0.5) * 1.6;
                        let other = if near < 0.0 {
                            bone.max(1) - 1
                        } else {
                            (bone + 1).min(3)
                        };
                        let share = (near.abs() - 0.3).max(0.0);
                        let point = net.point(Point {
                            at,
                            hold: shared(&[(arm[bone], 1.0 - share), (arm[other], share)]),
                            part: Part::Paddle,
                            on: Vec3::new(t, across, f32::from(u8::from(inner))),
                            lie: -Vec3::Y,
                        });
                        let sheet = sheets[usize::from(inner)];
                        net.corner(point, sheet.at(t, 0.5 + 0.5 * across))
                    })
                    .collect()
            })
            .collect();
        for pair in grid.windows(2) {
            if inner {
                net.strip(&pair[0], &pair[1]);
            } else {
                net.strip(&pair[1], &pair[0]);
            }
        }
        grid
    });
    // Sewn together round the end; the two long edges lie on each other.
    let [over, under] = &grids;
    net.strip(&over[ROWS], &under[ROWS]);
}

/// Where on the body the breast's feathers over the bend of the wing grow, as a
/// coat counts it, for each of the four that are painted.
pub(super) fn sides(wing: &Pinion, shape: &Shape) -> [[f32; 2]; 4] {
    let end = shape.marks()[0];
    let cards = wing.cards();
    std::array::from_fn(|which| {
        let of: Vec<Vec3> = cards
            .iter()
            .filter(|card| card.kind == Kind::Side && card.index * 4 / 6 == which)
            .map(|card| card.rows[card.rows.len() / 2].1[1])
            .collect();
        let at = of.iter().sum::<Vec3>() / of.len().max(1) as f32;
        let mut best = (f32::MAX, [0.94, 0.5]);
        for i in 12..=26 {
            for k in 4..=16 {
                let (way, round) = (i as f32 / 24.0, k as f32 / 20.0);
                let far = shape
                    .at(end * way, round * std::f32::consts::PI)
                    .distance_squared(at);
                if far < best.0 {
                    best = (far, [way, round]);
                }
            }
        }
        best.1
    })
}

/// How the feathers' half of the sheet is cut: from where each row runs and how
/// high it is, and how many feathers lie in it.
const SHEET: [(f32, f32, usize); 5] = [
    (0.0, 0.32, 20),
    (0.32, 0.18, 20),
    (0.50, 0.26, 12),
    (0.76, 0.12, 20),
    (0.88, 0.12, 20),
];
/// How many places a row of the sheet has at most, and so how many there are.
const ROOM: usize = 32;
pub(super) const SLOTS: usize = SHEET.len() * ROOM;
/// How many feathers there are for crests and trains.
pub(super) const PLUMES: usize = SHEET[2].2 - HALF - 2;

/// Which row and which place in it a feather of a kind is painted at: not every
/// feather of a wing is painted for itself.
fn slot(kind: Kind, index: usize, under: bool) -> usize {
    let flight = |column: usize| usize::from(under) * ROOM + column;
    let row = |row: usize, column: usize| row * ROOM + column;
    match kind {
        Kind::Hand => flight(index),
        Kind::Fore => flight(10 + index * 6 / 10),
        Kind::Inner => flight(16 + index.min(2)),
        Kind::Thumb => flight(19),
        Kind::Tail if under => row(2, HALF + index / 3),
        Kind::Tail => row(2, index),
        Kind::Plume => row(2, HALF + 2 + index),
        Kind::Greater => row(3, index % 16 * 6 / 14),
        Kind::HandCovert => row(3, 6 + index / 2 * 4 / 10),
        Kind::Scapular => row(3, 10 + index % 5),
        Kind::TailCovert => row(3, 15 + index / 6 * 3 + index % 2),
        Kind::Median => row(4, index % 7),
        Kind::Lesser => row(4, 7 + index % 5),
        Kind::Side => row(4, 12 + index * 4 / 6),
        Kind::Lining => row(4, 16 + index % 4),
    }
}

/// What is painted there.
pub(super) fn of_slot(slot: usize) -> Option<(Kind, usize, bool)> {
    let (row, column) = (slot / ROOM, slot % ROOM);
    if column >= SHEET[row].2 {
        return None;
    }
    Some(match (row, column) {
        (0 | 1, 0..10) => (Kind::Hand, column, row == 1),
        (0 | 1, 10..16) => (Kind::Fore, column - 10, row == 1),
        (0 | 1, 16..19) => (Kind::Inner, column - 16, row == 1),
        (0 | 1, _) => (Kind::Thumb, 0, row == 1),
        (2, 0..HALF) => (Kind::Tail, column, false),
        (2, 6..8) => (Kind::Tail, (column - HALF) * 3 + 1, true),
        (2, _) => (Kind::Plume, column - HALF - 2, false),
        (3, 0..6) => (Kind::Greater, column, false),
        (3, 6..10) => (Kind::HandCovert, column - 6, false),
        (3, 10..15) => (Kind::Scapular, column - 10, false),
        (3, _) => (Kind::TailCovert, column - 15, column >= 18),
        (4, 0..7) => (Kind::Median, column, false),
        (4, 7..12) => (Kind::Lesser, column - 7, false),
        (4, 12..16) => (Kind::Side, column - 12, false),
        _ => (Kind::Lining, column - 16, true),
    })
}

fn chart(slot: usize) -> Chart {
    let (from, high, many) = SHEET[slot / ROOM];
    let wide = 0.5 / many as f32;
    Chart([0.5 + wide * (slot % ROOM) as f32, from, wide, high])
}

pub(super) fn put(net: &mut Net, card: &Card, hold: impl Fn(f32) -> Held) {
    // The lining is seen from below alone, a covert from above.
    let lining = card.kind == Kind::Lining;
    for under in [false, true] {
        if !card.both && under != lining {
            continue;
        }
        let id = slot(card.kind, card.index, under);
        let chart = chart(id);
        let mut before: Vec<u32> = Vec::new();
        for (r, &(t, row)) in card.rows.iter().enumerate() {
            let lie = {
                let (a, b) = (r.max(1) - 1, (r + 1).min(card.rows.len() - 1));
                (card.rows[b].1[1] - card.rows[a].1[1]).normalize_or_zero()
            };
            let next: Vec<u32> = row
                .iter()
                .enumerate()
                .map(|(k, &at)| {
                    let across = k as f32 - 1.0;
                    let point = net.point(Point {
                        at: if under { at - card.out * THIN } else { at },
                        hold: hold(t),
                        part: Part::Quill,
                        on: Vec3::new(t, across, id as f32),
                        lie,
                    });
                    net.corner(point, chart.at(0.5 + 0.5 * across, t))
                })
                .collect();
            if !before.is_empty() {
                if under {
                    // Cut along the same diagonal as the upper side, or where
                    // a feather is wound the two run through each other.
                    for k in 1..next.len() {
                        net.quad([before[k], next[k], next[k - 1], before[k - 1]]);
                    }
                } else {
                    net.strip(&next, &before);
                }
            }
            before = next;
        }
    }
}
