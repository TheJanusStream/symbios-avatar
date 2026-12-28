//! What is put on the hide: feet, ears and a tail, each a piece with its own
//! place on the lower strip of the sheet.
//!
//! A piece has the same triangles on every animal that wears its kind, so the
//! coat is painted once for all of them, on the neutral animal's.

use glam::{Quat, Vec2, Vec3};

use super::bones::{CRANIUM, KNUCKLES, SHANKS, TAILS};
use super::hide::{Corner, Hide};
use super::page::{Page, TAIL};
use super::sculpt::HeadFrame;
use crate::det::{DetMath, Rot};
use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// How large the sheet is that the pieces' places are counted on.
const SHEET: f32 = 1024.0;
/// Where the pieces' strip begins on it, and how high it is.
const STRIP: [f32; 2] = [832.0, 192.0];

/// What an animal stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Foot {
    /// Four toes with claws.
    Paw,
    /// One hoof.
    Hoof,
    /// Two hooves, and two small ones behind.
    Cloven,
    /// A bird's: three toes before and one behind, scaled, with long claws.
    Talons,
    /// An elephant's: a round pillar with nails.
    Round,
    /// A camel's: a broad soft pad with two toes.
    Pad,
}

impl Foot {
    /// Whether it is horn it stands on.
    #[must_use]
    pub fn hoofed(self) -> bool {
        matches!(self, Self::Hoof | Self::Cloven)
    }

    /// Whether a body that stands on it couches to rest: see
    /// [`crate::Anatomy::couches`].
    #[must_use]
    pub fn couches(self) -> bool {
        self == Self::Pad
    }

    /// Its shape.
    fn cast(self) -> &'static Cast {
        match self {
            Self::Round => super::soles::round(),
            Self::Pad => super::soles::pad(),
            _ => &Hide::get().feet[self as usize],
        }
    }
}

/// What kind of nose an animal has: how the end of its muzzle is painted. Its
/// shape is on the page ([`Page::muzzle`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Nose {
    /// A dog's round button.
    Button,
    /// A cat's small triangle, over a line down to a split lip.
    Triangle,
    /// A bear's broad flat plate.
    Plate,
    /// None but the nostrils, in soft dusky skin: a horse's.
    Soft,
    /// A deer's: wet and dark from one nostril to the other and down to the lip.
    Wet,
}

/// What a place on an animal is a place of. Where on it that is stands beside
/// it: see [`Piece::at`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The skin of the body itself.
    Hide,
    /// A foot: x is one on horn and claw, y where it is scaled, z on nails, which
    /// are light.
    Foot,
    /// An ear: x from the root to the tip, y across from -1 to 1, z one inside.
    Ear,
    /// The tail: x from the root to the tip, y how far up it faces.
    Tail,
    /// A trunk: x and y as on a tail, z one inside its end.
    Trunk,
}

/// A part of an animal as it stands: points held by joints, and the triangles
/// between them on the sheet.
#[derive(Clone, Debug)]
pub struct Piece {
    /// What it is.
    pub part: Part,
    /// Where its points lie.
    pub points: Vec<Vec3>,
    /// Where on the part each lies, by the part's own measure.
    pub at: Vec<Vec3>,
    /// What holds them.
    pub holds: Vec<[Influence; MAX_INFLUENCES]>,
    /// The corners of its triangles.
    pub corners: Vec<Corner>,
    /// The triangles, each three corners.
    pub triangles: Vec<[u32; 3]>,
    /// The coarser ones: see [`Hide::coarse`].
    pub coarse: Vec<[u32; 3]>,
}

/// One foot as it was cut, in half widths of itself: see `tools/furrier`.
#[derive(Clone, Debug)]
pub struct Cast {
    /// Its points, the floor at nought and the knuckle over the middle.
    pub points: Vec<Vec3>,
    /// Whether each is on horn or a claw.
    pub horn: Vec<bool>,
    /// Its corners, their places in shares of a foot's own part of the sheet.
    pub corners: Vec<Corner>,
    /// Its triangles.
    pub triangles: Vec<[u32; 3]>,
    /// The coarser ones: see [`Hide::coarse`].
    pub coarse: Vec<[u32; 3]>,
}

/// How high the knuckle stands over the floor on a cast.
const KNUCKLE: f32 = 1.4;

pub(super) fn held(joint: usize) -> [Influence; MAX_INFLUENCES] {
    shared([(joint, 1.0), (joint, 0.0)])
}

pub(super) fn shared(two: [(usize, f32); 2]) -> [Influence; MAX_INFLUENCES] {
    let mut hold = [Influence::default(); MAX_INFLUENCES];
    for (own, (joint, weight)) in hold.iter_mut().zip(two) {
        *own = Influence {
            joint: joint as u16,
            weight,
        };
    }
    hold
}

pub(super) fn ease(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A place in shares of a box of the strip, as one on the whole sheet.
pub(super) fn on_strip([x, wide]: [f32; 2], at: Vec2) -> Vec2 {
    Vec2::new(x + at.x * wide, STRIP[0] + at.y * STRIP[1]) / SHEET
}

/// The four feet, in the order of [`KNUCKLES`]: what the hind legs stand on,
/// and what the fore ones do.
pub(super) fn feet(page: &Page, kinds: [Foot; 2]) -> impl Iterator<Item = Piece> + '_ {
    KNUCKLES.into_iter().enumerate().map(move |(slot, joint)| {
        let hind = slot % 2 == 0;
        let foot = kinds[slot % 2];
        let cast = foot.cast();
        let scaled = f32::from(u8::from(foot == Foot::Talons));
        let nailed = f32::from(u8::from(foot == Foot::Round));
        let side = if slot < 2 { -1.0 } else { 1.0 };
        let [y, z, out] = if hind { page.hind[3] } else { page.fore[4] };
        let size = page.foot;
        // The foot itself keeps its shape; what lies over it reaches as high as
        // the knuckle does.
        let high = y / size;
        let raised = |own: f32| {
            if high < KNUCKLE {
                own * high / KNUCKLE
            } else {
                own + (high - KNUCKLE) * ((own - 0.95) / (KNUCKLE - 0.95)).clamp(0.0, 1.0)
            }
        };
        // At the top it is no wider than the leg it stands in.
        let shank = if hind { page.leg[2] } else { page.arm[2] };
        let slim = (shank * 1.12 / (size * 0.80)).min(1.0);
        // Over a slim leg a hoof ends in a ball no taller than it is wide: a tall
        // one turned out of the leg like the top of a boot when the foot bent.
        let raised = |own: f32| {
            if foot.hoofed() && own > KNUCKLE {
                high + (own - KNUCKLE) * slim * 0.96
            } else {
                raised(own)
            }
        };
        let turned = |triangles: &[[u32; 3]]| {
            triangles
                .iter()
                .map(|&[a, b, c]| if side > 0.0 { [a, b, c] } else { [a, c, b] })
                .collect()
        };
        let place = |p: &Vec3| {
            let wide = size * (1.0 + (slim - 1.0) * ease(0.75, KNUCKLE, p.y));
            Vec3::new(
                (out + p.x * wide) * side,
                raised(p.y) * size,
                z + p.z * wide,
            )
        };
        Piece {
            part: Part::Foot,
            points: cast.points.iter().map(place).collect(),
            at: cast
                .horn
                .iter()
                .map(|&horn| Vec3::new(f32::from(u8::from(horn)), scaled, nailed))
                .collect(),
            holds: cast
                .points
                .iter()
                .map(|p| {
                    if !foot.hoofed() {
                        return held(joint);
                    }
                    // The skin over a hoof bends with the leg it runs into, and its
                    // rim stays in the leg.
                    let up = ease(KNUCKLE - 0.65, KNUCKLE + 0.25, p.y);
                    shared([(joint, 1.0 - up), (SHANKS[slot], up)])
                })
                .collect(),
            corners: cast
                .corners
                .iter()
                .map(|corner| Corner {
                    uv: on_strip([slot as f32 * 128.0, 128.0], corner.uv),
                    ..*corner
                })
                .collect(),
            triangles: turned(&cast.triangles),
            coarse: turned(&cast.coarse),
        }
    })
}

/// How many rows an ear has from its root to its tip, and how many places
/// across one of its faces.
const EAR: [usize; 2] = [10, 7];

/// The rows and the places across that the coarse net of an ear has: every
/// second one, but close together where the tip is round.
const EAR_COARSE: [&[usize]; 2] = [&[0, 2, 4, 6, 8, 9], &[0, 2, 4, 6]];

/// The way an ear's middle runs: where it is at `t` of its length, which way it
/// goes there and which way its mouth looks, in the ear's own frame.
struct Bend {
    at: Vec<(Vec3, Vec3)>,
}

/// How finely the bend of an ear is walked.
const BENDS: usize = 24;

impl Bend {
    fn of(fold: f32, over: f32) -> Self {
        let mut at = Vec3::ZERO;
        let mut walked = Vec::with_capacity(BENDS + 1);
        for step in 0..=BENDS {
            let t = (step as f32 + 0.5) / BENDS as f32;
            let turned = fold * ease(over - 0.16, over + 0.16, t);
            let run = Vec3::new(0.0, turned.det_cos(), turned.det_sin());
            walked.push((at, run));
            at += run / BENDS as f32;
        }
        Self { at: walked }
    }

    fn at(&self, t: f32) -> (Vec3, Vec3) {
        if t <= 0.0 {
            let (_, run) = self.at[0];
            return (run * t, run);
        }
        let on = (t * BENDS as f32).min(BENDS as f32);
        let i = (on as usize).min(BENDS - 1);
        let (a, b) = (self.at[i], self.at[i + 1]);
        let share = on - i as f32;
        (a.0.lerp(b.0, share), a.1.lerp(b.1, share).normalize())
    }
}

/// Where an ear stands: its root and its tip.
pub(super) struct EarSeat {
    root: Vec3,
    turn: Quat,
    bend: Bend,
    long: f32,
    wide: f32,
    lobe: [f32; 2],
}

impl EarSeat {
    /// The ear of the side x is above nought on.
    pub(super) fn of(page: &Page) -> Self {
        let [along, across, up, long, wide, out, forward] = page.ears;
        let [round, leaf, mouth, fold, over] = page.lobe;
        let size = page.head[3];
        Self {
            root: HeadFrame::of(page).at(across, up, along),
            turn: Rot::x(forward.to_radians())
                * Rot::z(-out.to_radians())
                * Rot::y(mouth.to_radians()),
            bend: Bend::of(fold.to_radians(), over),
            long: long * size,
            wide: wide * size,
            lobe: [round, leaf],
        }
    }

    /// Where the ear is `t` of its length up.
    pub(super) fn middle(&self, t: f32) -> Vec3 {
        self.root + self.turn * (self.bend.at(t).0 * self.long)
    }

    /// Half how wide it is there, a share of its widest.
    fn width(&self, t: f32) -> f32 {
        let [round, leaf] = self.lobe;
        let up = t.max(0.0);
        let point = (1.0 - up.det_powf(1.7)) * (0.86 + 0.3 * t);
        let ball = (1.0 - up.det_powf(3.2)).max(0.0).sqrt();
        let blade = (0.42 + 2.3 * up - 2.72 * up * up).clamp(0.0, 1.0);
        let half = point + (ball - point) * round;
        half + (blade - half) * leaf
    }

    /// A place on it: `t` of its length up, `s` across from -1 to 1, on the
    /// face its mouth is on or on its back.
    fn place(&self, t: f32, s: f32, inner: bool) -> Vec3 {
        let half = (self.width(t) * self.wide).max(0.0012 + 0.05 * self.wide);
        let (on, run) = self.bend.at(t);
        let out = Vec3::new(0.0, -run.z, run.y);
        let across = s * half;
        let cup = (across / self.wide).powi(2) * self.wide * 0.62
            - 0.10 * self.long * (1.0 - t).clamp(0.0, 1.1);
        let thick =
            (0.0016 + 0.0075 * (1.0 - t).clamp(0.0, 1.0) * self.wide / 0.05) * (1.0 - 0.75 * s * s);
        let deep = cup + if inner { thick } else { -thick };
        self.root + self.turn * (on * self.long + Vec3::X * across + out * deep)
    }
}

/// Both ears, held by the joints at their roots and their tips: the left one
/// first, which is the one x is above nought on.
pub(super) fn ears(page: &Page, joints: [[usize; 2]; 2]) -> impl Iterator<Item = Piece> {
    let seat = EarSeat::of(page);
    let [rows, across] = EAR;
    joints
        .into_iter()
        .enumerate()
        .map(move |(slot, [root, tip])| {
            let side = if slot == 0 { 1.0 } else { -1.0 };
            let mut piece = Piece {
                part: Part::Ear,
                points: Vec::new(),
                at: Vec::new(),
                holds: Vec::new(),
                corners: Vec::new(),
                triangles: Vec::new(),
                coarse: Vec::new(),
            };
            let own = [512.0 + 128.0 * slot as f32, 128.0];
            for inner in [false, true] {
                for row in 0..rows {
                    // Closer rows toward the tip, whose rim is a curve.
                    let share = row as f32 / (rows - 1) as f32;
                    let t = -0.15 + 1.145 * (1.35 * share - 0.35 * share * share);
                    for column in 0..across {
                        let s = column as f32 / (across - 1) as f32 * 2.0 - 1.0;
                        let at = seat.place(t, s, inner);
                        piece.points.push(Vec3::new(at.x * side, at.y, at.z));
                        piece
                            .at
                            .push(Vec3::new(t.clamp(0.0, 1.0), s, f32::from(u8::from(inner))));
                        let share = 0.8 * ease(0.35, 1.0, t);
                        piece
                            .holds
                            .push(shared([(root, 1.0 - share), (tip, share)]));
                        let x = 0.25 + (s * 0.23) + if inner { 0.5 } else { 0.0 };
                        piece.corners.push(Corner {
                            point: piece.points.len() as u16 - 1,
                            uv: on_strip(own, Vec2::new(x, 0.02 + 0.96 * (t + 0.15) / 1.15)),
                        });
                    }
                }
            }
            let [every_row, every_column] = [rows, across].map(|n| (0..n).collect::<Vec<_>>());
            piece.triangles = leaf(&every_row, &every_column, side);
            let [rows, columns] = EAR_COARSE;
            piece.coarse = leaf(rows, columns, side);
            piece
        })
}

/// The triangles of an ear between these of its rows and of its places across:
/// both faces, the rims between them and the tip.
fn leaf(rows: &[usize], columns: &[usize], side: f32) -> Vec<[u32; 3]> {
    let across = EAR[1];
    let face = EAR[0] * across;
    let mut triangles = Vec::new();
    let mut quad = |a: usize, b: usize, c: usize, d: usize| {
        let [a, b, c, d] = [a, b, c, d].map(|k| k as u32);
        let both = [[a, b, c], [a, c, d]];
        triangles.extend(both.map(|[a, b, c]| if side > 0.0 { [a, b, c] } else { [a, c, b] }));
    };
    for pair in rows.windows(2) {
        let [low, high] = [pair[0] * across, pair[1] * across];
        for pair in columns.windows(2) {
            let (left, right) = (pair[0], pair[1]);
            // The back looks away from the mouth.
            quad(low + left, high + left, high + right, low + right);
            let [low, high] = [low, high].map(|row| row + face);
            quad(low + left, low + right, high + right, high + left);
        }
        // The rim, on either side.
        let end = across - 1;
        quad(low, low + face, high + face, high);
        quad(low + end, high + end, high + face + end, low + face + end);
    }
    let top = face - across;
    for pair in columns.windows(2) {
        let [left, right] = [top + pair[0], top + pair[1]];
        quad(left, left + face, right + face, right);
    }
    triangles
}

/// Which joint the ears, the eyes and the jaw hang on.
pub(super) const OF_HEAD: usize = CRANIUM;

/// How many rings a tail has, and how many sides. The first lies in the rump.
const RINGS: [usize; 2] = [19, 12];

/// The rings of its coarse net: every second one, and the round tip.
const RINGS_COARSE: [usize; 11] = [0, 1, 3, 5, 7, 9, 11, 13, 15, 17, 18];

/// The tail's middle at `at`, counted in the page's points from the root, on a
/// curve through them: y, z, radius.
fn tail_on(page: &Page, at: f32) -> [f32; 3] {
    let at = at.clamp(0.0, (TAIL - 1) as f32);
    let i = (at as usize).min(TAIL - 2);
    let t = at - i as f32;
    let [a, b, c, d] = [i.max(1) - 1, i, i + 1, (i + 2).min(TAIL - 1)].map(|k| page.tail[k]);
    std::array::from_fn(|k| {
        0.5 * (2.0 * b[k]
            + (c[k] - a[k]) * t
            + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t * t
            + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t * t * t)
    })
}

/// The part of the sheet's strip a tail has to itself.
pub(super) const TAIL_BOX: [f32; 2] = [768.0, 256.0];

/// How much broader and how much flatter a tail is `along` its length that is
/// spread `paddle` to a paddle: a beaver's.
fn spread(paddle: f32, along: f32) -> [f32; 2] {
    let much = paddle * ease(0.10, 0.42, along);
    [1.0 + 2.3 * much, 1.0 - 0.45 * much.min(1.0)]
}

/// The tail, held by the joints along it, its skin in the part `own` of the
/// strip.
pub(super) fn tail(page: &Page, own: [f32; 2], paddle: f32) -> Piece {
    let [rings, sides] = RINGS;
    let mut piece = Piece {
        part: Part::Tail,
        points: Vec::new(),
        at: Vec::new(),
        holds: Vec::new(),
        corners: Vec::new(),
        triangles: tube(&(0..rings).collect::<Vec<_>>()),
        coarse: tube(&RINGS_COARSE),
    };
    let last = (TAIL - 1) as f32;
    for ring in 0..rings {
        // Two more rings where the tip is rounded off, and one before the root,
        // or a raised tail would open a gap behind it.
        let seen = ring.max(1) as f32 - 1.0;
        let along = (seen / (rings - 4) as f32).min(1.0);
        let past = (seen - (rings - 4) as f32).max(0.0) * 0.5;
        let on = along * last;
        let [y, z, wide] = tail_on(page, on);
        let run = {
            let (a, b) = (tail_on(page, on - 0.1), tail_on(page, on + 0.1));
            Vec3::new(0.0, b[0] - a[0], b[1] - a[1]).normalize_or(Vec3::NEG_Y)
        };
        let up = Vec3::new(0.0, -run.z, run.y);
        let mut middle = Vec3::new(0.0, y, z) + run * wide * past * 0.9;
        let mut wide = wide * (1.0 - past * past).max(0.0).sqrt();
        if ring == 0 {
            middle += Vec3::new(0.0, -0.6, 1.4) * wide;
            wide *= 0.35;
        }
        // A joint turns what comes after it.
        let joint = (along * 4.0 - 0.5).clamp(0.0, 3.999);
        let first = joint as usize;
        let hold = shared([
            (TAILS[first], 1.0 - joint.fract()),
            (TAILS[first + 1], joint.fract()),
        ]);
        let [broad, flat] = spread(paddle, along);
        // The tip is one point, which the hair on it cannot pull apart.
        let round = if ring + 1 == rings { 1 } else { sides };
        for side in 0..round {
            let turn = (side as f32 / sides as f32 - 0.25) * std::f32::consts::TAU;
            let out = Vec3::X * (turn.det_cos() * broad) + up * (turn.det_sin() * flat);
            piece.points.push(middle + out * wide);
            let along = if ring == 0 { -0.05 } else { along };
            piece.at.push(Vec3::new(along, turn.det_sin(), 0.0));
            piece.holds.push(hold);
        }
        for side in 0..=sides {
            let at = Vec2::new(
                side as f32 / sides as f32,
                0.01 + 0.98 * ring as f32 / (rings - 1) as f32,
            );
            piece.corners.push(Corner {
                point: (ring * sides + side % round) as u16,
                uv: on_strip(own, Vec2::new(0.008 + 0.984 * at.x, at.y)),
            });
        }
    }
    piece
}

/// The triangles of a tail between these of its rings, the last of which is
/// one point.
fn tube(rings: &[usize]) -> Vec<[u32; 3]> {
    let [last, sides] = [RINGS[0] - 1, RINGS[1]];
    let mut triangles = Vec::new();
    for pair in rings.windows(2) {
        let [ring, next] = [pair[0], pair[1]].map(|ring| ring * (sides + 1));
        for side in 0..sides {
            let [a, b, c, d] =
                [ring + side, ring + side + 1, next + side + 1, next + side].map(|k| k as u32);
            triangles.push([a, c, b]);
            if pair[1] < last {
                triangles.push([a, d, c]);
            }
        }
    }
    triangles
}
