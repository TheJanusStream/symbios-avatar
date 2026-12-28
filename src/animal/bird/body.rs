//! The skin from rump to beak, with its two eyes, and the legs that leave it.

use glam::{Mat3, Quat, Vec2, Vec3};

use super::bones::{Joints, LIDS, stations};
use super::net::{self, Held, Net, Part, Point, by_one, mixed, shared};
use super::page::Page;
use super::shape::Shape;
use crate::det::{self, DetMath};

/// How many columns go from the back to the belly.
const COLUMNS: usize = 24;
/// How many rows there are from the rump to the thigh, over the thigh, on to the
/// neck, up it to the eye, over the eye, and on to the beak.
const ROWS: [usize; 6] = [7, 4, 11, 26, 4, 6];
/// The row and the column the middle of the thigh and of the eye lie on.
const THIGH: [usize; 2] = [ROWS[0] + 2, 17];
const EYE: [usize; 2] = [ROWS[0] + ROWS[1] + ROWS[2] + ROWS[3] + 2, 10];
/// How many corners go once round a hole.
const ROUND: usize = 16;

/// The left eye: its middle, how it is turned (z the way it looks, y up), and
/// its radius.
#[derive(Clone, Copy, Debug)]
pub(super) struct Eye {
    pub at: Vec3,
    pub gaze: Quat,
    pub radius: f32,
}

/// How far the slit of the lids stands open from the middle of the gaze, in
/// radians, and how far the upper and the lower lid swing to close it.
const OPEN: f32 = 0.92;
pub(super) const SWING: [f32; 2] = [1.32, 0.62];

impl Eye {
    pub fn of(page: &Page, shape: &Shape) -> Self {
        let (skin, [s, round]) = shape.eye(page);
        let radius = page.eye[3] * shape.head.long;
        let at = skin - shape.normal(s, round) * radius * page.eye[2];
        Self {
            at,
            gaze: gaze(page, shape, 1.0),
            radius,
        }
    }
}

/// The turn of the eye on one side: z the way it looks, y up.
pub(super) fn gaze(page: &Page, shape: &Shape, side: f32) -> Quat {
    let (out, up) = (page.eye[4].to_radians(), page.eye[5].to_radians());
    let head = &shape.head;
    let level = head.along * out.det_cos() + Vec3::X * side * out.det_sin();
    let z = level * up.det_cos() + head.up * up.det_sin();
    let x = head.up.cross(z).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}

fn ease(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `many` steps from `a` to `b`, closer where the body is thin; without `a`.
fn spread(shape: &Shape, a: f32, b: f32, many: usize) -> Vec<f32> {
    const FINE: usize = 64;
    let mut sum = [0.0f32; FINE + 1];
    let ends = |k: usize| {
        let s = a + (b - a) * k as f32 / FINE as f32;
        [0.0, 0.25, 0.5, 0.75, 1.0].map(|half| shape.at(s, std::f32::consts::PI * half))
    };
    let mut before = ends(0);
    for k in 0..FINE {
        let own = shape.section(a + (b - a) * (k as f32 + 0.5) / FINE as f32);
        let next = ends(k + 1);
        // As far as the skin goes and not the line in it: round the outside of
        // a bend and over a flat face that is much further.
        let far = (0..5)
            .map(|k| before[k].distance(next[k]))
            .fold(0.0, f32::max);
        sum[k + 1] = sum[k] + far / (0.05 + (own.reach[0] + own.reach[1] + own.wide) / 3.0);
        before = next;
    }
    (1..=many)
        .map(|i| {
            let to = sum[FINE] * i as f32 / many as f32;
            let k = (1..FINE).take_while(|&k| sum[k] < to).count();
            let share = (to - sum[k]) / (sum[k + 1] - sum[k]);
            a + (b - a) * (k as f32 + share) / FINE as f32
        })
        .collect()
}

/// A leg's line below where it leaves the body.
struct Line {
    points: Vec<Vec3>,
}

impl Line {
    fn long(&self) -> f32 {
        self.points
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .sum()
    }

    fn at(&self, mut along: f32) -> Vec3 {
        for pair in self.points.windows(2) {
            let own = pair[0].distance(pair[1]);
            if along <= own {
                return pair[0].lerp(pair[1], along / own);
            }
            along -= own;
        }
        self.points[self.points.len() - 1]
    }
}

/// Where the leg's line leaves the body: how far along it, and the place on the
/// skin.
fn leaves(shape: &Shape, line: &Line) -> (f32, [f32; 2]) {
    let end = shape.marks()[0];
    let mut skin = Vec::new();
    for i in 0..=44 {
        for k in 6..=24 {
            let own = [
                end * i as f32 / 44.0,
                std::f32::consts::PI * k as f32 / 25.0,
            ];
            skin.push((own, shape.at(own[0], own[1]), shape.normal(own[0], own[1])));
        }
    }
    let long = line.long();
    let mut found = (0.0, [end * 0.4, 2.2]);
    for i in 0..=80 {
        let along = long * 0.9 * i as f32 / 80.0;
        let at = line.at(along);
        let near = skin.iter().min_by(|a, b| {
            a.1.distance_squared(at)
                .total_cmp(&b.1.distance_squared(at))
        });
        let Some(near) = near else { break };
        found = (along, near.0);
        if (at - near.1).dot(near.2) > 0.0 {
            break;
        }
    }
    found
}

/// What is known of the body once its grid is laid out.
pub(super) struct Laid {
    /// How far along the line each row stands.
    rows: Vec<f32>,
    /// Where the thigh leaves, and how far along the leg's line.
    line: Line,
    leaves: f32,
}

impl Laid {
    fn round(row: usize, column: usize, holes: &[[f32; 4]; 2]) -> f32 {
        let even = std::f32::consts::PI * column as f32 / COLUMNS as f32;
        let bent = |[_, _, round, step]: [f32; 4], middle: usize| {
            let (from, to) = (middle - 2, middle + 2);
            let (low, high) = (round - 2.0 * step, round + 2.0 * step);
            if column < from {
                low * column as f32 / from as f32
            } else if column <= to {
                low + step * (column - from) as f32
            } else {
                high + (std::f32::consts::PI - high) * (column - to) as f32 / (COLUMNS - to) as f32
            }
        };
        let near = |hole: [usize; 2], fades: f32| {
            let off = row.abs_diff(hole[0]).saturating_sub(2) as f32;
            1.0 - ease(0.0, fades, off)
        };
        let [thigh, eye] = holes;
        let mut own = even;
        own += (bent(*thigh, THIGH[1]) - even) * near(THIGH, 7.0);
        own += (bent(*eye, EYE[1]) - even) * near(EYE, 9.0);
        own
    }
}

/// Holds the skin along the line: each joint what lies before it, run into the
/// next over the bend.
pub(super) struct Holds {
    joints: Vec<(usize, f32)>,
}

impl Holds {
    pub fn of(page: &Page, shape: &Shape, joints: &Joints) -> Self {
        let (trunk, neck, skull) = stations(page, shape);
        let mut all = vec![(joints.tail[0], -0.05)];
        all.extend(joints.trunk.iter().copied().zip(trunk));
        all[1].1 = shape.along_trunk(page, 0.08);
        all.extend(joints.neck.iter().copied().zip(neck));
        all.push((joints.head, skull));
        Self { joints: all }
    }

    pub fn at(&self, s: f32) -> Held {
        let last = self.joints.len() - 1;
        let k = (1..=last).take_while(|&k| self.joints[k].1 <= s).count();
        let (own, from) = self.joints[k];
        let to = if k < last {
            self.joints[k + 1].1
        } else {
            f32::MAX
        };
        let before = if k > 0 {
            self.joints[k - 1].1
        } else {
            from - 1.0
        };
        let bend = |a: f32, b: f32| 0.5 * a.min(b).min(0.2);
        // Half way over a bend it is held by both alike.
        let first = bend(from - before, (to - from).min(1.0));
        let second = bend(to - from, 1.0);
        if k > 0 && s < from + first {
            let share = 0.5 + 0.5 * ease(0.0, 1.0, (s - from) / first);
            shared(&[(own, share), (self.joints[k - 1].0, 1.0 - share)])
        } else if k < last && s > to - second {
            let share = 0.5 * ease(0.0, 1.0, 1.0 - (to - s) / second);
            shared(&[(own, 1.0 - share), (self.joints[k + 1].0, share)])
        } else {
            by_one(own)
        }
    }
}

/// How far along a place of the line is, in the numbers a coat is painted by: see
/// [`Part::Body`].
pub(super) fn way(marks: [f32; 3], s: f32) -> f32 {
    let [trunk, skull, end] = marks;
    if s < trunk {
        s / trunk
    } else if s < skull {
        1.0 + (s - trunk) / (skull - trunk)
    } else {
        2.0 + (s - skull) / (end - skull)
    }
}

/// And back.
pub(super) fn along_of(marks: [f32; 3], way: f32) -> f32 {
    let [trunk, skull, end] = marks;
    if way < 1.0 {
        way * trunk
    } else if way < 2.0 {
        trunk + (way - 1.0) * (skull - trunk)
    } else {
        skull + (way - 2.0) * (end - skull)
    }
}

/// Weaves the left half of the skin with its eye and its leg down to the foot.
pub(super) fn weave(net: &mut Net, page: &Page, shape: &Shape, joints: &Joints) {
    let marks = shape.marks();
    let [trunk, _, end] = marks;
    let eye = Eye::of(page, shape);
    let (_, [eye_s, eye_round]) = shape.eye(page);
    // How long a step along the line and one round it is there.
    let steps = |s: f32, round: f32| {
        let (ds, dr) = (end * 0.004, 0.02);
        [
            shape.at(s + ds, round).distance(shape.at(s - ds, round)) / (2.0 * ds),
            shape.at(s, round + dr).distance(shape.at(s, round - dr)) / (2.0 * dr),
        ]
    };
    let hole = |s: f32, round: f32, half: f32, room: [f32; 2]| {
        let [along, across] = steps(s, round);
        let step = (half / along / 2.0).min(room[0]);
        [s, step, round, (half / across / 2.0).min(room[1])]
    };
    let line = Line {
        points: page.leg[1..]
            .iter()
            .map(|&[y, z, x]| Vec3::new(x, y, z))
            .collect(),
    };
    let (out, [thigh_s, thigh_round]) = leaves(shape, &line);
    let thigh_s = thigh_s.clamp(trunk * 0.24, trunk * 0.72);
    let round_room = (std::f32::consts::PI - thigh_round) * 0.42;
    let holes = [
        hole(
            thigh_s,
            thigh_round,
            page.girth[0] * 1.18,
            [trunk * 0.10, round_room],
        ),
        hole(
            eye_s,
            eye_round,
            eye.radius * 1.75,
            [(end - eye_s) * 0.42, 0.30],
        ),
    ];
    let [thigh, sight] = holes;
    let mut rows = vec![0.0f32];
    rows.extend(spread(shape, 0.0, thigh[0] - 2.0 * thigh[1], ROWS[0]));
    rows.extend((1..=4).map(|k| thigh[0] + thigh[1] * (k as f32 - 2.0)));
    rows.extend(spread(shape, thigh[0] + 2.0 * thigh[1], trunk, ROWS[2]));
    rows.extend(spread(shape, trunk, sight[0] - 2.0 * sight[1], ROWS[3]));
    rows.extend((1..=4).map(|k| sight[0] + sight[1] * (k as f32 - 2.0)));
    rows.extend(spread(shape, sight[0] + 2.0 * sight[1], end, ROWS[5]));
    let laid = Laid {
        rows,
        line,
        leaves: out,
    };

    let holds = Holds::of(page, shape, joints);
    let hip = [joints.leg[0], joints.leg[1]];
    let last = laid.rows.len() - 1;
    let places = laid_out(shape, &laid, &holes);
    let grid: Vec<Vec<u32>> = laid
        .rows
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            (0..=COLUMNS)
                .map(|k| {
                    let round = Laid::round(i, k, &holes);
                    let at = places[i][k];
                    // Feathers lie from the beak to the tail, and down a little
                    // on the flank.
                    let ahead =
                        shape.at((s + 0.01).min(end), round) - shape.at((s - 0.01).max(0.0), round);
                    let mut hold = holds.at(s);
                    // The thigh takes the skin round it along.
                    let far = [
                        (s - thigh[0]) / (thigh[1] * 4.2),
                        (round - thigh[2]) / (thigh[3] * 4.2),
                    ];
                    let near = 1.0 - ease(0.35, 1.0, Vec2::from(far).length());
                    if near > 0.0 {
                        hold = mixed(&hold, &by_one(hip[1]), 0.45 * near);
                    }
                    let point = net.point(Point {
                        at,
                        hold,
                        part: Part::Body,
                        on: Vec3::new(way(marks, s), round / std::f32::consts::PI, 0.0),
                        lie: -ahead.normalize_or_zero(),
                    });
                    let uv = net::BODY.at(k as f32 / COLUMNS as f32, i as f32 / last as f32);
                    net.corner(point, uv)
                })
                .collect()
        })
        .collect();
    let within = |[row, column]: [usize; 2], i: usize, k: usize| {
        (row - 2..row + 2).contains(&i) && (column - 2..column + 2).contains(&k)
    };
    for i in 0..last {
        for k in 0..COLUMNS {
            if !within(THIGH, i, k) && !within(EYE, i, k) {
                net.quad([
                    grid[i][k],
                    grid[i + 1][k],
                    grid[i + 1][k + 1],
                    grid[i][k + 1],
                ]);
            }
        }
    }
    // Both ends are closed: the rump under the tail, the face behind the beak.
    for row in [0, last] {
        let own = shape.section(laid.rows[row]);
        let out = if row == 0 { -1.0 } else { 1.0 };
        let point = net.point(Point {
            at: own.middle + own.along * own.wide * out * 0.4,
            hold: holds.at(laid.rows[row]),
            part: Part::Body,
            on: Vec3::new(if row == 0 { 0.0 } else { 3.0 }, 0.5, 0.0),
            lie: -own.along,
        });
        let hub = net.corner(point, net::BODY.at(0.5, row as f32 / last as f32));
        for k in 0..COLUMNS {
            let (a, b) = (grid[row][k], grid[row][k + 1]);
            net.triangle(if row == 0 { [hub, a, b] } else { [hub, b, a] });
        }
    }
    let round_of = |[row, column]: [usize; 2]| -> Vec<u32> {
        let (a, b, c, d) = (row - 2, row + 2, column - 2, column + 2);
        (a..b)
            .map(|i| grid[i][c])
            .chain((c..d).map(|k| grid[b][k]))
            .chain((a + 1..=b).rev().map(|i| grid[i][d]))
            .chain((c + 1..=d).rev().map(|k| grid[a][k]))
            .collect()
    };
    lids(net, &round_of(EYE), &eye, joints.head);
    leg(net, &round_of(THIGH), page, &laid, joints);
}

/// The places of the grid, faired where the sections of a sharp bend lie over
/// each other.
fn laid_out(shape: &Shape, laid: &Laid, holes: &[[f32; 4]; 2]) -> Vec<[Vec3; COLUMNS + 1]> {
    let rows = laid.rows.len();
    let mut at: Vec<[Vec3; COLUMNS + 1]> = laid
        .rows
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            std::array::from_fn(|k| {
                let mut at = shape.at(s, Laid::round(i, k, holes));
                if k == 0 || k == COLUMNS {
                    at.x = 0.0;
                }
                at
            })
        })
        .collect();
    // How much each place is drawn to its neighbours: where the rows stand far
    // closer than the line they hang on goes, or turn back.
    let mut draws = vec![[0.0f32; COLUMNS + 1]; rows];
    for i in 1..rows - 1 {
        let (a, b) = (
            shape.section(laid.rows[i - 1]),
            shape.section(laid.rows[i + 1]),
        );
        let own = shape.section(laid.rows[i]);
        let step = a.middle.distance(b.middle);
        for k in 0..=COLUMNS {
            let goes = (at[i + 1][k] - at[i - 1][k]).dot(own.along);
            draws[i][k] = 1.0 - ease(0.15, 0.55, goes / step);
        }
    }
    for _ in 0..3 {
        let old = draws.clone();
        for i in 1..rows - 1 {
            for k in 0..=COLUMNS {
                let (l, r) = (k.max(1) - 1, (k + 1).min(COLUMNS));
                let most = old[i - 1][k]
                    .max(old[i + 1][k])
                    .max(old[i][l])
                    .max(old[i][r]);
                draws[i][k] = old[i][k].max(most * 0.7);
            }
        }
    }
    let across = |at: Vec3| Vec3::new(-at.x, at.y, at.z);
    let kept = |i: usize, k: usize| {
        let [row, column] = EYE;
        row.abs_diff(i) <= 2 && column.abs_diff(k) <= 2
    };
    for _ in 0..24 {
        let old = at.clone();
        for i in 1..rows - 1 {
            for k in 0..=COLUMNS {
                if draws[i][k] < 0.01 || kept(i, k) {
                    continue;
                }
                let l = if k > 0 {
                    old[i][k - 1]
                } else {
                    across(old[i][1])
                };
                let r = if k < COLUMNS {
                    old[i][k + 1]
                } else {
                    across(old[i][COLUMNS - 1])
                };
                let middle = (old[i - 1][k] + old[i + 1][k]) * 0.35 + (l + r) * 0.15;
                at[i][k] = old[i][k].lerp(middle, 0.8 * draws[i][k]);
            }
        }
    }
    at
}

/// Closes a loop: its first corner stands at its end once more.
fn closed(row: &[u32]) -> Vec<u32> {
    row.iter().chain(row.first()).copied().collect()
}

fn lids(net: &mut Net, edge: &[u32], eye: &Eye, head: usize) {
    let back = eye.gaze.inverse();
    let mut before = edge.to_vec();
    let middle: Vec2 = edge
        .iter()
        .map(|&k| net.corners[k as usize].1)
        .sum::<Vec2>()
        / ROUND as f32;
    // Each row: how far from the way it looks, how far out in radii of the
    // globe, how much of the lid's swing it takes, and how far it is from the
    // skin round it.
    let rows = [
        (1.36, 1.16, 0.10, 0.55),
        (1.12, 1.12, 0.60, 0.80),
        (OPEN, 1.06, 1.0, 1.0),
        (OPEN + 0.05, 1.005, 1.0, 1.0),
    ];
    for (row, (polar, out, swings, own)) in rows.into_iter().enumerate() {
        let next: Vec<u32> = edge
            .iter()
            .map(|&k| {
                let (point, uv) = net.corners[k as usize];
                let from = net.points[usize::from(point)];
                let seen = back * (from.at - eye.at);
                let around = seen.y.det_atan2(seen.x);
                let (sin, cos) = det::sin_cos(around);
                let (side, ahead) = det::sin_cos(polar);
                let on = Vec3::new(side * cos, side * sin, ahead) * out;
                let to = eye.at + eye.gaze * on * eye.radius;
                let mut at = from.at.lerp(to, own);
                // Never under the globe.
                let off = at - eye.at;
                let least = eye.radius * out.min(1.10);
                if off.length() < least {
                    at = eye.at + off.normalize_or_zero() * least;
                }
                let lid = usize::from(sin < 0.0);
                // The corners of the eye stay where they are.
                let share = swings * ease(0.0, 0.55, sin.abs());
                let point = net.point(Point {
                    at,
                    hold: shared(&[(LIDS + lid, share), (head, 1.0 - share)]),
                    part: Part::Body,
                    on: Vec3::new(from.on.x, from.on.y, 0.25 * (row + 1) as f32),
                    lie: from.lie,
                });
                net.corner(point, uv.lerp(middle, 0.22 * (row + 1) as f32))
            })
            .collect();
        net.strip(&closed(&before), &closed(&next));
        before = next;
    }
}

fn leg(net: &mut Net, edge: &[u32], page: &Page, laid: &Laid, joints: &Joints) {
    let [thigh, shin, ankle, shank, pad] = page.girth;
    let [_, knee, heel, ball, _] = joints.leg;
    let line = &laid.line;
    let whole = line.long();
    let from = laid.leaves;
    // Where the ankle is, or a little on where a short leg leaves the body
    // below it.
    let bent = line.points[0]
        .distance(line.points[1])
        .max(from + (whole - from) * 0.25);
    let upper = [0.24, 0.44, 0.63, 0.80, 0.92].map(|t| (t, from + (bent - from) * t));
    let lower = [0.10, 0.30, 0.55, 0.80, 1.0].map(|t| (1.0 + t, bent + (whole - bent) * t));
    let rows: Vec<(f32, f32)> = upper
        .into_iter()
        .chain([(1.0, bent)])
        .chain(lower)
        .collect();
    let radius = |t: f32| {
        if t <= 1.0 {
            let first = thigh + (shin - thigh) * ease(0.0, 0.62, t);
            first + (ankle * 0.86 - first) * ease(0.42, 0.95, t) + ankle * 0.16 * ease(0.90, 1.0, t)
        } else {
            let own = ankle * 1.02 + (shank - ankle * 1.02) * ease(1.0, 1.28, t);
            own + (pad - own) * ease(1.72, 2.0, t)
        }
    };
    let foot = |t: f32| -> Held {
        let blend = |a: usize, b: usize, share: f32| shared(&[(a, 1.0 - share), (b, share)]);
        if t < 1.5 {
            blend(knee, heel, ease(0.86, 1.14, t))
        } else {
            blend(heel, ball, ease(1.86, 2.10, t))
        }
    };
    let frame = |along: f32, t: f32| {
        let step = whole * 0.045;
        let down = line.at((along + step).min(whole)) - line.at((along - step).max(0.0));
        let down = if t > 1.9 {
            Vec3::NEG_Y
        } else {
            down.normalize_or(Vec3::NEG_Y)
        };
        let side = (Vec3::X - down * down.x).normalize_or(Vec3::X);
        (down, side, down.cross(side))
    };
    let (_, side, fore) = frame(rows[0].1, rows[0].0);
    let middle: Vec3 = edge.iter().map(|&k| net.place(k)).sum::<Vec3>() / ROUND as f32;
    // How far round the leg each corner of the hole lies, and the even places
    // they run to.
    let mut turns: Vec<f32> = edge
        .iter()
        .map(|&k| {
            let off = net.place(k) - middle;
            off.dot(fore).det_atan2(off.dot(side))
        })
        .collect();
    for i in 1..ROUND {
        while turns[i] < turns[i - 1] - 0.5 {
            turns[i] += std::f32::consts::TAU;
        }
    }
    let mean = (0..ROUND)
        .map(|i| turns[i] - std::f32::consts::TAU * i as f32 / ROUND as f32)
        .sum::<f32>()
        / ROUND as f32;
    let chart = net::LEG;
    let ring = |net: &mut Net, places: &[(Vec3, Held, Vec3)], t: f32| -> Vec<u32> {
        let mut row = Vec::with_capacity(ROUND + 1);
        for (i, &(at, hold, lie)) in places.iter().enumerate() {
            let around = turns[i] / std::f32::consts::TAU;
            let point = net.point(Point {
                at,
                hold,
                part: Part::Leg,
                on: Vec3::new(t, around, 0.0),
                lie,
            });
            row.push(net.corner(point, chart.at(i as f32 / ROUND as f32, t.max(0.0) / 2.0)));
        }
        let first = net.corners[row[0] as usize].0;
        row.push(net.corner(first, chart.at(1.0, t.max(0.0) / 2.0)));
        row
    };
    let round_at = |along: f32, t: f32, even: f32| -> Vec<Vec3> {
        let (_, side, fore) = frame(along, t);
        let r = radius(t);
        let (a, b) = if t < 1.0 {
            let own = 1.0 - ease(0.2, 0.95, t);
            (r * (1.0 - 0.10 * own), r * (1.0 + 0.12 * own))
        } else {
            (r * 0.88, r * 1.08)
        };
        let at = line.at(along);
        (0..ROUND)
            .map(|i| {
                let own = mean + std::f32::consts::TAU * i as f32 / ROUND as f32;
                let turn = turns[i] + (own - turns[i]) * even;
                let (sin, cos) = det::sin_cos(turn);
                at + side * cos * a + fore * sin * b
            })
            .collect()
    };
    // From the skin of the flank into the leg in a smooth bend.
    let first = round_at(rows[0].1, rows[0].0, 0.35);
    let (down, ..) = frame(rows[0].1, rows[0].0);
    let edge_points: Vec<Point> = edge
        .iter()
        .map(|&k| net.points[usize::from(net.corners[k as usize].0)])
        .collect();
    let own_edge: Vec<(Vec3, Held, Vec3)> = edge_points
        .iter()
        .map(|own| (own.at, own.hold, own.lie))
        .collect();
    // The leg's paint begins at the hole's own points, seen a second time.
    let mut before: Vec<u32> = {
        let mut row: Vec<u32> = edge
            .iter()
            .enumerate()
            .map(|(i, &k)| {
                let point = net.corners[k as usize].0;
                net.corner(point, chart.at(i as f32 / ROUND as f32, 0.0))
            })
            .collect();
        let point = net.corners[edge[0] as usize].0;
        row.push(net.corner(point, chart.at(1.0, 0.0)));
        row
    };
    for share in [0.34f32, 0.68] {
        let places: Vec<(Vec3, Held, Vec3)> = (0..ROUND)
            .map(|i| {
                let (a, b) = (own_edge[i].0, first[i]);
                let far = a.distance(b);
                let inward = (b - a) - down * (b - a).dot(down);
                let (t, t2, t3) = (share, share * share, share * share * share);
                let leaves = (inward.normalize_or_zero() * 0.8 + down * 0.25) * far;
                let at = a * (2.0 * t3 - 3.0 * t2 + 1.0)
                    + leaves * (t3 - 2.0 * t2 + t)
                    + b * (3.0 * t2 - 2.0 * t3)
                    + down * far * (t3 - t2);
                let hold = mixed(&own_edge[i].1, &by_one(knee), ease(0.0, 1.0, share));
                (at, hold, own_edge[i].2.lerp(down, share).normalize_or(down))
            })
            .collect();
        let next = ring(net, &places, rows[0].0 * share);
        net.strip(&before, &next);
        before = next;
    }
    for (i, &(t, along)) in rows.iter().enumerate() {
        let even = 0.35 + 0.65 * (i as f32 / 3.0).min(1.0);
        let (down, ..) = frame(along, t);
        let places: Vec<(Vec3, Held, Vec3)> = round_at(along, t, even)
            .into_iter()
            .map(|at| (at, foot(t), down))
            .collect();
        let next = ring(net, &places, t);
        net.strip(&before, &next);
        before = next;
    }
    // A round end, in the middle of the toes.
    let end = line.at(whole);
    let point = net.point(Point {
        at: end - Vec3::Y * pad * 0.55,
        hold: by_one(ball),
        part: Part::Leg,
        on: Vec3::new(2.0, 0.0, 0.0),
        lie: Vec3::Z,
    });
    let hub = net.corner(point, chart.at(0.5, 1.0));
    for i in 0..ROUND {
        net.triangle([before[i], before[i + 1], hub]);
    }
}
