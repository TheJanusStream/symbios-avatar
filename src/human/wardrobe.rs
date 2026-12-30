//! The clothes there are, read out of `assets/wear.bin`.
//!
//! Each garment is the light half of a sculpt - the other half is its mirror
//! image - hung on the points of the skin, with a sheet that says what the
//! sculpt had and the light mesh has not. `tools/tailor` writes the file (its
//! `file.rs` and `pack.rs`); the two must agree byte for byte.
//!
//! Both are squeezed: a mesh as a walk from edge to edge, each point as what
//! differs from the ones it is found from, a sheet as waves in blocks of 8 by
//! 8 texels, rounded. A garment is read when somebody first wears it.

use std::collections::VecDeque;
use std::sync::OnceLock;

use glam::{IVec2, IVec3, Vec2, Vec3};

use super::template::Template;

/// How many points of the skin hold one of the cloth.
pub(crate) const HELD: usize = 8;

/// Which end of a garment its length moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hem {
    None,
    Sleeves,
    Legs,
}

/// What holds one point of the cloth.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hold {
    pub to: [u16; HELD],
    pub share: [f32; HELD],
    /// From where the skin holds it to where it hangs, on the body it was
    /// sculpted on.
    pub offset: Vec3,
    /// How far down the limb it lies, if its length can cut it away.
    pub along: Option<f32>,
    /// How far off the skin it lay there.
    pub gap: f32,
}

/// One garment.
pub(crate) struct Garment {
    pub name: &'static str,
    pub hem: Hem,
    /// Whether it grows with the feet rather than with the body.
    pub foot: bool,
    /// Whether it is a hat, which keeps its shape on every head: its offsets
    /// are places about the hat line of the head it was cut for.
    pub hat: bool,
    /// Whether what lies below the hips hangs free of the legs.
    pub free: bool,
    /// Whether the cloth's threads run along the sheet instead of down it.
    pub turned: bool,
    /// How tall the body was it was sculpted on, or for shoes how long its foot.
    pub measure: f32,
    /// How many texels of its sheet lie on a metre of its cloth.
    pub density: f32,
    pub points: Vec<Hold>,
    /// The first so many points lie on the midline.
    pub middle: usize,
    /// Which point each corner is, and where it lies on the sheet, for the
    /// left side and for the right.
    pub corners: Vec<(u16, [Vec2; 2])>,
    pub triangles: Vec<[u16; 3]>,
    /// The first so many triangles have a twin on the right.
    pub paired: usize,
    /// The points of the skin's left half nobody sees while it is worn.
    pub covers: Vec<bool>,
    pub size: [usize; 2],
    squeezed: &'static [u8],
    sheet: OnceLock<Sheet>,
}

/// What a garment's sheet says, texel by texel.
pub(crate) struct Sheet {
    pub region: Vec<u8>,
    /// Two leans of the normal, in 254 steps from -1 to 1, and the light left
    /// in the creases, in as many from 0.
    pub channels: [Vec<u8>; 3],
}

/// The file, whole.
pub(crate) struct Wardrobe {
    /// How far down the arm and down the leg each point of the skin's left
    /// half lies.
    pub along: [Vec<Option<f32>>; 2],
    /// The points of the skin that hold cloth.
    anchors: Vec<u16>,
    /// The points that hold what is worn on a hand.
    on_hand: Vec<u16>,
    /// The points that hold a cloth laid over the head.
    on_head: Vec<u16>,
    pub garments: Vec<Shelf>,
}

/// A garment of the file, unread until it is worn.
pub(crate) struct Shelf {
    pub name: &'static str,
    bytes: &'static [u8],
    garment: OnceLock<Garment>,
}

/// A walk along the file's bytes.
struct Reader(&'static [u8]);

impl Reader {
    fn bytes(&mut self, count: usize) -> Option<&'static [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }
    fn u8(&mut self) -> Option<u8> {
        self.bytes(1).map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.bytes(2)?.try_into().ok()?))
    }
    fn u32(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?) as usize)
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.bytes(4)?.try_into().ok()?))
    }
}

/// How many points of the skin hold all the cloth there is.
const ANCHORS: usize = 1024;

/// From how far down the arm on every point of the skin holds what is worn on
/// a hand: from the middle of the lower arm. The common ones are too few there
/// to tell one finger from the next. The tailor finds the same list by the same
/// rule, in hundredths.
const ON_HAND: f32 = 0.615;

/// From how far above the hip on, in lengths of the leg, every point of the
/// skin holds a cloth laid over the head. The common ones stop at the jaw. The
/// tailor finds the same list by the same rule.
const ON_HEAD: f32 = -0.575;

/// What a squeezed part of the file ends in, if all of it was read as it was
/// written.
const END: i32 = 1905;

impl Wardrobe {
    /// The wardrobe this crate ships.
    ///
    /// # Panics
    ///
    /// When the file in `assets/` is not the format this reads: a build of
    /// the crate gone wrong, which a test catches.
    pub fn get() -> &'static Self {
        static SHIPPED: OnceLock<Wardrobe> = OnceLock::new();
        SHIPPED.get_or_init(|| {
            Self::parse(include_bytes!("../../assets/wear.bin"))
                .expect("the shipped wardrobe reads")
        })
    }

    /// The garment of a name.
    ///
    /// # Panics
    ///
    /// As [`Self::get`] does.
    pub fn garment(&self, name: &str) -> Option<&Garment> {
        let shelf = self.garments.iter().find(|shelf| shelf.name == name)?;
        Some(shelf.garment.get_or_init(|| {
            // What it is worn on is its second mark: 1 is the foot, 2 the hand,
            // 3 the head as a hat sits on it, and 4 the head as cloth lies on it.
            let anchors = match shelf.bytes[1] {
                2 => &self.on_hand,
                4 => &self.on_head,
                _ => &self.anchors,
            };
            Garment::parse(shelf.name, shelf.bytes, anchors, self.along[0].len())
                .expect("the shipped garment reads")
        }))
    }

    fn parse(file: &'static [u8]) -> Option<Self> {
        let mut from = Reader(file);
        let half = Template::get().half;
        if from.bytes(4)? != b"SYMW" || from.u32()? != 2 || from.u32()? != half {
            return None;
        }
        let length = from.u32()?;
        let mut bits = Bits::new(from.bytes(length)?);
        let mut number = Number::default();
        let mut limb = || {
            let mut last = 0;
            (0..half)
                .map(|_| {
                    last += number.next(&mut bits);
                    (last != -128).then(|| last as f32 / 100.0)
                })
                .collect::<Vec<_>>()
        };
        let along = [limb(), limb()];
        let mut last = 0;
        let anchors = (0..ANCHORS)
            .map(|_| {
                last += number.next(&mut bits);
                u16::try_from(last).ok()
            })
            .collect::<Option<_>>()?;
        let garments = (0..from.u32()?)
            .map(|_| {
                let length = usize::from(from.u8()?);
                let name = std::str::from_utf8(from.bytes(length)?).ok()?;
                let bytes = from.0;
                // Its marks, its measures, its size, and how long the rest is.
                from.bytes(16)?;
                let rest = from.u32()? + from.u32()?;
                from.bytes(rest)?;
                Some(Shelf {
                    name,
                    bytes: bytes.get(..24 + rest)?,
                    garment: OnceLock::new(),
                })
            })
            .collect::<Option<_>>()?;
        let on_hand = along[0]
            .iter()
            .enumerate()
            .filter(|(_, at)| at.is_some_and(|at| at > ON_HAND))
            .filter_map(|(k, _)| u16::try_from(k).ok())
            .collect();
        let on_head = along[1]
            .iter()
            .enumerate()
            .filter(|(_, at)| at.is_some_and(|at| at < ON_HEAD))
            .filter_map(|(k, _)| u16::try_from(k).ok())
            .collect();
        Some(Self {
            along,
            anchors,
            on_hand,
            on_head,
            garments,
        })
    }
}

impl Garment {
    fn parse(
        name: &'static str,
        bytes: &'static [u8],
        anchors: &[u16],
        half: usize,
    ) -> Option<Self> {
        let mut from = Reader(bytes);
        let hem = match from.u8()? {
            0 => Hem::None,
            1 => Hem::Sleeves,
            _ => Hem::Legs,
        };
        let on = from.u8()?;
        let [free, turned] = [from.u8()? == 1, from.u8()? == 1];
        let (measure, density) = (from.f32()?, from.f32()?);
        let size = [usize::from(from.u16()?), usize::from(from.u16()?)];
        let (mesh, sheet) = (from.u32()?, from.u32()?);
        let mut bits = Bits::new(from.bytes(mesh)?);
        let squeezed = from.bytes(sheet)?;

        let mut odds = [EVEN; 8];
        let mut last = 0;
        let covers = (0..half)
            .map(|_| {
                let own = bits.bit(&mut odds[last]);
                last = (last * 2 + own) & 7;
                own == 1
            })
            .collect();
        let mut count = Number::default();
        let mut cloth = Cloth::default();
        let charts = count.next(&mut bits);
        let mut paired = 0;
        for _ in 0..charts {
            let twin = count.next(&mut bits) == 1;
            let apart = count.next(&mut bits) == 1;
            let triangles = usize::try_from(count.next(&mut bits)).ok()?;
            cloth.chart(&mut bits, triangles, apart)?;
            if twin {
                paired = cloth.triangles.len();
            }
        }
        if count.next(&mut bits) != END {
            return None;
        }
        // Points on the midline first.
        let mut order: Vec<usize> = (0..cloth.points.len()).collect();
        order.sort_by_key(|&k| !cloth.points[k].middle);
        let mut to = vec![0u16; order.len()];
        for (new, &old) in order.iter().enumerate() {
            to[old] = u16::try_from(new).ok()?;
        }
        let scale = Vec2::new(size[0] as f32, size[1] as f32) * PLACES;
        Some(Self {
            name,
            hem,
            foot: on == 1,
            hat: on == 3,
            free,
            turned,
            measure,
            density,
            points: order
                .iter()
                .map(|&k| cloth.points[k].hold(anchors))
                .collect::<Option<_>>()?,
            middle: cloth.points.iter().filter(|p| p.middle).count(),
            corners: cloth
                .corners
                .iter()
                .map(|&(point, on)| (to[point], on.map(|at| at.as_vec2() / scale)))
                .collect(),
            triangles: cloth.triangles,
            paired,
            covers,
            size,
            squeezed,
            sheet: OnceLock::new(),
        })
    }

    /// Its sheet, unpacked the first time somebody wears it.
    pub fn sheet(&self) -> &Sheet {
        self.sheet.get_or_init(|| unpack(self.squeezed, self.size))
    }
}

/// How fine the places on a sheet are: steps a texel.
const PLACES: f32 = 4.0;

/// A point of the cloth as the file has it, in whole steps.
#[derive(Clone, Default)]
struct Read {
    middle: bool,
    offset: IVec3,
    /// Which anchors hold it, and their shares, of 256.
    hold: Vec<(u16, i32)>,
    along: Option<i32>,
    gap: i32,
}

impl Read {
    fn hold(&self, anchors: &[u16]) -> Option<Hold> {
        let (mut to, mut share) = ([0; HELD], [0.0; HELD]);
        for (k, &(anchor, own)) in self.hold.iter().enumerate() {
            *to.get_mut(k)? = *anchors.get(usize::from(anchor))?;
            share[k] = own as f32 / 256.0;
        }
        // A place left over names a point that is there, without a share.
        for k in self.hold.len()..HELD {
            to[k] = to[0];
        }
        Some(Hold {
            to,
            share,
            offset: self.offset.as_vec3() / 4000.0,
            along: self.along.map(|t| t as f32 / 100.0),
            gap: self.gap as f32 / 4000.0,
        })
    }
}

/// The odds of everything a mesh is made of.
struct Kinds {
    /// What lies across an edge: nothing, a new corner, one there is.
    across: [Odds; 4],
    fresh: Odds,
    old: Number,
    place: [Number; 2],
    right: [Number; 2],
    which: [Odds; 4],
    seen: Number,
    offset: [Number; 3],
    gap: Number,
    off: [Odds; 3],
    along: Number,
    count: [Odds; 16],
    kept: [Odds; 5],
    anchor: Vec<Odds>,
    share: [Number; 2],
}

impl Default for Kinds {
    fn default() -> Self {
        Self {
            across: [EVEN; 4],
            fresh: EVEN,
            old: Number::default(),
            place: Default::default(),
            right: Default::default(),
            which: [EVEN; 4],
            seen: Number::default(),
            offset: Default::default(),
            gap: Number::default(),
            off: [EVEN; 3],
            along: Number::default(),
            count: [EVEN; 16],
            kept: [EVEN; 5],
            anchor: vec![EVEN; ANCHORS],
            share: Default::default(),
        }
    }
}

/// A mesh while it is read.
#[derive(Default)]
struct Cloth {
    odds: Kinds,
    points: Vec<Read>,
    corners: Vec<(usize, [IVec2; 2])>,
    triangles: Vec<[u16; 3]>,
}

impl Cloth {
    /// A chart: its triangles as they are found walking from edge to edge.
    fn chart(&mut self, bits: &mut Bits, mut left: usize, apart: bool) -> Option<()> {
        let first = self.corners.len();
        let mut edges: VecDeque<[usize; 3]> = VecDeque::new();
        while left > 0 {
            let (own, new) = if let Some([a, b, c]) = edges.pop_front() {
                // The far side of the edge from a to b, c being on this one.
                let far = match bits.tree(&mut self.odds.across, 2) {
                    0 => continue,
                    1 => {
                        let on = [a, b, c].map(|k| self.corners[k].1);
                        let guess = [0, 1].map(|side| on[0][side] + on[1][side] - on[2][side]);
                        let near = [a, b, c].map(|k| self.corners[k].0);
                        self.corner(bits, guess, &near, apart)?
                    }
                    _ => self.old(bits, first)?,
                };
                ([b, a, far], 1)
            } else {
                let mut own = [0; 3];
                for slot in &mut own {
                    *slot = if bits.bit(&mut self.odds.fresh) == 1 {
                        let last = (self.corners.len() > first)
                            .then(|| self.corners.last().copied())
                            .flatten();
                        let near = last
                            .map(|(point, _)| point)
                            .or_else(|| self.points.len().checked_sub(1));
                        let guess = last.map_or([IVec2::ZERO; 2], |(_, on)| on);
                        self.corner(bits, guess, near.as_slice(), apart)?
                    } else {
                        self.old(bits, first)?
                    };
                }
                (own, 0)
            };
            left -= 1;
            self.triangles.push([
                u16::try_from(own[0]).ok()?,
                u16::try_from(own[1]).ok()?,
                u16::try_from(own[2]).ok()?,
            ]);
            for k in new..3 {
                edges.push_back([own[k], own[(k + 1) % 3], own[(k + 2) % 3]]);
            }
        }
        Some(())
    }

    /// A corner of this chart that is there already.
    fn old(&mut self, bits: &mut Bits, first: usize) -> Option<usize> {
        let back = usize::try_from(self.odds.old.next(bits)).ok()?;
        (self.corners.len() - 1)
            .checked_sub(back)
            .filter(|&k| k >= first)
    }

    fn corner(
        &mut self,
        bits: &mut Bits,
        guess: [IVec2; 2],
        near: &[usize],
        apart: bool,
    ) -> Option<usize> {
        let mut on = guess;
        on[0] += IVec2::from_array(self.odds.place.each_mut().map(|odds| odds.next(bits)));
        let point = match bits.tree(&mut self.odds.which, 2) {
            2 => {
                let back = usize::try_from(self.odds.seen.next(bits)).ok()?;
                (self.points.len()).checked_sub(1 + back)?
            }
            middle => {
                let mut point = self.point(bits, near);
                point.middle = middle == 1;
                self.points.push(point);
                self.points.len() - 1
            }
        };
        if apart {
            on[1] += IVec2::from_array(self.odds.right.each_mut().map(|odds| odds.next(bits)));
        } else {
            on[1] = on[0];
        }
        self.corners.push((point, on));
        Some(self.corners.len() - 1)
    }

    /// A point not seen before, foretold by those it is found from.
    fn point(&mut self, bits: &mut Bits, near: &[usize]) -> Read {
        let around: Vec<&Read> = near.iter().map(|&k| &self.points[k]).collect();
        // Two of them lie on the edge; the third is farther off.
        let close = &around[..around.len().min(2)];
        let mean = |of: &dyn Fn(&Read) -> i32| match close {
            [] => 0,
            [a] => of(a),
            [a, b, ..] => (of(a) + of(b)).div_euclid(2),
        };
        // Which anchors: those of the neighbours first, one odds each.
        let mut known: Vec<(u16, usize)> = Vec::new();
        for &(k, _) in around.iter().flat_map(|own| &own.hold) {
            match known.iter_mut().find(|(own, _)| *own == k) {
                Some(own) => own.1 += 1,
                None => known.push((k, 1)),
            }
        }
        known.sort_by_key(|&(k, times)| (std::cmp::Reverse(times), k));
        let odds = &mut self.odds;
        let many = bits.tree(&mut odds.count, 4);
        let mut kept: Vec<u16> = Vec::with_capacity(HELD);
        for &(k, times) in &known {
            if kept.len() == many {
                break;
            }
            if bits.bit(&mut odds.kept[times]) == 1 {
                kept.push(k);
            }
        }
        while kept.len() < many {
            kept.push(bits.tree(&mut odds.anchor, 10) as u16);
        }
        let mut rest = 256;
        let mut hold = Vec::with_capacity(many);
        for (at, &k) in kept.iter().enumerate() {
            let share = if at + 1 == many {
                rest
            } else {
                let (sum, own) = around
                    .iter()
                    .flat_map(|own| &own.hold)
                    .filter(|(own, _)| *own == k)
                    .fold((0, 0), |(sum, n), (_, share)| (sum + share, n + 1));
                let guess = if own > 0 { sum.div_euclid(own) } else { 0 };
                guess + odds.share[usize::from(own > 0)].next(bits)
            };
            rest -= share;
            hold.push((k, share));
        }
        let mut offset = IVec3::ZERO;
        for k in 0..3 {
            offset[k] = mean(&|own| own.offset[k]) + odds.offset[k].next(bits);
        }
        let gap = mean(&|own| own.gap) + odds.gap.next(bits);
        let before: Vec<i32> = close.iter().filter_map(|own| own.along).collect();
        let along = (bits.bit(&mut odds.off[before.len()]) == 1).then(|| {
            let guess = if before.is_empty() {
                0
            } else {
                before.iter().sum::<i32>().div_euclid(before.len() as i32)
            };
            guess + odds.along.next(bits)
        });
        Read {
            middle: false,
            offset,
            hold,
            along,
            gap,
        }
    }
}

/// The other end of the tailor's range coder.
struct Bits<'a> {
    from: &'a [u8],
    range: u32,
    code: u32,
}

/// How likely a zero is, of 4096.
type Odds = u16;

const EVEN: Odds = 2048;

impl<'a> Bits<'a> {
    fn new(from: &'a [u8]) -> Self {
        let mut bits = Self {
            from,
            range: u32::MAX,
            code: 0,
        };
        for _ in 0..5 {
            bits.code = bits.code << 8 | u32::from(bits.byte());
        }
        bits
    }

    /// The next byte; past the end, nothing.
    fn byte(&mut self) -> u8 {
        let Some((&first, rest)) = self.from.split_first() else {
            return 0;
        };
        self.from = rest;
        first
    }

    #[inline]
    fn bit(&mut self, odds: &mut Odds) -> usize {
        let bound = (self.range >> 12) * u32::from(*odds);
        let bit = self.code >= bound;
        if bit {
            self.code -= bound;
            self.range -= bound;
            *odds -= *odds >> 5;
        } else {
            self.range = bound;
            *odds += (4096 - *odds) >> 5;
        }
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.code = self.code << 8 | u32::from(self.byte());
        }
        usize::from(bit)
    }

    #[inline]
    fn tree(&mut self, odds: &mut [Odds], bits: u32) -> usize {
        let mut node = 1usize;
        for _ in 0..bits {
            node = node * 2 + self.bit(&mut odds[node]);
        }
        node - (1 << bits)
    }
}

/// The odds of a number of any size: how many bits it has, one odds a bit,
/// and what the bits are.
struct Number {
    size: [Odds; 18],
    bits: [[Odds; 18]; 18],
}

impl Default for Number {
    fn default() -> Self {
        Self {
            size: [EVEN; 18],
            bits: [[EVEN; 18]; 18],
        }
    }
}

impl Number {
    fn next(&mut self, from: &mut Bits) -> i32 {
        let mut size = 0;
        while size < 17 && from.bit(&mut self.size[size]) == 1 {
            size += 1;
        }
        let mut value = 1i32;
        for k in (0..size).rev() {
            value = value * 2 + from.bit(&mut self.bits[size][k]) as i32;
        }
        if value % 2 == 0 {
            value / 2
        } else {
            -(value / 2)
        }
    }
}

/// How many steps each channel of a sheet has.
pub(crate) const STEPS: [i32; 3] = [255, 255, 255];

fn unpack(squeezed: &[u8], [w, h]: [usize; 2]) -> Sheet {
    /// How wide the steps are the sheet was rounded in: the tailor's number.
    const FINE: f32 = 7.0;
    let mut bits = Bits::new(squeezed);
    let region = regions(&mut bits, [w, h]);
    let mut counts = vec![0; w / 8 * (h / 8)];
    let x = waves(&mut bits, [w, h], FINE, &mut counts);
    let y = waves(&mut bits, [w, h], FINE, &mut counts);
    let (hw, hh) = (w / 2, h / 2);
    let mut counts = vec![0; hw / 8 * (hh / 8)];
    let half = waves(&mut bits, [hw, hh], FINE * 1.3, &mut counts);
    // The light has half as many texels each way: the nearest four mixed.
    let mut light = vec![0u8; w * h];
    for (at, light) in light.iter_mut().enumerate() {
        let (x, y) = (at % w, at / w);
        let beside = |x: usize, most: usize| {
            let own = x / 2;
            (
                own,
                if x.is_multiple_of(2) {
                    own.saturating_sub(1)
                } else {
                    (own + 1).min(most - 1)
                },
            )
        };
        let ((x, dx), (y, dy)) = (beside(x, hw), beside(y, hh));
        let value = half[y * hw + x] * 0.5625
            + (half[y * hw + dx] + half[dy * hw + x]) * 0.1875
            + half[dy * hw + dx] * 0.0625;
        *light = (value * 2.0 + 0.5).clamp(0.0, 254.0) as u8;
    }
    let lean = |of: Vec<f32>| {
        of.into_iter()
            .map(|x| (x + 127.5).clamp(0.0, 254.0) as u8)
            .collect()
    };
    let whole = Number::default().next(&mut bits) == END;
    debug_assert!(whole, "a sheet is read as it was written");
    Sheet {
        region,
        channels: [lean(x), lean(y), light],
    }
}

/// Which part each texel is: mostly what the one before it is.
fn regions(bits: &mut Bits, [w, h]: [usize; 2]) -> Vec<u8> {
    let mut of = vec![0u8; w * h];
    let (mut same, mut up) = ([EVEN; 32], [EVEN; 32]);
    let mut named = [[EVEN; 8]; 8];
    for at in 0..w * h {
        let (x, y) = (at % w, at / w);
        let west = match (x, y) {
            (0, 0) => 0,
            (0, _) => of[at - w],
            _ => of[at - 1],
        };
        let north = if y > 0 { of[at - w] } else { west };
        let corner = if x > 0 && y > 0 {
            of[at - w - 1]
        } else {
            north
        };
        let past = if x + 1 < w && y > 0 {
            of[at - w + 1]
        } else {
            north
        };
        let round = usize::from(north == west)
            + 2 * usize::from(corner == west)
            + 4 * usize::from(past == west)
            + 8 * usize::from(corner == north)
            + 16 * usize::from(past == north);
        of[at] = if bits.bit(&mut same[round]) == 0 {
            west
        } else if north != west && bits.bit(&mut up[round]) == 0 {
            north
        } else {
            bits.tree(&mut named[usize::from(west)], 3) as u8
        };
    }
    of
}

/// The way through a block of 8 by 8, slow waves first.
fn zigzag() -> [usize; 64] {
    let mut all: [usize; 64] = std::array::from_fn(|k| k);
    all.sort_by_key(|k| {
        let (x, y) = (k % 8, k / 8);
        (x + y, if (x + y) % 2 == 0 { x } else { y })
    });
    all
}

/// The eight waves a row of a block is a sum of, at its eight texels: the
/// cosines of the sixteenths of a half turn, by a half.
fn wave(k: usize, x: usize) -> f32 {
    const COS: [f32; 8] = [
        1.0,
        0.980_785_25,
        0.923_879_5,
        0.831_469_6,
        0.707_106_77,
        0.555_570_25,
        0.382_683_43,
        0.195_090_32,
    ];
    if k == 0 {
        return 0.5 * COS[4];
    }
    let turn = k * (2 * x + 1) % 32;
    let turn = if turn > 16 { 32 - turn } else { turn };
    0.5 * match turn {
        8 => 0.0,
        0..8 => COS[turn],
        _ => -COS[16 - turn],
    }
}

/// How busy the blocks round one are, in three grades, and in six.
fn busy(around: usize) -> usize {
    match around {
        0 => 0,
        1..=2 => 1,
        3..=6 => 2,
        7..=14 => 3,
        15..=30 => 4,
        _ => 5,
    }
}

/// Which waves share their odds.
fn zone(k: usize) -> usize {
    match k {
        1..=2 => 0,
        3..=5 => 1,
        6..=9 => 2,
        10..=14 => 3,
        15..=20 => 4,
        21..=27 => 5,
        28..=35 => 6,
        36..=44 => 7,
        45..=54 => 8,
        _ => 9,
    }
}

/// One channel, block by block. `counts` is how many waves each block of the
/// channel before had, and becomes how many this one has.
fn waves(bits: &mut Bits, [w, h]: [usize; 2], fine: f32, counts: &mut [usize]) -> Vec<f32> {
    let way = zigzag();
    let wave: [[f32; 8]; 8] = std::array::from_fn(|k| std::array::from_fn(|x| wave(k, x)));
    let mut first = Number::default();
    let mut last = [[EVEN; 64]; 6];
    let mut some = [[[EVEN; 3]; 3]; 10];
    let mut more = [[EVEN; 14]; 10];
    let (mut huge, mut sign) = (Number::default(), EVEN);
    let (bw, bh) = (w / 8, h / 8);
    let mut level = vec![0i32; bw * bh];
    let mut out = vec![0.0f32; w * h];
    for b in 0..bw * bh {
        let (bx, by) = (b % bw, b / bw);
        let guess = match (bx > 0, by > 0) {
            (true, true) => (level[b - 1] + level[b - bw]).div_euclid(2),
            (true, false) => level[b - 1],
            (false, true) => level[b - bw],
            _ => 0,
        };
        level[b] = guess + first.next(bits);
        // Blocks before this one hold their own count already.
        let around = counts[b]
            + if bx > 0 { counts[b - 1] } else { 0 }
            + if by > 0 { counts[b - bw] } else { 0 };
        let grade = busy(around);
        let end = bits.tree(&mut last[grade], 6);
        let mut block = [[0.0f32; 8]; 8];
        let mut high = 0;
        block[0][0] = level[b] as f32 * fine;
        let (mut one, mut two, mut n) = (0, 0, 0);
        for (k, &at) in way.iter().enumerate().take(end + 1).skip(1) {
            let z = zone(k);
            let there = k == end || bits.bit(&mut some[z][one + two][grade / 2]) == 1;
            (two, one) = (one, usize::from(there));
            if !there {
                continue;
            }
            n += 1;
            let mut size = 0;
            while size < 14 && bits.bit(&mut more[z][size]) == 1 {
                size += 1;
            }
            let mut value = size as i32 + 1;
            if size == 14 {
                value += huge.next(bits);
            }
            if bits.bit(&mut sign) == 1 {
                value = -value;
            }
            let (u, v) = (at % 8, at / 8);
            high = high.max(v);
            block[v][u] = value as f32 * fine * (1.0 + 0.16 * (u + v) as f32);
        }
        counts[b] = n;
        let place = |x: usize, y: usize| (by * 8 + y) * w + bx * 8 + x;
        if n == 0 {
            let flat = block[0][0] * 0.125;
            for y in 0..8 {
                out[place(0, y)..place(0, y) + 8].fill(flat);
            }
            continue;
        }
        // Along the rows, then down the columns.
        let mut rows = [[0.0f32; 8]; 8];
        for (row, own) in rows.iter_mut().zip(&block).take(high + 1) {
            for (&size, wave) in own.iter().zip(&wave) {
                if size != 0.0 {
                    row.iter_mut()
                        .zip(wave)
                        .for_each(|(to, wave)| *to += size * wave);
                }
            }
        }
        for y in 0..8 {
            let mut sum = [0.0f32; 8];
            for (row, wave) in rows.iter().zip(&wave).take(high + 1) {
                sum.iter_mut()
                    .zip(row)
                    .for_each(|(to, own)| *to += own * wave[y]);
            }
            out[place(0, y)..place(0, y) + 8].copy_from_slice(&sum);
        }
    }
    out
}
