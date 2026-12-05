//! The face's own landmark curves, in body space, for the painter's crease
//! lines (#502).
//!
//! A crease the painter draws as a line has to run where the face build put
//! the feature, on every face the sliders can make, so nothing here is a
//! hand-placed coordinate: each curve is read off the arithmetic or the
//! surgery that made its feature. The mouth's parting is the cut's own seam
//! ([`super::mouth`]); the nostril wing's crease and the crease under the lower
//! lip are the relief's own terms ([`super::relief::guides`]), and the fold
//! from the wing to the mouth's corner runs between the two landmarks the
//! relief anchors them to; the lid's crease is where the head's skin closes
//! over the upper lid's shell ([`super::eye`]); the line under the jaw is the
//! mandible's carved border ([`super::skull`]); and the ear's fold is the rim of
//! its built bowl ([`super::features`]).
//!
//! **Projected onto the built surface.** A curve the relief defines in the
//! face's own frame is a height and a width; where the skin stands there is
//! the built head's to say, so each point is found by casting a ray at the
//! mesh that was built - after the carve, the cut and every refinement - and a
//! texel's distance to the curve is then millimetres on the skin.
//!
//! **Left and right mirror by construction**: a curve on one side is found on
//! the body's left (`+x`) and reflected across the head's midline, so the two
//! lines are one line drawn twice, not two measurements that nearly agree.
//!
//! Every point carries the side its shade falls on - the occluded side, under
//! the part of the face that overhangs it - and the skin's normal there, which
//! the painter holds a texel's own normal against so that the far side of a
//! fold, the inside of the mouth or a lid is not mistaken for the skin the
//! curve lies on.
//!
//! **And the face's shine patches** (#504, [`patches`]): where the skin's
//! painter lowers the roughness, read off the same build and found on the
//! same surface - the nose's bridge and tip, the forehead over the brow's
//! crest, the lips, the lower lids and the cheekbones.

use glam::{Vec2, Vec3};

use super::canon::Canon;
use super::eye::{Eye, EyeParams, Eyes};
use super::features::{FaceParams, Features};
use super::mouth::Mouth;
use super::skull::HeadTraits;
use crate::mesh::PolyMesh;
use crate::rig::Rig;

/// Which landmark a curve follows: what the painter draws it with
/// (`texture::lines`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// The mouth's parting, weld to weld, along the upper edge of the cut.
    Parting,
    /// The crease where a nostril's wing meets the cheek.
    Nostril,
    /// The fold from the nostril's wing to the mouth's corner.
    Fold,
    /// The crease under the lower lip.
    Sulcus,
    /// The upper lid's crease, where the socket's skin closes over the lid.
    Lid,
    /// The mandible's lower border, along each side of the jaw.
    Jaw,
    /// The rim of an ear's bowl.
    Ear,
}

impl Kind {
    /// Every kind, in the order the painter's styles are listed.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 7] = [
        Self::Parting,
        Self::Nostril,
        Self::Fold,
        Self::Sulcus,
        Self::Lid,
        Self::Jaw,
        Self::Ear,
    ];
}

/// One point of a curve, in body space at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Point {
    /// Where it is, on the skin.
    pub(crate) at: Vec3,
    /// The unit direction, along the skin and across the curve, the line's
    /// shade falls toward: the occluded side.
    pub(crate) side: Vec3,
    /// The skin's unit normal here.
    pub(crate) normal: Vec3,
    /// How much of the line is drawn here, `0..1`: how much of its feature
    /// the face build cut at this point, so a line ends where its feature
    /// does.
    pub(crate) weight: f32,
}

/// One curve: an open polyline, or a closed one whose last point repeats its
/// first.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Guide {
    /// What it follows.
    pub(crate) kind: Kind,
    /// Its points, in order along it.
    pub(crate) points: Vec<Point>,
}

/// What one person's face was built from: everything [`of`] reads its curves
/// off.
pub(crate) struct Face<'a> {
    /// The body as built, at rest: carved, cut and refined.
    pub(crate) body: &'a PolyMesh,
    /// The rig the head hangs from.
    pub(crate) rig: &'a Rig,
    /// The head's ruler.
    pub(crate) canon: &'a Canon,
    /// The face axes the carve read.
    pub(crate) params: &'a FaceParams,
    /// The head's traits, which seat the mandible's border.
    pub(crate) traits: &'a HeadTraits,
    /// The mouth's cut, where there is one.
    pub(crate) mouth: Option<&'a Mouth>,
    /// The eyes and their lids, where there are any.
    pub(crate) eyes: Option<&'a Eyes>,
    /// The ears, where there are any.
    pub(crate) features: Option<&'a Features>,
}

/// How far round the head [`Caster`] keeps the body's triangles, in head
/// radii from the head's joint: the whole face, the ears and the jaw's
/// underside, with room. Provenance: **chosen**; the farthest a curve
/// reaches is the ear's rim, about 1.1 head radii out.
const CAST_REACH: f32 = 1.6;

/// The side of one of [`Caster`]'s cells, in metres. Provenance: **chosen**,
/// a few cells of the face's refined mesh (0.8 to 6.8 mm).
const CAST_CELL: f32 = 0.006;

/// How many azimuths the lid's crease is searched at, canthus to canthus.
/// Provenance: **chosen**: five degrees apart, under 1.5 mm of skin on the
/// default globe.
const LID_SAMPLES: usize = 25;

/// How many halvings each azimuth's search for the lid's crease takes:
/// 90 degrees to under a hundredth of one.
const LID_HALVINGS: usize = 14;

/// How far from the eye's pivot the crease the lid's search finds may lie,
/// in lid shells: it closes on where the skin crosses the shell, so a point
/// past this is a jump in the skin's reach, not a crossing. Provenance:
/// **chosen**: a tenth of the default globe's radius off the shell.
const LID_CLOSE: f32 = 1.1;

/// How many azimuths the line under the jaw is sampled at, dead ahead to the
/// side.
const JAW_SAMPLES: usize = 31;

/// How far round the line under the jaw runs, as the azimuth's cosine: to the
/// side, where the mandible's border turns up at its angle.
///
/// **Not as far as the carve's window reaches.** The window
/// ([`super::skull::jaw_window`]) still holds half its weight at about 99
/// degrees, and a line followed to 107 drew a level stroke under the ear's
/// lobe, behind the jaw's angle, in every side view (#502's critic).
/// Provenance: **chosen**.
const JAW_BEHIND: f32 = 0.0;

/// Where the line under the jaw starts to fade toward [`JAW_BEHIND`], as the
/// azimuth's cosine: from 70 degrees to none at the side, so the line ends at
/// the jaw's angle rather than stopping. Provenance: **chosen** (#502).
const JAW_FADE: f32 = 0.34;

/// How far either side of the nose's edge the wing's crease is looked for, in
/// metres: see [`groove`]. Provenance: **chosen** (#502): wider than the
/// tenth of a millimetre the single cast flipped over, and narrow beside the
/// cheek's fall away from the nose, so the groove's floor stays the deepest
/// skin in the window.
const GROOVE_REACH: f32 = 0.001;

/// In how many steps a side [`GROOVE_REACH`] is searched: casts a quarter of
/// a millimetre apart.
const GROOVE_STEPS: i32 = 4;

/// How far the fold from the wing to the mouth's corner bows outward, as a
/// share of the straight line between them.
///
/// **The one shape constant among the curves**, because the face carves no
/// fold: its ends are the relief's own landmarks, and a straight chord
/// between them reads as a ruled line where the fold on a face runs as a
/// shallow arc round the cheek's front. Provenance: **chosen by render**
/// (#502): a tenth reads as an arc at the close view and stays inside the
/// cheek's front on the narrow-nose, wide-mouth corner.
const FOLD_BOW: f32 = 0.10;

/// How many points the fold is sampled at.
const FOLD_SAMPLES: usize = 13;

/// How much of the fold is drawn `along` it, wing to corner, `0..1`: eased
/// in off the wing, held, and let go before the corner.
///
/// **Let go before the corner, because the fold is an age line.** It reads
/// at its top, beside the wing, on every face, and its lower end on a young
/// face is no line at all. Provenance: **chosen by render** (#502).
fn fold_weight(along: f32) -> f32 {
    super::step(0.0, 0.2, along) * super::step(1.0, 0.55, along)
}

/// The face's landmark curves in body space: see the module's docs.
///
/// Empty for a head with no surface near its joint to cast at.
#[must_use]
pub(crate) fn of(face: &Face<'_>) -> Vec<Guide> {
    let head = &face.rig.joints[face.canon.head];
    let centre = head.position;
    let caster = Caster::of(face.body, centre, CAST_REACH * head.radius);
    if caster.triangles.is_empty() {
        return Vec::new();
    }
    let mirror = |guide: &Guide| Guide {
        kind: guide.kind,
        points: guide
            .points
            .iter()
            .map(|point| Point {
                at: Vec3::new(2.0 * centre.x - point.at.x, point.at.y, point.at.z),
                side: point.side * Vec3::new(-1.0, 1.0, 1.0),
                normal: point.normal * Vec3::new(-1.0, 1.0, 1.0),
                weight: point.weight,
            })
            .collect(),
    };
    let mut guides = Vec::new();
    let paired = |guide: Option<Guide>, guides: &mut Vec<Guide>| {
        if let Some(guide) = guide {
            guides.push(mirror(&guide));
            guides.push(guide);
        }
    };

    if let Some(mouth) = face.mouth {
        guides.extend(parting(face.body, mouth, centre));
    }

    let relief = super::relief::guides(face.canon, face.params);
    let far = 2.0 * CAST_REACH * head.radius;
    let front = |local: Vec2| {
        caster.cast(
            centre + Vec3::new(local.x, local.y, far * 0.5),
            Vec3::NEG_Z,
            far,
            false,
        )
    };
    // The wing's crease: its shade falls out onto the cheek the wing
    // stands off.
    paired(
        groove(Kind::Nostril, &relief.alar, &front, Vec3::X),
        &mut guides,
    );
    // The crease under the lower lip: under the lip that overhangs it.
    guides.extend(projected(Kind::Sulcus, &relief.sulcus, &front, Vec3::NEG_Y));
    // The fold from the wing to the corner: its shade falls in toward the
    // mouth, under the cheek that overhangs it.
    let fold: Vec<(Vec2, f32)> = {
        let (from, to) = (relief.wing, relief.corner);
        let chord = to - from;
        let out = Vec2::new(chord.y, -chord.x).normalize_or_zero();
        let out = if out.x < 0.0 { -out } else { out };
        let bow = from + chord * 0.5 + out * (FOLD_BOW * chord.length());
        (0..FOLD_SAMPLES)
            .map(|at| {
                let along = at as f32 / (FOLD_SAMPLES - 1) as f32;
                let rest = 1.0 - along;
                let point =
                    from * (rest * rest) + bow * (2.0 * rest * along) + to * (along * along);
                (point, fold_weight(along))
            })
            .collect()
    };
    paired(
        projected(Kind::Fold, &fold, &front, Vec3::NEG_X),
        &mut guides,
    );

    if let Some(eyes) = face.eyes {
        paired(lid(&caster, &eyes.left, &eyes.params, centre), &mut guides);
    }

    paired(jaw(face, &caster, centre), &mut guides);

    if let Some(features) = face.features {
        // The `+x` ear, mirrored to the other: see `Features::build`.
        let left = features
            .ears
            .iter()
            .find(|ear| ear.positions.iter().map(|at| at.x).sum::<f32>() > 0.0);
        paired(left.and_then(|ear| helix(ear, centre)), &mut guides);
    }
    guides
}

/// The mouth's parting, weld to weld along the upper edge of the cut, its
/// shade falling down onto the lower lip the upper one overhangs.
///
/// The seam's own vertices, where the cut put them on the carved groove, and
/// so no cast: the skin's normal there is taken as the horizontal outward
/// from the head's axis, which is what the outer lips face and the pocket's
/// roof and floor do not.
fn parting(body: &PolyMesh, mouth: &Mouth, centre: Vec3) -> Option<Guide> {
    let chain: Vec<Vec3> = std::iter::once(mouth.welds[0])
        .chain(mouth.upper.iter().copied())
        .chain(std::iter::once(mouth.welds[1]))
        .map(|vertex| body.positions.get(vertex as usize).copied())
        .collect::<Option<_>>()?;
    let normals: Vec<Vec3> = chain
        .iter()
        .map(|&at| {
            Vec3::new(at.x - centre.x, 0.0, at.z - centre.z)
                .try_normalize()
                .unwrap_or(Vec3::Z)
        })
        .collect();
    finished(
        Kind::Parting,
        &chain,
        &normals,
        &vec![1.0; chain.len()],
        |_| Vec3::NEG_Y,
    )
}

/// A curve given head-local `(x, y)` with weights, each point found on the
/// skin by `cast`, its shade falling toward `hint`. Points the cast misses
/// are dropped.
fn projected(
    kind: Kind,
    curve: &[(Vec2, f32)],
    cast: &impl Fn(Vec2) -> Option<(Vec3, Vec3)>,
    hint: Vec3,
) -> Option<Guide> {
    let mut at = Vec::with_capacity(curve.len());
    let mut normals = Vec::with_capacity(curve.len());
    let mut weights = Vec::with_capacity(curve.len());
    for &(local, weight) in curve {
        if let Some((point, normal)) = cast(local) {
            at.push(point);
            normals.push(normal);
            weights.push(weight);
        }
    }
    finished(kind, &at, &normals, &weights, |_| hint)
}

/// A groove's curve given head-local `(x, y)` with weights, its shade
/// falling toward `hint`: at each point the deepest skin `cast` finds across
/// a window of [`GROOVE_REACH`] either side in `x`, its normal the window's
/// normals averaged. Points where every cast misses are dropped.
///
/// **The deepest skin across the edge, not the first a ray from in front
/// meets there.** The wing's crease lies at the nose's edge, where a ray from
/// in front grazes the wing's flank: shifted a tenth of a millimetre it met
/// the flank, facing out, or passed it to the cheek's wall of the groove,
/// facing in and 4 mm farther back. The curve zigzagged between the two
/// walls, and the side its shade fell on and the skin it was drawn on
/// flipped with it, two segments of it shading their open side more than
/// their occluded one (#502). Across the window the deepest hit is the
/// groove's floor, and the walls' normals averaged face out of the groove,
/// so the line lies on its floor and its skirt falls on the cheek.
fn groove(
    kind: Kind,
    curve: &[(Vec2, f32)],
    cast: &impl Fn(Vec2) -> Option<(Vec3, Vec3)>,
    hint: Vec3,
) -> Option<Guide> {
    let mut at = Vec::with_capacity(curve.len());
    let mut normals = Vec::with_capacity(curve.len());
    let mut weights = Vec::with_capacity(curve.len());
    for &(local, weight) in curve {
        let mut deepest: Option<Vec3> = None;
        let mut facing = Vec3::ZERO;
        for step in -GROOVE_STEPS..=GROOVE_STEPS {
            let shift = Vec2::new(GROOVE_REACH * step as f32 / GROOVE_STEPS as f32, 0.0);
            if let Some((point, normal)) = cast(local + shift) {
                facing += normal;
                if deepest.is_none_or(|best| point.z < best.z) {
                    deepest = Some(point);
                }
            }
        }
        if let Some(point) = deepest {
            at.push(point);
            normals.push(facing.try_normalize().unwrap_or(Vec3::Z));
            weights.push(weight);
        }
    }
    finished(kind, &at, &normals, &weights, |_| hint)
}

/// The upper lid's crease on the `+x` eye: at each azimuth between the
/// canthi, where the head's skin, read outward from the eye's pivot, first
/// stands farther out than the lid shell's outer surface - the line along
/// which the socket's skin closes over the lid. Its shade falls down toward
/// the lid; its weight eases to nothing at the canthi, where the two lids
/// meet and the fold runs out.
///
/// Searched by halving between the lid's own margin, where the lid shows and
/// the skin lies under its shell, and straight up, where the skin covers it;
/// an azimuth where the two ends do not disagree has no crease and is left
/// out.
fn lid(caster: &Caster, eye: &Eye, params: &EyeParams, centre: Vec3) -> Option<Guide> {
    let pivot = centre + eye.pivot;
    let shell = eye.shell();
    let canthus = Eye::canthus();
    let toward = |azimuth: f32, elevation: f32| {
        let (sin, cos) = azimuth.sin_cos();
        let band = elevation.cos();
        eye.rest * Vec3::new(sin * band, elevation.sin(), cos * band)
    };
    let reach = |azimuth: f32, elevation: f32| {
        caster.cast(pivot, toward(azimuth, elevation), 4.0 * shell, true)
    };
    let covers = |azimuth: f32, elevation: f32| {
        reach(azimuth, elevation).is_none_or(|(at, _)| (at - pivot).length() >= shell)
    };
    let mut at = Vec::new();
    let mut normals = Vec::new();
    let mut weights = Vec::new();
    for sample in 0..LID_SAMPLES {
        let azimuth = canthus * (2.0 * sample as f32 / (LID_SAMPLES - 1) as f32 - 1.0);
        let (mut low, mut high) = (
            eye.upper_margin(azimuth, params.aperture),
            std::f32::consts::FRAC_PI_2,
        );
        if covers(azimuth, low) || !covers(azimuth, high) {
            continue;
        }
        for _ in 0..LID_HALVINGS {
            let middle = 0.5 * (low + high);
            if covers(azimuth, middle) {
                high = middle;
            } else {
                low = middle;
            }
        }
        // Where the reach jumps rather than crosses - a ray past the socket
        // that lands on the bridge of the nose - the halving closes on the
        // jump, and the skin it finds is nowhere near the lid.
        let Some((point, normal)) = reach(azimuth, high)
            .filter(|(point, _)| (*point - pivot).length() <= LID_CLOSE * shell)
        else {
            continue;
        };
        at.push(point);
        normals.push(normal);
        weights.push(super::step(canthus, 0.6 * canthus, azimuth.abs()));
    }
    let lid_side = |point: Vec3| pivot - point;
    finished(Kind::Lid, &at, &normals, &weights, lid_side)
}

/// The mandible's lower border along the `+x` side of the jaw: at each
/// azimuth, the skin straight out from the head's axis at the height the
/// skull carved the border to there ([`super::skull::border`]), weighted by
/// the carve's own window ([`super::skull::jaw_window`]), so the line runs
/// where the jaw turns under and fades where the chin and the neck take
/// over, and ends at the jaw's angle ([`JAW_BEHIND`], [`JAW_FADE`]). Its
/// shade falls under the jaw.
fn jaw(face: &Face<'_>, caster: &Caster, centre: Vec3) -> Option<Guide> {
    let head = face.canon.head;
    let far = CAST_REACH * face.rig.joints[head].radius;
    let mut at = Vec::new();
    let mut normals = Vec::new();
    let mut weights = Vec::new();
    for sample in 0..JAW_SAMPLES {
        let facing = 1.0 - (1.0 - JAW_BEHIND) * sample as f32 / (JAW_SAMPLES - 1) as f32;
        let side = (1.0 - facing * facing).max(0.0).sqrt();
        let weight =
            super::skull::jaw_window(facing, side) * super::step(JAW_BEHIND, JAW_FADE, facing);
        let height = super::skull::border(
            face.rig,
            head,
            face.traits,
            super::skull::border_raise(facing),
        );
        let from = centre + Vec3::Y * height;
        let Some((point, normal)) = caster.cast(from, Vec3::new(side, 0.0, facing), far, true)
        else {
            continue;
        };
        at.push(point);
        normals.push(normal);
        weights.push(weight);
    }
    finished(Kind::Jaw, &at, &normals, &weights, |_| Vec3::NEG_Y)
}

/// The fold round an ear's bowl, on the ear the body's left (`+x`) wears:
/// the inner surface's rim, its shade falling into the bowl toward the inner
/// pole. See [`super::features::helix`].
///
/// The bowl's normal at each rim point is the inner surface's own, across
/// the rim and the ring inside it, turned to face the bowl's open side: from
/// the outer pole toward the inner one, which is the way the cap's concave
/// side looks.
fn helix(ear: &PolyMesh, centre: Vec3) -> Option<Guide> {
    let helix = super::features::helix(ear)?;
    let rim: Vec<Vec3> = helix.rim.iter().map(|&at| at + centre).collect();
    let open = helix.inner_pole - helix.outer_pole;
    let normals: Vec<Vec3> = (0..rim.len())
        .map(|at| {
            let inward = helix.inside[at] + centre - rim[at];
            let normal = tangent(&rim, at).cross(inward).normalize_or_zero();
            if normal.dot(open) < 0.0 {
                -normal
            } else {
                normal
            }
        })
        .collect();
    let pole = helix.inner_pole + centre;
    finished(
        Kind::Ear,
        &rim,
        &normals,
        &vec![1.0; rim.len()],
        move |at| pole - at,
    )
}

/// A guide of `kind` through `at`, with the skin's `normals` there and the
/// line's `weights`, each point's shade falling across the curve toward the
/// side `hint` gives at that point. `None` with fewer than two points.
fn finished(
    kind: Kind,
    at: &[Vec3],
    normals: &[Vec3],
    weights: &[f32],
    hint: impl Fn(Vec3) -> Vec3,
) -> Option<Guide> {
    if at.len() < 2 {
        return None;
    }
    let points = (0..at.len())
        .map(|index| {
            let normal = normals[index];
            let across = normal.cross(tangent(at, index)).normalize_or_zero();
            let side = if across.dot(hint(at[index])) < 0.0 {
                -across
            } else {
                across
            };
            Point {
                at: at[index],
                side,
                normal,
                weight: weights[index].clamp(0.0, 1.0),
            }
        })
        .collect();
    Some(Guide { kind, points })
}

/// The unit direction along polyline `at` at its point `index`: from the
/// point before to the point after, one-sided at the ends.
fn tangent(at: &[Vec3], index: usize) -> Vec3 {
    let before = at[index.saturating_sub(1)];
    let after = at[(index + 1).min(at.len() - 1)];
    (after - before).normalize_or_zero()
}

/// The triangles of the body near the head, binned in a grid, for casting
/// rays at the built surface.
///
/// Deterministic: cells hold triangles in the order the mesh lists them, and
/// a cast keeps the nearest hit, ties to the first listed.
struct Caster {
    /// Each kept triangle's corners, fanned from each face's first.
    triangles: Vec<[Vec3; 3]>,
    /// The grid's lowest corner.
    origin: Vec3,
    /// How many cells along each axis.
    cells: [usize; 3],
    /// Where each cell's triangles start in `items`, and one past the last.
    starts: Vec<u32>,
    /// The triangles of each cell, cell by cell.
    items: Vec<u32>,
}

impl Caster {
    /// The triangles of `mesh` whose corners all lie within `reach` of
    /// `centre`.
    fn of(mesh: &PolyMesh, centre: Vec3, reach: f32) -> Self {
        let near = |vertex: u32| {
            mesh.positions
                .get(vertex as usize)
                .is_some_and(|at| (*at - centre).length_squared() <= reach * reach)
        };
        let mut triangles = Vec::new();
        for face in &mesh.faces {
            if face.len() < 3 || !face.iter().all(|&vertex| near(vertex)) {
                continue;
            }
            let at = |corner: usize| mesh.positions[face[corner] as usize];
            for corner in 1..face.len() - 1 {
                triangles.push([at(0), at(corner), at(corner + 1)]);
            }
        }
        // Over the kept triangles' own bounds, which on a head are well
        // inside the sphere they were kept from.
        let (lo, hi) = triangles.iter().flatten().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), &at| (lo.min(at), hi.max(at)),
        );
        let origin = lo - Vec3::splat(CAST_CELL);
        let cells = ((hi - lo) / CAST_CELL + 3.0)
            .max(Vec3::ONE)
            .to_array()
            .map(|count| count as usize);
        let total = cells[0] * cells[1] * cells[2];
        // A triangle is binned wherever its bounds, grown by a quarter of a
        // cell, reach: a cast samples its ray every half cell, so a sample is
        // never more than a quarter cell from where the ray meets the
        // triangle, and the cell it lands in holds it.
        let grow = 0.25 * CAST_CELL;
        let span = |triangle: &[Vec3; 3]| {
            let lo = triangle[0].min(triangle[1]).min(triangle[2]) - Vec3::splat(grow);
            let hi = triangle[0].max(triangle[1]).max(triangle[2]) + Vec3::splat(grow);
            (
                cell_of(origin, cells, lo, true),
                cell_of(origin, cells, hi, true),
            )
        };
        let mut counts = vec![0u32; total + 1];
        let each = |triangle: &[Vec3; 3], visit: &mut dyn FnMut(usize)| {
            let (lo, hi) = span(triangle);
            if let (Some(lo), Some(hi)) = (lo, hi) {
                for z in lo[2]..=hi[2] {
                    for y in lo[1]..=hi[1] {
                        for x in lo[0]..=hi[0] {
                            visit((z * cells[1] + y) * cells[0] + x);
                        }
                    }
                }
            }
        };
        for triangle in &triangles {
            each(triangle, &mut |cell| counts[cell + 1] += 1);
        }
        for cell in 0..total {
            counts[cell + 1] += counts[cell];
        }
        let starts = counts;
        let mut fill = starts.clone();
        let mut items = vec![0u32; starts[total] as usize];
        for (index, triangle) in triangles.iter().enumerate() {
            each(triangle, &mut |cell| {
                items[fill[cell] as usize] = index as u32;
                fill[cell] += 1;
            });
        }
        Self {
            triangles,
            origin,
            cells,
            starts,
            items,
        }
    }

    /// Where the ray from `from` along the unit `toward` first meets the
    /// surface within `far`, and the surface's unit normal there: turned to
    /// face along the ray if `from` is `inside` the surface, which a ray
    /// leaving it crosses outward, and back along it otherwise.
    fn cast(&self, from: Vec3, toward: Vec3, far: f32, inside: bool) -> Option<(Vec3, Vec3)> {
        let step = 0.5 * CAST_CELL;
        let mut nearest: Option<(f32, usize)> = None;
        let mut last = usize::MAX;
        let mut along = 0.0f32;
        while along <= far {
            if nearest.is_some_and(|(hit, _)| along > hit + step) {
                break;
            }
            if let Some([x, y, z]) = cell_of(self.origin, self.cells, from + toward * along, false)
            {
                let cell = (z * self.cells[1] + y) * self.cells[0] + x;
                if cell != last {
                    last = cell;
                    let span = self.starts[cell] as usize..self.starts[cell + 1] as usize;
                    for &index in &self.items[span] {
                        let [a, b, c] = self.triangles[index as usize];
                        if let Some(hit) = crossing(from, toward, a, b, c)
                            && hit <= far
                            && nearest.is_none_or(|(best, was)| {
                                hit < best || (hit == best && (index as usize) < was)
                            })
                        {
                            nearest = Some((hit, index as usize));
                        }
                    }
                }
            }
            along += step;
        }
        let (hit, index) = nearest?;
        let [a, b, c] = self.triangles[index];
        let normal = (b - a).cross(c - a).try_normalize()?;
        let outward = if inside { toward } else { -toward };
        let normal = if normal.dot(outward) < 0.0 {
            -normal
        } else {
            normal
        };
        Some((from + toward * hit, normal))
    }
}

/// The cell of a grid at `origin` of `cells` cells of [`CAST_CELL`] that
/// `at` lies in, clamped into the grid if `clamp`, otherwise `None` outside
/// it.
fn cell_of(origin: Vec3, cells: [usize; 3], at: Vec3, clamp: bool) -> Option<[usize; 3]> {
    let local = (at - origin) / CAST_CELL;
    let mut out = [0usize; 3];
    for axis in 0..3 {
        let value = local[axis].floor();
        let top = (cells[axis] - 1) as f32;
        if !clamp && !(0.0..=top).contains(&value) {
            return None;
        }
        out[axis] = value.clamp(0.0, top) as usize;
    }
    Some(out)
}

/// How far along the unit ray from `origin` it crosses triangle `a b c`,
/// either face: Moller and Trumbore's test. `None` behind the origin or
/// beside the triangle.
fn crossing(origin: Vec3, ray: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (one, two) = (b - a, c - a);
    let p = ray.cross(two);
    let det = one.dot(p);
    if det.abs() < 1e-14 {
        return None;
    }
    let inverse = 1.0 / det;
    let t = origin - a;
    let u = t.dot(p) * inverse;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = t.cross(one);
    let v = ray.dot(q) * inverse;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let distance = two.dot(q) * inverse;
    (distance > 1e-7).then_some(distance)
}

/// Which of the face's shine patches a [`Patch`] is (#504): where the skin's
/// painter makes the skin smoother, so the real lights place a highlight
/// there (`texture::shine`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Gloss {
    /// The forehead and the nose's bridge: the T-zone.
    Tzone,
    /// The nose's tip.
    Tip,
    /// The lips.
    Lips,
    /// The lower lids.
    Lids,
    /// The cheekbones.
    Cheeks,
}

impl Gloss {
    /// Every kind, in the order the painter's factors are listed.
    pub(crate) const ALL: [Self; 5] =
        [Self::Tzone, Self::Tip, Self::Lips, Self::Lids, Self::Cheeks];
}

/// One point of a [`Patch`], in body space at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spot {
    /// Where it is, on the skin.
    pub(crate) at: Vec3,
    /// How much of the patch is laid here, `0..1`.
    pub(crate) weight: f32,
    /// How far round it the patch is laid at full strength, in metres.
    pub(crate) core: f32,
    /// How far past the core it fades to nothing, in metres.
    pub(crate) falloff: f32,
}

/// One shine patch: a polyline on the skin, or a single point, on the `+x`
/// half of the face and its midline, which the painter mirrors to the other
/// half by folding the texel it asks about across [`Patches::middle`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Patch {
    /// What it is.
    pub(crate) kind: Gloss,
    /// Its points, in order along it.
    pub(crate) spots: Vec<Spot>,
}

/// The face's shine patches and the plane they mirror across: see
/// [`patches`].
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Patches {
    /// Every patch, kind by kind.
    pub(crate) patches: Vec<Patch>,
    /// The head's midline, `x` in body space.
    pub(crate) middle: f32,
}

/// How far round the T-zone's line it is laid at full strength and then how
/// far it fades, in eye-widths: down the nose's bridge, and over the
/// forehead. Provenance: **chosen** (#504), from the anatomy the research
/// names (the forehead and the bridge, lines 18 to 22): on the default face
/// (an eye-width of 27.6 mm) the bridge's core is 2.8 mm and its fade
/// 6.9 mm, so the patch stays on the bridge's ridge, whose half-width is
/// 7.5 to 8 mm; the forehead's core is 9.7 mm and its fade 15 mm, so its
/// band reaches from about 11 mm to 61 mm above the eye line, the brow's
/// crest to the hairline. **Judged by render.**
const TZONE_BRIDGE: (f32, f32) = (0.10, 0.25);
/// See [`TZONE_BRIDGE`].
const TZONE_BROW: (f32, f32) = (0.35, 0.55);

/// How high over the eye line the forehead's band runs, in the brow crest's
/// own rise above it: once more above the crest. Provenance: **chosen**
/// (#504): 36 mm above the eye line on the default face, the middle of the
/// forehead between the crest (18 mm) and the hairline.
const TZONE_HEIGHT: f32 = 2.0;

/// How many points the T-zone's line takes down the bridge, up the
/// forehead's middle and across its band, each. Provenance: **chosen**: a
/// chord between two cast points stands under a millimetre off the skin.
const TZONE_SAMPLES: usize = 7;

/// The nose's tip's core and fade, in eye-widths: 3.3 mm and 8.3 mm on the
/// default face, about the lobule over the alar cartilages. Provenance:
/// **chosen** (#504), **judged by render**.
const TIP_REACH: (f32, f32) = (0.12, 0.30);

/// Each lip's core and fade round its middle, in the lip stack's own height
/// (the relief's `plump`, 13.7 mm on the default face): 2.7 mm and 4.8 mm,
/// so a lip's patch fades out before the parting's groove, which the crease
/// lines roughen instead, and runs a little past its vermilion border: by
/// head height on the default face the upper patch stands at about 0.6 of
/// its mask on its border and reaches about 2.5 mm onto the skin above it,
/// the lower at about 0.9 and 3.7 mm onto the chin, less where the lip
/// curves back. Provenance: **chosen** (#504), **judged by render**.
const LIP_REACH: (f32, f32) = (0.20, 0.35);

/// The lower lid's core and fade round its line, in eye-widths: 1.1 mm and
/// 5 mm on the default face, the lid's own skin below its margin and no
/// farther than the upper lid. Provenance: **chosen** (#504), **judged by
/// render**.
const LID_REACH: (f32, f32) = (0.04, 0.18);

/// How far under the lower lid's margin its line runs, in radians of the
/// eye's elevation: about 2 mm on the lid shell's outer face. Provenance:
/// **chosen** (#504).
const LID_BELOW: f32 = 0.15;

/// Where the cheekbone's patch sits, in eye-widths out from the pupil and as
/// a share of the way from the eye line down to the nose's wing; and its
/// core and fade, in eye-widths: 7 mm out from the pupil, under the outer
/// half of the eye and a little under halfway down to the wing, the malar
/// eminence, with a core of 5.5 mm and a fade of 14 mm on the default face.
/// Provenance: **chosen** (#504); the research names the cheekbones among
/// the places that shine (line 3) and gives no number. The painter leaves
/// the patch at a factor of one (`texture::shine::FACTOR`).
const CHEEK_OUT: f32 = 0.25;
/// See [`CHEEK_OUT`].
const CHEEK_DOWN: f32 = 0.45;
/// See [`CHEEK_OUT`].
const CHEEK_REACH: (f32, f32) = (0.20, 0.50);

/// The face's shine patches in body space (#504): the T-zone down the nose's
/// bridge and over the forehead, the nose's tip, the middle of each lip, the
/// lower lids and the cheekbones, each on the `+x` half and its midline.
///
/// **Read off the face build, never placed by hand**, as the crease lines
/// are: the bridge runs from the relief's root to its tip, the forehead's
/// band rides the brow's own crest, the lips follow the relief's two lobes
/// on its dipping mouth line, the lids their own margin on the lid shell,
/// and the cheekbone sits off the pupil and the nose's wing. Every point but
/// the lids' is cast onto the built surface from in front; the lids' lie on
/// the shell, which the head's skin closes over. Sizes are in the face's
/// own rulers, so a patch is the same share of every face the sliders make.
///
/// Empty for a head with no surface near its joint to cast at.
#[must_use]
pub(crate) fn patches(face: &Face<'_>) -> Patches {
    let head = &face.rig.joints[face.canon.head];
    let centre = head.position;
    let caster = Caster::of(face.body, centre, CAST_REACH * head.radius);
    if caster.triangles.is_empty() {
        return Patches::default();
    }
    let unit = face.canon.unit;
    let relief = super::relief::guides(face.canon, face.params);
    let far = 2.0 * CAST_REACH * head.radius;
    let front = |local: Vec2| {
        caster
            .cast(
                centre + Vec3::new(local.x, local.y, far * 0.5),
                Vec3::NEG_Z,
                far,
                false,
            )
            .map(|(at, _)| at)
    };
    let spot = |at: Vec3, weight: f32, (core, falloff): (f32, f32)| Spot {
        at,
        weight,
        core,
        falloff,
    };
    let mut patches = Vec::new();
    let mut add = |kind: Gloss, spots: Vec<Spot>| {
        if !spots.is_empty() {
            patches.push(Patch { kind, spots });
        }
    };

    // The T-zone: up the bridge from the tip to the root, up the forehead's
    // middle to its band, and out along the band over the pupil.
    let (root, tip) = (relief.root, relief.tip);
    let band = face.canon.level + TZONE_HEIGHT * (relief.crest.y - face.canon.level);
    let last = (TZONE_SAMPLES - 1) as f32;
    let narrow = (unit * TZONE_BRIDGE.0, unit * TZONE_BRIDGE.1);
    let wide = (unit * TZONE_BROW.0, unit * TZONE_BROW.1);
    let mut tzone = Vec::new();
    for at in 0..TZONE_SAMPLES {
        let along = at as f32 / last;
        let local = Vec2::new(0.0, tip.y + (root.y - tip.y) * along);
        tzone.extend(front(local).map(|at| spot(at, 1.0, narrow)));
    }
    for at in 1..TZONE_SAMPLES {
        let along = at as f32 / last;
        let local = Vec2::new(0.0, root.y + (band - root.y) * along);
        let reach = (
            narrow.0 + (wide.0 - narrow.0) * along,
            narrow.1 + (wide.1 - narrow.1) * along,
        );
        tzone.extend(front(local).map(|at| spot(at, 1.0, reach)));
    }
    for at in 1..TZONE_SAMPLES {
        let along = at as f32 / last;
        let local = Vec2::new(relief.crest.x * along, band);
        tzone.extend(front(local).map(|at| spot(at, 1.0, wide)));
    }
    add(Gloss::Tzone, tzone);

    add(
        Gloss::Tip,
        front(tip)
            .map(|at| spot(at, 1.0, (unit * TIP_REACH.0, unit * TIP_REACH.1)))
            .into_iter()
            .collect(),
    );

    // Each lip along its middle, weighted by its own taper to the corner.
    let plump = relief.plump;
    for lip in &relief.lips {
        add(
            Gloss::Lips,
            lip.iter()
                .filter_map(|&(local, weight)| {
                    front(local)
                        .map(|at| spot(at, weight, (plump * LIP_REACH.0, plump * LIP_REACH.1)))
                })
                .collect(),
        );
    }

    // The lower lid, on the `+x` eye's shell, eased to nothing at the canthi
    // where the two lids meet.
    if let Some(eyes) = face.eyes {
        let eye = &eyes.left;
        let pivot = centre + eye.pivot;
        let shell = eye.shell();
        let canthus = Eye::canthus();
        let reach = (unit * LID_REACH.0, unit * LID_REACH.1);
        let spots = (0..LID_SAMPLES)
            .map(|sample| {
                let azimuth = canthus * (2.0 * sample as f32 / (LID_SAMPLES - 1) as f32 - 1.0);
                let elevation = eye.lower_margin(azimuth, eyes.params.aperture) - LID_BELOW;
                let (sin, cos) = azimuth.sin_cos();
                let band = elevation.cos();
                let toward = eye.rest * Vec3::new(sin * band, elevation.sin(), cos * band);
                let weight = super::step(canthus, 0.6 * canthus, azimuth.abs());
                spot(pivot + toward * shell, weight, reach)
            })
            .collect();
        add(Gloss::Lids, spots);
    }

    // The cheekbone, under the outer half of the `+x` eye.
    let level = face.canon.level;
    let cheek = Vec2::new(
        face.canon.apart + CHEEK_OUT * unit,
        level + CHEEK_DOWN * (relief.wing.y - level),
    );
    add(
        Gloss::Cheeks,
        front(cheek)
            .map(|at| spot(at, 1.0, (unit * CHEEK_REACH.0, unit * CHEEK_REACH.1)))
            .into_iter()
            .collect(),
    );

    Patches {
        patches,
        middle: centre.x,
    }
}
