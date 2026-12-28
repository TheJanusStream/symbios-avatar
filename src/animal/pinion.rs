//! **A wing that folds**, for any body: a bird's, and as well a griffin's or a
//! winged horse's.
//!
//! It is laid out closed, because closed is where a wing has to fit something.
//! The flank it lies on is looked at from the side and a little from above, and
//! over what is seen there a smooth shell is spread that runs on past the rump
//! toward the tail ([`Shell`]). On that shell the wing is a flat drawing: the
//! arm folded to a Z, the flight feathers lying back from it one over the other,
//! the coverts in rows over their roots. Each feather is laid on the shell a
//! hair higher than the one it covers, so none passes through another or into
//! the body, whatever the body is.
//!
//! Every flight feather has a joint at its root, and what it carries is one
//! turn: from how it lies closed to where it stands in the open wing. The arm's
//! joints have the same, so opening is one number, and so is every beat between.
//! A covert goes with the feather it covers.

use glam::{Mat3, Quat, Vec2, Vec3};

use crate::det::{self, DetMath};
use crate::rig::{Rig, Role};
use crate::wing::Drive;

/// How many flight feathers there are on the hand and the finger, on the
/// forearm, and by the elbow and on the upper arm.
pub(super) const HAND: usize = 10;
pub(super) const FORE: usize = 10;
pub(super) const INNER: usize = 4;
/// All of them, and two joints more: the thumb's, and the one that carries the
/// feathers over the shoulder.
pub(super) const QUILLS: usize = HAND + FORE + INNER + 2;
const THUMB: usize = QUILLS - 2;
const CAPE: usize = QUILLS - 1;

/// A wing's measures, in the lengths its body is measured in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Build {
    /// The way the trunk runs forward, and the way out of its back.
    pub along: Vec3,
    pub up: Vec3,
    /// Where on the skin the shoulder is.
    pub shoulder: Vec3,
    /// How far up from straight back the closed upper arm runs, and how far down
    /// from straight ahead the forearm comes forward again, in radians.
    pub folds: [f32; 2],
    /// How long upper arm, forearm, hand and finger are.
    pub bones: [f32; 4],
    /// How far the closed wing leans in over the back, in radians.
    pub lean: f32,
    /// The longest feather of the hand, and those of the forearm.
    pub quills: [f32; 2],
    /// From nought, the round wing of an owl or a hen, to one, a falcon's.
    pub pointed: f32,
    /// How far the tips stand apart in the open wing, like fingers.
    pub fingers: f32,
    /// How broad the feathers are.
    pub broad: f32,
    /// How far up over the tail the closed tips are carried, in radians.
    pub rise: f32,
    /// Whether it is no wing to fold but a penguin's: a stiff paddle, straight from
    /// the shoulder to its tip and without a feather that stands off.
    pub paddle: bool,
    /// How large the bird is that the thicknesses are meant for: a trunk's length.
    pub unit: f32,
}

/// What a feather is, and so what it is painted as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A flight feather of the hand, from the outermost in.
    Hand,
    /// One of the forearm, from the wrist in.
    Fore,
    /// One by the elbow or on the upper arm: they lie on top.
    Inner,
    /// The thumb's.
    Thumb,
    /// The large coverts of the forearm, and of the hand.
    Greater,
    HandCovert,
    /// The rows before them, smaller each.
    Median,
    Lesser,
    /// Those over the shoulder.
    Scapular,
    /// The breast's own at its side, which lie over the bend of the closed wing.
    Side,
    /// The lining under the open wing.
    Lining,
    /// The tail's own, from the middle out.
    Tail,
    /// Those over its roots and under them.
    TailCovert,
    /// One of a crest or a train.
    Plume,
}

/// One feather as it lies closed.
#[derive(Clone, Debug)]
pub(super) struct Card {
    pub kind: Kind,
    /// Which of its kind it is.
    pub index: usize,
    /// How far along it each row lies, with the row's two edges and its shaft
    /// between them.
    pub rows: Vec<(f32, [Vec3; 3])>,
    /// Which way its upper side faces.
    pub out: Vec3,
    /// What holds it: a quill by its place in the list, or the body.
    pub quill: Option<usize>,
    /// Whether it is seen from below as well.
    pub both: bool,
}

/// The smooth surface a closed wing lies on.
struct Shell {
    from: Vec3,
    /// The ways back, up along the wing, and out of it.
    back: Vec3,
    rise: Vec3,
    out: Vec3,
    cell: f32,
    high: Vec<f32>,
    /// How high the body itself lies, as far as there is one.
    skin: Vec<f32>,
    /// The same, however far under the shell it is.
    bare: Vec<f32>,
    /// How far down the body is seen in each column, in cells.
    low: Vec<f32>,
}

const ACROSS: usize = 128;
const DOWN: usize = 56;
/// Where the shoulder lies in that grid.
const ORIGIN: [f32; 2] = [26.0, 30.0];

impl Shell {
    /// Over the triangles of the left flank.
    fn over(build: &Build, flank: impl Iterator<Item = [Vec3; 3]>, clear: f32) -> Self {
        let (sin, cos) = det::sin_cos(build.lean);
        let mut own = Self {
            from: Vec3::new(0.0, build.shoulder.y, build.shoulder.z),
            back: -build.along,
            rise: build.up * cos - Vec3::X * sin,
            out: Vec3::X * cos + build.up * sin,
            cell: build.unit * 0.024,
            high: Vec::new(),
            skin: Vec::new(),
            bare: Vec::new(),
            low: Vec::new(),
        };
        let mut seen = vec![f32::MIN; ACROSS * DOWN];
        for corners in flank {
            let on = corners.map(|at| own.seen(at));
            let [a, b, c] = on.map(|at| Vec2::new(at.x, at.y));
            let whole = (b - a).perp_dot(c - a);
            if whole.abs() < 1e-9 {
                continue;
            }
            let (low, top) = (a.min(b).min(c), a.max(b).max(c));
            let cells = |at: f32, most: usize| (at.max(0.0) as usize).min(most);
            for y in cells(low.y.ceil(), DOWN)..cells(top.y.floor() + 1.0, DOWN) {
                for x in cells(low.x.ceil(), ACROSS)..cells(top.x.floor() + 1.0, ACROSS) {
                    let at = Vec2::new(x as f32, y as f32);
                    let second = (at - a).perp_dot(c - a) / whole;
                    let third = (b - a).perp_dot(at - a) / whole;
                    let first = 1.0 - second - third;
                    if first.min(second).min(third) < -1e-4 {
                        continue;
                    }
                    let high = on[0].z * first + on[1].z * second + on[2].z * third;
                    let slot = &mut seen[y * ACROSS + x];
                    *slot = slot.max(high);
                }
            }
        }
        // Where there is no body the wing comes in to the tail.
        let tip = build.shoulder.x.max(0.0) * -sin;
        let bare = (0.05 * build.unit + sin * tip) / cos;
        let least: Vec<Option<f32>> = seen
            .iter()
            .map(|&high| (high > f32::MIN).then_some(high + clear))
            .collect();
        let mut high: Vec<f32> = least.iter().map(|own| own.unwrap_or(bare)).collect();
        for turn in 0..90 {
            let old = high.clone();
            let at = |x: usize, y: usize| old[y.min(DOWN - 1) * ACROSS + x.min(ACROSS - 1)];
            for y in 0..DOWN {
                for x in 0..ACROSS {
                    let (l, u) = (x.max(1) - 1, y.max(1) - 1);
                    let even = (at(l, y) + at(x + 1, y) + at(x, u) + at(x, y + 1)) * 0.25;
                    let slot = &mut high[y * ACROSS + x];
                    *slot = match least[y * ACROSS + x] {
                        // The last turns only smooth: a shell held up at one
                        // cell and free beside it has an edge there.
                        Some(least) if turn < 80 => even.max(least),
                        Some(_) => even,
                        None => even + (bare - even) * 0.02,
                    };
                }
            }
        }
        own.skin = seen
            .iter()
            .zip(&high)
            .map(|(&skin, &shell)| skin.max(shell - 0.08 * build.unit).min(shell))
            .collect();
        own.low = (0..ACROSS)
            .map(|x| {
                let first = (0..DOWN).find(|&y| seen[y * ACROSS + x] > f32::MIN);
                first.unwrap_or(DOWN) as f32
            })
            .collect();
        own.bare = seen
            .iter()
            .zip(&own.skin)
            .map(|(&seen, &skin)| if seen > f32::MIN { seen } else { skin })
            .collect();
        own.high = high;
        own
    }

    /// A place in the grid's cells, and how far out it lies.
    fn seen(&self, at: Vec3) -> Vec3 {
        let off = at - self.from;
        Vec3::new(
            off.dot(self.back) / self.cell + ORIGIN[0],
            off.dot(self.rise) / self.cell + ORIGIN[1],
            off.dot(self.out),
        )
    }

    /// How far down the body is seen there, so far back.
    fn lowest(&self, back: f32) -> f32 {
        let x = (back / self.cell + ORIGIN[0]).clamp(0.0, ACROSS as f32 - 1.0);
        (self.low[x as usize] - ORIGIN[1]) * self.cell
    }

    /// The place on the shell so far back and up, `over` it.
    fn at(&self, on: Vec2, over: f32) -> Vec3 {
        self.sunk(on, over, 0.0, None, f32::MAX)
    }

    /// How far from the middle of the body a wing ends.
    fn least(&self, over: f32) -> f32 {
        self.cell * 0.4 + over.max(0.0)
    }

    /// Whether a place on it is on the wing's own side of the body's middle.
    fn holds(&self, on: Vec2, over: f32) -> bool {
        self.at(on, over).x > self.least(over)
    }

    /// The same, but for `much` of it let down into the skin, or to `onto` over it,
    /// and by `most` at the most.
    fn sunk(&self, on: Vec2, over: f32, much: f32, onto: Option<f32>, most: f32) -> Vec3 {
        let cells = on / self.cell + Vec2::from(ORIGIN);
        let cells = cells.clamp(
            Vec2::ZERO,
            Vec2::new(ACROSS as f32 - 1.01, DOWN as f32 - 1.01),
        );
        let (x, y) = (cells.x as usize, cells.y as usize);
        let share = cells - Vec2::new(x as f32, y as f32);
        let read = |of: &[f32]| {
            let own = |x: usize, y: usize| of[y * ACROSS + x];
            let near = own(x, y) * (1.0 - share.x) + own(x + 1, y) * share.x;
            let far = own(x, y + 1) * (1.0 - share.x) + own(x + 1, y + 1) * share.x;
            near + (far - near) * share.y
        };
        let mut high = read(&self.high) + over;
        if much > 0.0 {
            let to = match onto {
                Some(onto) => read(&self.bare) + onto,
                None => read(&self.skin) + 0.10 * over - 0.7 * self.cell,
            };
            high = mix(high, to, much).max(high - most);
        }
        let mut at = self.from + self.back * on.x + self.rise * on.y + self.out * high;
        // The wings do not pass through each other over the tail.
        let least = self.least(over);
        if at.x < least {
            at.x = least;
        }
        at
    }
}

/// One feather of the drawing.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    kind: Kind,
    index: usize,
    root: Vec2,
    /// Its way in the closed wing, from straight back, up counting up.
    lies: f32,
    long: f32,
    wide: f32,
    /// How far down in the stack it lies.
    rank: f32,
    /// How far it bows to the trailing side, in shares of its length.
    bow: f32,
    /// How much narrower it is toward its end, and how pointed.
    finger: f32,
    sharp: f32,
    quill: Option<usize>,
    /// How far the leading half is narrower than the trailing one.
    uneven: f32,
}

/// A closed wing.
pub(super) struct Pinion {
    build: Build,
    shell: Shell,
    /// Shoulder, elbow, wrist, the hand's end and the finger's.
    arm: [Vec2; 5],
    drawn: Vec<Drawn>,
    /// For every quill its bone, and the way it stands in the open wing: from
    /// straight out, forward counting up, and how far it is raised.
    quills: Vec<(usize, Vec2, f32, f32)>,
}

/// How the arm stands in the open wing, each bone from straight out.
const OPEN: [f32; 4] = [-0.30, 0.24, 0.02, -0.10];
/// How far the open wing is raised out of the trunk's own plane.
const RAISED: f32 = 0.10;
/// How steeply the feathers of the shoulder fall off to the open wing, in radians.
/// Provenance: **chosen by render**.
const FALLS: f32 = 0.38;
/// How far over the one below it a feather lies, in shares of the unit.
const LIFT: f32 = 0.0021;
/// How far a feather leans, in lifts: the half that lies on its neighbour is so
/// much higher than its shaft, and the half under the next one so much lower.
/// The lifts alone are too thin for that: a feather is drawn in a few straight
/// pieces, and where the flank is round one would come through the other.
/// Provenance: **chosen by render**.
const LEAN: f32 = 4.0;
/// How much higher than its root its tip lies, in lifts: it lies on the row
/// behind, and its root under the row before.
const PITCH: f32 = 5.0;

pub(super) fn mix(a: f32, b: f32, share: f32) -> f32 {
    a + (b - a) * share
}

impl Pinion {
    /// Lays a wing out on the left flank of a body.
    pub fn of(build: Build, flank: impl Iterator<Item = [Vec3; 3]>) -> Self {
        let shell = Shell::over(&build, flank, 0.022 * build.unit);
        let mut own = Self {
            build,
            shell,
            arm: [Vec2::ZERO; 5],
            drawn: Vec::new(),
            quills: Vec::new(),
        };
        own.fold();
        own
    }

    /// Carries the closed tips so much higher, in radians.
    pub fn raise(&mut self, by: f32) {
        self.build.rise += by;
        self.fold();
    }

    /// Draws the closed wing on the shell.
    fn fold(&mut self) {
        let Self { build, shell, .. } = &*self;
        let [upper, fore, hand, finger] = build.bones;
        let on = shell.seen(build.shoulder);
        let shoulder = (Vec2::new(on.x, on.y) - Vec2::from(ORIGIN)) * shell.cell;
        let lies = |angle: f32| {
            let (sin, cos) = det::sin_cos(angle);
            Vec2::new(cos, sin)
        };
        let [up, down] = build.folds;
        let elbow = shoulder + lies(up) * upper;
        let (over, on, out) = if build.paddle {
            (lies(up), lies(up - down), lies(up - down))
        } else {
            let (hand, finger) = (-0.10 + build.rise * 0.5, 0.02 + build.rise);
            (-lies(down), lies(hand), lies(finger))
        };
        let wrist = elbow + over * fore;
        let palm = wrist + on * hand;
        let tip = palm + out * finger;
        let paddle = build.paddle;
        self.arm = [shoulder, elbow, wrist, palm, tip];
        self.drawn.clear();
        self.quills.clear();
        if !paddle {
            self.draw();
        }
    }

    /// Where the closed arm's joints lie in the body: the blade over the
    /// shoulder, then the five.
    pub fn joints(&self) -> [Vec3; 6] {
        let deep = 0.010 * self.build.unit;
        let [s, e, w, p, t] = self.arm.map(|on| self.shell.at(on, deep));
        let blade = s + self.build.up * 0.08 * self.build.unit - Vec3::X * s.x * 0.5;
        [blade, s, e, w, p, t]
    }

    /// A paddle's place so far along it and across, from its leading edge at minus
    /// one to the other at one, and how far down its arm that is, a bone to one.
    pub fn paddle(&self, t: f32, across: f32, over: f32) -> (Vec3, f32) {
        let far: Vec<f32> = self
            .arm
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .collect();
        let whole: f32 = far.iter().sum();
        let mut left = t * whole;
        let mut bone = 0;
        while bone < 3 && left > far[bone] {
            left -= far[bone];
            bone += 1;
        }
        let share = (left / far[bone]).min(1.0);
        let on = self.arm[bone].lerp(self.arm[bone + 1], share);
        let way = (self.arm[4] - self.arm[0]).normalize_or(Vec2::X);
        let half = self.build.quills[0] * 0.5 * vane(0.25 + 0.75 * t, 0.35, 0.0);
        // It sweeps back a little toward its end.
        let aside = Vec2::new(-way.y, way.x) * (half * across + 0.10 * whole * t * t);
        (self.shell.at(on + aside, over), bone as f32 + share)
    }

    /// Whether it is one.
    pub fn is_paddle(&self) -> bool {
        self.build.paddle
    }

    fn draw(&mut self) {
        let Build {
            quills: [longest, short],
            pointed,
            fingers,
            broad,
            rise,
            unit,
            ..
        } = self.build;
        let [s, e, w, p, t] = self.arm;
        let hand = p.distance(w);
        let whole = hand + t.distance(p);
        // The hand's, from the outermost in.
        for k in 0..HAND {
            let out = 1.0 - k as f32 / (HAND - 1) as f32;
            let on = whole * (0.04 + 0.94 * out);
            let (bone, root) = if on < hand {
                (2, w.lerp(p, on / hand))
            } else {
                (3, p.lerp(t, (on - hand) / (whole - hand)))
            };
            let peak = 0.62;
            let round = if out < peak {
                (out / peak * std::f32::consts::FRAC_PI_2).det_sin()
            } else {
                1.0 - 0.34 * ((out - peak) / (1.0 - peak)).powi(2)
            };
            let point = out.det_powf(1.25) - 0.05 * ((out - 0.9).max(0.0) * 10.0);
            let long = mix(short * 1.02, longest, mix(round, point, pointed));
            let fan = mix(out, out.det_powf(0.72), pointed);
            let open = mix(-1.56, mix(-0.30, -0.34, pointed) + 0.16 * fingers, fan);
            let finger = fingers * ((out - 0.28) / 0.30).clamp(0.0, 1.0);
            self.drawn.push(Drawn {
                kind: Kind::Hand,
                index: k,
                root,
                lies: rise + 0.015 + 0.075 * (1.0 - out),
                long,
                wide: long.min(short * 1.35) * mix(0.150, 0.118, pointed * out) * broad,
                rank: k as f32,
                bow: 0.035 + 0.03 * out,
                finger,
                sharp: mix(0.25, 0.9, pointed.max(0.4 * out)),
                quill: Some(k),
                uneven: 0.55 * out,
            });
            self.quills.push((bone, root, open, 0.0));
        }
        // The forearm's, from the wrist in.
        for k in 0..FORE {
            let share = k as f32 / (FORE - 1) as f32;
            let root = w.lerp(e, 0.05 + 0.84 * share);
            self.drawn.push(Drawn {
                kind: Kind::Fore,
                index: k,
                root,
                lies: rise * (1.0 - 0.6 * share) + 0.02 - 0.05 * share,
                long: short * (1.0 - 0.05 * share),
                wide: short * 0.165 * broad,
                rank: 13.0 + k as f32,
                bow: 0.04,
                finger: 0.0,
                sharp: 0.0,
                quill: Some(HAND + k),
                uneven: 0.25,
            });
            self.quills.push((1, root, mix(-1.57, -1.72, share), 0.0));
        }
        // By the elbow and on the upper arm.
        for k in 0..INNER {
            let share = k as f32 / (INNER - 1) as f32;
            let (bone, root) = if k == 0 {
                (1, w.lerp(e, 0.96))
            } else {
                (0, e.lerp(s, 0.06 + 0.26 * (k - 1) as f32))
            };
            self.drawn.push(Drawn {
                kind: Kind::Inner,
                index: k,
                root,
                lies: rise * 0.4 - 0.03 - 0.05 * share,
                long: short * mix(0.94, 0.62, share),
                wide: short * 0.185 * broad,
                rank: 23.0 + k as f32,
                bow: 0.03,
                finger: 0.0,
                sharp: 0.1,
                quill: Some(HAND + FORE + k),
                uneven: 0.0,
            });
            let open = mix(-1.78, -2.05, share);
            self.quills.push((bone, root, open, 0.10 * share));
        }
        // The thumb.
        self.quills.push((2, w, -0.10, 0.10));
        for k in 0..3 {
            self.drawn.push(Drawn {
                kind: Kind::Thumb,
                index: k,
                root: w + Vec2::new(0.01, -0.012 * k as f32) * unit,
                lies: -0.02 - 0.03 * k as f32,
                long: hand * mix(1.25, 0.8, k as f32 / 2.0),
                wide: hand * 0.17 * broad,
                rank: 28.0 + k as f32 * 0.7,
                bow: 0.03,
                finger: 0.0,
                sharp: 0.5,
                quill: Some(THUMB),
                uneven: 0.3,
            });
        }
        self.cover(short, broad, unit);
    }

    /// The coverts, each over the root of a flight feather and with it.
    fn cover(&mut self, short: f32, broad: f32, unit: f32) {
        let flight: Vec<Drawn> = self.drawn[..THUMB].to_vec();
        for (k, own) in flight.iter().enumerate() {
            let quill = Some(k);
            let (sin, cos) = det::sin_cos(own.lies);
            let ahead = |by: f32| own.root - Vec2::new(cos, sin) * by;
            let base = Drawn {
                quill,
                bow: 0.02,
                finger: 0.0,
                sharp: 0.0,
                uneven: 0.0,
                ..*own
            };
            if own.kind == Kind::Hand {
                let out = 1.0 - k as f32 / (HAND - 1) as f32;
                for (row, (size, before)) in [(0.42, -0.01), (0.24, 0.030)].into_iter().enumerate()
                {
                    let long = short * size * (1.0 - 0.25 * out);
                    self.drawn.push(Drawn {
                        kind: Kind::HandCovert,
                        index: k * 2 + row,
                        root: ahead(before * unit),
                        long,
                        wide: (long * 0.24).max(0.030 * unit) * broad,
                        rank: 10.0 + row as f32 * 1.5 + 0.12 * k as f32,
                        ..base
                    });
                }
                self.drawn.push(Drawn {
                    kind: Kind::Lining,
                    index: k,
                    root: ahead(0.02 * unit),
                    long: own.long * 0.42,
                    wide: own.wide * 0.95,
                    rank: -2.0 - 0.1 * k as f32,
                    ..base
                });
                continue;
            }
            // Before the forearm lies the skin that runs from the shoulder to
            // the wrist: the small rows reach out over it, least at the wrist.
            let share = ((k - HAND) as f32 / (FORE - 1) as f32).min(1.0);
            let skin = mix(0.45, 1.0, share) * unit;
            let rows = [
                (Kind::Greater, 0.50, -0.015, 0.150, 28.0),
                (Kind::Median, 0.31, 0.045, 0.135, 31.0),
                (Kind::Lesser, 0.215, 0.095, 0.125, 33.5),
                (Kind::Lesser, 0.175, 0.140, 0.120, 36.0),
            ];
            for (row, (kind, size, before, wide, rank)) in rows.into_iter().enumerate() {
                self.drawn.push(Drawn {
                    kind,
                    index: k - HAND + 16 * usize::from(row == 3),
                    root: ahead(before * skin),
                    long: short * size,
                    wide: short * wide * broad,
                    rank: rank + 0.14 * (k - HAND) as f32,
                    ..base
                });
            }
            self.drawn.push(Drawn {
                kind: Kind::Lining,
                index: k,
                root: ahead(0.06 * skin),
                long: own.long * 0.50,
                wide: own.wide * 1.0,
                rank: -2.0 - 0.1 * k as f32,
                ..base
            });
        }
        // The breast's side feathers come over the bend, and stay with the breast.
        let [s, e, w, ..] = self.arm;
        let (top, low) = (s.y + 0.005 * unit, w.y - 0.055 * unit);
        let front = s.x.min(w.x);
        // No further down than the body is seen from there: past that they would
        // stand off it like a flap.
        let sees = |back: f32| self.shell.lowest(front + back * unit);
        let low = low.max(sees(-0.07).max(sees(0.02)).max(sees(0.09)) + 0.05 * unit);
        for row in 0..2 {
            for k in 0..6 {
                let share = (k as f32 + 0.5 * (1 - row) as f32) / 5.5;
                let y = mix(top, low, share);
                let bulge = 1.0 - (2.0 * share - 1.0).powi(2);
                let x = front - (0.070 + 0.02 * bulge - 0.045 * row as f32) * unit;
                self.drawn.push(Drawn {
                    kind: Kind::Side,
                    index: k,
                    root: Vec2::new(x, y),
                    lies: mix(0.10, -0.30, share),
                    long: 0.17 * unit,
                    wide: 0.046 * unit,
                    rank: 41.0 - 1.5 * row as f32 + 0.2 * k as f32,
                    bow: 0.0,
                    finger: 0.0,
                    sharp: 0.0,
                    quill: None,
                    uneven: 0.0,
                });
            }
        }
        // Over the shoulder: they round the closed wing off toward the back, and
        // hinge there, so that open they lie from the back out over its root.
        let over = Vec2::new(0.0, 0.055 * unit);
        self.quills
            .push((usize::MAX, s.lerp(e, 0.35) + over * 1.5, 0.0, 0.0));
        for row in 0..3 {
            for k in 0..5 {
                let share = (k as f32 + 0.5 * (row % 2) as f32) / 4.5;
                let root = s.lerp(e, -0.12 + 0.86 * share) + over * (1.35 - 0.95 * row as f32);
                self.drawn.push(Drawn {
                    kind: Kind::Scapular,
                    index: row * 5 + k,
                    root,
                    lies: -0.10 - 0.08 * (2 - row) as f32,
                    long: short * mix(0.32, 0.44, share),
                    wide: short * 0.135 * broad,
                    rank: 40.0 + 1.4 * (2 - row) as f32 + 0.2 * (4 - k) as f32,
                    bow: -0.02,
                    finger: 0.0,
                    sharp: 0.1,
                    quill: Some(CAPE),
                    uneven: 0.0,
                });
            }
        }
    }

    /// Every feather laid on the shell.
    pub fn cards(&self) -> Vec<Card> {
        self.drawn.iter().map(|own| self.lay(own)).collect()
    }

    /// How far a place is let down into the body: at the bend the small feathers
    /// run into those of the breast, over the upper arm they go under those of
    /// the shoulder, and those toward the back into the back's.
    fn sinks(&self, kind: Kind, on: Vec2) -> f32 {
        let unit = self.build.unit;
        let smooth = |share: f32| {
            let share = share.clamp(0.0, 1.0);
            share * share * (3.0 - 2.0 * share)
        };
        let [s, e, w, ..] = self.arm;
        let ahead = smooth((s.x.min(w.x) + 0.04 * unit - on.x) / (0.12 * unit));
        // Under the bend as well as before it.
        let below = (w - on).dot(Vec2::new(0.72, 0.69));
        let ahead = ahead.max(smooth((below + 0.03 * unit) / (0.09 * unit)));
        let line = ((on.x - s.x) / (e.x - s.x).max(1e-4)).clamp(0.0, 1.6);
        let line = s.y + (e.y - s.y) * line;
        let above = smooth((on.y - line) / (0.07 * unit));
        match kind {
            // Below the wing there is none to lie over.
            Kind::Side => ahead.max(smooth((w.y - 0.025 * unit - on.y) / (0.05 * unit))),
            Kind::Scapular => ahead.max(smooth((on.y - line - 0.015 * unit) / (0.095 * unit))),
            Kind::Lesser | Kind::Median | Kind::Greater => ahead.max(above),
            // The wing's upper edge lies on the back, or one would look in between
            // the two from the other side.
            Kind::Inner | Kind::Fore | Kind::Lining => {
                let edge = self.edge(on.x).map_or(f32::MIN, |edge| on.y - edge);
                ahead.max(0.9 * smooth(1.0 + edge / (0.075 * unit)))
            }
            // The bend of the wing lies under the feathers of the breast's side.
            _ => ahead,
        }
    }

    /// The most up to `end` for which something still holds.
    fn most(&self, end: f32, holds: impl Fn(f32) -> bool) -> f32 {
        let (mut low, mut high) = (0.0, end);
        for _ in 0..12 {
            let middle = 0.5 * (low + high);
            if holds(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    }

    /// How high up the closed wing's upper edge runs so far back: along the last
    /// feather of the upper arm.
    fn edge(&self, back: f32) -> Option<f32> {
        let last = self
            .drawn
            .iter()
            .filter(|own| own.kind == Kind::Inner)
            .max_by(|a, b| a.rank.total_cmp(&b.rank))?;
        let (sin, cos) = det::sin_cos(last.lies);
        let t = ((back - last.root.x) / (cos * last.long).max(1e-4)).clamp(0.0, 1.0);
        Some(last.root.y + sin * last.long * t + last.bow * last.long * t * t + cos * last.wide)
    }

    fn lay(&self, own: &Drawn) -> Card {
        let flight = matches!(own.kind, Kind::Hand | Kind::Fore | Kind::Inner | Kind::Tail);
        let long: &[f32] = match own.kind {
            Kind::Hand => &[0.0, 0.14, 0.34, 0.52, 0.70, 0.86, 0.95, 1.0],
            Kind::Fore | Kind::Inner => &[0.0, 0.2, 0.45, 0.70, 0.88, 0.97, 1.0],
            Kind::Greater | Kind::HandCovert | Kind::Thumb => &[0.0, 0.35, 0.72, 0.90, 0.97, 1.0],
            Kind::Side => &[0.0, 0.2, 0.4, 0.6, 0.8, 0.94, 1.0],
            _ => &[0.0, 0.22, 0.5, 0.84, 0.96, 1.0],
        };
        let (sin, cos) = det::sin_cos(own.lies);
        let (way, side) = (Vec2::new(cos, sin), Vec2::new(-sin, cos));
        let lift = LIFT * self.build.unit;
        let over = (4.0 + own.rank) * lift;
        let rows: Vec<(f32, [Vec3; 3])> = long
            .iter()
            .map(|&t| {
                let wide = own.wide * vane(t, own.sharp, own.finger);
                let mut on = own.root + way * (own.long * t) + side * (own.bow * own.long * t * t);
                // Over a broad back a feather that would reach past the ridge
                // draws in and is cut off there: pushed aside instead its two
                // halves would stand folded shut, and be seen so once the wing
                // opens.
                let leans = self.shell.rise.x < -0.5;
                if leans && !self.shell.holds(on, over) {
                    let from = on;
                    on.y -= self.most(0.08 * self.build.unit, |down| {
                        !self.shell.holds(from - Vec2::Y * down, over)
                    });
                }
                // The leading half lies below as the wing is closed.
                let lead = on - side * wide * (1.0 - own.uneven * 0.55);
                let trail = side * wide * (1.0 + own.uneven * 0.20);
                let whole = !leans || self.shell.holds(on + trail, over);
                let trail = if whole {
                    on + trail
                } else {
                    on + trail
                        * self
                            .most(1.0, |share| self.shell.holds(on + trail * share, over))
                            .max(0.02)
                };
                let ridge = if flight { 0.35 * lift } else { 0.0 };
                // Over the outermost rows lies nothing: their roots come out of
                // the skin, or one would look in under them from before.
                let roots = match own.kind {
                    Kind::Side => {
                        let left = 1.0 - (t / 0.8).min(1.0);
                        left * left * (3.0 - 2.0 * left)
                    }
                    Kind::Lesser | Kind::Scapular => 1.0 - (t / 0.45).min(1.0).powi(2),
                    _ => 0.0,
                };
                let whole = self.sinks(own.kind, on).max(roots);
                // A flight feather is stiff: its edge bends down to the back as far
                // as its breadth lets it, and no further.
                let most = |at: Vec2| match own.kind {
                    Kind::Fore | Kind::Inner | Kind::Lining => {
                        0.10 * wide + 0.75 * (at - on).length()
                    }
                    _ => f32::MAX,
                };
                let place = |at: Vec2, more: f32| {
                    // Toward the back a feather goes under as a whole, or its two
                    // halves part; round the bend each place by itself, or the
                    // feathers stand there like stairs.
                    let sunk = match own.kind {
                        Kind::Scapular => whole.max(self.sinks(own.kind, at)),
                        _ => self.sinks(own.kind, at).max(roots),
                    };
                    // The breast's come out of the skin and lie on it as far as
                    // the wing is under it.
                    let onto = (own.kind == Kind::Side)
                        .then(|| self.build.unit * (0.012 * (t / 0.35).min(1.0) - 0.008));
                    self.shell.sunk(at, over + more, sunk, onto, most(at))
                };
                // Under the lining there is nothing it could lie on.
                let along = match own.kind {
                    Kind::Lining => 0.0,
                    _ => PITCH * lift * (t - 0.5),
                };
                let row = [
                    place(lead, along + LEAN * lift),
                    place(on, along + ridge),
                    place(trail, along - LEAN * lift),
                ];
                (t, row)
            })
            .collect();
        let middle = rows[rows.len() / 2].1;
        let run = rows[rows.len() - 1].1[1] - rows[0].1[1];
        let out = run
            .cross(middle[0] - middle[2])
            .normalize_or(self.shell.out);
        let out = if out.dot(self.shell.out) < 0.0 {
            -out
        } else {
            out
        };
        Card {
            kind: own.kind,
            index: own.index,
            rows,
            out,
            quill: own.quill,
            both: matches!(
                own.kind,
                Kind::Hand | Kind::Fore | Kind::Inner | Kind::Thumb
            ),
        }
    }

    /// Hangs the quills of both wings on a rig, `tall` metres to one, whose arms'
    /// joints from the shoulder on are `arms`, the left one's first. Gives the
    /// quills of the left wing and both wings' drives.
    pub fn hang(
        &self,
        rig: &mut Rig,
        arms: [[usize; 5]; 2],
        tall: f32,
        pairs: &mut Vec<u16>,
    ) -> Option<(Vec<usize>, [Vec<Drive>; 2])> {
        let mut drives = [Vec::new(), Vec::new()];
        let plane = Open::of(&self.build);
        let places = self.arm.map(|on| self.shell.at(on, 0.0));
        let flat = self.shell.out;
        for bone in 0..4 {
            let rest = places[bone + 1] - places[bone];
            let turn = turned((rest, flat), (plane.way(OPEN[bone], 0.0), plane.out_of));
            for (side, drives) in drives.iter_mut().enumerate() {
                drives.push(Drive {
                    joint: arms[side][bone],
                    spread: across(turn, side),
                    anchor: (bone > 0).then(|| arms[side][bone - 1]),
                    from: 0.0,
                    to: 1.0,
                });
            }
        }
        let cards = self.cards();
        let mut quills = Vec::with_capacity(QUILLS);
        for (k, &(bone, root, open, raised)) in self.quills.iter().enumerate() {
            let cape = k == CAPE;
            let over = if cape { -0.02 } else { 0.010 };
            let at = self.shell.at(root, over * self.build.unit) * tall;
            let turn = if cape {
                // It hinges on the back, higher than the wing's root, and falls off
                // to it, or one would look in between the two.
                let (sin, cos) = det::sin_cos(FALLS);
                let out = plane.out_of * cos + plane.side * sin;
                turned((self.shell.back, flat), (self.shell.back, out))
            } else {
                let first = cards
                    .iter()
                    .find(|card| card.quill == Some(k) && card.both)?;
                let rest = first.rows[first.rows.len() - 1].1[1] - first.rows[0].1[1];
                turned((rest, first.out), (plane.way(open, raised), plane.out_of))
            };
            for (side, drives) in drives.iter_mut().enumerate() {
                let anchor = arms[side].get(bone).copied();
                let above = match anchor {
                    Some(above) => above,
                    None => rig.joints[arms[side][0]].parent?,
                };
                let own = if side == 0 {
                    at
                } else {
                    Vec3::new(-at.x, at.y, at.z)
                };
                let joint = rig.attach(above, own, Role::Digit)?;
                if side == 0 {
                    quills.push(joint);
                }
                drives.push(Drive {
                    joint,
                    spread: across(turn, side),
                    anchor,
                    from: 0.08,
                    to: 1.0,
                });
            }
            let left = quills[k];
            pairs.extend([left as u16 + 1, left as u16]);
        }
        Some((quills, drives))
    }
}

/// How wide a vane is so far along it, against its widest.
pub(super) fn vane(t: f32, sharp: f32, finger: f32) -> f32 {
    let base = 0.30 + 0.70 * (t / 0.30).min(1.0).det_powf(0.7);
    let left = (1.0 - t).max(0.0);
    let round = (left / 0.20).min(1.0).det_powf(0.5);
    let point = (left / 0.62).min(1.0).det_powf(0.72);
    let end = mix(round, point, sharp).max(0.03);
    // A finger is cut in on both sides from its middle on.
    let cut = ((t - 0.42) / 0.16).clamp(0.0, 1.0);
    base * end * (1.0 - 0.46 * finger * cut * cut * (3.0 - 2.0 * cut))
}

/// The open wing's plane on the left side.
struct Open {
    side: Vec3,
    ahead: Vec3,
    out_of: Vec3,
}

impl Open {
    fn of(build: &Build) -> Self {
        let (sin, cos) = det::sin_cos(RAISED);
        Self {
            side: Vec3::X * cos + build.up * sin,
            ahead: build.along,
            out_of: build.up * cos - Vec3::X * sin,
        }
    }

    fn way(&self, open: f32, raised: f32) -> Vec3 {
        let (sin, cos) = det::sin_cos(open);
        (self.side * cos + self.ahead * sin + self.out_of * raised).normalize()
    }
}

/// The turn that takes one way and the way out of it to another pair.
fn turned(from: (Vec3, Vec3), to: (Vec3, Vec3)) -> Quat {
    let frame = |(way, out): (Vec3, Vec3)| {
        let way = way.normalize_or(Vec3::Z);
        let out = (out - way * out.dot(way)).normalize_or(Vec3::Y);
        Mat3::from_cols(way, out, way.cross(out))
    };
    let turn = Quat::from_mat3(&(frame(to) * frame(from).transpose())).normalize();
    if turn.w < 0.0 { -turn } else { turn }
}

/// A turn of the left side, or the same on the right.
fn across(turn: Quat, side: usize) -> Quat {
    if side == 0 {
        turn
    } else {
        Quat::from_xyzw(turn.x, -turn.y, -turn.z, turn.w)
    }
}
