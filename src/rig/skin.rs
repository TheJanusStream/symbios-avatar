//! Attaching a mesh to a rig.
//!
//! Because the same code generates both the skeleton and the surface, skin
//! weights can be derived analytically rather than solved for: every vertex is
//! near a known bone, and how near is exactly the influence that bone should
//! have. A general auto-rigger has to infer the skeleton from the mesh first,
//! which is the hard part — and it is a part we simply do not have.
//!
//! The falloff has bounded support, so a vertex is only influenced by bones that
//! can plausibly reach it. Raw distance weights are then **smoothed across the
//! surface**, which is what keeps a broad region like a torso from creasing
//! where two bones' influence meets — the classic failure of purely
//! distance-based weighting.
//!
//! # Which joint owns a bone
//!
//! A bone spans two joints, and only one of them deforms it. [`Pose::forward`]
//! places a joint at `positions[parent] + parent_rotation * offset`, so the
//! rotation stored at a joint turns that joint's *children* about it: rotating
//! a hip swings the thigh, and rotating a knee does not touch the thigh at all.
//! The joint that deforms the bone `parent → child` is therefore the **parent**
//! — the proximal end.
//!
//! [`Rig::bone`] names its segments by the distal end, because that is the
//! joint the segment leads into and there is exactly one of them. Binding has to
//! undo that: the weight a vertex earns from lying near the segment `hip → knee`
//! belongs to the **hip**, not to the knee.
//!
//! **Getting this wrong is what makes limbs bend like rope.** Binding the
//! thigh to the knee means flexing a knee rotates the thigh about the knee as
//! well, so the whole leg curves instead of hinging.
//!
//! A consequence worth stating, because it looks like a bug: **a leaf joint gets
//! no weight from the body's own surface.** A hand, a foot, a crown has no bone
//! leaving it, so nothing on the body is deformed by rotating one. That is
//! correct — those joints are position markers for the body, and they earn
//! their weight from the geometry *attached* at them, which is bound
//! separately.
//!
//! [`Pose::forward`]: crate::anim::Pose::forward

use glam::{Vec2, Vec3};
use std::collections::BTreeSet;

use super::Rig;
use crate::mesh::PolyMesh;
use crate::plan::{Limb, Zone};

/// How many bones may influence one vertex.
///
/// Four is what glTF, and every engine that reads it, expects per vertex.
pub const MAX_INFLUENCES: usize = 4;

/// One bone's hold on one vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Influence {
    /// Index of the influencing joint in [`Rig::joints`].
    pub joint: u16,
    /// How strongly it pulls, in `0..=1`.
    pub weight: f32,
}

impl Default for Influence {
    fn default() -> Self {
        Self {
            joint: 0,
            weight: 0.0,
        }
    }
}

/// Tuning for [`bind`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinConfig {
    /// How far a bone reaches, in multiples of its own radius.
    ///
    /// Larger values blend more bones together and soften joints; smaller ones
    /// keep influence local and crease more readily.
    pub reach: f32,
    /// Exponent on the falloff. Higher concentrates weight near the bone.
    pub falloff: f32,
    /// Surface smoothing passes applied to the raw distance weights.
    pub smoothing_iterations: usize,
    /// How far each pass moves a vertex toward its neighbours' average.
    pub smoothing_strength: f32,
}

impl Default for SkinConfig {
    fn default() -> Self {
        // Swept against the reference mannequin's own binding rather than
        // picked (#97). The two figures a bind is judged on are how many bones
        // hold a vertex — the reference averages 1.88, with 85% of its vertices
        // on two or fewer — and how much of a bone moves when the joint *after*
        // it turns, which the reference makes zero by giving the grandparent
        // bone no weight at all.
        //
        // Down from `reach: 2.6, smoothing_iterations: 3`, which averaged 3.12
        // bones per vertex with only 31% on two or fewer: three bones shared
        // the middle of every bone, and the ankle held 0.18 of the mid-thigh.
        // Measured across the sweep, at one smoothing pass:
        //
        // ```text
        //   reach   bones/vertex   <=2 bones   knee leak   area kept
        //    2.6        3.12          31%         13%        100%
        //    2.0        2.71          49%          6%        100%
        //    1.6        2.44          58%          3%        101%
        //    1.3        2.13          68%          2%         99%
        //    1.1        1.92          80%          1%         98%
        //    0.9        1.67          92%          0%         96%
        // ```
        //
        // 1.1 is where the locality lands on the reference; 0.9 overshoots it
        // and starts spending surface area on the inside of a fold. The area
        // column is why this is a floor rather than a preference — it is the
        // crease the smoothing exists to prevent, and it only becomes visible
        // below about 1.3. That it stays as high as 98% at all is dual
        // quaternion skinning doing its job; under matrices this column would
        // decide the value on its own.
        //
        // `falloff` and `smoothing_strength` were swept too and neither moved
        // anything worth having: 1.5 through 3.0 span 1.94 to 1.85 bones per
        // vertex, buying a percent of locality for a percent of area. They stay
        // where they were.
        Self {
            reach: 1.1,
            falloff: 2.0,
            smoothing_iterations: 1,
            smoothing_strength: 0.5,
        }
    }
}

/// Per-vertex bone influences.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkinWeights {
    /// Influences per vertex, normalised and sorted strongest first.
    pub vertices: Vec<[Influence; MAX_INFLUENCES]>,
}

impl SkinWeights {
    /// The joint holding `vertex` most strongly.
    #[must_use]
    pub fn dominant(&self, vertex: usize) -> u16 {
        self.vertices[vertex][0].joint
    }

    /// Which body zone each vertex belongs to.
    ///
    /// A vertex takes the zone of the **nearer end** of the bone holding it, not
    /// the bone's own joint. A bone spans two nodes that may sit in different
    /// zones — the thigh bone runs from pelvis to knee — and reading one end
    /// alone would label the whole crotch as thigh, and leave the root's zone
    /// with no surface at all.
    ///
    /// The dominant joint is the bone's *proximal* end (see the module docs), so
    /// the bone in question is one of those **leaving** it. A joint may have
    /// several — a pelvis has three — which is why the nearest has to be
    /// searched for rather than looked up.
    #[must_use]
    pub fn zone_map(&self, mesh: &PolyMesh, rig: &Rig) -> Vec<Zone> {
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); rig.len()];
        for joint in 0..rig.len() {
            if let Some(parent) = rig.joints[joint].parent {
                children[parent].push(joint);
            }
        }

        (0..self.vertices.len())
            .map(|vertex| {
                let joint = self.dominant(vertex) as usize;
                let here = rig.joints[joint];
                let position = mesh.positions[vertex];
                let nearest = children[joint]
                    .iter()
                    .map(|&child| {
                        let (distance, along) = distance_to_segment(
                            position,
                            here.position,
                            rig.joints[child].position,
                        );
                        (distance, along, child)
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                match nearest {
                    Some((_, along, child)) if along >= handover(rig, joint, child) => {
                        rig.joints[child].zone
                    }
                    _ => here.zone,
                }
            })
            .collect()
    }

    /// Whether every vertex's weights sum to one, within `tolerance`.
    #[must_use]
    pub fn is_normalized(&self, tolerance: f32) -> bool {
        self.vertices.iter().all(|influences| {
            let total: f32 = influences.iter().map(|i| i.weight).sum();
            (total - 1.0).abs() <= tolerance
        })
    }
}

/// The mouth-corner joints a rig carries, each `(corner, side sign, head)` —
/// empty when it carries none.
///
/// A corner is a skeleton-backed lone marker leaf off a non-marker parent,
/// off the midline and BELOW its parent joint — above it is a brow, and the
/// jaw is the marker chain.
///
/// Empty on a head its plan does not call human (#365): these are a human
/// face's corners, and a beast's head may carry marker leaves of its own.
pub(crate) fn mouth_corners(rig: &Rig) -> Vec<(usize, f32, usize)> {
    if !rig.anatomy.human_head() {
        return Vec::new();
    }
    (0..rig.len())
        .filter(|&joint| face_leaf(rig, joint) && !upper_leaf(rig, joint))
        .filter_map(|joint| {
            Some((
                joint,
                rig.joints[joint].position.x.signum(),
                rig.joints[joint].parent?,
            ))
        })
        .collect()
}

/// The brow joints a rig carries, each `(brow, side sign)` — the lone leaves
/// ABOVE the head joint, where [`mouth_corners`] finds the ones below. Empty,
/// as those are, on a head its plan does not call human (#365).
pub(crate) fn brow_joints(rig: &Rig) -> Vec<(usize, f32)> {
    if !rig.anatomy.human_head() {
        return Vec::new();
    }
    (0..rig.len())
        .filter(|&joint| face_leaf(rig, joint) && upper_leaf(rig, joint))
        .map(|joint| (joint, rig.joints[joint].position.x.signum()))
        .collect()
}

/// The joint the jaw swings on, if this rig carries the jaw's marker chain:
/// the parent of a marker whose parent is a marker, which is the jaw's tip.
///
/// Both in the head's zone (#374): a beast's foreleg carries its shoulder blade
/// and its shoulder as a run of markers inside the trunk, and talk and visemes
/// must not swing a leg.
pub(crate) fn jaw_pivot(rig: &Rig) -> Option<usize> {
    let facial = |joint: usize| rig.joints[joint].marker && rig.joints[joint].zone == Zone::Head;
    (0..rig.len()).find_map(|tip| {
        let pivot = rig.joints[tip].parent?;
        (facial(tip) && facial(pivot)).then_some(pivot)
    })
}

/// Whether `joint` is a skeleton-backed lone marker leaf off a non-marker
/// parent, off the midline — the shape every per-side face joint (a brow, a
/// mouth corner) has. `node.is_some()` excludes the lid joints, which are
/// attached after the first bind with no skeleton node behind them; the
/// jaw's chain is excluded by both ends (the pivot has a marker child, the
/// tip a marker parent).
fn face_leaf(rig: &Rig, joint: usize) -> bool {
    rig.joints[joint].marker
        && rig.joints[joint].node.is_some()
        && rig.joints[joint]
            .parent
            .is_some_and(|parent| !rig.joints[parent].marker)
        && !(0..rig.len())
            .any(|child| rig.joints[child].marker && rig.joints[child].parent == Some(joint))
        && rig.joints[joint].position.x != 0.0
}

/// Which family a face leaf belongs to: the upper pair are the brows, the lower
/// the mouth's corners.
///
/// Told by height among the leaves themselves and not against the head joint: a
/// corner turns about a point beside the nose, not about the corner, and where
/// that lies against the skull's own joint is the face's business.
fn upper_leaf(rig: &Rig, joint: usize) -> bool {
    let (low, high) = (0..rig.len())
        .filter(|&other| face_leaf(rig, other))
        .map(|other| rig.joints[other].position.y)
        .fold((f32::MAX, f32::MIN), |(low, high), y| {
            (low.min(y), high.max(y))
        });
    rig.joints[joint].position.y > (low + high) * 0.5
}

/// The lower lip's own corner joints, each `(joint, side sign)`: where the
/// jaw's hold and a smile's overlap.
///
/// A point there follows the jaw by one share and the smile by another, and
/// weights that add up to one cannot hold both at once. So the corner is two
/// joints on each side that turn alike, one hanging from the head
/// ([`mouth_corners`]) and one from the jaw, and a point is held by the
/// product of its two shares. Empty on a rig that has none.
pub(crate) fn jaw_corners(rig: &Rig) -> Vec<(usize, f32)> {
    let Some(pivot) = jaw_pivot(rig) else {
        return Vec::new();
    };
    rig.joints
        .iter()
        .enumerate()
        .filter(|(_, joint)| {
            joint.parent == Some(pivot) && joint.node.is_none() && joint.position.x != 0.0
        })
        .map(|(at, joint)| (at, joint.position.x.signum()))
        .collect()
}

/// Turns both joints of each mouth corner by `degrees`: toward a smile when
/// positive, toward a frown or a pout when negative.
///
/// A smile draws the corner up, out and back round the teeth. The axis leans
/// so that one turn does all three.
pub(crate) fn turn_corners(rig: &Rig, pose: &mut crate::anim::Pose, degrees: f32) {
    let corners = mouth_corners(rig)
        .into_iter()
        .map(|(joint, sign, _)| (joint, sign));
    for (joint, sign) in corners.chain(jaw_corners(rig)) {
        if let Some(rotation) = pose.rotations.get_mut(joint) {
            let axis = Vec3::new(SMILE_AXIS.x, SMILE_AXIS.y * sign, SMILE_AXIS.z * sign);
            *rotation = crate::det::Rot::axis_angle(axis, degrees.to_radians());
        }
    }
}

/// What the left mouth corner turns about, of unit length.
const SMILE_AXIS: Vec3 = Vec3::new(0.329_9, 0.429_9, 0.840_4);

/// Computes skin weights binding `mesh` to `rig`.
///
/// Every vertex ends up with at most [`MAX_INFLUENCES`] joints whose weights sum
/// to one, sorted strongest first.
///
/// Only [`crate::rig::Role::Deform`] joints are bound against. A rig may carry
/// joints the body is not made of — a spring chain down a lock of hair, a face
/// rig, a socket a prop hangs from — and the body's surface has to ignore every
/// one of them. Binding against a bone with no capsule behind it does not fail
/// loudly; it quietly attaches a patch of skin to something that was never
/// meant to move it.
///
#[must_use]
pub fn bind(mesh: &PolyMesh, rig: &Rig, config: &SkinConfig) -> SkinWeights {
    let vertices = mesh.positions.len();
    let joints = rig.len();
    let Some(first_deforming) = rig.deforming().next() else {
        return SkinWeights::default();
    };
    if vertices == 0 || joints == 0 {
        return SkinWeights::default();
    }

    // The limbs hung from a bridge (#374): a beast's, whose upper bones lie
    // inside its trunk as markers. See [`trunk_depth`] for what their skin
    // does differently.
    let bridged: Vec<Limb> = Limb::ALL
        .into_iter()
        .filter(|&limb| {
            rig.in_zone(Zone::UpperLimb(limb))
                .into_iter()
                .any(|joint| rig.joints[joint].marker)
        })
        .collect();
    let trunk: Vec<usize> = if bridged.is_empty() {
        Vec::new()
    } else {
        (0..joints)
            .filter(|&joint| {
                matches!(
                    rig.joints[joint].zone,
                    Zone::Pelvis | Zone::Abdomen | Zone::Chest
                ) && !rig.joints[joint].marker
            })
            .collect()
    };

    let mut dense = vec![0.0f32; vertices * joints];
    // Which limb each vertex is on, if any — read once for the gate below and
    // again after the smoothing, which can leak across a seam the gate closed.
    let mut limbs: Vec<Option<Limb>> = vec![None; vertices];
    for (vertex, &position) in mesh.positions.iter().enumerate() {
        let row = &mut dense[vertex * joints..(vertex + 1) * joints];
        let mut nearest = (f32::INFINITY, first_deforming);
        let mut nearest_limb: Option<(f32, usize)> = None;
        // Which body part this vertex is ON. See [`owner_of`]: for one bone
        // in the rig the answer decides which end of it turns this vertex.
        let mine = rig.joints[rig.nearest_bone(position).joint].zone;
        limbs[vertex] = mine.limb();

        // Iterated by *segment*, credited to the joint that deforms it. See the
        // module docs: `rig.bone(segment)` runs `parent → segment`, and it is
        // the parent's rotation that turns it.
        for segment in 0..joints {
            // A face's markers take their skin from the regions below; a
            // limb's are bones inside a beast's trunk (#374), and the skin
            // over a shoulder blade is the blade's to move.
            let facial = rig.joints[segment].marker && rig.joints[segment].zone.limb().is_none();
            if !rig.joints[segment].role.deforms() || facial {
                continue;
            }
            let (start, end) = rig.bone(segment);
            let (start_radius, end_radius) = rig.bone_radii(segment);
            let (distance, along) = distance_to_segment(position, start, end);
            let radius = start_radius + (end_radius - start_radius) * along;
            let owner = owner_of(rig, segment, mine, along, start.distance(end), position);
            if !rig.joints[owner].role.deforms() {
                continue;
            }
            // **The cross-limb gate** (#303). Within reach was the only test,
            // and a distance cannot tell one leg from the other: seed 7 rests
            // its feet 1.6 mm apart and 80 foot-band vertices carried up to
            // 0.411 from the OTHER leg's bones — dragged between the feet as
            // a walk separated them, the fuse-and-release the owner saw.
            // A bone of one limb may not hold a vertex of another; limb and
            // trunk stay open, because a thigh legitimately shares the crotch
            // with the pelvis and a quadruped's shoulder blends into its own
            // back. Gated BEFORE the nearest-bone fallback, so a vertex beyond
            // every bone's reach cannot fall back onto the wrong leg either.
            if crosses(limbs[vertex], rig.joints[owner].zone) {
                continue;
            }

            if distance < nearest.0 {
                nearest = (distance, owner);
            }
            if rig.joints[owner].zone.limb().is_some()
                && nearest_limb.is_none_or(|(closest, _)| distance < closest)
            {
                nearest_limb = Some((distance, owner));
            }
            let span = radius * config.reach;
            if span > 0.0 {
                // Several bones may leave one joint — a pelvis has three — and
                // a joint's hold on a vertex is the strongest of them rather
                // than their sum, which would give a crotch vertex twice the
                // pull of a thigh one for no reason but the topology above it.
                let base = (1.0 - distance / span).max(0.0);
                // **An integral falloff is multiplied, not raised** (found on
                // CI after #351). `powf` is the platform's libm, and one ulp of
                // it on these weights moved the jaw's binding far enough to
                // fold a sculpted chin at jaw 20; the default falloff is 2, and
                // a product is IEEE-exact everywhere - and the same bits a
                // correctly rounded `powf` gives, so no body moved.
                let pull = if config.falloff.fract() == 0.0 && config.falloff.abs() <= 8.0 {
                    base.powi(config.falloff as i32)
                } else {
                    base.powf(config.falloff)
                };
                row[owner] = row[owner].max(pull);
            }
        }

        // **A leg's skin below the trunk is the leg's** (#374). A beast's
        // upper arm and thigh run inside its trunk, whose bones are as wide
        // as the body, so their reach takes in the whole upper leg: measured
        // on the default dog, the trunk held 0.60 of the skin round the upper
        // arm and the shoulder 0.30, so a stride swung the arm out from under
        // a sleeve that stayed with the chest. Where the skin leaves the
        // trunk's own section the trunk lets go of it, over a band, so the
        // shoulder and the croup still blend into the back.
        if let Some(limb) = limbs[vertex].filter(|limb| bridged.contains(limb)) {
            let keep = 1.0
                - crate::face::smooth(
                    (trunk_depth(rig, &trunk, position) - TRUNK_HOLDS)
                        / (TRUNK_LETS_GO - TRUNK_HOLDS),
                );
            if keep < 1.0 {
                for (joint, weight) in row.iter_mut().enumerate() {
                    if rig.joints[joint].zone.limb().is_none() {
                        *weight *= keep;
                    }
                }
                if row.iter().all(|w| *w <= 0.0)
                    && let Some((_, owner)) = nearest_limb
                {
                    debug_assert_eq!(rig.joints[owner].zone.limb(), Some(limb));
                    row[owner] = 1.0;
                }
            }
        }

        // A vertex beyond every bone's reach still has to belong somewhere.
        if row.iter().all(|w| *w <= 0.0) {
            row[nearest.1] = 1.0;
        }

        normalize(row);
    }

    smooth(&mut dense, mesh, joints, config);

    // **Re-gated after the smoothing** (#303). Smoothing averages over mesh
    // adjacency, and the two legs are one mesh through the crotch — so a
    // thigh vertex a few edges from the seam picks up a little of the other
    // thigh's weight from its neighbours, which is the leak the gate exists
    // to close. Zeroed and renormalised; what a vertex loses goes back to the
    // bones that legitimately hold it.
    for (vertex, mine) in limbs.iter().enumerate() {
        if mine.is_none() {
            continue;
        }
        let row = &mut dense[vertex * joints..(vertex + 1) * joints];
        let mut leaked = false;
        for (joint, weight) in row.iter_mut().enumerate() {
            if *weight > 0.0 && crosses(*mine, rig.joints[joint].zone) {
                *weight = 0.0;
                leaked = true;
            }
        }
        if leaked {
            normalize(row);
        }
    }

    SkinWeights {
        vertices: (0..vertices)
            .map(|vertex| strongest(&dense[vertex * joints..(vertex + 1) * joints]))
            .collect(),
    }
}

/// How far along the bone from `joint` to its `child` a vertex held by
/// `joint` takes the child's zone, for [`SkinWeights::zone_map`]: halfway, on
/// every bone but a tail's dock.
///
/// **A dock is the trunk's until the tail leaves it** (#375). A beast's tail
/// is set on the back of its croup, and the bone the rig runs to it from the
/// pelvis's centre lies inside the croup for most of its length: zoned at
/// halfway, the skin over the rump was the tail's, so the coat painted a
/// tail's rings across it and the tail's brush grew out of it - the flap
/// the probe saw on a cat's croup. The tail's zone starts a root's radius
/// short of the root, where its surface does.
///
/// **And never where the dock is a marker** (#426): a bird's bony tail is a
/// stub of markers under its rump that draws nothing of its own (its visible
/// tail is the fan), so the skin past its root is the rump's, and handed to
/// the tail a stored coat would paint the tail's colour across it.
fn handover(rig: &Rig, joint: usize, child: usize) -> f32 {
    let (parent, dock) = (&rig.joints[joint], &rig.joints[child]);
    if dock.zone != Zone::Tail || !matches!(parent.zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest)
    {
        return 0.5;
    }
    if dock.marker {
        return f32::INFINITY;
    }
    let length = parent.position.distance(dock.position);
    (1.0 - dock.radius / length.max(f32::EPSILON)).max(0.5)
}

/// How deep in the trunk's own section a beast's skin lies at which the trunk
/// begins to let a leg's skin go, and where it has let it go: see
/// [`trunk_depth`]. The skin of the trunk itself measures about 0.9, the
/// subdivided surface inside the cage rings it is measured against.
/// Provenance: **chosen** (#374), so the band ends above the elbow and the
/// stifle on every family and starts outside the trunk's own skin.
const TRUNK_HOLDS: f32 = 1.0;
/// See [`TRUNK_HOLDS`].
const TRUNK_LETS_GO: f32 = 1.2;

/// How far out of the trunk `position` lies, as a share of the trunk's own
/// cross-section where it lies: under one inside the body, one on the cage
/// rings' ellipse, and more on a leg below or beside it.
///
/// Read in the section's own plane: across (`x`) against the ring's
/// half-width and up (`y`) against its half-depth, on the trunk bone the
/// point lies nearest - a beast's spine runs fore and aft, so its rings face
/// along `z`. `trunk` is the trunk's joints, each bone between one and its
/// parent among them.
fn trunk_depth(rig: &Rig, trunk: &[usize], position: Vec3) -> f32 {
    let mut nearest = (f32::INFINITY, f32::INFINITY);
    for &joint in trunk {
        let Some(parent) = rig.joints[joint]
            .parent
            .filter(|parent| trunk.contains(parent))
        else {
            continue;
        };
        let (from, to) = (&rig.joints[parent], &rig.joints[joint]);
        let (distance, along) = distance_to_segment(position, from.position, to.position);
        if distance >= nearest.0 {
            continue;
        }
        let centre = from.position.lerp(to.position, along);
        let half = (from.scale * from.radius).lerp(to.scale * to.radius, along);
        let across = (position.x - centre.x) / half.x.max(f32::EPSILON);
        let up = (position.y - centre.y) / half.y.max(f32::EPSILON);
        nearest = (distance, Vec2::new(across, up).length());
    }
    nearest.1
}

/// Whether a bone in `zone` is on a different limb from a vertex on `mine`.
///
/// Trunk against anything is never a crossing — the trunk has no limb — so
/// the hips hold the crotch and a quadruped's back holds its shoulders; only
/// limb against a DIFFERENT limb is. See the gate in [`bind`].
fn crosses(mine: Option<Limb>, zone: Zone) -> bool {
    matches!((mine, zone.limb()), (Some(on), Some(bone)) if on != bone)
}

/// Where the head's own hold ends in front, as a share of its reach below its
/// joint: about the larynx, where the throat goes vertical under the jaw.
const LARYNX: f32 = 0.84;

/// Where the skull stops owning the nape, in the same shares: the occiput is
/// rigid and the column below it is neck.
const NAPE: f32 = 0.35;

/// Which joint's rotation turns the bone leading into `segment`, for a vertex
/// lying on the body part `on`.
///
/// Almost always the parent, for the reason the module docs give. The exception
/// is the head, a rigid body that extends below its own joint: the jaw and the
/// chin hang off the `neck -> head` bone, below the joint that has to turn them,
/// and credited to the parent they would stay behind while the skull turned.
///
/// The test is the vertex's own body part rather than a distance, which could
/// not reach the chin without also swallowing the throat. The neck keeps the
/// bone for its own vertices, so rotating it still deforms something.
fn owner_of(rig: &Rig, segment: usize, on: Zone, along: f32, length: f32, position: Vec3) -> usize {
    let parent = rig.joints[segment].parent.unwrap_or(segment);
    if on != Zone::Head
        || rig.joints[segment].zone != Zone::Head
        || rig.joints[parent].zone == Zone::Head
    {
        return parent;
    }
    // The head's surface runs on past its jaw to meet the neck, so its claim
    // ends part way down the bone: at [`LARYNX`] in front and [`NAPE`] behind,
    // as shares of the bone, which hold on every body.
    if length <= f32::EPSILON {
        return segment;
    }
    // The claim stays at full depth for the whole face and its sides: only past
    // the ear does the column begin.
    let crest = rig.joints[segment].position;
    let across = Vec3::new(position.x - crest.x, 0.0, position.z - crest.z);
    let facing = across.z / across.length().max(f32::EPSILON);
    let round = crate::face::smooth((facing + 0.30) / 0.30);
    let covered = NAPE + (LARYNX - NAPE) * round;
    if along >= 1.0 - covered {
        segment
    } else {
        parent
    }
}

/// Distance from `point` to the segment `start..end`, and how far along it fell.
fn distance_to_segment(point: Vec3, start: Vec3, end: Vec3) -> (f32, f32) {
    let axis = end - start;
    let length_squared = axis.length_squared();
    if length_squared <= f32::EPSILON {
        return (point.distance(start), 0.0);
    }
    let along = ((point - start).dot(axis) / length_squared).clamp(0.0, 1.0);
    (point.distance(start + axis * along), along)
}

/// Scales a row so its weights sum to one.
fn normalize(row: &mut [f32]) {
    let total: f32 = row.iter().sum();
    if total > 0.0 {
        for weight in row.iter_mut() {
            *weight /= total;
        }
    }
}

/// Blends each vertex's weights toward its neighbours'.
///
/// Distance alone gives a sharp boundary wherever two bones' influence meets,
/// which shows up as a crease across a broad region under animation. Averaging
/// over the surface turns that boundary into a gradient.
fn smooth(dense: &mut [f32], mesh: &PolyMesh, joints: usize, config: &SkinConfig) {
    if config.smoothing_iterations == 0 || config.smoothing_strength <= 0.0 {
        return;
    }
    let neighbors = adjacency(mesh);

    for _ in 0..config.smoothing_iterations {
        let previous = dense.to_vec();
        for (vertex, near) in neighbors.iter().enumerate() {
            if near.is_empty() {
                continue;
            }
            let row = &mut dense[vertex * joints..(vertex + 1) * joints];
            for (joint, weight) in row.iter_mut().enumerate() {
                let average: f32 = near
                    .iter()
                    .map(|&other| previous[other * joints + joint])
                    .sum::<f32>()
                    / near.len() as f32;
                *weight += (average - *weight) * config.smoothing_strength;
            }
            normalize(row);
        }
    }
}

/// Vertices sharing an edge with each vertex.
fn adjacency(mesh: &PolyMesh) -> Vec<Vec<usize>> {
    let mut sets: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); mesh.positions.len()];
    for face in &mesh.faces {
        for corner in 0..face.len() {
            let a = face[corner] as usize;
            let b = face[(corner + 1) % face.len()] as usize;
            if a < sets.len() && b < sets.len() {
                sets[a].insert(b);
                sets[b].insert(a);
            }
        }
    }
    sets.into_iter()
        .map(|set| set.into_iter().collect())
        .collect()
}

/// The strongest influences in a row, normalised and sorted.
fn strongest(row: &[f32]) -> [Influence; MAX_INFLUENCES] {
    let mut ranked: Vec<Influence> = row
        .iter()
        .enumerate()
        .filter(|(_, weight)| **weight > 0.0)
        .map(|(joint, &weight)| Influence {
            joint: joint as u16,
            weight,
        })
        .collect();
    ranked.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    ranked.truncate(MAX_INFLUENCES);

    let total: f32 = ranked.iter().map(|i| i.weight).sum();
    let mut out = [Influence::default(); MAX_INFLUENCES];
    if total <= 0.0 {
        out[0].weight = 1.0;
        return out;
    }
    for (slot, influence) in out.iter_mut().zip(ranked) {
        *slot = Influence {
            joint: influence.joint,
            weight: influence.weight / total,
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cage::{CageConfig, build_cage};
    use crate::plan::BodyPlan;
    use crate::subdiv::catmull_clark;

    #[test]
    fn every_vertex_is_bound_and_normalized() {
        let (mesh, rig, _) = beast();
        let skin = bind(&mesh, &rig, &SkinConfig::default());

        assert_eq!(skin.vertices.len(), mesh.vertex_count());
        assert!(skin.is_normalized(1e-4), "weights must sum to one");
        for (vertex, influences) in skin.vertices.iter().enumerate() {
            assert!(
                influences[0].weight > 0.0,
                "vertex {vertex} has no dominant joint"
            );
            assert!(
                influences.iter().all(|i| (i.joint as usize) < rig.len()),
                "vertex {vertex} references a joint that does not exist"
            );
        }
    }

    #[test]
    fn influences_are_sorted_strongest_first() {
        let (mesh, rig, _) = beast();
        let skin = bind(&mesh, &rig, &SkinConfig::default());
        for influences in &skin.vertices {
            for pair in influences.windows(2) {
                assert!(pair[0].weight >= pair[1].weight);
            }
        }
    }

    #[test]
    fn vertices_bind_to_the_body_part_they_sit_on() {
        let (mesh, rig, skin) = beast();
        let zones = skin.zone_map(&mesh, &rig);

        // The foremost vertex is on the head, the hindmost on the tail and the
        // lowest on a foot.
        assert_eq!(zones[argmax(&mesh, |p| p.z)], Zone::Head);
        assert_eq!(zones[argmax(&mesh, |p| -p.z)], Zone::Tail);
        let lowest = zones[argmax(&mesh, |p| -p.y)];
        assert!(
            matches!(lowest, Zone::Extremity(_)),
            "lowest vertex should be a foot, got {lowest:?}"
        );
    }

    #[test]
    fn smoothing_softens_the_boundary_between_bones() {
        let (mesh, rig, _) = beast();
        let sharp = bind(
            &mesh,
            &rig,
            &SkinConfig {
                smoothing_iterations: 0,
                ..Default::default()
            },
        );
        let soft = bind(&mesh, &rig, &SkinConfig::default());

        // A smoothed bind spreads each vertex over more bones.
        let blended =
            |skin: &SkinWeights| skin.vertices.iter().filter(|i| i[1].weight > 0.01).count();
        assert!(
            blended(&soft) > blended(&sharp),
            "smoothing should blend more vertices across bones"
        );
        assert!(soft.is_normalized(1e-4));
    }

    #[test]
    fn binding_is_deterministic() {
        let (mesh, rig, _) = beast();
        let config = SkinConfig::default();
        assert_eq!(bind(&mesh, &rig, &config), bind(&mesh, &rig, &config));
    }

    #[test]
    fn an_empty_mesh_binds_to_nothing() {
        let (_, rig, _) = beast();
        let skin = bind(&PolyMesh::new(), &rig, &SkinConfig::default());
        assert!(skin.vertices.is_empty());
    }

    /// Index of the vertex scoring highest under `score`.
    fn argmax(mesh: &PolyMesh, score: impl Fn(Vec3) -> f32) -> usize {
        mesh.positions
            .iter()
            .enumerate()
            .max_by(|a, b| score(*a.1).total_cmp(&score(*b.1)))
            .expect("mesh has vertices")
            .0
    }

    /// The default beast's body, the rig it is bound to, and the binding.
    fn beast() -> (PolyMesh, Rig, SkinWeights) {
        let skeleton = crate::QuadrupedParams::default().skeleton(&crate::Composites::default());
        let cage = build_cage(&skeleton, &CageConfig::default()).expect("the beast meshes");
        let mesh = catmull_clark(&cage, crate::BODY_SUBDIVISIONS);
        let rig = Rig::from_skeleton(&skeleton).expect("the beast rigs");
        let weights = bind(&mesh, &rig, &SkinConfig::default());
        (mesh, rig, weights)
    }

    #[test]
    fn a_beast_s_leg_below_its_trunk_is_the_leg_s() {
        // #374: a beast's upper arm and thigh run inside its trunk, whose
        // bones are as wide as the body; their reach took in the whole upper
        // leg, and a stride swung the arm out from under skin that stayed with
        // the chest. Out of the trunk's own section the trunk lets go.
        let (mesh, rig, weights) = beast();
        let trunk: Vec<usize> = (0..rig.len())
            .filter(|&joint| {
                matches!(
                    rig.joints[joint].zone,
                    Zone::Pelvis | Zone::Abdomen | Zone::Chest
                ) && !rig.joints[joint].marker
            })
            .collect();
        let (mut free, mut held) = (0, 0.0f32);
        for (vertex, &position) in mesh.positions.iter().enumerate() {
            let on_leg = rig.joints[rig.nearest_bone(position).joint]
                .zone
                .limb()
                .is_some();
            if !on_leg || trunk_depth(&rig, &trunk, position) < TRUNK_LETS_GO + 0.1 {
                continue;
            }
            free += 1;
            held += weights.vertices[vertex]
                .iter()
                .filter(|influence| trunk.contains(&(influence.joint as usize)))
                .map(|influence| influence.weight)
                .sum::<f32>();
        }
        let held = held / free.max(1) as f32;
        assert!(
            free > 100,
            "only {free} leg vertices stand out of the trunk"
        );
        // Measured on the default dog: 0.068 of each such vertex without the
        // band, 0.006 with it - the smoothing pass blends a little back
        // across the band's edge.
        assert!(
            held < 0.02,
            "the trunk still holds {held:.3} of a leg outside it"
        );
    }

    #[test]
    fn a_shoulder_blade_carries_the_skin_over_it() {
        // #374: the blade's top and the shoulder are markers the cage sweeps
        // past, and a marker held no skin, so nothing the blade did would
        // show. A limb's markers bind as bones; a face's still take their
        // skin from their regions.
        let (mesh, rig, weights) = beast();
        for limb in [Limb::ForeLeft, Limb::ForeRight] {
            let blade = rig.in_zone(Zone::UpperLimb(limb))[0];
            assert!(rig.joints[blade].marker, "the blade's top is a marker");
            // In vertex-weights: none while a marker held no skin, about
            // eight on the default dog.
            let carried: f32 = weights
                .vertices
                .iter()
                .flat_map(|influences| influences.iter())
                .filter(|influence| influence.joint as usize == blade)
                .map(|influence| influence.weight)
                .sum();
            assert!(
                carried > 3.0,
                "{limb:?}'s blade carries {carried:.1} vertices"
            );
            // And turning it moves them, as a drive of the blade will (#378).
            let mut pose = crate::anim::Pose::rest(&rig);
            pose.rotations[blade] = glam::Quat::from_rotation_x(0.3);
            let moved = pose.forward(&rig).deform(&rig, &mesh.positions, &weights);
            let travelled = moved
                .iter()
                .zip(&mesh.positions)
                .map(|(a, b)| a.distance(*b))
                .fold(0.0f32, f32::max);
            assert!(travelled > 0.01, "{limb:?}: the blade moved no skin");
        }
    }

    #[test]
    fn a_beast_s_croup_is_not_its_tail() {
        // #375: a tail is set on the back of the croup, and the bone the rig
        // runs to it from the pelvis lies inside the croup. Zoned halfway
        // along it, the rump's skin was the tail's: the coat painted a tail's
        // rings across it and the brush grew out of it. The tail's zone
        // starts at the surface over its root.
        let (mesh, rig, weights) = beast();
        let zones = weights.zone_map(&mesh, &rig);
        let dock = rig.in_zone(Zone::Tail)[0];
        let pelvis = rig.joints[dock].parent.expect("a pelvis");
        let (from, to) = (rig.joints[pelvis].position, rig.joints[dock].position);
        let root = rig.joints[dock].radius;
        let tail: Vec<Vec3> = mesh
            .positions
            .iter()
            .zip(&zones)
            .filter(|(_, zone)| **zone == Zone::Tail)
            .map(|(&position, _)| position)
            .collect();
        assert!(!tail.is_empty(), "no skin is the tail's");
        for position in tail {
            let (_, along) = distance_to_segment(position, from, to);
            assert!(
                along * from.distance(to) >= from.distance(to) - root * 1.01,
                "the croup at {position} is zoned the tail's"
            );
        }
    }
}
