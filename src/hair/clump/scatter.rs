//! Where the clumps of one region are rooted.
//!
//! **Scattered over the built surface's own faces, not over a profile of it.**
//! Every other way of placing hair on a head approximates the surface: a node
//! radius floats hair a head-width off the scalp, a radius-against-height
//! profile lets the brow ridge and the occiput poke through, and a profile per
//! sector is better and still a table. The faces of
//! the mesh ARE the surface, so a point placed inside one is on the head by
//! construction and needs no clearance pass at all.
//!
//! It also makes the density right for free. A root every so many square
//! millimetres of real surface is what "how thick is this hair" means; scattering
//! per vertex instead would follow `refine_face`'s schedule, putting a thousand
//! roots on a chin and a dozen on a crown.
//!
//! **Each seat draws from a stream of its own, keyed by the region and the
//! seat's index** (#532). One stream shared by every seat, and by every region
//! after it, made each draw depend on how many draws the seats before it had
//! taken - a rejection more or less where the mesh changed - so any change to
//! the skin a region is seated on re-drew every seat after it, and every
//! region after that. A region now takes exactly one number from the shared
//! stream, its key, whatever the mesh, and a seat's own draws come from its
//! [`Seat`]. Seated by meridians, a change to one sector of the skin moves
//! the seats in that sector and no others. Seated by area, each stratum's
//! share of the region is read off the mask's whole claim, so a change to the
//! skin that moves the mask's claim on a face can still shift a stratum's
//! seat (#550), though it re-draws none of its card's numbers.

use glam::Vec3;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

use super::super::follicle::{Follicle, Follicles};
use super::{Bed, Seating};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::plan::Zone;
use crate::rig::Rig;
use crate::rig::skin::SkinWeights;

/// One clump's footing on the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Root {
    /// Where it sits, in head-local metres — on the surface, not above it.
    pub at: Vec3,
    /// Which way the surface faces there, head-local and unit length.
    ///
    /// Interpolated from the corners' own shading normals rather than taken
    /// from the face, because a vault carries 24 mm faces and a per-face normal
    /// would send every clump in one of them the same way — which reads as
    /// tufts on facets.
    pub out: Vec3,
    /// What the region's mask said where it landed, `0` to `1`.
    ///
    /// Carried rather than re-queried because a style wants it: a clump rooted
    /// in the soft edge of a hairline should be shorter and thinner than one
    /// rooted in the middle of the scalp, and that is what makes an edge read
    /// as hair thinning out rather than as hair stopping.
    pub weight: f32,
    /// Which joints hold the skin this root grew out of, and how strongly.
    ///
    /// **Hair is bound like the skin it grows from, not like the head it is
    /// near.** Binding the whole crop rigidly to the head joint is right for a
    /// scalp and wrong for a face: measured with the jaw
    /// twenty-five degrees open, the chin's own skin moves 44.7 mm and hair
    /// bound to the head moves NOTHING — so a beard stays where the closed
    /// mouth was while the chin it grows on drops away from underneath it.
    ///
    /// Copied whole from the corner of the face the seat landed nearest, rather
    /// than reduced to one joint: the jaw's hold on the skin fades across the
    /// jawline, and a beard whose flank hairs snapped from all-skull to all-jaw
    /// would tear along the same line the flank mask is drawn on.
    pub skin: VertexSkin,
}

/// How thoroughly one region's surface is walked when scattering.
///
/// Roots are placed at even intervals of weighted area with a jitter inside
/// each, which is a stratified sample: it cannot leave the bald gaps a plain
/// uniform draw does at these counts, and cannot comb into rows the way a grid
/// does. This is how much of an interval the jitter may move a root.
///
/// Provenance: **derived** — a full interval of jitter is a uniform draw again,
/// and none is a grid, so it is the largest value that is neither.
const JITTER: f32 = 0.8;

/// How many times a root may be redrawn inside its face before it is given up.
///
/// The draw is accepted with probability equal to the mask's weight where it
/// landed, so a face wholly inside the region takes the first try and one
/// straddling the edge takes about two. Four is generous for a rejection whose
/// worst case is a face that barely touches the region at all — and giving up
/// drops the root rather than seating it where no hair grows.
///
/// Provenance: **derived** from the acceptance rate the weights imply.
const RETRIES: usize = 4;

/// Scatters `count` roots over one region of a built head.
///
/// Density follows the mask: a face holds roots in proportion to its own area
/// times the weight there, so the soft edge of a region thins out rather than
/// stopping, and both layers thin together.
///
/// Deterministic in `stream`, which the caller draws from a record's seed, so
/// the same body grows the same hair every time it is built. It takes exactly
/// one number from `stream`, whatever the mesh and the count, and draws each
/// root from a stream of its own keyed by that number and the root's stratum
/// (#532): see the module header.
#[must_use]
pub fn scatter(
    mesh: &PolyMesh,
    rig: &Rig,
    weights: &SkinWeights,
    follicles: &Follicles,
    follicle: Follicle,
    count: usize,
    stream: &mut Pcg64Mcg,
) -> Vec<Root> {
    let region = stream.random::<u64>();
    unseated(scatter_seats(
        mesh, rig, weights, follicles, follicle, count, region,
    ))
}

/// [`scatter`], with each root's [`Seat`], from the region's key.
fn scatter_seats(
    mesh: &PolyMesh,
    rig: &Rig,
    weights: &SkinWeights,
    follicles: &Follicles,
    follicle: Follicle,
    count: usize,
    region: u64,
) -> Vec<(Root, Seat)> {
    if count == 0 {
        return Vec::new();
    }
    let origin = follicles.origin();
    let normals = mesh.shading_normals();
    // One entry per face the region touches at all: its corners, its area, and
    // the mask's mean over its corners.
    let mut patches: Vec<(usize, f32)> = Vec::new();
    let mut total = 0.0;
    for face in 0..mesh.face_count() {
        let corners = &mesh.faces[face];
        if corners.len() < 3 {
            continue;
        }
        let centre = mesh.face_centroid(face);
        if rig.joints[rig.nearest_bone(centre).joint].zone != Zone::Head {
            continue;
        }
        // Averaged over the corners rather than read at the centroid: a 24 mm
        // face on the vault straddles a hairline, and a centroid reads that
        // face as wholly in or wholly out — which puts a straight edge through
        // the one boundary the whole region exists to make soft.
        //
        // **How densely it is sown, not only how much may grow** (#475's
        // fixer): a moustache's ends are sown thinner than its lip, which a
        // face's claim carries; the draw inside a face below still follows
        // the mask alone, the crowd being even across one face.
        let weight = corners
            .iter()
            .map(|corner| {
                follicles.sown_on(
                    follicle,
                    mesh.positions[*corner as usize] - origin,
                    normals[*corner as usize],
                )
            })
            .sum::<f32>()
            / corners.len() as f32;
        if weight <= f32::EPSILON {
            continue;
        }
        let claim = area_of(mesh, face) * weight;
        if claim <= f32::EPSILON {
            continue;
        }
        total += claim;
        patches.push((face, total));
    }
    if patches.is_empty() || total <= f32::EPSILON {
        return Vec::new();
    }

    let step = total / count as f32;
    let mut roots = Vec::with_capacity(count);
    for index in 0..count {
        let seat = Seat::new(region, index, count);
        let stream = &mut seat.stream();
        let jitter = stream.random_range(-0.5..0.5) * JITTER;
        let wanted = step * (index as f32 + 0.5 + jitter);
        let wanted = wanted.clamp(0.0, total - f32::EPSILON);
        let slot = patches.partition_point(|(_, upto)| *upto <= wanted);
        let (face, _) = patches[slot.min(patches.len() - 1)];
        // **Rejection-sampled inside the face, because a face is not one
        // weight.** A 24 mm quad on the vault straddles the hairline, and its
        // corners average to something well over zero while a third of it is
        // outside the region entirely — so a root drawn uniformly in it lands
        // where the mask says no hair. Accepting a point with probability equal
        // to its own weight makes the density follow the mask WITHIN a face as
        // well as between faces, which is what makes a soft edge thin out
        // smoothly rather than in steps of one face.
        let mut drawn = inside(mesh, &normals, weights, face, stream);
        let mut weight = follicles.weight_on(follicle, drawn.0 - origin, drawn.1);
        for _ in 0..RETRIES {
            if weight > stream.random_range(0.0..1.0) {
                break;
            }
            drawn = inside(mesh, &normals, weights, face, stream);
            weight = follicles.weight_on(follicle, drawn.0 - origin, drawn.1);
        }
        if weight <= f32::EPSILON {
            continue;
        }
        roots.push((
            Root {
                at: drawn.0 - origin,
                out: drawn.1,
                weight,
                skin: drawn.2,
            },
            seat,
        ));
    }
    roots
}

/// Scatters `count` roots over one region the way `seating` asks.
///
/// **The one place the two scatters are told apart**, shared by
/// [`super::Growth::grow`] and by `tests/budget.rs`, which advances the root
/// stream past regions it is not costing: both have to draw exactly what the
/// other draws or the cheap costing and the dear one disagree, which is what
/// `the_cheap_way_to_cost_a_region_agrees_with_the_dear_one` is for. Either
/// way it takes exactly one number from `stream` (#532).
#[must_use]
pub fn roots(
    bed: &Bed,
    follicle: Follicle,
    seating: Seating,
    count: usize,
    stream: &mut Pcg64Mcg,
) -> Vec<Root> {
    unseated(seats(bed, follicle, seating, count, stream))
}

/// [`roots`], each with the [`Seat`] its card is keyed by (#532).
///
/// What [`super::Growth::grow`] seats a region with: the roots are exactly
/// [`roots`]'s, and the seats travel beside them to the style through
/// [`super::Shape::seated`], so a card's stagger and role come from its seat
/// rather than from the bits of its root's position.
pub(in crate::hair) fn seats(
    bed: &Bed,
    follicle: Follicle,
    seating: Seating,
    count: usize,
    stream: &mut Pcg64Mcg,
) -> Vec<(Root, Seat)> {
    let Bed {
        body,
        rig,
        weights,
        follicles,
    } = *bed;
    let region = stream.random::<u64>();
    match seating {
        Seating::Surface => scatter_seats(body, rig, weights, follicles, follicle, count, region),
        Seating::Meridians => {
            meridian_seats(body, rig, weights, follicles, follicle, count, region)
        }
    }
}

/// The roots alone, their seats dropped.
fn unseated(seated: Vec<(Root, Seat)>) -> Vec<Root> {
    seated.into_iter().map(|(root, _)| root).collect()
}

/// What keys one seated card apart from where its root landed: its region's
/// key, drawn once from the record's stream, and its stratum or sector (#532).
///
/// **Why a card is not keyed by its root.** A style gives each card numbers
/// of its own - a stagger, a share of roles, a tone - and they were hashed
/// from the exact bits of the root's position, on the premise that a root's
/// position is fixed by the record's seed. It is fixed only while the skin is:
/// a root moved by one ulp drew new numbers for every lane, so any change to
/// the skin re-drew every card, and a guard read on one record reported which
/// build drew the luckiest layout. A seat is a pair of integers, which no
/// change to the skin can move.
///
/// Plumbing between the seating and a style, through
/// [`super::Shape::seated`]: opaque outside the crate, and hidden because
/// nothing outside it has a use for one.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    /// The region's key, one draw from the record's stream.
    region: u64,
    /// Which stratum or sector of the region this is, from `0`.
    index: u32,
    /// How many the region was cut into.
    count: u32,
}

/// The golden ratio's fractional part, the step of [`Sequence::Golden`]: the
/// irrational whose multiples spread most evenly over the unit interval.
///
/// Provenance: **derived** (the three-gap theorem: `n` of its multiples cut
/// the circle into gaps of at most three lengths, the largest under `2.62 / n`).
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// Which even sequence a lane of [`Seat::even`] is read from (#532).
///
/// **Two lanes read on the same seats need two sequences.** Two lanes that
/// step by one ratio differ by a constant, offset or not, so one is a function
/// of the other: the tied-back's rise and stagger were both golden, the two
/// differed by one of two constants either side of the seam, and whether a
/// card rose was decided by its stagger. On a back of 28 seats that left the
/// risers' staggers in one band of 0.4, so no riser started low or high in its
/// stagger, and the fallen tails ended in the band left over. The two below
/// are spread together: over the seats, a lane of one takes its values
/// independently of a lane of the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::hair) enum Sequence {
    /// The seat's step times [`GOLDEN`].
    Golden,
    /// The base-2 van der Corput sequence: the seat's step with its bits
    /// mirrored about the binary point. Any run of consecutive steps is
    /// spread nearly as evenly as [`Sequence::Golden`] spreads it, and the
    /// two together are a hybrid sequence, even over the square.
    Binary,
}

impl Sequence {
    /// The `step`-th term, in `[0, 1)`.
    fn term(self, step: u32) -> f64 {
        match self {
            Self::Golden => f64::from(step) * GOLDEN,
            // Exact: thirty-two bits divided by a power of two.
            Self::Binary => f64::from(step.reverse_bits()) / 4_294_967_296.0,
        }
    }
}

/// A lane apart from every salt lane, for [`Seat::even`]'s offsets.
const EVEN_LANE: u64 = 0x5EED_0E7E;

/// A lane apart from every salt lane, for [`Seat::lane`].
const MASK_LANE: u64 = 0x5EED_1A9E;

impl Seat {
    /// The seat at `index` of `count` in the region keyed by `region`.
    pub(in crate::hair) fn new(region: u64, index: usize, count: usize) -> Self {
        Self {
            region,
            index: index as u32,
            count: count as u32,
        }
    }

    /// This seat's own key.
    fn key(self) -> u64 {
        mix(self.region, u64::from(self.index))
    }

    /// The stream this seat's root is drawn from: its own, so how many draws
    /// another seat took cannot move it.
    fn stream(self) -> Pcg64Mcg {
        Pcg64Mcg::seed_from_u64(self.key())
    }

    /// A number in `[0, 1)` that is this card's own, one per `lane`, and
    /// unrelated to its neighbours': a tone, an edge.
    pub(in crate::hair) fn salt(self, lane: u32) -> f32 {
        unit(mix(self.key(), u64::from(lane)))
    }

    /// A number in `[0, 1)` per `lane` that is spread EVENLY over the region's
    /// seats in their order: the seat's place in `sequence`, offset per region
    /// and lane (#532). Two lanes a style reads on the same seats take two
    /// sequences (see [`Sequence`]).
    ///
    /// **For a share of roles or a stagger, where a coin per card is the
    /// defect.** Given a role by `salt < share`, each card flips its own coin,
    /// and on a few cards that is a run of one role as often as not: the
    /// back of a tied-back head has seven or eight cards, and which of them
    /// rose from the nape was a bare patch behind the temples on most seeds.
    /// Over consecutive seats this sequence takes the role in proportion to
    /// `share` within a card or two over any run, so the roles alternate as
    /// evenly as the share allows, and tips staggered by it end at heights
    /// spread across the stagger rather than bunched.
    ///
    /// The sequence starts again where the region's seats wrap round; `turn`
    /// rotates where that seam falls, as a share of the way round the seats,
    /// so a style can put it where the lane matters least.
    pub(in crate::hair) fn even(self, lane: u32, turn: f32, sequence: Sequence) -> f32 {
        let count = self.count.max(1);
        let shift = (turn.rem_euclid(1.0) * count as f32).round() as u32;
        let step = (self.index + shift) % count;
        let offset = f64::from(unit(mix(self.region ^ EVEN_LANE, u64::from(lane))));
        (offset + sequence.term(step)).fract() as f32
    }

    /// How many seats the region was cut into: what a style that wants a
    /// number of its cards in a role, rather than a share, divides by (#549).
    pub(in crate::hair) fn count(self) -> usize {
        self.count as usize
    }

    /// Which lane of the strand mask this card is cut from (#340): the
    /// seat's, where it was the root's position's (`mask::lane_of`).
    pub(in crate::hair) fn lane(self) -> u32 {
        (mix(self.key(), MASK_LANE) % u64::from(super::super::mask::LANES)) as u32
    }
}

/// Two numbers mixed into one, every bit of each reaching every bit of the
/// result: `SplitMix64`'s finaliser over the pair.
fn mix(one: u64, two: u64) -> u64 {
    let mut z = one
        ^ two
            .wrapping_add(0x9E37_79B9_7F4A_7C15)
            .wrapping_mul(0xD1B5_4A32_D192_ED03);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The top 24 bits of `bits` as a number in `[0, 1)`.
fn unit(bits: u64) -> f32 {
    (bits >> 40) as f32 / (1u64 << 24) as f32
}

/// How many more draws a sector gets than a face does, to land inside itself.
///
/// A draw inside a face is rejected both by the mask's weight (as in
/// [`scatter`]) and by whether it fell in the sector, and the second is the
/// harder test at the back of a head where a face spans a sector and a half.
///
/// Provenance: **derived** from the face-to-sector ratio on the default head.
const SECTOR_TRIES: usize = 4;

/// Scatters `count` roots over one region, one per sector of azimuth.
///
/// **For a style whose root is a meridian rather than a point** — see
/// [`super::Seating`]. The sectors are stratified round the head with a
/// jitter inside each, exactly as [`scatter`] stratifies area, so the
/// spacing cannot leave the bald wedge a uniform draw does and cannot comb
/// into a perfect fan the way a grid does. Within its sector a root is seated
/// exactly as [`scatter`] seats one — in one of the region's own faces, drawn
/// by area times the mask's weight and rejection-sampled inside it — so it is
/// on the built surface by construction and the density across the region's
/// height still follows the mask.
///
/// **In a face and not on a vertex**, because a built head's vertices sit in
/// columns: seated on the nearest vertex, two sectors in three picked the same
/// column and the sheet had the same gaps it had before, one card to the
/// left. A face has extent, so an azimuth inside one is continuous.
///
/// Azimuth is measured about the head's own origin, which is what a scalp
/// style measures it about; a sector that claims no face at all is widened
/// until it does rather than dropped, because a style that roots by meridian
/// has already said it wants the whole circumference covered.
///
/// Sectors run from the back of the head round, and like [`scatter`] this
/// takes exactly one number from `stream` and seats each sector from a stream
/// of its own (#532), so a change to the skin in one sector re-seats that
/// sector alone.
#[must_use]
pub fn meridians(
    mesh: &PolyMesh,
    rig: &Rig,
    weights: &SkinWeights,
    follicles: &Follicles,
    follicle: Follicle,
    count: usize,
    stream: &mut Pcg64Mcg,
) -> Vec<Root> {
    let region = stream.random::<u64>();
    unseated(meridian_seats(
        mesh, rig, weights, follicles, follicle, count, region,
    ))
}

/// [`meridians`], with each root's [`Seat`], from the region's key.
fn meridian_seats(
    mesh: &PolyMesh,
    rig: &Rig,
    weights: &SkinWeights,
    follicles: &Follicles,
    follicle: Follicle,
    count: usize,
    region: u64,
) -> Vec<(Root, Seat)> {
    if count == 0 {
        return Vec::new();
    }
    let origin = follicles.origin();
    let normals = mesh.shading_normals();
    // Every face the region touches: its centroid's azimuth, its claim on
    // the region (area times the mask's mean over its corners), its index.
    let mut patches: Vec<(f32, f32, usize)> = Vec::new();
    for face in 0..mesh.face_count() {
        let corners = &mesh.faces[face];
        if corners.len() < 3 {
            continue;
        }
        let centre = mesh.face_centroid(face);
        if rig.joints[rig.nearest_bone(centre).joint].zone != Zone::Head {
            continue;
        }
        let weight = corners
            .iter()
            .map(|corner| {
                follicles.weight_on(
                    follicle,
                    mesh.positions[*corner as usize] - origin,
                    normals[*corner as usize],
                )
            })
            .sum::<f32>()
            / corners.len() as f32;
        if weight <= f32::EPSILON {
            continue;
        }
        let claim = area_of(mesh, face) * weight;
        if claim <= f32::EPSILON {
            continue;
        }
        let local = centre - origin;
        patches.push((local.x.atan2(local.z), claim, face));
    }
    if patches.is_empty() {
        return Vec::new();
    }
    let sector = std::f32::consts::TAU / count as f32;
    let mut roots = Vec::with_capacity(count);
    for index in 0..count {
        let seat = Seat::new(region, index, count);
        let stream = &mut seat.stream();
        let jitter = stream.random_range(-0.5..0.5) * JITTER;
        let azimuth = sector * (index as f32 + 0.5 + jitter) - std::f32::consts::PI;
        // The sector's own half-width first, doubled until something is in it.
        let mut reach = sector * 0.5;
        let mut within: Vec<&(f32, f32, usize)> = Vec::new();
        while within.is_empty() && reach < std::f32::consts::PI {
            within = patches
                .iter()
                .filter(|(at, _, _)| {
                    let apart = (at - azimuth + std::f32::consts::PI)
                        .rem_euclid(std::f32::consts::TAU)
                        - std::f32::consts::PI;
                    apart.abs() <= reach
                })
                .collect();
            reach *= 2.0;
        }
        if within.is_empty() {
            continue;
        }
        // The sector is the half-width the search settled on, and the seat
        // itself has to be in it: a face at the back of a head is 24 mm
        // across, which is seventeen degrees at the head's radius, so a point
        // drawn inside a face whose CENTROID is in the sector can land a
        // sector and a half away — and three of them did, within three
        // degrees of one another, with a forty-degree gap beside them.
        let reach = reach * 0.5;
        let total: f32 = within.iter().map(|(_, claim, _)| claim).sum();
        let mut landed = None;
        let mut weight = 0.0;
        let mut fallback: Option<((Vec3, Vec3, VertexSkin), f32, bool)> = None;
        for _ in 0..RETRIES * SECTOR_TRIES {
            let mut want = stream.random_range(0.0..1.0) * total;
            let mut face = within[within.len() - 1].2;
            for (_, claim, candidate) in &within {
                if want <= *claim {
                    face = *candidate;
                    break;
                }
                want -= claim;
            }
            let drawn = inside(mesh, &normals, weights, face, stream);
            let local = drawn.0 - origin;
            let apart = (local.x.atan2(local.z) - azimuth + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            let here = follicles.weight_on(follicle, local, drawn.1);
            let near = apart.abs() <= reach;
            if here > f32::EPSILON
                && fallback.is_none_or(|(_, best, was)| (near, here) > (was, best))
            {
                fallback = Some((drawn, here, near));
            }
            if here > f32::EPSILON && near && here > stream.random_range(0.0..1.0) {
                landed = Some(drawn);
                weight = here;
                break;
            }
        }
        // **Every draw that landed on hair is kept as the fallback, the best
        // of them taken when none was accepted** (#532): in the sector before
        // out of it, then where the mask is strongest. Only the last draw was
        // kept, and where the mask is thin - over the ear, where the scalp
        // narrows to its hairline - the last draw often landed on none, and
        // the sector was dropped: two neighbours dropped over the ear were a
        // gap of three sectors on a crop.
        if landed.is_none()
            && let Some((drawn, here, _)) = fallback
        {
            landed = Some(drawn);
            weight = here;
        }
        let Some(landed) = landed else {
            continue;
        };
        roots.push((
            Root {
                at: landed.0 - origin,
                out: landed.1,
                weight,
                skin: landed.2,
            },
            seat,
        ));
    }
    roots
}

/// A point inside one face, and the surface normal there.
///
/// Fanned from the first corner and drawn over the fan by area, so a face that
/// subdivision left as a long thin quad is sampled evenly rather than favouring
/// whichever triangle came first.
pub(in crate::hair) fn inside(
    mesh: &PolyMesh,
    normals: &[Vec3],
    weights: &SkinWeights,
    face: usize,
    stream: &mut Pcg64Mcg,
) -> (Vec3, Vec3, VertexSkin) {
    let corners = &mesh.faces[face];
    let fan = corners.len() - 2;
    let areas: Vec<f32> = (0..fan)
        .map(|step| triangle_area(mesh, corners, step))
        .collect();
    let total: f32 = areas.iter().sum();
    let mut want = stream.random_range(0.0..1.0) * total.max(f32::EPSILON);
    let mut pick = 0;
    for (step, area) in areas.iter().enumerate() {
        if want <= *area {
            pick = step;
            break;
        }
        want -= area;
        pick = step;
    }
    let (one, two, three) = (
        corners[0] as usize,
        corners[pick + 1] as usize,
        corners[pick + 2] as usize,
    );
    // Uniform barycentric coordinates over a triangle: the square root is what
    // stops the sample bunching toward the first corner.
    let a: f32 = stream.random_range(0.0..1.0);
    let b: f32 = stream.random_range(0.0..1.0);
    let a = a.sqrt();
    let (u, v, w) = (1.0 - a, a * (1.0 - b), a * b);
    let at = mesh.positions[one] * u + mesh.positions[two] * v + mesh.positions[three] * w;
    let out = (normals[one] * u + normals[two] * v + normals[three] * w).normalize_or(Vec3::Y);
    // **The nearest corner's binding, taken whole rather than blended** (#207).
    // Two influence lists cannot be averaged entry by entry — they are sorted by
    // strength and index different joints, so entry `k` of one is a different
    // bone from entry `k` of the other, and the mean of the two is a joint list
    // nobody wrote. A clump is a few millimetres across on a face whose own
    // faces are larger than that, so the corner it sits nearest is the honest
    // answer and the blend it would have wanted is already in that corner's own
    // four weights.
    let nearest = if u >= v && u >= w {
        one
    } else if v >= w {
        two
    } else {
        three
    };
    (at, out, weights.vertices[nearest])
}

/// One triangle of a face's fan, by area.
fn triangle_area(mesh: &PolyMesh, corners: &[u32], step: usize) -> f32 {
    let one = mesh.positions[corners[step + 1] as usize] - mesh.positions[corners[0] as usize];
    let two = mesh.positions[corners[step + 2] as usize] - mesh.positions[corners[0] as usize];
    one.cross(two).length() * 0.5
}

/// A whole face's area.
pub(in crate::hair) fn area_of(mesh: &PolyMesh, face: usize) -> f32 {
    let corners = &mesh.faces[face];
    (0..corners.len() - 2)
        .map(|step| triangle_area(mesh, corners, step))
        .sum()
}
