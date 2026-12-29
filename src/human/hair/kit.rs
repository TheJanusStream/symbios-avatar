//! Locks of hair: laid through a few drawn points, bent by the record's
//! sliders, and swept into triangles.

use glam::{Vec2, Vec3};

use super::clear::Clear;
use super::skull::{Skull, angles, dir, smooth};
use crate::det::{DetMath, Rot};
use crate::hair::Cut;
use crate::hair::mask::{EVEN, LIFT};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::skin::Influence;
use crate::texture::shade::{linear, srgb};

/// What a drawn point is measured from.
#[derive(Clone, Copy, PartialEq)]
enum On {
    Scalp,
    Hang,
    Air,
    Jaw,
    /// A place in the body's own space, in metres.
    Fixed,
}

/// A point a lock runs through, with the lock's half width there, in the
/// head's own units.
#[derive(Clone, Copy)]
pub(crate) struct Point {
    at: [f32; 3],
    half: f32,
    on: On,
}

/// On the scalp: degrees round (0 the face, 90 the left ear, 180 the back),
/// degrees up from the skull's middle, and the height over the skin. The
/// hairline over the forehead lies near 28 degrees up.
pub(crate) const fn on(round: f32, up: f32, off: f32, half: f32) -> Point {
    Point {
        at: [round, up, off],
        half,
        on: On::Scalp,
    }
}

/// Hanging beside the head: degrees round, how high (0 the chin, 1 the crown),
/// and how far outside an upright pipe as wide as the skull.
pub(crate) const fn by(round: f32, level: f32, off: f32, half: f32) -> Point {
    Point {
        at: [round, level, off],
        half,
        on: On::Hang,
    }
}

/// Free in the air: to the side, how high, and toward the face from the
/// hindmost of the skull.
pub(crate) const fn at(x: f32, level: f32, z: f32, half: f32) -> Point {
    Point {
        at: [x, level, z],
        half,
        on: On::Air,
    }
}

/// On the lower face, seen from the middle of the jaw.
pub(crate) const fn jaw(round: f32, up: f32, off: f32, half: f32) -> Point {
    Point {
        at: [round, up, off],
        half,
        on: On::Jaw,
    }
}

/// At a place in the body's own space, in metres; only the half width is in the
/// head's units.
pub(crate) fn fixed(at: Vec3, half: f32) -> Point {
    Point {
        at: at.to_array(),
        half,
        on: On::Fixed,
    }
}

/// How a lock is laid.
#[derive(Clone, Copy)]
pub(crate) struct Lay {
    /// Its thickness as a share of its half width.
    pub flat: f32,
    /// How far it is rolled about its own run, in degrees, so that locks lie
    /// over one another like shingles.
    pub roll: f32,
    /// From the shade under everything, 0, to the lightest, 1.
    pub tone: f32,
    /// How much darker its root is.
    pub root: f32,
    /// Degrees its section turns from knot to knot, as a rope's strands do.
    pub twist: f32,
    /// Whether it holds one width to near its end, as a rope does, rather than
    /// a leaf's.
    pub fine: bool,
    /// A curl's own radius, in the head's units, and how many turns it takes.
    pub curl: [f32; 2],
    /// How long one lump of a braid is, in the head's units; nothing for a
    /// lock that is not braided.
    pub plait: f32,
    /// Its outer face looks away from the middle of its own winding, not from
    /// the head: a coil, or a lock of a knot.
    pub away: bool,
    /// Its broad side looks to the side of the head, as a crest's does.
    pub broad: bool,
    /// A rope: round, and lit as one.
    pub rope: bool,
    /// How wide its end is cut, as a share of its last drawn half width: a
    /// point at nothing, a hem at one.
    pub blunt: f32,
}

pub(crate) const LAY: Lay = Lay {
    flat: 0.42,
    roll: 0.0,
    tone: 0.7,
    root: 0.45,
    twist: 0.0,
    fine: false,
    curl: [0.0; 2],
    plait: 0.0,
    away: false,
    broad: false,
    rope: false,
    blunt: 0.0,
};

/// The sliders of a cut as what they do. All ones, and no `hang`, is a cut as
/// drawn, which is what the record's defaults ask for.
#[derive(Clone, Copy)]
pub(crate) struct Bend {
    pub long: f32,
    pub full: f32,
    pub many: f32,
    /// From standing out, -1, over as drawn to hanging down, 1.
    pub hang: f32,
}

impl Bend {
    /// What the shortest hair keeps of the length it is drawn with.
    const SHORTEST: f32 = 0.30;

    pub fn of(cut: &Cut) -> Self {
        let about = |at: f32, middle: f32| {
            if at < middle {
                (at - middle) / middle
            } else {
                (at - middle) / (1.0 - middle)
            }
        };
        let two = |at: f32, low: f32, high: f32| {
            1.0 + if at < 0.0 {
                at * (1.0 - low)
            } else {
                at * (high - 1.0)
            }
        };
        let many = two(about(cut.density, 0.6), 0.45, 1.45);
        Self {
            long: two(about(cut.length, 0.35), Self::SHORTEST, 2.8),
            // More hair stands fuller too.
            full: two(about(cut.thickness, 0.5), 0.25, 2.6) * many.det_powf(0.35),
            many,
            hang: about(cut.droop, 0.5),
        }
    }

    /// The same for a beard: never so short that its locks are beads, and
    /// standing off the face no further than a brush does.
    pub fn bearded(self) -> Self {
        Self {
            long: self.long.max(0.45 + 0.55 * self.long.min(1.0)),
            hang: self.hang.max(0.38 * self.hang),
            ..self
        }
    }
}

/// How finely locks are swept.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Tier {
    Near,
    Far,
}

/// One knot of a lock on its way to being swept.
#[derive(Clone, Copy)]
struct Knot {
    at: Vec3,
    half: f32,
    /// Which way its outer face looks, where the lock's own winding says so.
    up: Option<Vec3>,
    /// How light it is among its neighbours.
    light: f32,
}

impl Knot {
    fn new(at: Vec3, half: f32) -> Self {
        Self {
            at,
            half,
            up: None,
            light: 1.0,
        }
    }
}

/// A head of hair being grown.
pub(crate) struct Kit<'a> {
    pub skull: &'a Skull<'a>,
    /// The room the pieces on this head leave.
    pub clear: &'a Clear,
    skin: &'a [VertexSkin],
    pub bend: Bend,
    tier: Tier,
    /// Which way round the cut is worn.
    pub side: f32,
    roots: Vec3,
    tips: Vec3,
    /// The heights hair stops being the head's and starts being the body's.
    shoulders: [f32; 2],
    draws: u32,
    /// A beard: each lock is held by the skin at its root.
    pub beard: bool,
    /// How far down the neck this record asks the nape's locks to end past
    /// where they are drawn, in metres.
    pub low: f32,
    /// How much coarser than usual locks are grown, to keep within a budget.
    pub coarse: f32,
    pub mesh: PolyMesh,
}

/// The joints hair is held by when no skin is near it.
const HEAD: u16 = 15;
const NECK: u16 = 10;
const GIRDLE: u16 = 7;

/// Where hair leaves the head, and where it comes to lie on the shoulders, by the
/// height of the chest's upper joint.
pub(crate) fn shoulders(skull: &Skull, girdle: f32) -> [f32; 2] {
    [skull.level(0.12), girdle + 0.12 * skull.unit]
}

impl<'a> Kit<'a> {
    pub fn new(
        skull: &'a Skull<'a>,
        clear: &'a Clear,
        skin: &'a [VertexSkin],
        cut: &Cut,
        colours: [[f32; 3]; 2],
        girdle: f32,
        tier: Tier,
    ) -> Self {
        let [roots, tips] = colours.map(|colour| linear(Vec3::from_array(colour)));
        Self {
            skull,
            clear,
            skin,
            low: 0.0,
            bend: Bend::of(cut),
            tier,
            side: 1.0,
            roots,
            tips,
            shoulders: shoulders(skull, girdle),
            draws: 0,
            beard: false,
            coarse: 1.0,
            mesh: PolyMesh::default(),
        }
    }

    /// The next of a fixed run of even draws.
    pub fn draw(&mut self) -> f32 {
        self.draws = self
            .draws
            .wrapping_mul(747_796_405)
            .wrapping_add(2_891_336_453);
        (self.draws >> 8) as f32 / 16_777_216.0
    }

    /// How much wider than the drawn head this one is.
    fn wide(&self) -> f32 {
        self.skull.breadth / (0.30 * self.skull.unit)
    }

    /// Where a scalp point lies as a direction, moved with the hairline: all
    /// of the move at the line itself, none of it at the crown.
    fn turned(&self, round: f32, up: f32) -> Vec3 {
        let line = self.skull.hairline(round);
        let share = 1.0 - smooth(line, line + 62.0, up);
        dir(round, up + self.skull.moved(round) * share)
    }

    /// The direction a point lies in from the skull's middle, and where it is.
    fn put(&self, point: &Point) -> (Vec3, Vec3) {
        let skull = self.skull;
        let [x, y, z] = point.at;
        let unit = skull.unit;
        match point.on {
            On::Scalp => {
                let d = self.turned(x, y);
                (d, skull.scalp(d, z * self.bend.full))
            }
            On::Jaw => {
                let d = dir(x, y);
                (
                    d,
                    skull.face(d, z * if z > 0.0 { self.bend.full } else { 1.0 }),
                )
            }
            On::Hang => {
                let round = dir(x, 0.0);
                let off = z * self.bend.full * unit;
                let at = Vec3::new(
                    round.x * (skull.breadth + off),
                    skull.level(y),
                    skull.middle.z + round.z * (skull.depth + off),
                );
                ((at - skull.middle).normalize_or(Vec3::Y), at)
            }
            On::Fixed => {
                let at = Vec3::from_array(point.at);
                ((at - skull.middle).normalize_or(Vec3::Y), at)
            }
            On::Air => {
                let at = Vec3::new(
                    x * skull.breadth / 0.30,
                    skull.level(y),
                    skull.middle.z - skull.depth + z * unit,
                );
                ((at - skull.middle).normalize_or(Vec3::Y), at)
            }
        }
    }

    /// Where the back of the head lies, so many degrees up: its level, and how
    /// far before the hindmost of the skull, as [`at`] takes them.
    pub fn back(&self, up: f32) -> [f32; 2] {
        let skull = self.skull;
        let at = skull.scalp(dir(180.0, up), 0.0);
        let level = 0.60
            + (at.y - skull.middle.y)
                / if at.y > skull.middle.y {
                    skull.unit
                } else {
                    (skull.middle.y - skull.chin) / 0.60
                };
        [level, (at.z - (skull.middle.z - skull.depth)) / skull.unit]
    }

    /// The smooth curve through drawn points, finely, and its length.
    fn curve(&self, points: &[Point]) -> (Vec<Knot>, f32) {
        const FINE: usize = 8;
        let put: Vec<(Vec3, Vec3)> = points.iter().map(|point| self.put(point)).collect();
        let count = put.len();
        let mut fine = Vec::with_capacity(count * FINE);
        // A short beard is fine, a long one keeps its breadth to the end.
        let short = if self.beard {
            let long = self.bend.long;
            long.min(1.0) * (1.0 + 0.16 * (long - 1.0).clamp(0.0, 4.0))
        } else {
            1.0
        };
        let wide = self.wide() * self.skull.unit * self.bend.full.sqrt() * short;
        for i in 0..count - 1 {
            let (u, v) = (put[i].1, put[i + 1].1);
            let a = if i > 0 { put[i - 1].1 } else { u * 2.0 - v };
            let b = if i + 2 < count {
                put[i + 2].1
            } else {
                v * 2.0 - u
            };
            // A curve that never loops, however unevenly the points stand
            // (centripetal Catmull-Rom).
            let gap = |a: Vec3, b: Vec3| (b - a).length().sqrt().max(1.0e-3);
            let t1 = gap(a, u);
            let t2 = t1 + gap(u, v);
            let t3 = t2 + gap(v, b);
            let own = |point: &Point| match point.on {
                On::Scalp => Some(true),
                On::Jaw => Some(false),
                On::Hang | On::Air | On::Fixed => None,
            };
            let on = own(&points[i]).filter(|_| own(&points[i]) == own(&points[i + 1]));
            let last = i == count - 2;
            for step in 0..FINE + usize::from(last) {
                let t = step as f32 / FINE as f32;
                let g = t1 + (t2 - t1) * t;
                let (a1, a2, a3) = (
                    a.lerp(u, g / t1),
                    u.lerp(v, t),
                    v.lerp(b, (g - t2) / (t3 - t2)),
                );
                let b1 = a1.lerp(a2, g / t2);
                let b2 = a2.lerp(a3, (g - t1) / (t3 - t1));
                let mut at = b1.lerp(b2, t);
                let eased = t * t * (3.0 - 2.0 * t);
                if let Some(scalp) = on {
                    // Between two points on the skin a lock follows the skin.
                    let d = put[i].0.lerp(put[i + 1].0, t);
                    let off = points[i].at[2] + (points[i + 1].at[2] - points[i].at[2]) * eased;
                    let off = if scalp || off > 0.0 {
                        off * self.bend.full
                    } else {
                        off
                    };
                    let held = if scalp {
                        self.skull.scalp(d, off)
                    } else {
                        self.skull.face(d, off)
                    };
                    // The curve gives the way across, the skin the height.
                    at = held.lerp(at, 0.25);
                }
                let share = if last {
                    1.0 - (1.0 - t).max(0.0).det_powf(0.8)
                } else {
                    eased
                };
                let half = points[i].half + (points[i + 1].half - points[i].half) * share;
                fine.push(Knot::new(at, half * wide));
            }
        }
        let run = fine
            .windows(2)
            .map(|pair| (pair[1].at - pair[0].at).length())
            .sum();
        (fine, run)
    }

    /// The knots of a lock: as long as this record's hair is, closest together
    /// where it bends, and bent as it hangs.
    fn knots(&self, points: &[Point], lay: Lay) -> Vec<Knot> {
        let unit = self.skull.unit;
        let (drawn, run) = self.curve(points);
        let all = self.long(points, &drawn, run);
        let end = drawn.len() - 1;
        // The line itself, cut short or carried on.
        let mut line: Vec<Knot> = Vec::with_capacity(end + 12);
        let mut gone = 0.0;
        for (i, knot) in drawn.iter().enumerate() {
            let next = if i > 0 {
                (knot.at - drawn[i - 1].at).length()
            } else {
                0.0
            };
            if gone + next > all {
                let share = (all - gone) / next.max(1.0e-9);
                line.push(Knot::new(drawn[i - 1].at.lerp(knot.at, share), 0.0));
                gone = all;
                break;
            }
            gone += next;
            line.push(*knot);
        }
        if all > run * 1.001 {
            // On the way it was going, and more and more down.
            let mut way = (drawn[end].at - drawn[end - 1 - end / 6].at).normalize_or(Vec3::NEG_Y);
            // Not all to one point under the chin.
            if self.beard {
                way.x = drawn[end].at.x * 2.0;
                way = way.normalize_or(Vec3::NEG_Y);
            }
            let steps = ((all - gone) / (0.08 * unit)).ceil().max(1.0);
            let step = (all - gone) / steps;
            for _ in 0..steps as usize {
                way = (way + Vec3::NEG_Y * 0.22).normalize_or(Vec3::NEG_Y);
                line.push(Knot::new(line[line.len() - 1].at + way * step, 0.0));
            }
        }
        self.hung(&mut line);
        self.lowered(&mut line);
        self.draped(&mut line);
        self.seeing(&mut line);
        for knot in &mut line {
            knot.at = self.clear.under(self.skull, knot.at, 0.0);
        }
        // The width a lock was drawn with, by its share of the length.
        let mut far = vec![0.0f32; line.len()];
        for i in 1..line.len() {
            far[i] = far[i - 1] + (line[i].at - line[i - 1].at).length();
        }
        let whole = far[far.len() - 1].max(1.0e-9);
        for (knot, far) in line.iter_mut().zip(&far) {
            // Longer than drawn, it widens from the root as drawn all the same.
            let begun = 0.5 * run;
            let share = if whole <= run {
                far / whole
            } else if *far < begun {
                far / run
            } else {
                0.5 + 0.5 * (far - begun) / (whole - begun)
            };
            let along = share * end as f32;
            let low = (along as usize).min(end - 1);
            knot.half =
                drawn[low].half + (drawn[low + 1].half - drawn[low].half) * (along - low as f32);
        }
        let (step, turn, least, most) = match self.tier {
            Tier::Near if lay.away => (0.40, 0.80, 6, 7),
            Tier::Near => (0.34, 0.50, 5, 16),
            Tier::Far => (0.60, 1.0, 3, 8),
        };
        // A moustache is small, and its curl all bend.
        let turn = turn * if self.beard { 0.55 } else { 1.0 };
        let (step, turn) = (step * self.coarse, turn * self.coarse);
        // What each stretch asks for: its length, and how far it turns.
        let mut asked = vec![0.0f32; line.len()];
        for i in 1..line.len() {
            let here = line[i].at - line[i - 1].at;
            let bend = if i + 1 < line.len() {
                let next = line[i + 1].at - line[i].at;
                here.cross(next).length().det_atan2(here.dot(next))
            } else {
                0.0
            };
            asked[i] = asked[i - 1] + here.length() / (step * unit) + bend / turn;
        }
        let total = asked[asked.len() - 1].max(1.0e-9);
        let count = (total.ceil() as usize).clamp(least, most);
        let mut at = 1;
        let mut knots: Vec<Knot> = (0..=count)
            .map(|knot| {
                let want = total * knot as f32 / count as f32;
                while at + 1 < asked.len() && asked[at] < want {
                    at += 1;
                }
                let share = ((want - asked[at - 1]) / (asked[at] - asked[at - 1]).max(1.0e-9))
                    .clamp(0.0, 1.0);
                Knot::new(
                    line[at - 1].at.lerp(line[at].at, share),
                    line[at - 1].half + (line[at].half - line[at - 1].half) * share,
                )
            })
            .collect();
        self.cleared(&mut knots);
        for knot in &mut knots {
            let thick = 0.34 * knot.half / unit;
            knot.at = self.clear.under(self.skull, knot.at, thick);
        }
        knots
    }

    /// How high at the back a knot of hair can sit that is drawn at `up` and
    /// stands `size` units off the scalp: there, or lower where a hat or a crown
    /// takes the room.
    pub fn knotted(&self, up: f32, size: f32) -> f32 {
        const STEP: f32 = 4.0;
        const NAPE: f32 = -26.0;
        let mut up = up;
        while up - STEP >= NAPE && self.clear.taken(dir(180.0, up), size) {
            up -= STEP;
        }
        up
    }

    /// How long this record's hair makes a lock drawn `run` long. A fringe grows
    /// no further than over the eyes, or the longest hair would be a curtain
    /// before the face. The shortest lock that falls down the head still reaches
    /// the hairline, so that no cut ever shows the bare mass it lies on.
    fn long(&self, points: &[Point], drawn: &[Knot], run: f32) -> f32 {
        let long = self.bend.long;
        if self.beard || !matches!(points[0].on, On::Scalp) {
            return run * long;
        }
        let middle = self.skull.middle;
        if long >= 1.0 {
            let end = angles(drawn[drawn.len() - 1].at - middle);
            let round = end.x.min(360.0 - end.x);
            let fringe = round < 62.0 && (-20.0..self.skull.hairline(end.x)).contains(&end.y);
            return run * if fringe { 1.0 } else { long };
        }
        let way = |knot: &Knot| (knot.at - middle).normalize_or(Vec3::Y);
        // One that stands where it grows is short as it is.
        if way(&drawn[0]).dot(way(&drawn[drawn.len() - 1])) > 0.9 {
            return run * long;
        }
        let mut gone = 0.0;
        let mut least = 0.86 * run;
        for pair in drawn.windows(2) {
            gone += (pair[1].at - pair[0].at).length();
            let at = angles(pair[1].at - middle);
            if gone > 0.15 * run && at.y < self.skull.hairline(at.x) + 6.0 {
                least = least.min(gone);
                break;
            }
        }
        let share = ((long - Bend::SHORTEST) / (1.0 - Bend::SHORTEST)).max(0.0);
        least + (run - least) * share
    }

    /// Ends a line at a share of itself, in the same number of places.
    fn ended(line: &mut [Knot], end: usize) {
        let last = line.len() - 1;
        let end = end.clamp(1, last);
        let old: Vec<Vec3> = line[..=end].iter().map(|knot| knot.at).collect();
        for (step, knot) in line.iter_mut().enumerate() {
            let along = (step * end) as f32 / last as f32;
            let low = (along as usize).min(end - 1);
            knot.at = old[low].lerp(old[low + 1], along - low as f32);
        }
    }

    /// Lets the locks that end on the nape end as much lower as its hairline
    /// was drawn down.
    fn lowered(&self, line: &mut [Knot]) {
        let unit = self.skull.unit;
        let last = line.len() - 1;
        let tip = line[last].at;
        if self.beard
            || self.low <= 0.0
            || tip.z > self.skull.middle.z
            || tip.y > self.skull.level(0.45)
            || !matches!(self.skull.off_skin(tip), Some((off, _)) if off < 0.09 * unit)
        {
            return;
        }
        for (i, knot) in line.iter_mut().enumerate() {
            let share = smooth(0.35, 1.0, i as f32 / last as f32);
            if share <= 0.0 {
                continue;
            }
            let before = self.skull.off_skin(knot.at);
            knot.at.y -= self.low * share;
            if let (Some((was, _)), Some((off, out))) = (before, self.skull.off_skin(knot.at)) {
                knot.at += out * (was - off);
            }
        }
    }

    /// Keeps a lock out of the eyes: one that would end over an eye ends above
    /// it, and one that hangs on past it goes by at the side.
    fn seeing(&self, line: &mut [Knot]) {
        if self.beard {
            return;
        }
        let globe = self.skull.globe;
        let last = line.len() - 1;
        for eye in self.skull.eyes {
            let over = |knot: &Knot| {
                let off = knot.at - eye;
                off.z > -globe
                    && off.x.abs() < 1.75 * globe + 0.55 * knot.half
                    && (-1.9 * globe..1.35 * globe).contains(&off.y)
            };
            let Some(first) = line.iter().position(over) else {
                continue;
            };
            if first * 3 >= last {
                let rest = line[last].at.y;
                if rest > eye.y - 7.0 * globe {
                    Self::ended(line, first - 1);
                    continue;
                }
            }
            let aside = if eye.x < 0.0 { -1.0 } else { 1.0 };
            for knot in line.iter_mut() {
                let off = knot.at - eye;
                let near = 1.0 - smooth(1.6 * globe, 5.0 * globe, off.y.abs());
                let want = 1.9 * globe + 0.6 * knot.half;
                if off.z > -globe && off.x * aside < want {
                    knot.at.x += aside * (want - off.x * aside) * near;
                }
            }
        }
    }

    /// Bends a line from its root on as the record's hair hangs, its length
    /// kept.
    fn hung(&self, line: &mut [Knot]) {
        let hang = self.bend.hang;
        if hang == 0.0 {
            return;
        }
        let last = line.len() - 1;
        let mut from = line[0].at;
        for i in 1..=last {
            let old = line[i].at;
            let run = old - from;
            from = old;
            let share = (i as f32 / last as f32).sqrt();
            let length = run.length();
            let way = run / length.max(1.0e-9);
            let here = line[i - 1].at;
            let way = if hang > 0.0 {
                (way + Vec3::NEG_Y * hang * 1.3 * share).normalize_or(way)
            } else {
                let up = Vec3::Y * 0.12 * self.skull.unit;
                let out = (here - self.skull.middle + up).normalize_or(Vec3::Y);
                (way * (1.0 + 0.75 * hang) - out * hang * 1.5 * share).normalize_or(way)
            };
            line[i].at = here + way * length;
        }
    }

    /// Lays the lower part of a line over whatever of the body is in its way. A
    /// beard goes out and up until it is free; hair runs on down over what it
    /// meets, as long as it is.
    fn draped(&self, line: &mut [Knot]) {
        let unit = self.skull.unit;
        let clear = 0.03 * unit;
        // A beard is on the face to begin with.
        let low = if self.beard {
            self.skull.chin - 0.06 * unit
        } else {
            self.skull.level(0.45)
        };
        let mut inside = false;
        let within = |at: Vec3, inside: bool| match self.skull.off_skin(at) {
            Some((off, _)) => off < clear,
            // Far from any skin: outside, or deep within.
            None => inside,
        };
        let Some(first) = (1..line.len()).find(|&i| {
            inside = line[i].at.y <= low && within(line[i].at, inside);
            inside
        }) else {
            return;
        };
        // What is combed up to a knot hangs nowhere.
        let falls = line[line.len() - 1].at.y < line[0].at.y - 0.3 * unit;
        if !falls || (self.beard && self.bend.long <= 1.3) {
            self.pushed(line, first, clear, within);
        } else if first * 5 > line.len() * 4 && !self.beard {
            // Only its end would touch: it ends there, in the same number of
            // places.
            Self::ended(line, first - 1);
        } else {
            self.running(line, first, clear);
        }
    }

    /// Moves every place from `first` on that lies in the body out and up until
    /// it is free.
    fn pushed(
        &self,
        line: &mut [Knot],
        first: usize,
        clear: f32,
        within: impl Fn(Vec3, bool) -> bool,
    ) {
        let unit = self.skull.unit;
        let mut inside = true;
        for knot in &mut line[first..] {
            let at = knot.at;
            inside = within(at, inside);
            if !inside {
                continue;
            }
            let deep = at.z - self.skull.middle.z;
            let before = if deep < 0.0 { -0.5 * unit } else { 0.5 * unit };
            let round = Vec3::new(at.x * 0.08, 0.0, deep + before).normalize_or(Vec3::Z);
            let step = (round + Vec3::Y * 0.4) * 0.04 * unit;
            if let Some(free) = (1..45)
                .map(|count| at + step * count as f32)
                .find(|&at| matches!(self.skull.off_skin(at), Some((off, _)) if off >= clear))
            {
                knot.at = free;
            }
        }
        for _ in 0..4 {
            Self::even(line, first.saturating_sub(5).max(1));
        }
    }

    /// Lets a line run on from `first` as a rope would: down, along whatever
    /// it lies on, and freely again where that falls away, each stretch as long
    /// as it was.
    fn running(&self, line: &mut [Knot], first: usize, clear: f32) {
        let unit = self.skull.unit;
        let steps: Vec<f32> = line
            .windows(2)
            .map(|pair| (pair[1].at - pair[0].at).length())
            .collect();
        // Off the shoulder's ridge to the front or to the back, whichever side
        // of the neck the hair already hangs on.
        let side = if line[first].at.z < self.skull.middle.z {
            Vec3::NEG_Z
        } else {
            Vec3::Z
        };
        let begun = first.saturating_sub(1).max(1);
        let mut way = (line[begun].at - line[begun - 1].at).normalize_or(Vec3::NEG_Y);
        for i in begun + 1..line.len() {
            let from = line[i - 1].at;
            let step = steps[i - 1];
            way = (way * 0.65 + Vec3::NEG_Y * 0.35).normalize_or(Vec3::NEG_Y);
            for _ in 0..4 {
                let Some((off, out)) = self.skull.off_skin(from + way * step) else {
                    break;
                };
                if off >= clear {
                    break;
                }
                // Along the slope it met, not into it.
                let ridge = side * 0.5 * smooth(0.35, 0.8, out.y);
                let turned = way * step + out * (clear - off) + ridge * step;
                way = turned.normalize_or(way);
            }
            // It never climbs.
            way.y = way.y.min(-0.02);
            way = way.normalize_or(Vec3::NEG_Y);
            line[i].at = from + way * step;
        }
        // Evened out from a little higher up, so that it comes over a collar in
        // one sweep; what that lays within goes straight out again.
        let above = begun.saturating_sub(9).max(2);
        for _ in 0..5 {
            for _ in 0..4 {
                Self::even(line, above);
            }
            for knot in &mut line[above..] {
                if let Some((off, out)) = self.skull.off_skin(knot.at)
                    && off < clear
                {
                    knot.at += out * (clear - off).min(0.3 * unit);
                }
            }
        }
        Self::even(line, above);
    }

    /// Evens a line out from one of its places on.
    fn even(line: &mut [Knot], first: usize) {
        for i in first..line.len() - 1 {
            line[i].at = line[i].at * 0.5 + (line[i - 1].at + line[i + 1].at) * 0.25;
        }
    }

    /// Keeps a lock clear of the skin by most of its own thickness.
    fn cleared(&self, knots: &mut [Knot]) {
        let unit = self.skull.unit;
        let last = knots.len() - 1;
        let mut moved = Vec3::ZERO;
        for (i, knot) in knots.iter_mut().enumerate().skip(1) {
            let old = knot.at;
            let share = i as f32 / last as f32;
            knot.at += moved;
            if share > 0.2 {
                let clear = (0.016 * unit + 0.22 * knot.half) * smooth(0.2, 0.45, share);
                for _ in 0..3 {
                    match self.skull.off_skin(knot.at) {
                        Some((off, out)) if off < clear => {
                            // Over an ear straight away from the head: its own
                            // folds face every way.
                            let away = knot.at - self.skull.middle;
                            let away = Vec3::new(away.x, 0.0, away.z).normalize_or(out);
                            let beside = !self.beard
                                && knot.at.y > self.skull.chin
                                && knot.at.y < self.skull.middle.y
                                && out.dot(away) > 0.1;
                            let way = if beside { away } else { out };
                            knot.at += way * (clear - off);
                        }
                        _ => break,
                    }
                }
            }
            // Later knots keep some of an earlier push, so that a lock bends
            // round a shoulder rather than kinks at it.
            moved = (knot.at - old) * 0.6;
        }
        // One round of evening out what the skin pushed.
        let old: Vec<Vec3> = knots.iter().map(|knot| knot.at).collect();
        for i in 2..last {
            knots[i].at = old[i] * 0.6 + (old[i - 1] + old[i + 1]) * 0.2;
        }
        // Which must not have laid it back into a round shoulder.
        for knot in knots.iter_mut().skip(2) {
            if knot.at.y < self.skull.chin {
                for _ in 0..2 {
                    match self.skull.off_skin(knot.at) {
                        Some((off, out)) if off < 0.02 * unit => {
                            knot.at += out * (0.02 * unit - off);
                        }
                        _ => break,
                    }
                }
            }
        }
    }

    /// `count` + 1 places evenly along a lock, on a smooth curve through its
    /// knots.
    fn finer(knots: &[Knot], count: usize) -> Vec<Knot> {
        let last = knots.len() - 1;
        let mut far = vec![0.0f32; knots.len()];
        for i in 1..knots.len() {
            far[i] = far[i - 1] + (knots[i].at - knots[i - 1].at).length();
        }
        let mut at = 1;
        (0..=count)
            .map(|step| {
                let want = far[last] * step as f32 / count as f32;
                while at < last && far[at] < want {
                    at += 1;
                }
                let t =
                    ((want - far[at - 1]) / (far[at] - far[at - 1]).max(1.0e-9)).clamp(0.0, 1.0);
                let point = |i: usize| knots[i.min(last)].at;
                let (a, b, c, d) = (
                    point(at.saturating_sub(2)),
                    point(at - 1),
                    point(at),
                    point(at + 1),
                );
                let curve = (b * 2.0
                    + (c - a) * t
                    + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t
                    + (b * 3.0 - a - c * 3.0 + d) * t * t * t)
                    * 0.5;
                Knot::new(
                    curve,
                    knots[at - 1].half + (knots[at].half - knots[at - 1].half) * t,
                )
            })
            .collect()
    }

    /// A lock wound round its own run, as a curl is: it swings from side to
    /// side along the head and stands off and on it a little, its outer face
    /// always outward.
    fn curled(&self, knots: &[Knot], curl: [f32; 2], start: f32, flip: f32) -> Vec<Knot> {
        /// Knots a turn.
        const TURN: f32 = 5.0;
        let turns = curl[1] * self.bend.long.max(0.4);
        let count = ((turns * TURN / self.coarse).ceil() as usize).clamp(6, 26);
        let mut line = Self::finer(knots, count);
        let radius = curl[0] * self.skull.unit * self.bend.full.sqrt();
        let axis: Vec<Vec3> = line.iter().map(|knot| knot.at).collect();
        for (i, knot) in line.iter_mut().enumerate() {
            let run =
                (axis[(i + 1).min(count)] - axis[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Y);
            let along = i as f32 / count as f32;
            let turn = (start + 360.0 * turns * along).to_radians() * flip;
            let outward = (axis[i] - self.skull.middle).normalize_or(Vec3::Y);
            let lies =
                (outward - run * outward.dot(run)).normalize_or(run.any_orthonormal_vector());
            let across = run.cross(lies);
            let grown = smooth(0.0, 0.25, along);
            knot.at += (across * turn.det_cos() + lies * turn.det_sin() * 0.6) * radius * grown;
            // What stands out is nearer and lighter, what turns in is dark.
            knot.half *= 1.0 + 0.16 * turn.det_sin() * grown;
            knot.light = 0.86 + 0.26 * turn.det_sin();
        }
        line
    }

    /// A lock plaited: lumps, each darker where the next one passes over it.
    fn plaited(&self, knots: &[Knot], lump: f32) -> Vec<Knot> {
        let run: f32 = knots
            .windows(2)
            .map(|pair| (pair[1].at - pair[0].at).length())
            .sum();
        let lumps = ((run / (lump * self.coarse * self.skull.unit)).round() as usize)
            .clamp(3, (30.0 / self.coarse) as usize);
        let mut line = Self::finer(knots, lumps * 2);
        let last = line.len() - 1;
        for (i, knot) in line.iter_mut().enumerate().take(last) {
            let thick = i % 2 == 1;
            knot.half *= if thick { 1.06 } else { 0.84 };
            knot.light = if thick { 1.12 } else { 0.50 };
        }
        line
    }

    /// Grows a part of the cut that the sliders leave as drawn but for its
    /// volume: hair pulled tight, or a knot.
    pub fn still(&mut self, part: impl FnOnce(&mut Self)) {
        let bend = self.bend;
        self.bend = Bend {
            long: 1.0,
            hang: 0.0,
            ..bend
        };
        part(self);
        self.bend = bend;
    }

    /// Grows a part that a longer cut leaves as short as it is drawn: the top's
    /// own layer.
    pub fn no_longer(&mut self, part: impl FnOnce(&mut Self)) {
        let long = self.bend.long;
        self.bend.long = long.min(1.25);
        part(self);
        self.bend.long = long;
    }

    /// One drawn tuft as two finer ones that leave it one after another.
    pub fn tuft(&mut self, points: &[Point], lay: Lay) {
        let parts: &[(f32, f32, f32)] = match self.tier {
            Tier::Near if self.bend.many * 1.5 / self.coarse < 1.15 => &[(0.0, 0.0, 0.95)],
            Tier::Near if self.bend.many / self.coarse > 1.2 => {
                &[(0.0, 0.0, 1.10), (1.0, 0.10, 0.90), (-1.0, 0.16, 0.90)]
            }
            Tier::Near => &[(0.35, 0.0, 1.10), (-0.95, 0.14, 0.94)],
            Tier::Far => &[(0.0, 0.0, 1.1)],
        };
        let last = points.len() - 1;
        for &(aside, late, wide) in parts {
            let own: Vec<Point> = points
                .iter()
                .enumerate()
                .map(|(i, point)| {
                    let mut point = *point;
                    let across = point.half * aside * 62.0 * (0.4 + 0.6 * i as f32 / last as f32);
                    point.at[0] += if i == last { aside * 5.0 } else { across }
                        / dir(0.0, point.at[1]).z.max(0.3);
                    point.at[2] -= 0.010 * aside.abs();
                    if i == last {
                        point.at[1] += (points[last].at[1] - points[last - 1].at[1]) * late;
                    }
                    point.half *= if i == last { 1.0 } else { wide };
                    point
                })
                .collect();
            self.one(
                &own,
                Lay {
                    tone: lay.tone - 0.14 * aside.abs() - 0.06 * aside,
                    roll: lay.roll + 14.0 * aside,
                    ..lay
                },
            );
        }
    }

    /// Whether this is the copy for far away.
    pub fn far(&self) -> bool {
        self.tier == Tier::Far
    }

    /// Mirrored on both sides.
    pub fn pair(&mut self, points: &[Point], lay: Lay) {
        self.lay(points, lay, 1.0);
        self.lay(points, lay, -1.0);
    }

    /// On the cut's own side only.
    pub fn one(&mut self, points: &[Point], lay: Lay) {
        self.lay(points, lay, self.side);
    }

    fn lay(&mut self, points: &[Point], lay: Lay, flip: f32) {
        let mirrored: Vec<Point>;
        let points = if flip < 0.0 {
            mirrored = points
                .iter()
                .map(|point| Point {
                    at: [-point.at[0], point.at[1], point.at[2]],
                    ..*point
                })
                .collect();
            &mirrored
        } else {
            points
        };
        let mut knots = self.knots(points, lay);
        if self.tier == Tier::Near && lay.curl[1] > 0.0 {
            let start = self.draw() * 360.0;
            knots = self.curled(&knots, lay.curl, start, flip);
        } else if lay.curl[1] > 0.0 {
            let radius = lay.curl[0] * self.skull.unit * 0.8;
            knots.iter_mut().for_each(|knot| knot.half += radius);
        } else if self.tier == Tier::Near && lay.plait > 0.0 {
            knots = self.plaited(&knots, lay.plait);
        }
        if lay.broad {
            for knot in &mut knots {
                knot.up = Some(Vec3::X * flip);
            }
        }
        if lay.away {
            let middle = knots.iter().map(|knot| knot.at).sum::<Vec3>() / knots.len() as f32;
            let out = (middle - self.skull.middle).normalize_or(Vec3::Y);
            for knot in &mut knots {
                let own = (knot.at - middle).normalize_or(out);
                knot.up = Some((own + out * 0.8).normalize_or(out));
            }
        }
        self.sweep(
            &knots,
            Lay {
                roll: lay.roll * flip,
                twist: lay.twist * flip,
                ..lay
            },
        );
    }

    /// `count` locks spread evenly through the drawn ones, with a beat in their
    /// width and length so that no two neighbours are alike.
    pub fn rows(
        &mut self,
        count: usize,
        keys: &[&[Point]],
        beat: &[[f32; 2]],
        both: bool,
        lay: Lay,
    ) {
        // Drawn as broad locks and grown as finer ones between them, each the
        // narrower for it; fewer and broader again in a coarser copy.
        const FINER: f32 = 1.75;
        let finer = match (lay.rope, count > 2) {
            (true, _) => 1.0,
            (_, true) => FINER,
            _ => 1.5,
        };
        let coarser = match self.tier {
            Tier::Near => self.coarse,
            Tier::Far => 1.4 * self.coarse,
        };
        let drawn = count as f32 * finer / coarser;
        let count = ((drawn * self.bend.many).round() as usize).max(2);
        let broad = coarser.det_powf(0.75) * if lay.rope { 1.0 } else { 0.70 };
        // Fewer locks are finer ones too, and more of them no wider together.
        let slim = broad
            * if self.bend.many < 1.0 {
                0.55 + 0.45 * self.bend.many
            } else {
                (drawn / count as f32).sqrt().min(1.0)
            };
        // Even on the head, however unevenly the drawn ones lie.
        let spans: Vec<f32> = keys
            .windows(2)
            .map(|pair| {
                let inner = 1..pair[0].len() - 1;
                let apart =
                    |at: usize| (self.put(&pair[0][at]).1 - self.put(&pair[1][at]).1).length();
                inner.clone().map(apart).sum::<f32>() / inner.len() as f32
            })
            .collect();
        let all: f32 = spans.iter().sum();
        for i in 0..count {
            let mut along = i as f32 / (count - 1).max(1) as f32 * all;
            let mut key = 0;
            while key + 1 < spans.len() && along > spans[key] {
                along -= spans[key];
                key += 1;
            }
            let t = (along / spans[key].max(1.0e-9)).min(1.0);
            let (a, b) = (keys[key], keys[key + 1]);
            let [width, long] = beat[i % beat.len()];
            let mix = |a: f32, b: f32| a + (b - a) * t;
            let mut points: Vec<Point> = a
                .iter()
                .zip(b)
                .map(|(p, q)| Point {
                    at: std::array::from_fn(|axis| mix(p.at[axis], q.at[axis])),
                    half: mix(p.half, q.half) * width * slim,
                    on: p.on,
                })
                .collect();
            let last = points.len() - 1;
            let before = points[last - 1];
            if points[last].on == before.on {
                for axis in 0..3 {
                    points[last].at[axis] =
                        before.at[axis] + (points[last].at[axis] - before.at[axis]) * long;
                }
            }
            // Every other lock lies a hair higher, so that no two share a place.
            for point in &mut points[1..last] {
                point.at[2] += 0.007 * (i % 2) as f32 * f32::from(point.on == On::Scalp);
            }
            let lay = Lay {
                tone: lay.tone + [0.0, -0.22, 0.16, -0.10, 0.08][i % 5],
                roll: lay.roll + [0.0, 5.0, -4.0][i % 3],
                ..lay
            };
            if both {
                self.pair(&points, lay);
            } else {
                self.one(&points, lay);
            }
        }
    }

    /// What holds a place in the hair: the head, and lower down more and more
    /// the skin it hangs before.
    fn held(&self, at: Vec3) -> VertexSkin {
        let [from, to] = self.shoulders;
        let free = 1.0 - smooth(to, from.max(to + 0.05 * self.skull.unit), at.y);
        let mut held = vec![(HEAD, 1.0 - free)];
        if free > 0.0 {
            match self.skull.held(at, self.skin) {
                Some(skin) => held.extend(
                    skin.iter()
                        .map(|influence| (influence.joint, influence.weight * free)),
                ),
                None => held.extend([(NECK, free * 0.4), (GIRDLE, free * 0.6)]),
            }
        }
        weighted(&held)
    }

    pub fn push(
        &mut self,
        at: Vec3,
        normal: Vec3,
        colour: Vec3,
        uv: Vec2,
        held: VertexSkin,
    ) -> u32 {
        self.mesh.normals.push(normal);
        self.mesh
            .colours
            .push(srgb(colour.clamp(Vec3::ZERO, Vec3::ONE)));
        self.mesh.uvs.push(uv);
        self.mesh.skin.push(held);
        self.mesh.positions.push(at);
        self.mesh.positions.len() as u32 - 1
    }

    /// The colour a share of the way along hair of one tone.
    pub fn colour(&self, along: f32, tone: f32) -> Vec3 {
        let own = self
            .roots
            .lerp(self.tips, along * along * (3.0 - 2.0 * along));
        (own * (0.50 + 0.72 * tone) + Vec3::new(0.0035, 0.0026, 0.0020) * tone) * LIFT
    }

    /// Sweeps a lock's section along its knots.
    fn sweep(&mut self, knots: &[Knot], lay: Lay) {
        const RISE: [(f32, f32, f32, f32); 5] = [
            // Across, how high, how far the shading leans out, how light.
            (-1.0, -0.15, 1.7, 0.42),
            (-0.50, 0.84, 0.34, 1.06),
            (0.0, 0.82, 0.0, 0.74),
            (0.50, 0.84, 0.34, 1.06),
            (1.0, -0.15, 1.7, 0.42),
        ];
        const PLAIN: [(f32, f32, f32, f32); 3] = [
            (-1.0, -0.15, 1.4, 0.48),
            (0.0, 0.95, 0.0, 1.0),
            (1.0, -0.15, 1.4, 0.48),
        ];
        /// All the way round, for a rope: its light side winds with it.
        const ROUND: [(f32, f32, f32, f32); 5] = [
            (0.0, 1.0, 0.0, 1.12),
            (1.0, 0.0, 1.0, 0.80),
            (0.0, -1.0, 0.0, 0.62),
            (-1.0, 0.0, 1.0, 0.92),
            (0.0, 1.0, 0.0, 1.12),
        ];
        let rope = lay.rope && self.tier == Tier::Near;
        let section: &[(f32, f32, f32, f32)] = if rope {
            &ROUND
        } else if self.tier == Tier::Far || lay.fine || self.coarse > 1.3 {
            &PLAIN
        } else {
            &RISE
        };
        let last = knots.len() - 1;
        let middle = self.skull.middle;
        let lane = (self.draw() * 4.0) as u32;
        let (from, to) = crate::hair::StrandMask::lane_span(lane);
        let mut up = Vec3::Y;
        let mut before: Option<u32> = None;
        let rooted = self
            .beard
            .then(|| self.skull.held(knots[0].at, self.skin))
            .flatten();
        for (i, knot) in knots.iter().enumerate() {
            let along = i as f32 / last as f32;
            let run = (knots[(i + 1).min(last)].at - knots[i.saturating_sub(1)].at)
                .normalize_or(Vec3::NEG_Y);
            let axis = Vec3::new(0.0, middle.y.min(knot.at.y), middle.z);
            let out = knot.at - axis;
            let outward = out.normalize_or(Vec3::Y);
            // Away from the head, or where the lock itself runs that way, on as
            // it was.
            let away = outward - run * outward.dot(run);
            let on = up - run * up.dot(run);
            up = if let Some(up) = knot.up {
                (up - run * up.dot(run)).normalize_or(up)
            } else if i == 0 {
                // A lock standing straight off the head shows its broad side to
                // the side.
                let side = Vec3::X * if knot.at.x < 0.0 { -1.0 } else { 1.0 };
                if away.length() > 0.25 {
                    away.normalize()
                } else {
                    (side - run * side.dot(run)).normalize_or(Vec3::Z)
                }
            } else {
                let sure = smooth(0.15, 0.5, away.length());
                (away.normalize_or_zero() * sure + on.normalize_or_zero() * (1.0 - sure))
                    .normalize_or(up)
            };
            let turn = (lay.roll + lay.twist * i as f32).to_radians();
            let n = Rot::axis_angle(run, turn) * up;
            let b = run.cross(n);
            let root = 1.0 - lay.root * (1.0 - smooth(0.0, 0.30, along));
            // A lock comes out of the others flat, not as a cut end.
            let stands = 0.12 + 0.88 * smooth(0.0, 0.22, along);
            let held = rooted.unwrap_or_else(|| self.held(knot.at));
            let colour = self.colour(along, lay.tone) * (root * knot.light);
            let v = 0.02 + 0.55 * along;
            let first = self.mesh.positions.len() as u32;
            if i == last && lay.blunt == 0.0 {
                self.push(knot.at, n, colour, Vec2::new((from + to) * 0.5, v), held);
                let tip = first;
                if let Some(before) = before {
                    for strip in 0..section.len() as u32 - 1 {
                        self.mesh
                            .faces
                            .push(vec![before + strip, tip, before + strip + 1]);
                    }
                }
                break;
            }
            for &(across, high, lean, light) in section {
                let (half, past) = if i == last {
                    // A cut end, a little rounded.
                    let half = knots[last - 1].half * lay.blunt;
                    (half, run * half * 0.35 * (1.0 - across * across))
                } else {
                    (knot.half, Vec3::ZERO)
                };
                let at =
                    knot.at + past + b * (across * half) + n * (high * lay.flat * half * stands);
                let normal = if rope {
                    (b * across + n * high).normalize_or(n)
                } else {
                    let own = (n + b * (lean * across.signum() * f32::from(across != 0.0)))
                        .normalize_or(n);
                    // Leaning on the head's own roundness makes one body of
                    // many locks.
                    (own * 0.80 + outward * 0.20).normalize_or(n)
                };
                let u = from + (to - from) * (0.5 + across * 0.38);
                self.push(at, normal, colour * light, Vec2::new(u, v), held);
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

    /// The close mass the locks lie on: from the hairline up, `off` over the
    /// skin round the sides and on top.
    pub fn base(&mut self, off: [f32; 2], tone: f32) {
        self.mass(tone, |kit, turn, high| {
            let aside = turn.min(360.0 - turn);
            // The painted scalp alone is the edge; the mass rises out of it.
            let temple = smooth(30.0, 60.0, aside) * (1.0 - smooth(95.0, 120.0, aside));
            let line = kit.skull.hairline(turn) + 5.0 + 9.0 * temple;
            let up = line + (90.0 - line) * high.det_powf(1.15);
            let off = off[0] + (off[1] - off[0]) * smooth(24.0, 52.0, up);
            [
                up,
                -0.012 + (off * kit.bend.full + 0.012) * smooth(0.0, 0.36, high),
            ]
        });
    }

    /// The same under a top alone, from `from` degrees up.
    pub fn base_over(&mut self, off: [f32; 2], tone: f32, from: f32) {
        self.mass(tone, |kit, turn, high| {
            let front = kit.skull.hairline(turn) + 6.0;
            let line = front.max(from);
            let up = line + (90.0 - line) * high;
            [
                up,
                -0.012 + (off[1] * kit.bend.full + 0.012) * smooth(0.0, 0.22, high),
            ]
        });
    }

    /// How much of its height a cloud has so many degrees up: piled on top when
    /// hair stands, wide and low when it hangs.
    pub fn piled(&self, up: f32) -> f32 {
        let top = smooth(10.0, 80.0, up);
        1.0 + self.bend.hang * (0.30 - 0.80 * top)
    }

    /// A soft lump: a low dome on a place, facing `out`.
    pub fn puff(&mut self, at: Vec3, out: Vec3, size: f32, tone: f32, held: VertexSkin) {
        let sides = if self.tier == Tier::Near { 6 } else { 5 };
        let size = size * self.skull.unit;
        let side = out.any_orthonormal_vector();
        let other = out.cross(side);
        let (from, to) = crate::hair::StrandMask::lane_span(0);
        let uv = Vec2::new((from + to) * 0.5, EVEN);
        let start = self.draw() * 360.0;
        let body = (at - self.skull.middle).normalize_or(out);
        let light = self.colour(0.7, tone);
        let top = self.push(at + out * size * 0.34, out, light * 1.05, uv, held);
        let near = self.tier == Tier::Near;
        let rings: &[(f32, f32, f32, f32)] = if near {
            &[(0.62, 0.20, 0.42, 0.90), (1.05, -0.16, 0.85, 0.68)]
        } else {
            &[(1.0, -0.16, 0.8, 0.58)]
        };
        for (ring, &(wide, high, lean, shade)) in rings.iter().enumerate() {
            for step in 0..sides {
                let turn =
                    (start + 360.0 * (step as f32 + 0.5 * ring as f32) / sides as f32).to_radians();
                let way = side * turn.det_cos() + other * turn.det_sin();
                let normal =
                    ((out + way * lean).normalize_or(out) * 0.6 + body * 0.4).normalize_or(out);
                self.push(
                    at + way * wide * size + out * high * size,
                    normal,
                    light * shade,
                    uv,
                    held,
                );
            }
        }
        let first = top + 1;
        for step in 0..sides {
            let next = (step + 1) % sides;
            self.mesh.faces.push(vec![top, first + step, first + next]);
            if near {
                let low = first + sides;
                self.mesh
                    .faces
                    .push(vec![first + step, low + step, first + next]);
                self.mesh
                    .faces
                    .push(vec![first + next, low + step, low + next]);
            }
        }
    }

    /// What holds hair at a place, for one that is grown by hand.
    pub fn hold(&self, at: Vec3) -> VertexSkin {
        self.held(at)
    }

    /// A thin wall down the middle of the head between two heights, for a
    /// crest to stand round: `line` answers the direction and the height over
    /// the skin for a share of the way back.
    pub fn wall(&mut self, tone: f32, line: impl Fn(f32) -> (Vec3, f32)) {
        let steps = if self.tier == Tier::Near { 14u32 } else { 7 };
        let (from, to) = crate::hair::StrandMask::lane_span(1);
        let uv = Vec2::new((from + to) * 0.5, EVEN);
        for side in [1.0f32, -1.0] {
            let first = self.mesh.positions.len() as u32;
            for step in 0..=steps {
                let (d, tall) = line(step as f32 / steps as f32);
                for (off, aside, shade) in [(-0.01, 0.095, 0.55), (tall, 0.012, 0.9)] {
                    let at = self
                        .skull
                        .scalp(d, off * if off > 0.0 { self.bend.full } else { 1.0 });
                    let at = self.clear.under(self.skull, at, 0.0)
                        + Vec3::X * side * aside * self.skull.unit;
                    let normal = (Vec3::X * side + d * 0.5).normalize_or(Vec3::X);
                    let colour = self.colour(0.3, tone) * shade;
                    let held = self.held(at);
                    self.push(at, normal, colour, uv, held);
                }
            }
            for step in 0..steps {
                let a = first + step * 2;
                self.mesh.faces.push(vec![a, a + 1, a + 2]);
                self.mesh.faces.push(vec![a + 1, a + 3, a + 2]);
            }
        }
    }

    /// Rings of points from the hairline to the crown; `place` answers degrees
    /// up and the height over the skin for a direction round and a share of the
    /// way up.
    fn mass(&mut self, tone: f32, place: impl Fn(&Self, f32, f32) -> [f32; 2]) {
        let (round, rows) = match self.tier {
            Tier::Near => (20usize, 6usize),
            Tier::Far => (10, 3),
        };
        let skull = self.skull;
        let first = self.mesh.positions.len() as u32;
        let (from, to) = crate::hair::StrandMask::lane_span(1);
        let uv = Vec2::new((from + to) * 0.5, EVEN);
        let colour = self.colour(0.0, tone);
        for row in 0..rows {
            let high = row as f32 / rows as f32;
            for step in 0..round {
                let turn = step as f32 / round as f32 * 360.0;
                let [up, lift] = place(self, turn, high);
                let at = self
                    .clear
                    .under(skull, skull.scalp(dir(turn, up), lift), 0.012);
                let normal = (at - skull.middle).normalize_or(Vec3::Y);
                let held = self.held(at);
                self.push(at, normal, colour, uv, held);
            }
        }
        let [_, lift] = place(self, 0.0, 1.0);
        let top = skull.scalp(Vec3::Y, lift);
        let held = self.held(top);
        let crown = self.push(top, Vec3::Y, colour, uv, held);
        let (round, rows) = (round as u32, rows as u32);
        for row in 0..rows {
            for step in 0..round {
                let next = (step + 1) % round;
                let (a, b) = (first + row * round + step, first + row * round + next);
                if row + 1 == rows {
                    self.mesh.faces.push(vec![a, b, crown]);
                } else {
                    self.mesh.faces.push(vec![a, b, b + round]);
                    self.mesh.faces.push(vec![a, b + round, a + round]);
                }
            }
        }
    }

    /// A sheet hanging inside long hair, so that no gap in it shows the neck
    /// from behind or daylight from before: from one direction round to another,
    /// and down to a level, or to what it meets on the way.
    pub fn curtain(&mut self, turns: [f32; 2], down: f32, off: f32, tone: f32) {
        let (columns, rows) = match self.tier {
            Tier::Near => (9usize, 4usize),
            Tier::Far => (5, 2),
        };
        let skull = self.skull;
        let top = 0.55;
        let down = top + (down - top) * self.bend.long.min(1.6);
        let first = self.mesh.positions.len() as u32;
        let (from, to) = crate::hair::StrandMask::lane_span(2);
        let uv = Vec2::new((from + to) * 0.5, EVEN);
        // Column by column down over whatever is in the way, as a lock goes.
        let mut sheet: Vec<Vec<Knot>> = Vec::with_capacity(columns);
        for column in 0..columns {
            let turn = turns[0] + (turns[1] - turns[0]) * column as f32 / (columns - 1) as f32;
            let round = dir(turn, 0.0);
            let out = off * self.bend.full * skull.unit;
            let mut line: Vec<Knot> = (0..=(rows - 1) * 4)
                .map(|step| {
                    let low = step as f32 / ((rows - 1) * 4) as f32;
                    let at = Vec3::new(
                        round.x * (skull.breadth * (1.0 - 0.14 * low) + out),
                        skull.level(top + (down - top) * low),
                        skull.middle.z + round.z * (skull.depth + out),
                    );
                    Knot::new(at, 0.0)
                })
                .collect();
            let near = 0.03 * skull.unit;
            let meets = |knot: &Knot| {
                knot.at.y < skull.level(0.45)
                    && matches!(skull.off_skin(knot.at), Some((off, _)) if off < near)
            };
            if let Some(first) = line.iter().position(meets) {
                Self::ended(&mut line, first.max(2) - 1);
            }
            sheet.push(line.into_iter().step_by(4).collect());
        }
        for row in 0..rows {
            let low = row as f32 / (rows - 1) as f32;
            for (column, line) in sheet.iter().enumerate() {
                let turn = turns[0] + (turns[1] - turns[0]) * column as f32 / (columns - 1) as f32;
                let mut at = line[row].at;
                if let Some((away, way)) = skull.off_skin(at) {
                    at += way * (0.02 * skull.unit - away).max(0.0);
                }
                let colour = self.colour(low, tone);
                let held = self.held(at);
                self.push(at, dir(turn, 0.0), colour, uv, held);
            }
        }
        let columns = columns as u32;
        for row in 0..rows as u32 - 1 {
            for column in 0..columns - 1 {
                let a = first + row * columns + column;
                self.mesh.faces.push(vec![a, a + columns, a + columns + 1]);
                self.mesh.faces.push(vec![a, a + columns + 1, a + 1]);
            }
        }
    }
}

/// The four strongest of a list of holds, one entry a joint, summing to one.
fn weighted(held: &[(u16, f32)]) -> VertexSkin {
    let mut own: Vec<(u16, f32)> = Vec::with_capacity(held.len());
    for &(joint, weight) in held.iter().filter(|(_, weight)| *weight > 0.0) {
        match own.iter_mut().find(|(other, _)| *other == joint) {
            Some((_, sum)) => *sum += weight,
            None => own.push((joint, weight)),
        }
    }
    own.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    own.truncate(crate::rig::skin::MAX_INFLUENCES);
    let sum: f32 = own.iter().map(|(_, weight)| weight).sum();
    let mut skin = VertexSkin::default();
    for (slot, (joint, weight)) in skin.iter_mut().zip(own) {
        *slot = Influence {
            joint,
            weight: weight / sum,
        };
    }
    skin
}
