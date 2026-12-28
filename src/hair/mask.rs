//! The single hairs drawn along every lock, on a person's head and in an
//! animal's mane.
//!
//! A lock is a tapering solid that ends in a point of its own. What it lacks is
//! anything finer than itself: a lock two centimetres wide in one tone reads as
//! clay. So hair is drawn through one image, four lanes across, each lock in one
//! of them and its root at row 0, that carries **hairs**: fine lines of light and
//! dark that wander a little on their way down. It is solid everywhere, so an
//! opaque material draws all there is.
//!
//! **One image for every avatar, built once per process**, the first time
//! anything asks for it: it depends on nothing a record says, nothing of it
//! crosses the worker boundary, and a consumer uploads it once. Painted from
//! integer hashes and the arithmetic IEEE-754 rounds exactly, so it is the same
//! bytes on every target. It carries its own mip levels: a hair is half a
//! millimetre wide, and without them it would crawl at any distance a chase
//! camera keeps.
//!
//! What it takes away from a colour on average, `LIFT` gives back, so a record's
//! hair is the colour it says.

use std::fmt;
use std::sync::LazyLock;

/// Texels along each side of the finest level.
pub const SIDE: u32 = 256;

/// How many locks the image carries side by side: enough that locks side by side
/// rarely show the same hairs.
pub const LANES: u32 = 4;

/// Texels across each lane.
const LANE: u32 = SIDE / LANES;

/// Texels a lock keeps off each side of its lane: a filtered sample at its very
/// edge reaches half a texel past it, and would draw a sliver of its neighbour.
///
/// Provenance: **derived** from a bilinear footprint, doubled.
const GUTTER: u32 = 2;

/// How much darker the darkest hair is drawn than the lightest.
///
/// Provenance: **tuned by render**, in Bevy at a head's length and at a chase
/// camera's: 0.25 is gone at arm's length, 0.7 is a wig of wire.
const DEEP: f32 = 0.5;

/// The hairs, coarse and fine: how many texels wide, over how many rows one
/// wanders to its next place, and its share of the light.
const HAIRS: [(f32, u32, f32); 3] = [(1.6, 64, 0.35), (3.0, 64, 0.35), (7.0, 128, 0.30)];

/// How far a hair wanders between two places, in its own widths.
const WANDER: f32 = 1.5;

/// The one tone of the rows a piece with no run to it is drawn through
/// ([`EVEN`]): the hairs' own average, as light.
const TONE: f32 = 0.7502;

/// What a linear colour is multiplied by before it is drawn through the image,
/// so that it comes out as light as it was. Held by this module's test.
pub(crate) const LIFT: f32 = 1.882;

/// Where along the image it carries [`TONE`] and no hairs: for a curl, a cap, a
/// wall, whatever has no run for a hair to follow.
pub(crate) const EVEN: f32 = 0.94;

/// The first row of those.
const EVEN_ROW: u32 = SIDE - SIDE / 8;

/// How many mip levels it carries: down to four texels across a lane.
const LEVELS: u32 = 5;

/// The image of single hairs: RGBA8, square, row 0 at a lock's root.
#[derive(Clone, PartialEq, Eq)]
pub struct StrandMask {
    /// Texels along each side of the finest level.
    pub side: u32,
    /// How many locks it carries side by side.
    pub lanes: u32,
    /// How many mip levels `rgba` holds, each half the side of the one before.
    pub mip_level_count: u32,
    /// RGBA8, level by level, row by row from the root to the tip. Grey, and
    /// opaque all over.
    pub rgba: Vec<u8>,
}

impl fmt::Debug for StrandMask {
    // Not derived: a third of a megabyte of bytes is not a debugging aid.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StrandMask")
            .field("side", &self.side)
            .field("lanes", &self.lanes)
            .field("bytes", &self.rgba.len())
            .finish()
    }
}

impl StrandMask {
    /// The span of `u` a lock laid into `lane` covers, edge to edge.
    ///
    /// Inset by the gutter at each side, so a lock's edge samples its own hairs
    /// and never its neighbour's.
    #[must_use]
    pub fn lane_span(lane: u32) -> (f32, f32) {
        let lane = lane % LANES;
        (
            (lane * LANE + GUTTER) as f32 / SIDE as f32,
            ((lane + 1) * LANE - GUTTER) as f32 / SIDE as f32,
        )
    }
}

/// The image, painted the first time anything asks for it.
#[must_use]
pub fn strand_mask() -> &'static StrandMask {
    static STRANDS: LazyLock<StrandMask> = LazyLock::new(paint);
    &STRANDS
}

fn paint() -> StrandMask {
    let mut level: Vec<f32> = (0..SIDE * SIDE)
        .map(|texel| match (texel % SIDE, texel / SIDE) {
            (_, EVEN_ROW..) => TONE,
            (column, row) => light(column / LANE, column % LANE, row),
        })
        .collect();
    let mut rgba = Vec::new();
    let mut side = SIDE;
    for at in 0..LEVELS {
        if at > 0 {
            level = halved(&level, side);
            side /= 2;
        }
        rgba.extend(level.iter().flat_map(|tone| {
            let tone = (tone * 255.0 + 0.5) as u8;
            [tone, tone, tone, 255]
        }));
    }
    StrandMask {
        side: SIDE,
        lanes: LANES,
        mip_level_count: LEVELS,
        rgba,
    }
}

/// How light the hair is that lies at one texel of a lane.
fn light(lane: u32, column: u32, row: u32) -> f32 {
    let mut light = 0.0;
    for (salt, (wide, long, share)) in (11u32..).zip(HAIRS) {
        let step = row / long;
        let down = smooth((row % long) as f32 / long as f32);
        let across = |step: u32| {
            let at = column as f32 / wide + WANDER * unit(hash(&[lane, salt, step]));
            let one = at as u32;
            let past = smooth(at - one as f32);
            let hair = |one: u32| unit(hash(&[lane, salt, one, step]));
            hair(one) + (hair(one + 1) - hair(one)) * past
        };
        light += share * (across(step) + (across(step + 1) - across(step)) * down);
    }
    1.0 - DEEP * (1.0 - light)
}

/// The next mip level: four texels to one, averaged as light. The square and its
/// root stand for the transfer curve, both exact on every target.
fn halved(level: &[f32], side: u32) -> Vec<f32> {
    let half = side / 2;
    (0..half * half)
        .map(|texel| {
            let (column, row) = (texel % half * 2, texel / half * 2);
            let at = |x: u32, y: u32| {
                let tone = level[((row + y) * side + column + x) as usize];
                tone * tone
            };
            ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) * 0.25).sqrt()
        })
        .collect()
}

/// An integer hash of a few words: the same bits on every target.
fn hash(words: &[u32]) -> u32 {
    let mut hash = 0x9E37_79B9u32;
    for word in words {
        hash ^= *word;
        hash = hash.wrapping_mul(0x85EB_CA6B);
        hash ^= hash >> 13;
        hash = hash.wrapping_mul(0xC2B2_AE35);
        hash ^= hash >> 16;
    }
    hash
}

/// A hash as a number in `0..1`, exactly.
fn unit(hash: u32) -> f32 {
    (hash >> 8) as f32 / (1u32 << 24) as f32
}

/// Hermite smoothstep over `0..1`, clamped: exact arithmetic only.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_as_light_through_the_hairs_as_without_them() {
        let image = strand_mask();
        let (hairs, even) =
            image.rgba[..(SIDE * SIDE * 4) as usize].split_at((EVEN_ROW * SIDE * 4) as usize);
        for (name, part) in [("hairs", hairs), ("the even rows", even)] {
            let lit = part
                .as_chunks::<4>()
                .0
                .iter()
                .map(|texel| (f64::from(texel[0]) / 255.0).powf(2.2))
                .sum::<f64>()
                / (part.len() / 4) as f64;
            let through = lit * f64::from(LIFT);
            assert!(
                (through - 1.0).abs() < 0.02,
                "through {name} a colour comes out {through:.3} as light"
            );
        }
        // And the even rows are even as far as a coarser level reaches.
        assert!((EVEN * SIDE as f32) as u32 > EVEN_ROW + (1 << (LEVELS - 2)));
    }

    #[test]
    fn it_cuts_nothing_out_and_carries_every_level_it_claims() {
        let image = strand_mask();
        let texels: u32 = (0..image.mip_level_count)
            .map(|level| (image.side >> level) * (image.side >> level))
            .sum();
        assert_eq!(image.rgba.len(), texels as usize * 4);
        assert!(
            image
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .all(|texel| texel[3] == 255)
        );
        // Lines down the lock, not specks: along a hair the tone changes far
        // less from texel to texel than across.
        let tone = |x: u32, y: u32| f32::from(image.rgba[((y * SIDE + x) * 4) as usize]);
        let mut steps = [0.0f32; 2];
        for (x, y) in (0..SIDE - 1).flat_map(|x| (0..EVEN_ROW - 1).map(move |y| (x, y))) {
            steps[0] += (tone(x + 1, y) - tone(x, y)).abs();
            steps[1] += (tone(x, y + 1) - tone(x, y)).abs();
        }
        assert!(
            steps[0] > 6.0 * steps[1],
            "across {} down {}",
            steps[0],
            steps[1]
        );
    }

    /// FNV-1a over the bytes: enough to notice any one of them move.
    fn checksum(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
            (sum ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    }

    /// The image's checksum, blessed when the painting last changed on purpose.
    const PINNED: u64 = 0xe42b_111f_deb4_7ae1;

    /// It is the same bytes on every target and every time, and painted once.
    #[test]
    fn it_is_the_same_bytes_every_time_it_is_built() {
        let painted = paint();
        assert!(painted == *strand_mask(), "two paintings disagree");
        assert!(std::ptr::eq(strand_mask(), strand_mask()), "painted twice");
        let sum = checksum(&painted.rgba);
        assert_eq!(sum, PINNED, "the bytes moved: {sum:#018x}");
    }

    /// Every lock samples its own hairs and nothing of the next.
    #[test]
    fn no_lane_reaches_its_neighbour() {
        let mut last = 0.0f32;
        for lane in 0..LANES {
            let (from, to) = StrandMask::lane_span(lane);
            assert!(
                from > last && to > from && to < 1.0,
                "lane {lane} spans {from}..{to}"
            );
            last = to;
        }
    }
}
