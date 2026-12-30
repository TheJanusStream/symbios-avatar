//! The skin from the tail's tip to the nose, with its eyes and its mouth, and the
//! four legs that leave it.
//!
//! It is one grid, a row for every place along the line and a column for every
//! place round it. A leg leaves through a hole in it, an eye looks out of
//! another, and before the corner of the mouth one column is there twice: once as
//! the upper lip and once as the lower.

use glam::{Quat, Vec2, Vec3};

use super::super::bones::{CRANIUM, KNUCKLES, TAILS};
use super::super::face::{Face, gaze};
use super::super::fit::{self, Bone};
use super::super::hide::{JAW, LIDS, NEUTRAL, neutral_rig};
use super::super::page::{Page, SKULL};
use super::super::sculpt::{mouth_at, mouth_corner, place};
use super::net::{self, Held, Net, Part, Point, by_one, mixed, shared};
use super::shape::Shape;
use crate::det::{self, DetMath};
use crate::rig::Rig;

/// How many columns go from the back to the belly, and the ones the middle of
/// the eye, the lips and the middle of a leg lie on.
pub(super) const COLUMNS: usize = 28;
const EYE_AT: usize = 9;
const LIP: usize = 16;
const LEG_AT: usize = 18;
/// Half how many rows a leg's hole and an eye's take, and columns.
const LEG_HALF: [usize; 2] = [3, 2];
const EYE_HALF: [usize; 2] = [2, 2];
/// How far round the end of the nose the rows of its dome stand, in degrees.
const DOME: [f32; 4] = [22.0, 44.0, 63.0, 79.0];
/// How often the net is evened out on the flesh.
const EVENED: usize = 9;
/// How often at most a fold in it is drawn apart, and how often in vain.
const DRAWN_APART: usize = 60;
const IN_VAIN: usize = 15;

/// How far the slit of the lids stands open from the middle of the gaze, in
/// radians, and how far the upper and the lower lid swing to close it.
const OPEN: f32 = 0.98;
pub(super) const SWING: [f32; 2] = [1.32, 0.66];

pub(super) fn ease(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The joints of the left side and of the middle.
#[derive(Clone, Copy, Debug)]
pub(super) struct Joints {
    pub tail: [usize; 5],
    pub spine: [usize; 6],
    pub neck: [usize; 2],
    /// The one between neck and skull.
    pub nape: usize,
    /// Blade, shoulder, elbow, wrist, knuckle and toes.
    pub fore: [usize; 6],
    /// Hip, stifle, hock, knuckle and toes.
    pub hind: [usize; 5],
}

impl Joints {
    pub fn of(rig: &Rig) -> Option<Self> {
        let up = |joint: usize| rig.joints[joint].parent;
        let toes = |knuckle: usize| (0..LIDS).find(|&joint| up(joint) == Some(knuckle));
        let nape = up(CRANIUM)?;
        let second = up(nape)?;
        let first = up(second)?;
        let mut spine = [0; 6];
        let mut at = up(first)?;
        for slot in spine.iter_mut().rev() {
            *slot = at;
            at = up(at).unwrap_or(0);
        }
        let mut fore = [0; 6];
        fore[5] = toes(KNUCKLES[3])?;
        let mut hind = [0; 5];
        hind[4] = toes(KNUCKLES[2])?;
        for k in (0..5).rev() {
            fore[k] = up(fore[k + 1])?;
        }
        for k in (0..4).rev() {
            hind[k] = up(hind[k + 1])?;
        }
        Some(Self {
            tail: TAILS,
            spine,
            neck: [first, second],
            nape,
            fore,
            hind,
        })
    }
}

/// Holds the skin along the line: each joint what lies between it and the next,
/// run into its neighbours over the bend.
pub(super) struct Holds {
    /// Each joint and how far along what it holds begins.
    joints: Vec<(usize, f32)>,
    end: f32,
}

impl Holds {
    fn of(page: &Page, shape: &Shape, rig: &Rig, joints: &Joints) -> Self {
        let at = |joint: usize| shape.along(rig.joints[joint].position);
        let mut all = vec![(joints.tail[3], -1.0)];
        for k in (0..3).rev() {
            all.push((joints.tail[k], at(joints.tail[k + 1])));
        }
        all.push((joints.spine[0], at(joints.tail[0])));
        all.extend(joints.spine[1..6].iter().map(|&joint| (joint, at(joint))));
        all.extend(joints.neck.iter().map(|&joint| (joint, at(joint))));
        all.push((joints.nape, at(joints.nape)));
        let skull = shape.along(shape.head.at(0.0, page.skull[1][1], 0.17));
        all.push((CRANIUM, skull));
        for k in 1..all.len() {
            all[k].1 = all[k].1.max(all[k - 1].1 + 1e-3);
        }
        let [.., end] = shape.marks();
        all[0].1 = -all[1].1;
        Self { joints: all, end }
    }

    pub fn at(&self, s: f32) -> Held {
        let last = self.joints.len() - 1;
        let from = |k: usize| {
            if k > last {
                self.end * 2.0
            } else {
                self.joints[k].1
            }
        };
        let k = (1..=last).take_while(|&k| self.joints[k].1 <= s).count();
        let own = self.joints[k].0;
        // Half way over a bend it is held by both alike, and the whole stretch of
        // the shorter of the two bends.
        let bend = |k: usize| 0.48 * (from(k) - from(k - 1)).min(from(k + 1) - from(k));
        let (low, high) = (from(k), from(k + 1));
        if k > 0 && s < low + bend(k) {
            let share = 0.5 + 0.5 * ((s - low) / bend(k));
            shared(&[
                (own, ease(0.0, 1.0, share)),
                (self.joints[k - 1].0, 1.0 - ease(0.0, 1.0, share)),
            ])
        } else if k < last && s > high - bend(k + 1) {
            let share = 0.5 - 0.5 * ((high - s) / bend(k + 1));
            let share = ease(0.0, 1.0, share);
            shared(&[(own, 1.0 - share), (self.joints[k + 1].0, share)])
        } else {
            by_one(own)
        }
    }
}

/// Where each place of the animal lies on the neutral one.
pub(super) struct Kin {
    page: Page,
    head: fit::Skull,
    legs: [Vec<Bone>; 2],
    marks: [f32; 4],
}

impl Kin {
    fn of(page: &Page, shape: &Shape, rig: &Rig, joints: &Joints) -> Self {
        let neutral = neutral_rig();
        let bones = |chain: &[usize]| -> Vec<Bone> {
            chain
                .windows(2)
                .map(|pair| Bone::of([rig, &neutral], pair[0], pair[1]))
                .collect()
        };
        Self {
            page: *page,
            head: fit::Skull::of(page, &NEUTRAL),
            legs: [bones(&joints.hind), bones(&joints.fore[1..])],
            marks: shape.marks(),
        }
    }

    /// Of a place of the body.
    fn body(&self, s: f32, at: Vec3) -> Vec3 {
        let [tail, trunk, skull, _] = self.marks;
        if s < tail {
            let [y, z, radius] = NEUTRAL.tail_at((1.0 - s / tail) * 6.0);
            let out = (at - Vec3::new(0.0, at.y, 0.0)).normalize_or_zero() * radius;
            return Vec3::new(out.x, y, z);
        }
        let on_trunk = fit::trunk(&self.page, &NEUTRAL, at);
        let on_neck = fit::neck(&self.page, &NEUTRAL, at);
        let run = (skull - trunk) * 0.25;
        let on = on_trunk.lerp(on_neck, ease(trunk - run, trunk + run, s));
        on.lerp(self.head.over(at), ease(skull - run, skull + run * 0.5, s))
    }

    /// Of a place on a foot.
    pub fn foot(&self, fore: bool, at: Vec3) -> Vec3 {
        self.leg(fore, usize::MAX, at)
    }

    fn leg(&self, fore: bool, bone: usize, at: Vec3) -> Vec3 {
        let bones = &self.legs[usize::from(fore)];
        bones[bone.min(bones.len() - 1)].over(at)
    }
}

/// One of the two legs of a side, before it is woven.
struct Leg {
    fore: bool,
    /// Its line from the shoulder or the hip down to the knuckle.
    line: Vec<Vec3>,
    /// How far along that it leaves the body, and where on the body.
    from: f32,
    s: f32,
    round: f32,
    /// How thick it is there.
    girth: f32,
}

fn walked(line: &[Vec3], mut along: f32) -> Vec3 {
    for pair in line.windows(2) {
        let own = pair[0].distance(pair[1]);
        if along <= own {
            return pair[0].lerp(pair[1], along / own);
        }
        along -= own;
    }
    line[line.len() - 1]
}

fn length(line: &[Vec3]) -> f32 {
    line.windows(2).map(|pair| pair[0].distance(pair[1])).sum()
}

impl Leg {
    fn of(page: &Page, shape: &Shape, fore: bool) -> Self {
        let (joints, girths) = if fore {
            (page.fore[1..].to_vec(), [page.arm[4], page.arm[0]])
        } else {
            (page.hind[..4].to_vec(), [page.leg[3] * 0.62, page.leg[0]])
        };
        let line: Vec<Vec3> = joints.into_iter().map(place).collect();
        let whole = length(&line);
        let first = line[0].distance(line[1]);
        let girth = |along: f32| {
            let share = (along / first).min(1.0);
            girths[0] + (girths[1] - girths[0]) * share
        };
        let mut from = 0.0;
        for k in 0..=60 {
            from = whole * 0.75 * k as f32 / 60.0;
            if shape.off_trunk(walked(&line, from)) > -0.10 * girth(from) {
                break;
            }
        }
        // A slender chest lets an upright shoulder stand out whole, and an arm that
        // left it right there would have to be drawn round it.
        if fore && shape.upright {
            from = from.max(first * 0.4);
        }
        let at = walked(&line, from);
        let s = shape.along(at);
        let own = shape.section(s);
        let off = at - own.middle;
        let up = off.dot(own.up);
        let reach = own.reach[usize::from(up < 0.0)];
        let round = (off.x / own.wide).det_atan2(up / reach);
        Self {
            fore,
            line,
            from,
            s,
            round,
            girth: girth(from),
        }
    }
}

/// A row of the grid before it is woven.
struct Row {
    s: f32,
    /// How far round the dome of the nose it stands, in radians.
    dome: f32,
    /// Where its columns lie, in shares of half the girth.
    shares: [f32; COLUMNS + 1],
}

/// Half a section as a walk from the back to the belly.
struct Girth {
    at: Vec<Vec3>,
    far: Vec<f32>,
}

impl Girth {
    const FINE: usize = 64;

    fn of(shape: &Shape, s: f32) -> Self {
        let at: Vec<Vec3> = (0..=Self::FINE)
            .map(|k| shape.at(s, std::f32::consts::PI * k as f32 / Self::FINE as f32))
            .collect();
        let mut far = vec![0.0];
        for pair in at.windows(2) {
            far.push(far[far.len() - 1] + pair[0].distance(pair[1]));
        }
        Self { at, far }
    }

    fn whole(&self) -> f32 {
        self.far[Self::FINE]
    }

    fn at(&self, share: f32) -> Vec3 {
        let to = self.whole() * share.clamp(0.0, 1.0);
        let k = (1..Self::FINE).take_while(|&k| self.far[k] < to).count();
        let on = (to - self.far[k]) / (self.far[k + 1] - self.far[k]).max(1e-9);
        self.at[k].lerp(self.at[k + 1], on.clamp(0.0, 1.0))
    }

    /// The share the place nearest to `at` lies at.
    fn near(&self, at: Vec3) -> f32 {
        let best = (0..=Self::FINE)
            .min_by(|&a, &b| {
                self.at[a]
                    .distance_squared(at)
                    .total_cmp(&self.at[b].distance_squared(at))
            })
            .unwrap_or(0);
        self.far[best] / self.whole()
    }
}

/// `many` steps from `a` to `b`, closer where the body is thin; without `a`.
fn spread(shape: &Shape, a: f32, b: f32, many: usize) -> Vec<f32> {
    const FINE: usize = 48;
    let mut sum = [0.0f32; FINE + 1];
    for k in 0..FINE {
        let own = shape.section(a + (b - a) * (k as f32 + 0.5) / FINE as f32);
        let thick = (own.reach[0] + own.reach[1] + own.wide) / 3.0;
        sum[k + 1] = sum[k] + 1.0 / (0.10 + thick);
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

/// The left eye.
#[derive(Clone, Copy, Debug)]
pub(super) struct Eye {
    pub at: Vec3,
    pub gaze: Quat,
    pub radius: f32,
}

impl Eye {
    pub fn of(page: &Page, shape: &Shape) -> Self {
        let [along, _, up, radius, _] = page.eye;
        Self {
            at: shape.head.at(page.eye_out(), up, along),
            gaze: gaze(page, &shape.head, 1.0),
            radius: radius * shape.head.long(),
        }
    }
}

/// How much of a lower lip goes with the jaw, this many rows before the corner.
fn parted(rows: usize) -> f32 {
    ease(0.0, 4.0, rows as f32)
}

/// The skin as it was woven, for what is put on it.
pub(super) struct Woven {
    /// The points of the grid, row by row; none where a hole is.
    grid: Vec<[Option<u16>; COLUMNS + 1]>,
    /// How far along the line each row stands, in the numbers of [`Part::Body`].
    pub ways: Vec<f32>,
    /// The first row before the corner of the mouth.
    corner: usize,
    /// The lower lip's own points, from the corner's on.
    lower: Vec<u16>,
    /// Two opposite corners of the flank between the legs on the sheet, before and
    /// high, behind and low.
    pub flank: [Vec2; 2],
}

/// A place on the woven skin.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seat {
    pub at: Vec3,
    /// Away from the body, and toward the nose along it.
    pub out: Vec3,
    pub ahead: Vec3,
    pub hold: Held,
    pub kin: Vec3,
}

impl Woven {
    /// The row that lies at `way`, and the share of the way to the next.
    fn row(&self, way: f32) -> (usize, f32) {
        let last = self.ways.len() - 1;
        let k = (1..last).take_while(|&k| self.ways[k] <= way).count();
        let share = (way - self.ways[k]) / (self.ways[k + 1] - self.ways[k]).max(1e-6);
        (k, share.clamp(0.0, 1.0))
    }

    /// The place at `way` along it and `round` from the back in half girths. The
    /// net has its normals.
    pub fn seat(&self, net: &Net, way: f32, round: f32) -> Option<Seat> {
        let (i, along) = self.row(way);
        let column = round.clamp(0.0, 1.0) * COLUMNS as f32;
        let k = (column as usize).min(COLUMNS - 1);
        let across = column - k as f32;
        let four = [
            (self.grid[i][k]?, (1.0 - along) * (1.0 - across)),
            (self.grid[i + 1][k]?, along * (1.0 - across)),
            (self.grid[i][k + 1]?, (1.0 - along) * across),
            (self.grid[i + 1][k + 1]?, along * across),
        ]
        .map(|(point, share)| (usize::from(point), share));
        let sum = |of: &dyn Fn(usize) -> Vec3| four.iter().map(|&(k, by)| of(k) * by).sum::<Vec3>();
        let holds: Vec<(usize, f32)> = four
            .iter()
            .flat_map(|&(k, by)| {
                net.points[k]
                    .hold
                    .map(|own| (usize::from(own.joint), own.weight * by))
            })
            .collect();
        let ahead = net.points[four[1].0].at - net.points[four[0].0].at;
        let mut at = sum(&|k| net.points[k].at);
        let mut out = sum(&|k| net.normals[k]).normalize_or(Vec3::Y);
        if round <= 0.0 || round >= 1.0 {
            (at.x, out.x) = (0.0, 0.0);
        }
        Some(Seat {
            at,
            out: out.normalize_or(Vec3::Y),
            ahead: (ahead - out * ahead.dot(out)).normalize_or(Vec3::Z),
            hold: shared(&holds),
            kin: sum(&|k| net.points[k].kin),
        })
    }

    /// The edge of a lip from the corner of the mouth to the middle, as points.
    pub fn lip(&self, upper: bool) -> Vec<u16> {
        if upper {
            (self.corner..self.grid.len())
                .filter_map(|i| self.grid[i][LIP])
                .collect()
        } else {
            self.lower.clone()
        }
    }
}

/// How far along a place of the line is, in the numbers of [`Part::Body`].
pub(super) fn way(marks: [f32; 4], s: f32) -> f32 {
    let [tail, trunk, skull, end] = marks;
    if s < tail {
        s / tail
    } else if s < trunk {
        1.0 + (s - tail) / (trunk - tail)
    } else if s < skull {
        2.0 + (s - trunk) / (skull - trunk)
    } else {
        3.0 + (s - skull) / (end - skull)
    }
}

/// Everything the grid is laid out by.
struct Plan {
    rows: Vec<Row>,
    /// The first rows of the holes of the hind leg, the fore leg and the eye.
    holes: [usize; 3],
    corner: usize,
    /// Whether its fore legs are woven here. A flying reptile's are its wings.
    arms: bool,
}

impl Plan {
    fn of(page: &Page, shape: &Shape, legs: &[Leg; 2], eye: &Eye) -> Self {
        let [.., skull, end] = shape.marks();
        let head = &shape.head;
        let [hind, fore] = legs;
        let sight = shape.along(eye.at);
        let mut steps = [hind, fore].map(|leg| leg.girth * 1.32 / LEG_HALF[0] as f32);
        // Two legs that stand close leave room for the flank between them.
        let room = (fore.s - hind.s) / 3.2 / LEG_HALF[0] as f32;
        steps = steps.map(|step| step.min(room));
        let look = eye.radius * 1.62 / EYE_HALF[0] as f32;
        let mut s = vec![0.0f32];
        let mut holes = [0; 3];
        let to = |s: &mut Vec<f32>, middle: f32, step: f32, half: usize, many: usize| {
            let first = middle - step * half as f32;
            let from = s[s.len() - 1];
            s.extend(spread(shape, from, first, many));
            let hole = s.len() - 1;
            s.extend((1..=2 * half).map(|k| first + step * k as f32));
            hole
        };
        holes[0] = to(&mut s, hind.s, steps[0], LEG_HALF[0], 25);
        let thick = shape.section((hind.s + fore.s) * 0.5);
        let flank = (fore.s - hind.s) / (thick.reach[0] + thick.reach[1]);
        let many = (flank * 7.5).round().clamp(9.0, 22.0) as usize;
        holes[1] = to(&mut s, fore.s, steps[1], LEG_HALF[0], many);
        let neck = (sight - fore.s) / thick.wide;
        let many = (neck * 2.6).round().clamp(10.0, 20.0) as usize;
        holes[2] = to(&mut s, sight, look, EYE_HALF[0], many);
        let from = s[s.len() - 1];
        s.extend(spread(shape, from, end, 9));

        let corner_at = shape
            .along(head.at(0.0, 0.0, mouth_corner(page)))
            .max(skull);
        let corner = (1..s.len() - 2)
            .min_by(|&a, &b| {
                (s[a] - corner_at)
                    .abs()
                    .total_cmp(&(s[b] - corner_at).abs())
            })
            .unwrap_or(s.len() - 3);
        let count = s.len();
        let near = |i: usize, first: usize, half: usize, fades: f32| {
            let off = first
                .saturating_sub(i)
                .max(i.saturating_sub(first + 2 * half));
            1.0 - ease(0.0, fades, off as f32)
        };
        let girths: Vec<Girth> = s.iter().map(|&s| Girth::of(shape, s)).collect();
        // Where each hole's middle lies round its own row and how wide a column of
        // it is there.
        let round = |i: usize, at: Vec3, half: f32, most: f32| {
            let girth = &girths[i];
            [girth.near(at), (half / girth.whole() / 2.0).min(most)]
        };
        let leg_at = |leg: &Leg, first: usize| {
            let at = shape.at(leg.s, leg.round);
            let [middle, step] = round(first + LEG_HALF[0], at, leg.girth * 1.22, 0.085);
            [middle.clamp(0.40, 0.96 - 2.0 * step), step]
        };
        let thighs = [leg_at(hind, holes[0]), leg_at(fore, holes[1])];
        let look = round(
            holes[2] + 2,
            eye.at + eye.gaze * Vec3::Z * eye.radius,
            eye.radius * 1.55,
            0.07,
        );
        let mut rows: Vec<Row> = (0..count)
            .map(|i| {
                let even = |k: usize| k as f32 / COLUMNS as f32;
                // The columns something lies on, and where they go for it.
                let mut marks =
                    [0, EYE_AT - 2, EYE_AT + 2, LIP, LEG_AT + 2, COLUMNS].map(|k| (k, even(k)));
                let sees = near(i, holes[2], EYE_HALF[0], 6.0);
                marks[1].1 += (look[0] - 2.0 * look[1] - marks[1].1) * sees;
                marks[2].1 += (look[0] + 2.0 * look[1] - marks[2].1) * sees;
                for (hole, [middle, step]) in holes.into_iter().zip(thighs) {
                    let share = near(i, hole, LEG_HALF[0], 6.0);
                    marks[3].1 += (middle - 2.0 * step - marks[3].1) * share;
                    marks[4].1 += (middle + 2.0 * step - marks[4].1) * share;
                }
                if i + 6 > corner {
                    let along = head.local(shape.section(s[i]).middle).z;
                    let line = mouth_at(page, along.max(mouth_corner(page)));
                    let at = girths[i]
                        .at
                        .iter()
                        .position(|&at| head.local(at).y < line)
                        .unwrap_or(Girth::FINE / 2);
                    let share = ease(-6.0, 0.0, i as f32 - corner as f32);
                    let to = girths[i].far[at] / girths[i].whole();
                    marks[3].1 += (to - marks[3].1) * share;
                    let below = to + (1.0 - to) * 0.36;
                    marks[4].1 += (below - marks[4].1) * share;
                }
                for k in 1..marks.len() {
                    marks[k].1 = marks[k].1.max(marks[k - 1].1 + 0.02);
                }
                let shares = std::array::from_fn(|k| {
                    let after = marks.iter().position(|own| own.0 >= k).unwrap_or(5).max(1);
                    let ((a, from), (b, to)) = (marks[after - 1], marks[after]);
                    from + (to - from) * (k - a) as f32 / (b - a) as f32
                });
                Row {
                    s: s[i],
                    dome: 0.0,
                    shares,
                }
            })
            .collect();
        let shares = rows[count - 1].shares;
        rows.extend(DOME.map(|dome| Row {
            s: end,
            dome: dome.to_radians(),
            shares,
        }));
        Self {
            rows,
            holes,
            corner,
            arms: true,
        }
    }

    /// Whether a place of the grid lies within a hole, its edge not.
    fn open(&self, i: usize, k: usize) -> bool {
        let [hind, fore, eye] = self.holes;
        let within = |first: usize, half: [usize; 2], middle: usize| {
            i > first && i < first + 2 * half[0] && k > middle - half[1] && k < middle + half[1]
        };
        within(hind, LEG_HALF, LEG_AT)
            || (self.arms && within(fore, LEG_HALF, LEG_AT))
            || within(eye, EYE_HALF, EYE_AT)
    }

    /// Once round the edge of a hole.
    fn edge(&self, hole: usize) -> Vec<(usize, usize)> {
        let (half, middle) = if hole == 2 {
            (EYE_HALF, EYE_AT)
        } else {
            (LEG_HALF, LEG_AT)
        };
        let (a, b) = (self.holes[hole], self.holes[hole] + 2 * half[0]);
        let (c, d) = (middle - half[1], middle + half[1]);
        (a..b)
            .map(|i| (i, c))
            .chain((c..d).map(|k| (b, k)))
            .chain((a + 1..=b).rev().map(|i| (i, d)))
            .chain((c + 1..=d).rev().map(|k| (a, k)))
            .collect()
    }
}

/// What the skin is woven from.
pub(super) struct Loom<'a> {
    pub page: &'a Page,
    pub shape: &'a Shape,
    pub joints: Joints,
    pub holds: Holds,
    pub kin: Kin,
    /// Whether the scales of a leg are laid out by its own skin, ring by ring: a
    /// dinosaur's are too large to hide how a thigh draws them out.
    pub measured: bool,
    /// Whether it has fore legs of this skin at all.
    pub arms: bool,
}

impl<'a> Loom<'a> {
    /// `rig` is the animal's own with its withers one high.
    pub fn of(page: &'a Page, shape: &'a Shape, rig: &Rig) -> Option<Self> {
        let joints = Joints::of(rig)?;
        Some(Self {
            page,
            shape,
            joints,
            holds: Holds::of(page, shape, rig, &joints),
            kin: Kin::of(page, shape, rig, &joints),
            measured: false,
            arms: true,
        })
    }

    /// Weaves the left half of the skin with its eye, its mouth and its two legs
    /// down to the knuckles.
    pub fn weave(&self, net: &mut Net) -> (Woven, Vec<Ankle>) {
        let Self { page, shape, .. } = *self;
        let legs = [false, true].map(|fore| Leg::of(page, shape, fore));
        let eye = Eye::of(page, shape);
        let mut plan = Plan::of(page, shape, &legs, &eye);
        plan.arms = self.arms;
        let marks = shape.marks();
        let last = plan.rows.len() - 1;
        let tip = page.skull[SKULL - 1][0];
        let pole = shape.head.at(
            0.0,
            mouth_at(page, tip + page.snout()),
            tip + page.snout() * 0.98,
        );
        let hung = self.jaw_holds();

        // The grid's places.
        let mut fixed: Vec<bool> = Vec::new();
        let mut grid: Vec<[Option<u16>; COLUMNS + 1]> = Vec::with_capacity(last + 1);
        for (i, row) in plan.rows.iter().enumerate() {
            let girth = Girth::of(shape, row.s);
            let (sin, cos) = det::sin_cos(row.dome);
            let middle = shape.section(row.s).middle;
            grid.push(std::array::from_fn(|k| {
                if plan.open(i, k) {
                    return None;
                }
                let mut at = girth.at(row.shares[k]);
                if row.dome > 0.0 {
                    // Smaller and smaller toward the end of the nose.
                    let to = middle.lerp(pole, sin);
                    at = to + (at - middle) * cos;
                }
                if k == 0 || k == COLUMNS {
                    at.x = 0.0;
                }
                let lower = if k > LIP {
                    parted(i.saturating_sub(plan.corner))
                } else {
                    0.0
                };
                fixed.push(false);
                Some(net.point(Point {
                    at,
                    hold: hung(&self.holds.at(row.s), at, lower, k),
                    part: Part::Body,
                    on: Vec3::new(way(marks, row.s) + sin * 0.04, row.shares[k], 0.0),
                    lay: Vec2::ZERO,
                    kin: Vec3::ZERO,
                }))
            }));
        }
        let mut same = |net: &mut Net, of: Point, at: Vec3, lower: Option<usize>| {
            fixed.push(true);
            net.point(Point {
                at,
                hold: match lower {
                    // As the skin under it: moved whole from the first on, the lip
                    // folded over behind the corner of an open mouth.
                    Some(k) => mixed(&by_one(CRANIUM), &by_one(JAW), parted(k)),
                    None => of.hold,
                },
                ..of
            })
        };
        let first = |k: Option<u16>, net: &Net| net.points[usize::from(k.unwrap_or(0))];
        let mut lower: Vec<u16> = vec![grid[plan.corner][LIP].unwrap_or(0)];
        for (k, row) in grid[plan.corner + 1..].iter().enumerate() {
            let own = first(row[LIP], net);
            lower.push(same(net, own, own.at, Some(k + 1)));
        }
        let own = first(grid[last][LIP], net);
        let poles = [false, true].map(|lower| {
            let mut on = own;
            on.on.x = 4.05;
            same(net, on, pole, lower.then_some(last))
        });

        // Drawn onto the flesh, with the legs.
        self.cloth(net, &plan, &grid, &lower, poles);
        let mut ankles = Vec::new();
        for (hole, leg) in legs.iter().enumerate().take(1 + usize::from(self.arms)) {
            let edge: Vec<u16> = plan
                .edge(hole)
                .into_iter()
                .map(|(i, k)| grid[i][k].unwrap_or(0))
                .collect();
            let joint = if leg.fore {
                self.joints.fore[1]
            } else {
                self.joints.hind[0]
            };
            ankles.push(self.leg(net, &edge, leg));
            // And so does the skin one place further out, or it would fold there.
            let mut round: Vec<u16> = Vec::new();
            for (i, k) in plan.edge(hole) {
                for (i, k) in [(i + 1, k), (i - 1, k), (i, k + 1), (i, k.max(1) - 1)] {
                    if let Some(Some(point)) = grid[i].get(k)
                        && !edge.contains(point)
                        && !round.contains(point)
                    {
                        round.push(*point);
                    }
                }
            }
            for point in round {
                let own = &mut net.points[usize::from(point)];
                if own.at.x > 0.0 {
                    own.hold = mixed(&own.hold, &by_one(joint), 0.22);
                }
            }
        }
        fixed.resize(net.points.len(), false);
        let ends = ankles.iter().flat_map(|ankle| ankle.ring.iter().copied());
        let ends: Vec<u16> = ends.collect();
        self.fit(net, &mut fixed, &plan, &grid, [&lower, &ends]);

        // What each place is, now it lies where it stays.
        for (i, row) in grid.iter().enumerate() {
            let mut round = 0.0;
            let mut before: Option<Vec3> = None;
            for point in row.iter().flatten().map(|&k| usize::from(k)) {
                let own = net.points[point].at;
                round += before.map_or(0.0, |before| own.distance(before));
                before = Some(own);
                let sin = plan.rows[i].dome.det_sin();
                net.points[point].lay =
                    Vec2::new(plan.rows[i].s + sin * page.snout() * page.head[3], round);
                net.points[point].kin = self.kin.body(plan.rows[i].s, own);
            }
        }
        for (k, &point) in lower.iter().enumerate().skip(1) {
            let of = first(grid[plan.corner + k][LIP], net);
            let own = &mut net.points[usize::from(point)];
            (own.lay, own.kin) = (of.lay, of.kin);
        }
        for pole in poles {
            let of = first(grid[last][LIP], net);
            let own = &mut net.points[usize::from(pole)];
            (own.lay, own.kin) = (of.lay, self.kin.body(marks[3], own.at));
        }

        lids(net, &plan, &grid, &eye);
        let mut lips = [Vec::new(), lower.clone()];
        lips[0] = (plan.corner..=last)
            .filter_map(|i| grid[i][LIP])
            .chain([poles[0]])
            .collect();
        lips[1].push(poles[1]);
        self.mouth(net, &lips);
        let ways = plan
            .rows
            .iter()
            .map(|row| way(marks, row.s) + row.dome.det_sin() * 0.04)
            .collect();
        let mut woven = Woven {
            grid,
            ways,
            corner: plan.corner,
            lower,
            flank: [Vec2::ZERO; 2],
        };
        let on_sheet = |i: usize, k: usize| {
            let point = woven.grid[i][k];
            let corner = net.corners.iter().find(|own| Some(own.0) == point);
            corner.map_or(Vec2::ZERO, |own| own.1)
        };
        let between = [plan.holes[1] - 1, plan.holes[0] + 2 * LEG_HALF[0] + 1];
        woven.flank = [on_sheet(between[0], 9), on_sheet(between[1], 15)];
        woven.lower.push(poles[1]);
        (woven, ankles)
    }

    /// How much of the skin below the mouth goes with the jaw: all of it before
    /// the lips' corner, and behind that ever less down the throat.
    fn jaw_holds(&self) -> impl Fn(&Held, Vec3, f32, usize) -> Held + '_ {
        let corner = mouth_corner(self.page);
        // The neck hangs right under a flying reptile's long head and is no throat.
        let throat = if self.arms { 0.34 } else { 0.08 };
        move |own: &Held, at: Vec3, lower: f32, column: usize| {
            if column <= LIP {
                return *own;
            }
            let along = self.shape.head.local(at).z;
            let down = ease(LIP as f32, LIP as f32 + 5.0, column as f32);
            let behind = ease(corner - throat, corner + 0.10, along) * down;
            mixed(own, &by_one(JAW), behind.max(lower))
        }
    }

    /// The triangles of the grid.
    fn cloth(
        &self,
        net: &mut Net,
        plan: &Plan,
        grid: &[[Option<u16>; COLUMNS + 1]],
        lower: &[u16],
        poles: [u16; 2],
    ) {
        let last = plan.rows.len() - 1;
        // The sheet has a chart for the tail, one for trunk and neck, and one for
        // the head; the rows between two are on both.
        let root = plan.holes[0].saturating_sub(3);
        let nape = plan
            .rows
            .iter()
            .position(|row| way(self.shape.marks(), row.s) > 2.72)
            .unwrap_or(plan.holes[2])
            .min(plan.holes[2].min(plan.corner) - 1);
        for (from, to, chart) in [
            (0, root, net::TAIL),
            (root, nape, net::TRUNK),
            (nape, last + 1, net::HEAD),
        ] {
            let ends = [from, to].map(|i| {
                let row = &plan.rows[i.min(last)];
                row.s
                    + if i > last {
                        1.35 * self.page.snout() * self.page.head[3]
                    } else {
                        0.0
                    }
            });
            let on = |i: usize| {
                let row = &plan.rows[i.min(last)];
                let dome = if i > last { 1.35 } else { row.dome };
                let s = row.s + dome * self.page.snout() * self.page.head[3];
                (s - ends[0]) / (ends[1] - ends[0])
            };
            let uv = |i: usize, k: usize| chart.at(on(i), k as f32 / COLUMNS as f32);
            let rows: Vec<[Option<[u32; 2]>; COLUMNS + 1]> = (from..=to.min(last))
                .map(|i| {
                    std::array::from_fn(|k| {
                        let point = grid[i][k]?;
                        let above = net.corner(point, uv(i, k));
                        let below = if k == LIP && i > plan.corner {
                            net.corner(lower[i - plan.corner], uv(i, k))
                        } else {
                            above
                        };
                        Some([above, below])
                    })
                })
                .collect();
            for i in 1..rows.len() {
                for k in 1..=COLUMNS {
                    let side = usize::from(k > LIP);
                    if let (Some(a), Some(b), Some(c), Some(d)) = (
                        rows[i - 1][k - 1],
                        rows[i][k - 1],
                        rows[i][k],
                        rows[i - 1][k],
                    ) && !plan.holed(from + i - 1, k - 1)
                    {
                        net.quad([a[side], b[side], c[side], d[1 - usize::from(k <= LIP)]]);
                    }
                }
            }
            // The tail's tip and the end of the nose are closed.
            if from == 0 {
                let own = net.points[usize::from(grid[0][0].unwrap_or(0))];
                let back = self.shape.section(0.0);
                let hub = net.point(Point {
                    at: back.middle - back.along * back.wide,
                    ..own
                });
                let hub = net.corner(hub, chart.at(0.0, 0.5));
                for k in 1..=COLUMNS {
                    if let (Some(a), Some(b)) = (rows[0][k - 1], rows[0][k]) {
                        net.triangle([hub, a[0], b[0]]);
                    }
                }
            }
            if to > last {
                let hubs = poles.map(|pole| net.corner(pole, uv(last + 1, LIP)));
                let row = rows[rows.len() - 1];
                for k in 1..=COLUMNS {
                    let side = usize::from(k > LIP);
                    if let (Some(a), Some(b)) = (row[k - 1], row[k]) {
                        net.triangle([hubs[side], b[1 - usize::from(k <= LIP)], a[side]]);
                    }
                }
            }
        }
    }

    /// Draws the net onto the flesh and evens it out there. What is `fixed` goes
    /// with what it belongs to.
    fn fit(
        &self,
        net: &mut Net,
        fixed: &mut Vec<bool>,
        plan: &Plan,
        grid: &[[Option<u16>; COLUMNS + 1]],
        [lower, ends]: [&[u16]; 2],
    ) {
        fixed.resize(net.points.len(), true);
        let mut round: Vec<Vec<u16>> = vec![Vec::new(); net.points.len()];
        for t in &net.triangles {
            let t = t.map(|corner| net.corners[corner as usize].0);
            for i in 0..3 {
                for other in [t[(i + 1) % 3], t[(i + 2) % 3]] {
                    let own = &mut round[usize::from(t[i])];
                    if !own.contains(&other) {
                        own.push(other);
                    }
                }
            }
        }
        for (k, own) in net.points.iter_mut().enumerate() {
            if fixed[k] {
                continue;
            }
            let middle = own.at.x == 0.0;
            for _ in 0..4 {
                let off = self.shape.off(own.at);
                if off.abs() < 2e-4 {
                    break;
                }
                own.at -= self.shape.facing(own.at) * off.clamp(-0.12, 0.12);
                if middle {
                    own.at.x = 0.0;
                }
            }
            own.at.x = own.at.x.max(0.0);
        }
        // The lips stay on their line, and so does what is round an eye.
        let mut stays = fixed.clone();
        for row in &grid[plan.corner..] {
            if let Some(lip) = row[LIP] {
                stays[usize::from(lip)] = true;
            }
        }
        for (i, k) in plan.edge(2) {
            if let Some(point) = grid[i][k] {
                stays[usize::from(point)] = true;
            }
        }
        // Nor does the end of a leg creep up it, where nothing holds it yet.
        for &end in ends {
            stays[usize::from(end)] = true;
        }
        for turn in 0..EVENED {
            net.shade();
            let old: Vec<Vec3> = net.points.iter().map(|own| own.at).collect();
            for k in 0..old.len() {
                if stays[k] || round[k].is_empty() {
                    continue;
                }
                let middle = old[k].x == 0.0;
                let mean = round[k]
                    .iter()
                    .map(|&other| {
                        let at = old[usize::from(other)];
                        if middle {
                            Vec3::new(0.0, at.y, at.z)
                        } else {
                            at
                        }
                    })
                    .sum::<Vec3>()
                    / round[k].len() as f32;
                let out = net.normals[k];
                let step = mean - old[k];
                let mut at = old[k] + (step - out * step.dot(out)) * 0.55;
                if turn % 2 == 1 || turn + 2 >= EVENED {
                    let off = self.shape.off(at);
                    at -= self.shape.facing(at) * off.clamp(-0.05, 0.05);
                }
                at.x = if middle { 0.0 } else { at.x.max(0.0) };
                net.points[k].at = at;
            }
        }
        for hole in 0..1 + usize::from(self.arms) {
            // The leg, and the body some way round where it leaves.
            let fore = hole == 1;
            let mut by: Vec<bool> = net
                .points
                .iter()
                .map(|own| own.part == Part::Leg && (own.on.z > 0.5) == fore)
                .collect();
            for (i, k) in plan.edge(hole) {
                if let Some(point) = grid[i][k] {
                    by[usize::from(point)] = true;
                }
            }
            for _ in 0..5 {
                widen(&mut by, &round);
            }
            for (own, stays) in by.iter_mut().zip(&stays) {
                *own &= !stays;
            }
            self.untangle(net, &by, &round);
        }
        // The lower lip lies on the upper, both drawn in a little to a line.
        let lips: Vec<u16> = grid[plan.corner..]
            .iter()
            .filter_map(|row| row[LIP])
            .collect();
        for (k, (&upper, &lower)) in lips.iter().zip(lower).enumerate() {
            let own = usize::from(upper);
            let deep = 0.010 * self.page.head[3] * ease(0.0, 2.0, k as f32);
            let at = net.points[own].at - net.normals[own] * deep;
            net.points[own].at = at;
            net.points[usize::from(lower)].at = at;
        }
    }

    /// Lays the net flat where it lies on the flesh the wrong way round, in the
    /// part `by` names. A slender body leaves its thighs standing out so far that a
    /// leg's first rows are drawn out past the edge they hang on, and evening alone
    /// holds such a fold. Drawn to the middle of their neighbours again and again
    /// its points come apart, whatever they were drawn over. What will not is left
    /// as it was at its best.
    fn untangle(&self, net: &mut Net, by: &[bool], round: &[Vec<u16>]) {
        let own = |k: &usize| by[*k];
        let near: Vec<[usize; 3]> = net
            .triangles
            .iter()
            .map(|t| t.map(|corner| usize::from(net.corners[corner as usize].0)))
            .filter(|t| t.iter().all(own))
            .collect();
        let mut out = vec![Vec3::ZERO; by.len()];
        for k in (0..by.len()).filter(own) {
            out[k] = self.shape.facing(net.points[k].at);
        }
        // Whose triangles do not face as the flesh does, and how many those are.
        let folded = |net: &Net, out: &[Vec3]| {
            let mut wrong = vec![false; by.len()];
            let mut many = 0;
            for t in &near {
                let [a, b, c] = t.map(|k| net.points[k].at);
                let facing = (b - a).cross(c - a).normalize_or_zero();
                let flesh = t.iter().map(|&k| out[k]).sum::<Vec3>();
                if facing != Vec3::ZERO && facing.dot(flesh.normalize_or_zero()) < 0.2 {
                    many += 1;
                    t.iter().for_each(|&k| wrong[k] = true);
                }
            }
            (many, wrong)
        };
        let places = |net: &Net| net.points.iter().map(|own| own.at).collect::<Vec<Vec3>>();
        let (mut many, mut wrong) = folded(net, &out);
        let mut best = (many, places(net));
        let (mut turns, mut in_vain) = (0, 0);
        while many > 0 && turns < DRAWN_APART && in_vain < IN_VAIN {
            widen(&mut wrong, round);
            widen(&mut wrong, round);
            let old = places(net);
            for k in (0..by.len()).filter(own).filter(|&k| wrong[k]) {
                let sum: Vec3 = round[k].iter().map(|&other| old[usize::from(other)]).sum();
                let mut at = sum / round[k].len() as f32;
                let middle = old[k].x == 0.0;
                if middle {
                    at.x = 0.0;
                }
                at -= self.shape.facing(at) * self.shape.off(at).clamp(-0.05, 0.05);
                at.x = if middle { 0.0 } else { at.x.max(0.0) };
                net.points[k].at = at;
                out[k] = self.shape.facing(at);
            }
            (many, wrong) = folded(net, &out);
            (turns, in_vain) = (turns + 1, in_vain + 1);
            if many < best.0 {
                best = (many, places(net));
                in_vain = 0;
            }
        }
        if turns > 0 {
            for (own, at) in net.points.iter_mut().zip(best.1) {
                own.at = at;
            }
            net.shade();
        }
    }

    /// The inside of the mouth behind the lips.
    fn mouth(&self, net: &mut Net, lips: &[Vec<u16>; 2]) {
        let face = Face::of(self.page);
        let line: Vec<Vec3> = lips[0]
            .iter()
            .map(|&k| net.points[usize::from(k)].at)
            .collect();
        let deep = super::super::face::DEEP;
        let within = face.mouth(&line);
        let count = line.len();
        let chart = net::MOUTH;
        let cavity = |row: usize| (row as f32 + 0.5) / (2 * count + 1) as f32;
        let put = |net: &mut Net, at: Vec3, hold: Held, k: usize, v: f32| {
            let point = net.point(Point {
                at,
                hold,
                part: Part::Mouth,
                on: Vec3::new((k + 1) as f32 / deep as f32, 0.0, 0.0),
                lay: Vec2::ZERO,
                kin: self.shape.head.at(0.0, 0.0, 0.4),
            });
            net.corner(point, chart.at((k + 1) as f32 / deep as f32, v))
        };
        // Between the jaws, from the corner inward.
        let web = |k: usize| {
            let jaw = [0.0, 0.12, 0.4, 0.5][k.min(3)];
            shared(&[(CRANIUM, 1.0 - jaw), (JAW, jaw)])
        };
        let mut backs = Vec::new();
        for (side, lip) in lips.iter().enumerate() {
            let joint = [CRANIUM, JAW][side];
            // At the corner it goes with the corner, which the skull holds: held by
            // the jaw it came out through the cheek of an open mouth.
            let own: Vec<Held> = lip
                .iter()
                .map(|&point| net.points[usize::from(point)].hold)
                .collect();
            let held = |i: usize, k: usize| match (i, side) {
                (0, 1) => web(k),
                (_, 1) => own[i],
                _ => by_one(joint),
            };
            let rows: Vec<Vec<u32>> = (0..count)
                .map(|i| {
                    let v = cavity(side * (count + 1) + i);
                    let edge = net.corner(lip[i], chart.at(0.0, v));
                    let own = (side * count + i) * deep;
                    let mut row = vec![edge];
                    for (k, &at) in within[own..own + deep].iter().enumerate() {
                        row.push(put(net, at, held(i, k), k, v));
                    }
                    row
                })
                .collect();
            for pair in rows.windows(2) {
                for k in 0..deep {
                    let four = [pair[0][k], pair[1][k], pair[1][k + 1], pair[0][k + 1]];
                    if side == 0 {
                        net.quad(four);
                    } else {
                        let [a, b, c, d] = four;
                        net.quad([a, d, c, b]);
                    }
                }
            }
            backs.push(rows[0].clone());
        }
        // Behind, both run into one row in the throat.
        let row: Vec<u32> = within[2 * count * deep..]
            .iter()
            .enumerate()
            .map(|(k, &at)| put(net, at, web(k), k, cavity(count)))
            .collect();
        let first = net.corner(lips[0][0], chart.at(0.0, cavity(count)));
        let back: Vec<u32> = [first].into_iter().chain(row).collect();
        for k in 0..deep {
            net.quad([back[k], backs[0][k], backs[0][k + 1], back[k + 1]]);
            net.quad([backs[1][k], back[k], back[k + 1], backs[1][k + 1]]);
        }
    }

    /// Weaves a leg from the hole it leaves by to its knuckle.
    fn leg(&self, net: &mut Net, edge: &[u16], leg: &Leg) -> Ankle {
        let many = edge.len();
        let whole = length(&leg.line);
        let page = self.page;
        let joints: Vec<usize> = if leg.fore {
            self.joints.fore[1..5].to_vec()
        } else {
            self.joints.hind[..4].to_vec()
        };
        // Where its joints lie along it: elbow and wrist, or stifle and hock.
        let first = leg.line[0].distance(leg.line[1]);
        let second = first + leg.line[1].distance(leg.line[2]);
        let radii = if leg.fore {
            [page.arm[4], page.arm[0], page.arm[1], page.arm[2]]
        } else {
            [page.leg[3] * 0.62, page.leg[0], page.leg[1], page.leg[2]]
        };
        let knots = [0.0, first, second, whole];
        let radius = |along: f32| {
            let k = (1..3).take_while(|&k| knots[k] <= along).count();
            let share = ((along - knots[k]) / (knots[k + 1] - knots[k])).clamp(0.0, 1.0);
            radii[k] + (radii[k + 1] - radii[k]) * share
        };
        let from = leg.from.min(second - 0.02);
        const MANY: usize = 11;
        // Closer rows where it bends.
        let mut stations: Vec<f32> = (0..MANY)
            .map(|k| {
                let t = (k as f32 + 1.0) / MANY as f32;
                from + (whole - from) * t
            })
            .collect();
        if let Some(near) = stations
            .iter_mut()
            .min_by(|a, b| (**a - second).abs().total_cmp(&(**b - second).abs()))
        {
            *near = second;
        }
        // A frame carried along without a twist.
        let step = whole * 0.05;
        let run = |along: f32| {
            let (a, b) = (
                walked(&leg.line, (along - step).max(0.0)),
                walked(&leg.line, (along + step).min(whole)),
            );
            (b - a).normalize_or(Vec3::NEG_Y)
        };
        let points: Vec<Point> = edge.iter().map(|&k| net.points[usize::from(k)]).collect();
        let middle = points.iter().map(|own| own.at).sum::<Vec3>() / many as f32;
        let mut down = run(from);
        let mut side = (Vec3::Z - down * down.z).normalize_or(Vec3::Y);
        let mut over = down.cross(side);
        let mut turns: Vec<f32> = points
            .iter()
            .map(|own| {
                let off = own.at - middle;
                off.dot(over).det_atan2(off.dot(side))
            })
            .collect();
        for i in 1..many {
            while turns[i] < turns[i - 1] - std::f32::consts::PI {
                turns[i] += std::f32::consts::TAU;
            }
            while turns[i] > turns[i - 1] + std::f32::consts::PI {
                turns[i] -= std::f32::consts::TAU;
            }
        }
        let way = if turns[many - 1] > turns[0] {
            1.0
        } else {
            -1.0
        };
        let evenly = |i: usize| way * std::f32::consts::TAU * i as f32 / many as f32;
        let mean = (0..many).map(|i| turns[i] - evenly(i)).sum::<f32>() / many as f32;

        let chart = net::LEGS[usize::from(leg.fore)];
        let fore = if leg.fore { 1.0 } else { 0.0 };
        let kin = |along: f32, at: Vec3| {
            let bone = usize::from(along > first) + usize::from(along > second);
            self.kin.leg(leg.fore, bone, at)
        };
        let hold = |along: f32| -> Held {
            let bend = [0.42 * (first - from).abs().max(0.06), radii[2] * 1.5];
            let low = ease(first - bend[0].min(0.12), first + bend[0].min(0.12), along);
            let foot = ease(second - bend[1], second + bend[1], along);
            let ball = ease(whole - radii[3] * 1.5, whole + radii[3] * 0.9, along);
            shared(&[
                (joints[0], 1.0 - low),
                (joints[1], low * (1.0 - foot)),
                (joints[2], foot * (1.0 - ball)),
                (joints[3], foot * ball),
            ])
        };
        let share = |along: f32| ((along - from) / (whole - from)).clamp(0.0, 1.0);
        let on = |along: f32| {
            if along < second {
                ((along - from) / (second - from)).max(0.0)
            } else {
                1.0 + (along - second) / (whole - second)
            }
        };
        let uv = |along: f32, i: usize| {
            chart.at(
                0.06 + (net::ANKLE - 0.06) * share(along),
                i as f32 / many as f32,
            )
        };
        // The leg's paint begins at the hole's own points, seen a second time.
        let perimeter = |ring: &[Vec3]| -> f32 {
            (0..many)
                .map(|i| ring[i].distance(ring[(i + 1) % many]))
                .sum()
        };
        let mut last: Vec<Vec3> = points.iter().map(|own| own.at).collect();
        let mut run_down = from;
        // Counted from the middle of the outside both ways, where it is measured.
        let half = if self.measured { 0.5 } else { 0.0 };
        let whole_round = if self.measured {
            perimeter(&last)
        } else {
            radius(from) * std::f32::consts::TAU
        };
        let mut before: Vec<u32> = (0..=many)
            .map(|i| {
                let turn = i as f32 / many as f32;
                let corner = net.corner(edge[i % many], chart.at(0.0, turn));
                let round = whole_round * (turn - half);
                net.seen
                    .push((corner, Vec3::new(0.0, turn, fore), Vec2::new(from, round)));
                corner
            })
            .collect();
        // The body beside it goes a little with the leg.
        for own in edge {
            let own = &mut net.points[usize::from(*own)];
            own.hold = mixed(&own.hold, &by_one(joints[0]), 0.5);
        }
        let mut ring = Vec::new();
        for (row, &along) in stations.iter().enumerate() {
            let next = run(along);
            let turn = det::from_rotation_arc(down, next);
            (side, over, down) = (turn * side, turn * over, next);
            let even = ease(0.0, 4.0, row as f32 + 1.0);
            let r = radius(along);
            let at = walked(&leg.line, along);
            let mut places: Vec<Vec3> = (0..many)
                .map(|i| {
                    let own = mean + evenly(i);
                    let turn = turns[i] + (own - turns[i]) * even;
                    let (sin, cos) = det::sin_cos(turn);
                    at + (side * cos + over * sin) * r
                })
                .collect();
            let mut round = r * std::f32::consts::TAU;
            let mut down_to = along;
            if self.measured {
                // Within the bend of a thick knee the rows would run into each other
                // and turn their inner side out.
                if row > 0 {
                    let least = 0.12 * (along - stations[row - 1]);
                    for (place, above) in places.iter_mut().zip(&last) {
                        *place += next * (least - (*place - *above).dot(next)).max(0.0);
                    }
                }
                round = perimeter(&places);
                let far = places.iter().zip(&last).map(|(a, b)| a.distance(*b));
                run_down += far.sum::<f32>() / many as f32;
                down_to = run_down;
                last.clone_from(&places);
            }
            ring = (0..many)
                .map(|i| {
                    let place = places[i];
                    // The first rows still go a little with the body.
                    let still = [0.34, 0.14].get(row).copied().unwrap_or(0.0);
                    net.point(Point {
                        at: place,
                        hold: mixed(&hold(along), &points[i].hold, still),
                        part: Part::Leg,
                        on: Vec3::new(on(along), i as f32 / many as f32, fore),
                        // In this order: the paint of every lizard hangs on how it rounds.
                        lay: Vec2::new(down_to, round * i as f32 / many as f32 - round * half),
                        kin: kin(along, place),
                    })
                })
                .collect::<Vec<u16>>();
            let row: Vec<u32> = (0..=many)
                .map(|i| net.corner(ring[i % many], uv(along, i)))
                .collect();
            net.seen.push((
                row[many],
                Vec3::new(on(along), 1.0, fore),
                Vec2::new(down_to, round * (1.0 - half)),
            ));
            net.strip(&before, &row);
            before = row;
        }
        Ankle {
            ring,
            corners: before,
            at: leg.line[leg.line.len() - 1],
            radius: radii[3],
            joint: joints[3],
            fore: leg.fore,
            lay: if self.measured { run_down } else { whole },
        }
    }
}

/// Takes in the neighbours of all that is in `some`.
fn widen(some: &mut [bool], round: &[Vec<u16>]) {
    let own: Vec<usize> = (0..some.len()).filter(|&k| some[k]).collect();
    for k in own {
        for &other in &round[k] {
            some[usize::from(other)] = true;
        }
    }
}

/// Where a leg ends and its foot begins.
pub(super) struct Ankle {
    /// The last ring's points, and its corners with the first once more.
    pub ring: Vec<u16>,
    pub corners: Vec<u32>,
    pub at: Vec3,
    pub radius: f32,
    pub joint: usize,
    pub fore: bool,
    /// How far down the leg it is along its line.
    pub lay: f32,
}

impl Plan {
    /// Whether the piece of the grid between this place and the next row's next
    /// column is one a hole takes up.
    fn holed(&self, i: usize, k: usize) -> bool {
        let within = |first: usize, half: [usize; 2], middle: usize| {
            (first..first + 2 * half[0]).contains(&i)
                && (middle - half[1]..middle + half[1]).contains(&k)
        };
        within(self.holes[0], LEG_HALF, LEG_AT)
            || (self.arms && within(self.holes[1], LEG_HALF, LEG_AT))
            || within(self.holes[2], EYE_HALF, EYE_AT)
    }
}

/// Closes a loop: its first corner stands at its end once more.
fn closed(row: &[u32]) -> Vec<u32> {
    row.iter().chain(row.first()).copied().collect()
}

fn lids(net: &mut Net, plan: &Plan, grid: &[[Option<u16>; COLUMNS + 1]], eye: &Eye) {
    let edge = plan.edge(2);
    let round = edge.len();
    // The corners the head's chart gave the rim.
    let points: Vec<u16> = edge.iter().map(|&(i, k)| grid[i][k].unwrap_or(0)).collect();
    let corner = |net: &Net, point: u16| {
        (0..net.corners.len())
            .rev()
            .find(|&k| net.corners[k].0 == point)
            .unwrap_or(0) as u32
    };
    let edge: Vec<u32> = points.iter().map(|&point| corner(net, point)).collect();
    let back = eye.gaze.inverse();
    let mut before = edge.clone();
    let middle: Vec2 = edge
        .iter()
        .map(|&k| net.corners[k as usize].1)
        .sum::<Vec2>()
        / round as f32;
    // Each row: how far from the way it looks, how far out in radii of the
    // globe, how much of the lid's swing it takes, and how far it is from the
    // skin round it.
    let rows = [
        (1.36, 1.17, 0.10, 0.60),
        (1.14, 1.13, 0.60, 0.88),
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
                    hold: shared(&[(LIDS + lid, share), (CRANIUM, 1.0 - share)]),
                    on: Vec3::new(from.on.x, from.on.y, 0.25 * (row + 1) as f32),
                    ..from
                });
                net.corner(point, uv.lerp(middle, 0.22 * (row + 1) as f32))
            })
            .collect();
        net.strip(&closed(&before), &closed(&next));
        before = next;
    }
}
