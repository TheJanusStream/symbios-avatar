//! Eyes, and the lids that close over them.
//!
//! Eyes carry more of a face than their size suggests, and the research on
//! stylised characters is unanimous about why: it is not the shading, it is that
//! they *move*. A body that blinks and looks at things reads as inhabited; the
//! same body with painted-on eyes reads as a mannequin. So this is geometry with
//! a rotation on it, not a texture.
//!
//! A person's lids are the skin of their own figure, held by the lid joints
//! ([`Eyes::rig`]). A beast's are **spherical shells that rotate**, upper and
//! lower, meeting at the eye's equator when shut: its head has no eyelid to
//! deform, and a shell that rotates is very nearly what a real lid does.
//!
//! Everything is built in **head-local space**.

use crate::det::DetMath;
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::mesh::PolyMesh;
use crate::prim;
use crate::rig::{Rig, Role, landmark};

use crate::plan::Pupil;

/// How a body's eyes are shaped and set.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EyeParams {
    /// Eye size, `0` small and `1` large.
    ///
    /// **Not a fraction of the head's size**: it stretches the globe the figure
    /// or the family's head carries, by about a sixth either way.
    #[serde(with = "crate::plan::scaled")]
    pub size: f32,
    /// How far apart the eyes are set, `-1` close and `+1` wide.
    #[serde(with = "crate::plan::scaled")]
    pub spacing: f32,
    /// How deeply the eyes are set into the head, `-1` protruding and `+1` sunken.
    #[serde(with = "crate::plan::scaled")]
    pub depth: f32,
    /// How far open the lids rest, `0` shut and `1` wide.
    #[serde(with = "crate::plan::scaled")]
    pub aperture: f32,
    /// How the eyes slant: above zero the outer corner is the higher.
    #[serde(with = "crate::plan::scaled")]
    pub tilt: f32,
    /// The iris beside the pupil, in sRGB.
    ///
    /// Two colours with a gradient between them, the way hair fades from roots
    /// to tips: this one at the pupil's edge, [`EyeParams::outer`] at the
    /// periphery.
    #[serde(with = "crate::plan::scaled::triple")]
    pub inner: [f32; 3],
    /// The iris at its periphery, in sRGB. Life runs darker out here.
    #[serde(with = "crate::plan::scaled::triple")]
    pub outer: [f32; 3],
    /// The limbal ring around the iris, in sRGB.
    ///
    /// The circle that makes an iris read as an iris rather than a coloured
    /// disc; its default is the old constant, which was the iris colour well
    /// down in value.
    #[serde(with = "crate::plan::scaled::triple")]
    pub ring: [f32; 3],
}

impl Default for EyeParams {
    fn default() -> Self {
        Self {
            size: 0.5,
            spacing: 0.0,
            depth: 0.0,
            aperture: 0.8,
            tilt: 0.0,
            inner: [0.24, 0.38, 0.46],
            outer: [0.24, 0.38, 0.46],
            ring: [0.1, 0.15, 0.19],
        }
    }
}

impl EyeParams {
    /// Clamps every axis into range. Idempotent.
    pub fn sanitize(&mut self) {
        // Ranges are the exploration envelope (#160): the conservative range
        // stretched about each axis's own default. `sanitize_axis` rather than
        // clamp-by-hand, for #55's reason: the guard must precede the clamp.
        use crate::plan::scaled::quantize;
        use crate::plan::{explore_range, sanitize_axis};
        self.size = sanitize_axis(self.size, 0.5, explore_range(0.5, (0.0, 1.0)));
        self.aperture = sanitize_axis(self.aperture, 0.8, explore_range(0.8, (0.0, 1.0)));
        self.spacing = sanitize_axis(self.spacing, 0.0, explore_range(0.0, (-1.0, 1.0)));
        self.depth = sanitize_axis(self.depth, 0.0, explore_range(0.0, (-1.0, 1.0)));
        self.tilt = sanitize_axis(self.tilt, 0.0, explore_range(0.0, (-1.0, 1.0)));
        for colour in [&mut self.inner, &mut self.outer, &mut self.ring] {
            for channel in colour.iter_mut() {
                // The guard precedes the clamp (#55): `clamp` hands NaN back.
                let safe = if channel.is_finite() { *channel } else { 0.0 };
                *channel = quantize(safe.clamp(0.0, 1.0));
            }
        }
    }
}

/// A natural iris colour, `0` dark brown through hazel and green to `1` a pale
/// grey.
///
/// The ramp for a ROLL, not a bound on the record: the record's channels are
/// free exactly as hair's are, so fantasy eyes need no special case — this is
/// only where a rolled body's colour comes from. Today's default blue sits on
/// the ramp at 0.85, so the population's cool tail passes through it.
#[must_use]
pub fn iris_pigment(shade: f32) -> [f32; 3] {
    const STOPS: [(f32, [f32; 3]); 6] = [
        (0.0, [0.15, 0.09, 0.06]),
        (0.3, [0.30, 0.17, 0.09]),
        (0.5, [0.42, 0.30, 0.15]),
        (0.65, [0.29, 0.37, 0.22]),
        (0.85, [0.24, 0.38, 0.46]),
        (1.0, [0.50, 0.54, 0.57]),
    ];
    let shade = shade.clamp(0.0, 1.0);
    for pair in STOPS.windows(2) {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        if shade <= to {
            let t = ((shade - from) / (to - from)).clamp(0.0, 1.0);
            return [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ];
        }
    }
    STOPS[STOPS.len() - 1].1
}

/// One eye's parts, in head-local space.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Eye {
    /// The eyeball, centred on [`Eye::pivot`].
    pub globe: PolyMesh,
    /// The upper lid, in its fully open position.
    pub upper_lid: PolyMesh,
    /// The lower lid, in its fully open position.
    pub lower_lid: PolyMesh,
    /// Where the eye turns about, in head-local space.
    pub pivot: Vec3,
    /// The joint the upper lid rotates on, once [`Eyes::rig`] has run.
    ///
    /// `None` on an eye that has been built and not yet rigged.
    pub upper_joint: Option<usize>,
    /// The joint the lower lid rotates on. See [`Eye::upper_joint`].
    pub lower_joint: Option<usize>,
    /// The joint the globe itself turns on, once [`Eyes::rig`] has run.
    ///
    /// **This is what lets an eye look somewhere its head is not pointing**
    /// (#235). The iris is baked into the globe as vertex colour, which is what
    /// makes the pair one draw and costs nothing per frame — but a baked colour
    /// cannot move, so before this the eye was welded to the skull and a body
    /// could not glance without turning its whole head. Rotating the globe
    /// carries the baked iris around with it and needs no mutable mesh, no
    /// second material and no atlas space: the three routes #235 weighed and
    /// rejected.
    ///
    /// `None` before [`Eyes::rig`], like the lid joints beside it.
    #[cfg_attr(feature = "serde-avatar", serde(default))]
    pub globe_joint: Option<usize>,
    /// Radius of the globe.
    pub radius: f32,
    /// The sign of this eye's `x`, so `+1` for the body's left eye and `-1` for
    /// its right.
    ///
    /// Left is `+X` — see [`crate::plan::Limb`] for the convention. What this
    /// field actually keys is
    /// `CANTHAL_TILT` — private, so unlinked — which tilts the outer canthus
    /// above the inner, and that
    /// wants the sign of `x` rather than a name; a name and a sign can only
    /// ever disagree about what to call the eye.
    pub side: f32,
    /// How the eye is turned at rest, in head-local space: from looking down
    /// the head's `+Z` to where it looks (#367).
    ///
    /// The identity on a person, whose eyes look where the face does. A
    /// beast's are turned out, a horse's most of a right angle - so a lid
    /// closes about the eye's own across rather than the head's, and a glance
    /// is measured from where the eye rests rather than from the face's
    /// forward. The globe and lids are built already turned; the joints turn
    /// them on from there.
    #[cfg_attr(feature = "serde-avatar", serde(default))]
    pub rest: Quat,
    /// Where the globe's colours change (#367): a person's round pupil and
    /// narrow iris, or a beast's.
    #[cfg_attr(feature = "serde-avatar", serde(default))]
    pub iris: Iris,
    /// How far the upper and the lower lid turn to shut, in radians: a
    /// person's lids are measured, a beast's the shells'.
    #[cfg_attr(feature = "serde-avatar", serde(default = "shell_swing"))]
    pub swing: [f32; 2],
}

/// How far the lids of an eye written without it turned: the upper does most of
/// the work, as a real one does; the lower barely moves.
#[cfg(feature = "serde-avatar")]
fn shell_swing() -> [f32; 2] {
    [1.45, 0.45]
}

impl Eye {
    /// How far past rest a lid may be WIDENED, as negative closure.
    ///
    /// The owner-side bound on [`super::Expression`]'s lids channel: the
    /// shells sit close over the socket's rim, so the widening arc is a
    /// twelfth of the closing one. Judged on `--expression surprised` across
    /// the seed sweep — the number to lower first if a rim ever shows.
    pub const WIDEN: f32 = 0.12;

    /// The rotation to apply to a lid, about the eye's pivot.
    ///
    /// `closure` runs `0` for fully open to `1` for shut.
    #[must_use]
    pub fn lid_rotation(&self, closure: f32, upper: bool) -> Quat {
        // The floor is not zero: an expression may WIDEN the lids past their
        // rest arc (#217), and the clamp is where that permission is bounded —
        // it used to be `0.0` and the widening end of the lids channel was
        // silently dead, a preset asking for wide eyes and getting rest ones.
        // [`Self::WIDEN`] is small because the shells sit close over the
        // socket's rim; the bound lives HERE, on the joint's owner, so the
        // expression layer cannot ask for more than the lid can do.
        let closure = closure.clamp(-Self::WIDEN, 1.0);
        // Positive about X carries the top of the eye forward over its front,
        // which is the direction an upper lid actually travels; the lower lid
        // starts underneath and so has to come the other way.
        let swing = if upper { self.swing[0] } else { -self.swing[1] };
        let lid = Quat::from_rotation_x(swing * closure);
        // About the eye's own across, on an eye that rests turned (#367).
        if self.rest == Quat::IDENTITY {
            lid
        } else {
            self.rest * lid * self.rest.inverse()
        }
    }

    /// The transform placing a lid for a given closure.
    #[must_use]
    pub fn lid_transform(&self, closure: f32, upper: bool) -> Mat4 {
        Mat4::from_translation(self.pivot)
            * Mat4::from_quat(self.lid_rotation(closure, upper))
            * Mat4::from_translation(-self.pivot)
    }

    /// The rotation turning this eye toward a point in head-local space.
    ///
    /// Clamped, because an eye that can point anywhere looks deranged rather
    /// than attentive.
    #[must_use]
    pub fn gaze_rotation(&self, target: Vec3, limit: f32) -> Quat {
        let toward = (target - self.pivot).normalize_or_zero();
        if toward == Vec3::ZERO {
            return Quat::IDENTITY;
        }
        let (axis, angle) =
            Quat::from_rotation_arc(self.rest * landmark::FORWARD, toward).to_axis_angle();
        Quat::from_axis_angle(axis, angle.min(limit.max(0.0)))
    }

    /// What a viewer can see of this eye, with the lids at rest.
    ///
    /// `skin` is the body as it will be drawn, paired with the head joint it is
    /// measured from, since the eye's own parts are head-local and the body is
    /// not. Passing `None` measures what the LIDS alone leave bare, and `lids`
    /// turns them off in the same way — the three readings together are what
    /// diagnose an aperture, because each names an owner: an edge that stays
    /// where it is without the skin is the lids', one that stays without the
    /// lids is the skin's. A person's lids are skin, so theirs answers `skin`
    /// alone.
    ///
    /// Sampled on the globe's own surface and weighted by solid angle. It is not
    /// a cheap call — a containment test per sample per occluder — and nothing
    /// in a build path uses it.
    #[must_use]
    pub fn aperture(&self, skin: Option<(&PolyMesh, Vec3)>, lids: bool) -> Aperture {
        let upper = self.upper_lid.transformed(self.lid_transform(0.0, true));
        let lower = self.lower_lid.transformed(self.lid_transform(0.0, false));

        let (mut whole, mut bare, mut moment) = (0.0f32, 0.0f32, Vec3::ZERO);
        let mut span = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        let mut elevation = -std::f32::consts::FRAC_PI_2 + APERTURE_STEP;
        while elevation < std::f32::consts::FRAC_PI_2 {
            let band = elevation.cos();
            let mut azimuth = -std::f32::consts::PI;
            while azimuth < std::f32::consts::PI {
                let (sin, cos) = azimuth.sin_cos();
                let toward = self.rest * Vec3::new(sin * band, elevation.sin(), cos * band);
                let on_globe = self.pivot + toward * self.radius;
                whole += band;
                let hidden = skin.is_some_and(|(mesh, head)| mesh.contains(head + on_globe))
                    || (lids && (upper.contains(on_globe) || lower.contains(on_globe)));
                if !hidden {
                    bare += band;
                    moment += toward * band;
                    span = (
                        span.0.min(azimuth),
                        span.1.max(azimuth),
                        span.2.min(elevation),
                        span.3.max(elevation),
                    );
                }
                azimuth += APERTURE_STEP;
            }
            elevation += APERTURE_STEP;
        }

        let axis = self.rest.inverse() * moment.normalize_or(Vec3::Z);
        Aperture {
            share: bare / whole.max(f32::EPSILON),
            centre: (axis.x.atan2(axis.z), axis.y.clamp(-1.0, 1.0).asin()),
            span,
        }
    }

    /// The globe's colour at `offset` from its pivot, in head-local space:
    /// [`iris_of`], drawn about where this eye looks and in its own
    /// [`Iris`].
    #[must_use]
    pub fn colour_at(&self, offset: Vec3, params: &EyeParams) -> Vec3 {
        if self.rest == Quat::IDENTITY {
            return self.iris.colour(offset, params);
        }
        self.iris.colour(self.rest.inverse() * offset, params)
    }

    /// Every part of this eye as one mesh, posed at the given closure.
    ///
    /// Convenient for inspection and export; a renderer keeps the parts separate
    /// so the lids can move without rebuilding anything.
    #[must_use]
    pub fn assembled(&self, closure: f32) -> PolyMesh {
        let mut mesh = self.globe.clone();
        mesh.append(
            &self
                .upper_lid
                .transformed(self.lid_transform(closure, true)),
        );
        mesh.append(
            &self
                .lower_lid
                .transformed(self.lid_transform(closure, false)),
        );
        mesh
    }
}

/// What a viewer can see of one eye, measured on the globe's own surface.
///
/// **The measurement the eye's whole shape turns on, and it lives here so that
/// nothing has to keep its own copy** and drift from it.
///
/// Angles are about the **gaze**, not about the head: azimuth is the turn right
/// of dead ahead and elevation the rise above it, both in radians, both measured
/// from the eye's own pivot. That frame is the point — an aperture centred
/// anywhere but zero is one the skin cut rather than one the lids opened.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aperture {
    /// How much of the globe is bare, as a share of its whole surface.
    ///
    /// Solid-angle weighted, not a count of samples: a degree of latitude near
    /// the pole is a shorter arc than one at the equator, and a share of samples
    /// is a share of the sampling.
    pub share: f32,
    /// Where the middle of the bare set points: azimuth, then elevation.
    pub centre: (f32, f32),
    /// How far it reaches: azimuth least and greatest, then elevation least and
    /// greatest.
    pub span: (f32, f32, f32, f32),
}

/// How finely [`Eye::aperture`] samples the globe, in radians.
///
/// A degree. The features it has to resolve — a canthus closing, a lid margin
/// crossing the skin's own edge — are tens of degrees across, and the cost is a
/// containment test per sample per occluder.
/// Provenance: **derived** — a degree, chosen against the angular size of
/// the features it must resolve and the cost per sample.
const APERTURE_STEP: f32 = 0.017_453;

/// A body's pair of eyes, and where they belong.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Eyes {
    /// The body's left eye, which is the one at `+X`.
    pub left: Eye,
    /// The body's right eye, which is the one at `−X`.
    pub right: Eye,
    /// The joint the pair is parented to.
    pub head: usize,
    /// The record axes the pair was built from, kept so the iris can be
    /// painted from the same description that placed the globes.
    pub params: EyeParams,
    /// How far these eyes turn from straight ahead before the head takes
    /// over, in radians, where it is not [`OCULAR_LIMIT`] (#424): a bird's,
    /// whose eyes barely move and whose head does the looking. Read through
    /// [`Self::range`].
    ///
    /// **`None` on every person and beast**, and left off the wire there, so
    /// their eyes are written as they were; a rig read from an older build
    /// carries none and turns its eyes as every body did.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub range: Option<f32>,
}

impl Eyes {
    /// A person's eyes (`crate::human`): globes on pivots the figure carries,
    /// relative to the `head` joint, behind lids that are the skin's own.
    pub(crate) fn set(
        head: usize,
        pivots: [Vec3; 2],
        radius: f32,
        swing: [f32; 2],
        params: &EyeParams,
    ) -> Self {
        let one = |side: f32, pivot: Vec3| Eye {
            globe: globe(radius).transformed(Mat4::from_translation(pivot)),
            upper_lid: PolyMesh::default(),
            lower_lid: PolyMesh::default(),
            pivot,
            upper_joint: None,
            lower_joint: None,
            globe_joint: None,
            radius,
            side,
            rest: Quat::IDENTITY,
            iris: Iris::HUMAN,
            swing,
        };
        Self {
            left: one(1.0, pivots[0]),
            right: one(-1.0, pivots[1]),
            head,
            params: *params,
            range: None,
        }
    }

    /// An animal's eyes (`crate::animal`): globes with an iris of their own on
    /// pivots relative to the `head` joint, each turned the way it rests, behind
    /// lids that are the skin's own. The left eye comes first.
    pub(crate) fn turned(
        head: usize,
        pivots: [Vec3; 2],
        rests: [Quat; 2],
        radius: f32,
        swing: [f32; 2],
        iris: Iris,
        params: &EyeParams,
    ) -> Self {
        let mut eyes = Self::set(head, pivots, radius, swing, params);
        for (eye, rest) in [&mut eyes.left, &mut eyes.right].into_iter().zip(rests) {
            let placed = Mat4::from_translation(eye.pivot) * Mat4::from_quat(rest);
            eye.globe = beast_globe(radius, &iris).transformed(placed);
            eye.rest = rest;
            eye.iris = iris;
        }
        eyes
    }

    /// Both eyes as one mesh, posed at the given closure.
    #[must_use]
    pub fn assembled(&self, closure: f32) -> PolyMesh {
        let mut mesh = self.left.assembled(closure);
        mesh.append(&self.right.assembled(closure));
        mesh
    }

    /// Hangs a joint under each of the four lids, so a blink becomes a pose.
    ///
    /// **A lid joint sits exactly on its eye's pivot, and that is the whole
    /// trick.** A joint's skinning matrix for a rotation `R` about a joint at
    /// `p` is `T(p) · R · T(−p)`, which is [`Eye::lid_transform`] written out —
    /// so a shell bound rigidly here and posed by [`Eye::lid_rotation`] lands on
    /// the same vertices the rebuilt geometry did, to the float. That
    /// equivalence is asserted rather than asserted-by-comment: see
    /// `a_posed_lid_lands_where_the_rebuilt_one_did`.
    ///
    /// **Call it AFTER the body has been bound and never before.** These
    /// are joints inside the skull, and `skin::bind`'s falloff would hand them
    /// cheek and brow vertices that would then follow a blink. They are markers
    /// for the same reason the mandible's are — the surface binds to them and is
    /// not made of them — so `Rig::surfaced` skips them and nothing measuring
    /// what lies under a point can find one.
    ///
    /// Idempotent in the sense that matters: a second call would attach four
    /// more joints, so it returns early once the pair is rigged.
    pub fn rig(&mut self, rig: &mut Rig) {
        if self.left.upper_joint.is_some() {
            return;
        }
        let Some(head) = rig.joints.get(self.head) else {
            return;
        };
        let origin = head.position;
        let mut hang = |pivot: Vec3| -> Option<usize> {
            let at = rig.attach(self.head, origin + pivot, Role::Deform)?;
            rig.joints[at].marker = true;
            Some(at)
        };
        // Upper before lower on each eye, and the left eye before the right, in
        // the order `Eyes::lids` walks them. Two lists that must agree, so the
        // one that hands out atlas regions and the one that binds geometry are
        // the same walk (see `Eyes::lids`).
        let (left_upper, left_lower) = (hang(self.left.pivot), hang(self.left.pivot));
        let (right_upper, right_lower) = (hang(self.right.pivot), hang(self.right.pivot));
        // And one per globe, on the same pivot as the lids that close over it,
        // because an eyeball turns about its own centre and that is where the
        // pivot already is. Hung after the lids so the four lid joints keep the
        // indices they have always had — `Eyes::lids` walks them by field
        // rather than by index, but a rig fingerprint does not.
        let left_globe = hang(self.left.pivot);
        let right_globe = hang(self.right.pivot);
        self.left.upper_joint = left_upper;
        self.left.lower_joint = left_lower;
        self.left.globe_joint = left_globe;
        self.right.upper_joint = right_upper;
        self.right.lower_joint = right_lower;
        self.right.globe_joint = right_globe;
    }

    /// The four lid shells with the joint each rotates on, in one fixed order.
    ///
    /// **One walk, used three times** — to size the atlas regions, to hand them
    /// out, and to bind the geometry — for the same reason `attached_meshes` is
    /// one walk: two hand-written lists in the same order agree until the first
    /// time somebody adds a lid to one of them.
    ///
    /// Yields nothing until [`Eyes::rig`] has run, because a lid with no joint
    /// is not geometry anybody can draw as part of the skin.
    pub fn lids(&self) -> impl Iterator<Item = (&PolyMesh, usize)> {
        [
            (&self.left.upper_lid, self.left.upper_joint),
            (&self.left.lower_lid, self.left.lower_joint),
            (&self.right.upper_lid, self.right.upper_joint),
            (&self.right.lower_lid, self.right.lower_joint),
        ]
        .into_iter()
        .filter_map(|(mesh, joint)| joint.map(|joint| (mesh, joint)))
    }

    /// Writes a blink onto a pose.
    ///
    /// `closure` runs `0` for open to `1` for shut, and only the four lid joints
    /// are touched — everything else the pose carries is left exactly as it was,
    /// so a blink layers over a walk the way [`crate::anim::gaze`] layers a head
    /// turn over one.
    ///
    /// Does nothing to a pose that is not this rig's, and nothing before
    /// [`Eyes::rig`].
    pub fn blink(&self, pose: &mut crate::anim::Pose, closure: f32) {
        for (eye, upper) in [
            (&self.left, true),
            (&self.left, false),
            (&self.right, true),
            (&self.right, false),
        ] {
            let joint = if upper {
                eye.upper_joint
            } else {
                eye.lower_joint
            };
            if let Some(joint) = joint
                && let Some(rotation) = pose.rotations.get_mut(joint)
            {
                *rotation = eye.lid_rotation(closure, upper);
            }
        }
    }

    /// Points both eyes at a target, in body space.
    ///
    /// **The half of a gaze the head cannot do** (#235). [`crate::anim::look_at`]
    /// turns the chain of chest, neck and head; this turns the globes inside the
    /// head that has just been turned, which is why it is called AFTER it and
    /// aims at the same target. What each eye then takes is whatever the head
    /// did not, which is the right composition rather than a convenient one: a
    /// gaze shift really is led by the eyes and finished by the head, and the
    /// eyes really do come back toward centre as the head arrives.
    ///
    /// Each eye is aimed from where IT is rather than from a point between
    /// them, so a near target converges the pair and a far one leaves them
    /// parallel — vergence for free, out of the geometry, with nothing to tune.
    ///
    /// Clamped to [`Self::range`] as a cone about straight ahead. Returns how
    /// far the further eye had to turn, in radians, and whether both reached
    /// the target within that limit — a caller aiming a head can use the second
    /// to decide whether to turn further.
    ///
    /// Does nothing before [`Eyes::rig`], and nothing to a pose that is not
    /// this rig's.
    pub fn look(&self, rig: &Rig, pose: &mut crate::anim::Pose, target: Vec3) -> (f32, bool) {
        if !pose.fits(rig) {
            return (0.0, false);
        }
        // The head as it stands THIS frame, after whatever turned it. Read once
        // rather than per eye: both globes hang off the same head and a second
        // forward pass would only cost the same answer again.
        let posed = pose.forward(rig);
        let limit = self.range();
        let mut turned = 0.0f32;
        let mut reached = true;
        for eye in [&self.left, &self.right] {
            let Some(joint) = eye.globe_joint else {
                return (0.0, false);
            };
            let Some(parent) = rig.joints[joint].parent else {
                continue;
            };
            // Into the joint's PARENT space, which is the frame its rotation is
            // written in. Aiming in body space and assigning the result would
            // point the eye correctly only on a body whose head happens to face
            // down +Z.
            let outer = posed.rotations[parent];
            let toward = target - posed.positions[joint];
            let Some(direction) = (outer.inverse() * toward).try_normalize() else {
                continue;
            };
            let aim = Quat::from_rotation_arc(eye.rest * landmark::FORWARD, direction);
            let (axis, angle) = aim.to_axis_angle();
            let angle = angle.rem_euclid(std::f32::consts::TAU);
            // Folded to `-PI..=PI` for the same reason `level_feet` folds its
            // ankle: `to_axis_angle` reports the short way or the long way
            // depending on the sign of the scalar part, and a small glance must
            // never be mistaken for a nearly-full turn.
            let angle = if angle > std::f32::consts::PI {
                angle - std::f32::consts::TAU
            } else {
                angle
            };
            reached &= angle.abs() <= limit;
            turned = turned.max(angle.abs().min(limit));
            if let Some(rotation) = pose.rotations.get_mut(joint) {
                *rotation = Quat::from_axis_angle(axis, angle.clamp(-limit, limit));
            }
        }
        (turned, reached)
    }

    /// How far these eyes turn from straight ahead, in radians: their own
    /// [`Self::range`] where they carry one, a bird's, and [`OCULAR_LIMIT`]
    /// on every other body.
    #[must_use]
    pub fn range(&self) -> f32 {
        self.range
            .filter(|range| range.is_finite())
            .map_or(OCULAR_LIMIT, |range| range.clamp(0.0, OCULAR_LIMIT))
    }
}

/// How far a bird's eyes turn in their sockets (#424), in radians: an owl's
/// with its full facial disc, and a bird's with none - a crow's or a
/// songbird's.
///
/// **A bird looks with its head** (research-10 fact 5 and 6.1, S12): a barn
/// owl's eyes move 1 to 4 degrees, so the owl's is 3; a starling's reach 32
/// degrees at most and a peafowl's go 10 between saccades, and a pigeon's
/// eyes give only 10 to 20 percent of its gaze changes, so the bird with no
/// disc turns its eyes 10 degrees and leaves the rest to its head.
/// Provenance: **the research's**, the owl's the middle of S12's range, the
/// discless bird's the peafowl's habit rather than the starling's limit.
pub const BIRD_EYE_RANGE: [f32; 2] = [0.052, 0.175];

/// Furthest an eye turns from straight ahead before the head takes over, in
/// radians.
///
/// **Thirty degrees, which is a habit rather than a hinge.** The mechanical
/// range of an eye is nearer 45 degrees, but people do not use it: past about
/// this angle a gaze shift is taken by the head and the eyes come back toward
/// centre as it arrives. Clamping at the mechanical limit would draw an eye
/// swivelled into the corner of its socket and held there, which reads as a
/// stare rather than as a look.
///
/// The clamp is on the whole turn rather than per axis, so a diagonal glance is
/// limited the same distance as a level one — an eye's range is a cone, not a
/// box.
///
/// Provenance: **looked up**, the customary comfortable ocular range, and it
/// wants a citation it does not have. The load-bearing claim is the habit
/// rather than the hinge: that the number to draw is where people stop using
/// their eyes, not where the eyes stop moving.
pub const OCULAR_LIMIT: f32 = 0.52;

/// Half-angle of the pupil, in radians.
///
/// **The eye's landmarks are ANGLES, and they live here so that the geometry and
/// the colours cannot drift apart.** Bare cosines kept in another file, over a
/// globe whose rings land nowhere near them, drift until a pupil covers 91.7%
/// of the visible cap by solid angle — a measured figure, not a hypothetical.
///
/// A pupil is about 3.5 mm across a 24.2 mm globe at an ordinary indoor light
/// level, which is this.
/// Provenance: **looked up** — 3.5 mm across a 24.2 mm globe at an
/// ordinary indoor light level. A bare cosine sitting in another file, with
/// nothing saying whether it had been measured or fitted, silently absorbs an
/// error in the face's width — which is what these provenance labels exist to
/// prevent.
const PUPIL: f32 = 0.1431;

/// Half-angle of the iris.
///
/// An 11.7 mm iris on a 24.2 mm globe. This is the best-sourced figure on the
/// whole face: visible iris diameter is near-constant across sex, age past
/// infancy and ethnicity, in the same way the globe itself is.
/// Provenance: **looked up** — 11.7 mm visible iris on a 24.2 mm
/// globe, and the docstring's claim that this is the best-sourced figure on
/// the face is true only in the sense that it is the most invariant; it
/// carries no more citation than the rest.
const LIMBUS: f32 = 0.5044;

/// How much of the iris, at its outer edge, is the darker limbal ring.
///
/// Life has one and it is most of what makes an iris read as an iris rather than
/// as a coloured disc.
/// Provenance: **tuned by render**.
const LIMBAL: f32 = 0.0454;

/// How tight a colour boundary is: the gap between the ring pair straddling it.
///
/// A colour boundary on a Gouraud-shaded mesh is only as sharp as the gap
/// between the two rings that carry the two colours. At 1.4° that is 0.3 mm on a
/// 12.5 mm globe, which reads as an edge; at a ring spacing of 18°,
/// it reads as a smear.
/// Provenance: **derived** from the ring spacing — 1.4 degrees is 0.3 mm on
/// a 12.5 mm globe, which is the width a colour boundary reads as an edge at.
const EDGE: f32 = 0.0244;

/// Where a point on the globe falls, as a colour.
///
/// Takes an offset from the eye's own pivot, so it turns with the gaze for free.
/// Lives here rather than in [`crate::avatar`] because it and `globe` below have to
/// agree about the angles above, and a threshold in one file with the rings that
/// carry it in another is how the two come to disagree by 30°.
///
/// The pupil and the sclera are constants — a pupil is a hole and a sclera a
/// membrane, and neither is a thing bodies differ in the way an iris is. The
/// iris runs the record's own gradient, [`EyeParams::inner`] at the pupil's
/// edge to [`EyeParams::outer`] at the periphery, carried by the two boundary
/// rings and Gouraud between them; the limbal ring is [`EyeParams::ring`].
#[must_use]
pub fn iris_of(offset: Vec3, params: &EyeParams) -> Vec3 {
    Iris::HUMAN.colour(offset, params)
}

/// The pupil's colour: a hole, and constant for the reason [`iris_of`] gives.
const PUPIL_COLOUR: Vec3 = Vec3::new(0.05, 0.06, 0.08);

/// The sclera's colour: a membrane, and constant for the same reason.
const SCLERA_COLOUR: Vec3 = Vec3::new(0.93, 0.92, 0.90);

/// Where an eye's colours change, as angles about its gaze (#367).
///
/// A person's pupil is round and their iris a quarter of the globe's
/// width; a beast's iris fills nearly all of what its lids leave bare, and
/// its pupil is the family's: a dog's round and wide, a cat's a vertical
/// slit, a horse's a bar held level. The pupil is an ellipse in angle about
/// the gaze, its two half-angles across (toward the eye's own `+X`) and up.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Iris {
    /// The pupil's half-angles, across and up, in radians: equal for a round
    /// pupil.
    pub pupil: (f32, f32),
    /// The iris's half-angle, to the outside of its limbal ring.
    pub limbus: f32,
}

/// A person's.
impl Default for Iris {
    fn default() -> Self {
        Self::HUMAN
    }
}

impl Iris {
    /// A person's: `PUPIL` round and `LIMBUS` wide, the angles the
    /// globe's rings were laid out for before a beast had eyes.
    pub const HUMAN: Self = Self {
        pupil: (PUPIL, PUPIL),
        limbus: LIMBUS,
    };

    /// A beast's, with the pupil its record names.
    ///
    /// The iris runs out to `BEAST_LIMBUS`, so the white of a beast's eye
    /// shows only when it looks hard aside, as an animal's does. The pupils
    /// are drawn large, for the epic's cute default.
    /// Provenance: **tuned by render** (#367).
    #[must_use]
    pub fn beast(pupil: Pupil) -> Self {
        let pupil = match pupil {
            Pupil::Round => (0.27, 0.27),
            Pupil::Slit => (0.07, 0.50),
            Pupil::Bar => (0.42, 0.16),
        };
        Self {
            pupil,
            limbus: BEAST_LIMBUS,
        }
    }

    /// An animal's of a real species (`crate::animal`): what its lids leave
    /// bare is iris to the corners.
    /// Provenance: **tuned by render**.
    pub(crate) fn animal(pupil: Pupil) -> Self {
        let pupil = match pupil {
            Pupil::Round => (0.40, 0.40),
            Pupil::Slit => (0.11, 0.52),
            Pupil::Bar => (0.52, 0.22),
        };
        Self {
            pupil,
            limbus: ANIMAL_LIMBUS,
        }
    }

    /// Whether the pupil is round.
    fn round(&self) -> bool {
        self.pupil.0 == self.pupil.1
    }

    /// The pupil's edge at `azimuth` round the gaze, as a polar angle:
    /// `azimuth` zero across toward the eye's `+X`, a quarter turn up.
    fn pupil_edge(&self, azimuth: f32) -> f32 {
        if self.round() {
            return self.pupil.0;
        }
        let (across, up) = self.pupil;
        let (sin, cos) = azimuth.sin_cos();
        ((cos / across).powi(2) + (sin / up).powi(2)).sqrt().recip()
    }

    /// The colour at `offset` from the pivot, in the eye's own frame - gaze
    /// `+Z`, up `+Y`. See [`iris_of`] for what each band is.
    #[must_use]
    pub fn colour(&self, offset: Vec3, params: &EyeParams) -> Vec3 {
        let direction = offset.normalize_or(Vec3::Z);
        if *self == Self::HUMAN {
            return human_colour(direction, params);
        }
        if self.limbus == ANIMAL_LIMBUS {
            return self.animal_colour(direction, params);
        }
        let polar = direction.z.clamp(-1.0, 1.0).acos();
        let edge = self.pupil_edge(direction.y.atan2(direction.x));
        if polar < edge {
            PUPIL_COLOUR
        } else if polar < self.limbus - LIMBAL {
            let toward = ((polar - edge) / (self.limbus - LIMBAL - edge)).clamp(0.0, 1.0);
            Vec3::from(params.inner).lerp(Vec3::from(params.outer), toward)
        } else if polar < self.limbus {
            Vec3::from(params.ring)
        } else {
            SCLERA_COLOUR
        }
    }

    /// An animal's: a dark rim that runs into the colour, and the upper lid's
    /// shade over it.
    fn animal_colour(&self, towards: Vec3, params: &EyeParams) -> Vec3 {
        let ramp = |from: f32, to: f32, at: f32| {
            let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let polar = towards.z.clamp(-1.0, 1.0).det_acos();
        let around = towards.y.det_atan2(towards.x);
        let edge = self.pupil_edge(around);
        if polar < edge {
            return PUPIL_COLOUR * 0.35;
        }
        let along = ((polar - edge) / (0.86 - edge)).clamp(0.0, 1.0);
        let fibre = (around * 7.0 + 0.7).det_sin() * 0.6 + (around * 11.0).det_sin() * 0.4;
        let body = Vec3::from(params.inner).lerp(Vec3::from(params.outer), along);
        let lit = body * (1.0 + 0.10 * fibre) * (1.0 + 0.25 * ramp(0.05, -0.45, towards.y));
        let rimmed = lit.lerp(Vec3::from(params.ring) * 0.6, ramp(0.55, 0.98, along));
        rimmed * (1.0 - 0.55 * ramp(0.05, 0.50, towards.y))
    }
}

/// A person's eye in the direction `towards` from its middle: a pupil, an iris
/// with fibres and a pale wreath round the pupil, its dark rim, and a white
/// that is not white - warmer toward the corners, and under the upper lid's
/// shade, which an open eye always has and a renderer's lights do not draw.
/// Provenance: **tuned by render**.
fn human_colour(towards: Vec3, params: &EyeParams) -> Vec3 {
    let ramp = |from: f32, to: f32, at: f32| {
        let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let polar = towards.z.clamp(-1.0, 1.0).det_acos();
    let shade = 1.0 - 0.46 * ramp(0.02, 0.44, towards.y);
    if polar < PUPIL {
        return PUPIL_COLOUR * 0.4;
    }
    let rim = LIMBUS - LIMBAL;
    if polar <= LIMBUS {
        let t = ((polar - PUPIL) / (rim - PUPIL)).clamp(0.0, 1.0);
        let azimuth = towards.y.det_atan2(towards.x);
        let fibre = (azimuth * 9.0 + 1.3).det_sin() * 0.5
            + (azimuth * 13.0 + 0.4).det_sin() * 0.3
            + (azimuth * 5.0).det_sin() * 0.2;
        let body = Vec3::from(params.inner).lerp(Vec3::from(params.outer), t);
        let wreath = 0.42 * ramp(0.0, 0.2, t) * (1.0 - ramp(0.3, 0.75, t));
        let lit = body * (0.92 + 0.20 * fibre + wreath);
        // The light a cornea gathers on the side away from the lamp.
        let gathered = lit * (1.0 + 0.30 * ramp(0.0, 0.40, -towards.y));
        let rimmed = gathered.lerp(Vec3::from(params.ring) * 0.8, ramp(0.62, 1.0, t));
        return rimmed * shade;
    }
    let corner = ramp(0.45, 0.95, towards.x.abs());
    SCLERA_COLOUR.lerp(Vec3::new(0.86, 0.72, 0.68), 0.55 * corner) * shade
}

/// How far round a beast's iris reaches from its gaze, in radians.
///
/// Most of what its lids leave bare: an animal's eye reads as all iris and
/// pupil, and a white showing round it reads as alarm.
/// Provenance: **tuned by render** (#367).
const BEAST_LIMBUS: f32 = 0.80;

/// The same of an animal of `crate::animal`, and what one is known by.
const ANIMAL_LIMBUS: f32 = 1.10;

/// A person's eyeball, with a latitude ring either side of every colour boundary.
///
/// The filler rings past the limbus only have to round a sphere off; nothing is
/// drawn on them and nothing looks at them, since the back of an eye is inside a
/// head.
fn globe(radius: f32) -> PolyMesh {
    /// How many facets round the iris: as many as its fibres have shades.
    const SEGMENTS: usize = 28;

    let across = |share: f32| PUPIL + (LIMBUS - LIMBAL - PUPIL) * share;
    let mut polars = vec![
        PUPIL * 0.5,
        PUPIL - EDGE * 0.5,
        PUPIL + EDGE * 0.5,
        across(0.24),
        across(0.45),
        across(0.72),
        LIMBUS - LIMBAL,
        LIMBUS - EDGE * 0.5,
        LIMBUS + EDGE,
    ];
    // The white, and enough behind it to be a sphere.
    polars.extend([0.70, 0.95, 1.3, 1.8, 2.4]);
    prim::sphere_rings(radius, &polars, SEGMENTS)
}

/// A beast's globe (#367): the pupil's edge carried by a pair of rings that
/// follow its ellipse, the iris between it and the limbus given rings of its
/// own - it is most of what shows, and a large eye faceted across it reads
/// as cut glass - and the back filled as a person's is.
fn beast_globe(radius: f32, iris: &Iris) -> PolyMesh {
    /// Facets round a beast's globe: a third more than a person's, for an
    /// eye drawn large.
    const SEGMENTS: usize = 24;
    let azimuths: Vec<f32> = (0..SEGMENTS)
        .map(|segment| std::f32::consts::TAU * segment as f32 / SEGMENTS as f32)
        .collect();
    let edge: Vec<f32> = azimuths.iter().map(|&at| iris.pupil_edge(at)).collect();
    let inner = iris.limbus - LIMBAL - EDGE * 0.5;
    let mut rings: Vec<Vec<f32>> = vec![
        edge.iter().map(|&at| at - EDGE * 0.5).collect(),
        edge.iter().map(|&at| at + EDGE * 0.5).collect(),
    ];
    for share in [1.0 / 3.0, 2.0 / 3.0] {
        rings.push(
            edge.iter()
                .map(|&at| {
                    let from = at + EDGE * 0.5;
                    from + (inner - from) * share
                })
                .collect(),
        );
    }
    for boundary in [iris.limbus - LIMBAL, iris.limbus] {
        rings.push(vec![boundary - EDGE * 0.5; SEGMENTS]);
        rings.push(vec![boundary + EDGE * 0.5; SEGMENTS]);
    }
    for filler in [1.2, 1.7, 2.2, 2.7] {
        rings.push(vec![filler; SEGMENTS]);
    }
    prim::sphere_rings_warped(radius, &rings, SEGMENTS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Archetype, BodyPlan, HumanoidParams};

    /// The eyes of this built person, and the rig they hang on.
    fn of(record: &crate::AvatarRecord) -> (Rig, Eyes) {
        let avatar = crate::Avatar::build_for_shape(record).expect("a person builds");
        (avatar.rig, avatar.parts.eyes.expect("a person has eyes"))
    }

    fn person(params: &EyeParams) -> (Rig, Eyes) {
        of(&crate::AvatarRecord {
            eyes: *params,
            ..crate::AvatarRecord::default()
        })
    }

    fn eyes(params: &EyeParams) -> Eyes {
        person(params).1
    }

    /// The eyes of a built beast who asks for these.
    fn beast(params: &EyeParams) -> Eyes {
        of(&crate::AvatarRecord {
            eyes: *params,
            archetype: Archetype::Animal(crate::animal::named("wolf")),
            ..crate::AvatarRecord::default()
        })
        .1
    }

    /// A rigged pair on a body, with the rig they were hung on.
    fn rigged() -> (Rig, Eyes) {
        person(&EyeParams::default())
    }

    /// Where the iris centre of each eye points, in HEAD-LOCAL space.
    ///
    /// The pupil is the globe's forward pole, so the direction the eye is
    /// looking IS the forward axis of its own joint carried into the head's
    /// frame. Read from the pose rather than from the mesh, because the colours
    /// are baked and the mesh cannot answer.
    fn iris_aim(rig: &Rig, pair: &Eyes, pose: &crate::anim::Pose) -> [Vec3; 2] {
        let posed = pose.forward(rig);
        let head = posed.rotations[pair.head].inverse();
        [&pair.left, &pair.right].map(|eye| {
            let joint = eye.globe_joint.expect("a rigged pair");
            (head * (posed.rotations[joint] * landmark::FORWARD)).normalize()
        })
    }

    #[test]
    fn an_eye_looks_somewhere_its_head_is_not_pointing() {
        // **The thing that could not happen before #235.** The iris is baked
        // into the globe as vertex colour, so it was welded to the skull and a
        // body could not glance without turning its whole face. The guard the
        // issue asked for is that the iris centre moves in HEAD-LOCAL space
        // under a change of gaze — head-local, because moving in BODY space
        // proves only that the head turned.
        let (rig, pair) = rigged();
        let head = rig.joints[pair.head].position;

        let mut ahead = crate::anim::Pose::rest(&rig);
        pair.look(&rig, &mut ahead, head + landmark::FORWARD * 3.0);
        let straight = iris_aim(&rig, &pair, &ahead);

        let mut aside = crate::anim::Pose::rest(&rig);
        let (turned, reached) = pair.look(
            &rig,
            &mut aside,
            head + (landmark::FORWARD * 3.0 + Vec3::X * 1.2),
        );
        let glanced = iris_aim(&rig, &pair, &aside);

        assert!(
            reached,
            "a target 22 degrees off centre is inside the range"
        );
        assert!(turned > 0.3, "the eyes turned only {turned:.3} rad");
        for which in 0..2 {
            let moved = straight[which].angle_between(glanced[which]);
            assert!(
                moved > 0.25,
                "eye {which} moved {:.1} degrees in head-local space — the gaze is still \
                 welded to the skull",
                moved.to_degrees()
            );
        }
    }

    #[test]
    fn a_near_target_converges_the_pair_and_a_far_one_does_not() {
        // Vergence, and it is worth a guard precisely because nothing
        // implements it: each eye is aimed from where IT is, so the convergence
        // falls out of the geometry. If someone later aims both from a point
        // between them to save a forward pass, this is what notices.
        let (rig, pair) = rigged();
        let head = rig.joints[pair.head].position;
        let angle_between = |distance: f32| {
            let mut pose = crate::anim::Pose::rest(&rig);
            pair.look(&rig, &mut pose, head + landmark::FORWARD * distance);
            let aim = iris_aim(&rig, &pair, &pose);
            aim[0].angle_between(aim[1])
        };
        let near = angle_between(0.30);
        let far = angle_between(50.0);
        println!(
            "vergence: {:.2} degrees at 300 mm, {:.3} at 50 m",
            near.to_degrees(),
            far.to_degrees()
        );
        assert!(
            near > far + 0.05,
            "a target at 300 mm converged the eyes {:.2} degrees against {:.2} at 50 m",
            near.to_degrees(),
            far.to_degrees()
        );
        assert!(
            far < 0.02,
            "eyes on a target 50 m away should be all but parallel, and are {:.2} degrees \
             apart",
            far.to_degrees()
        );
    }

    #[test]
    fn an_eye_stops_at_the_ocular_limit_instead_of_swivelling_into_its_corner() {
        // A gaze past what an eye does is the head's business. Clamped as a
        // CONE rather than per axis, so a diagonal target is limited the same
        // distance as a level one.
        let (rig, pair) = rigged();
        let head = rig.joints[pair.head].position;
        for target in [
            Vec3::X * 3.0,
            Vec3::new(1.0, 1.0, 0.2).normalize() * 3.0,
            -Vec3::Z * 3.0,
        ] {
            let mut pose = crate::anim::Pose::rest(&rig);
            let (turned, reached) = pair.look(&rig, &mut pose, head + target);
            assert!(
                !reached,
                "target {target:?} should be out of an eye's range"
            );
            assert!(
                turned <= OCULAR_LIMIT + 1e-4,
                "an eye turned {turned:.3} rad past a limit of {OCULAR_LIMIT}"
            );
            for aim in iris_aim(&rig, &pair, &pose) {
                let off = aim.angle_between(landmark::FORWARD);
                assert!(
                    off <= OCULAR_LIMIT + 1e-3,
                    "an eye ended {:.1} degrees off centre against a limit of {:.1}",
                    off.to_degrees(),
                    OCULAR_LIMIT.to_degrees()
                );
            }
        }
    }

    #[test]
    fn rigging_the_pair_twice_does_not_hang_a_second_set_of_joints() {
        // `rig` returns early once the pair is rigged, and the globe joints
        // must be inside that guard rather than beside it — a second call that
        // hung two more globes would leave the first pair bound to joints
        // nothing drives.
        let skeleton = HumanoidParams::default().skeleton(&crate::Composites::default());
        let mut rig = Rig::from_skeleton(&skeleton).expect("rigs");
        let mut pair = eyes(&EyeParams::default());
        pair.rig(&mut rig);
        let after_one = rig.joints.len();
        let joints = [pair.left.globe_joint, pair.right.globe_joint];
        pair.rig(&mut rig);
        assert_eq!(rig.joints.len(), after_one, "a second rig hung more joints");
        assert_eq!(
            [pair.left.globe_joint, pair.right.globe_joint],
            joints,
            "a second rig moved the globes onto different joints"
        );
    }

    #[test]
    fn an_iris_runs_from_a_dark_pupil_through_its_colours_to_a_dark_rim() {
        let params = EyeParams {
            inner: [0.0, 0.8, 0.0],
            outer: [0.8, 0.0, 0.0],
            ring: [0.0, 0.0, 0.3],
            ..EyeParams::default()
        };
        // Level with the gaze, where neither lid shades it, and the mean all
        // the way round, which is what is left of the fibres.
        let at = |polar: f32| {
            let round = |turn: i32| {
                let (sin, cos) = (std::f32::consts::TAU * turn as f32 / 64.0).sin_cos();
                iris_of(
                    Vec3::new(polar.sin() * cos, polar.sin() * sin, polar.cos()),
                    &params,
                )
            };
            (0..64).map(round).sum::<Vec3>() / 64.0
        };
        let (rim, middle) = (LIMBUS - LIMBAL, 0.5 * (PUPIL + LIMBUS));
        assert!(at(PUPIL * 0.5).max_element() < 0.05, "a pupil is a hole");
        let (inner, half, outer) = (at(PUPIL + 0.01), at(middle), at(rim));
        println!("iris {inner} {half} {outer}");
        assert!(inner.y > 0.4 && inner.x < 0.1, "beside the pupil {inner}");
        assert!(half.x > inner.x + 0.1 && half.y < inner.y, "midway {half}");
        assert!(
            outer.z > 0.1 && outer.max_element() < 0.4,
            "the rim {outer}"
        );
        assert!(at(LIMBUS + 0.05).min_element() > 0.6, "the white");
    }

    #[test]
    fn rolled_irises_are_mostly_warm_and_darker_at_the_rim() {
        // The population claim, over seeds rather than one draw (#131's
        // single-seed lesson): brown is home, cool eyes are the tail, and
        // every rim is darker than its centre because the fade only darkens.
        let mut warm = 0;
        for seed in 0..40 {
            let mut record = crate::AvatarRecord::new("Eyed", crate::Archetype::default());
            record.reroll(seed);
            let eyes = record.eyes;
            if eyes.inner[0] > eyes.inner[2] {
                warm += 1;
            }
            for channel in 0..3 {
                assert!(
                    eyes.outer[channel] <= eyes.inner[channel] + 1e-3,
                    "seed {seed}: the rim lightened past its centre"
                );
                assert!(
                    eyes.ring[channel] < eyes.outer[channel] + 1e-3,
                    "seed {seed}: the ring is not darker than the rim"
                );
            }
        }
        assert!(
            warm >= 24,
            "{warm}/40 rolled irises were warm; brown should be the population's home"
        );
    }

    #[test]
    fn a_person_s_lids_leave_the_iris_bare_and_the_globe_s_sides_covered() {
        // The opening is what the skin of the lids leaves of the globe, asked of
        // the built body. A person's reaches further round outward than toward
        // the nose, as life's does, so it is not centred on the gaze: the iris
        // has to lie inside it with white on both sides, and the globe's sides
        // outside it.
        for seed in [1i64, 7, 23, 42] {
            let mut record = crate::AvatarRecord::new("Opened", Archetype::default());
            record.reroll(seed);
            let avatar = crate::Avatar::build_for_shape(&record).expect("a biped builds");
            let eyes = avatar.parts.eyes.as_ref().expect("a humanoid has eyes");
            let head = avatar.rig.joints[eyes.head].position;
            // The right eye, whose nose is toward `+X`.
            let at = eyes.right.aperture(Some((&avatar.parts.body, head)), true);
            let (outward, inward) = (-at.span.0, at.span.1);
            println!("seed {seed}: {at:?}");
            for (side, reach) in [("outward", outward), ("inward", inward)] {
                assert!(
                    (LIMBUS..1.4).contains(&reach),
                    "seed {seed}: the eye opens {reach} rad {side}"
                );
            }
            assert!(
                (0.05..0.25).contains(&at.share),
                "seed {seed}: {}",
                at.share
            );
            assert!(at.centre.1.abs() < 0.2, "seed {seed}: {:?}", at.centre);
        }
    }

    #[test]
    fn a_body_gets_two_eyes_set_in_its_face() {
        let pair = eyes(&EyeParams::default());
        // Named by the coordinate convention rather than by which is further
        // along X: left is `+X` on a body facing `+Z` (#142, and see
        // [`crate::plan::Limb`]). Comparing the two against each other would
        // pass on a pair that was simply the wrong way round.
        assert!(pair.left.pivot.x > 0.0, "the left eye is at +X");
        assert!(pair.right.pivot.x < 0.0, "the right eye is at -X");
        assert!(
            pair.left.pivot.z > 0.0,
            "eyes belong on the front of a head"
        );
        assert_eq!(pair.left.pivot.x, -pair.right.pivot.x, "and are symmetric");
    }

    #[test]
    fn a_globe_is_a_solid() {
        let params = EyeParams::default();
        for pair in [eyes(&params), beast(&params)] {
            assert!(
                pair.left.globe.is_closed_manifold(),
                "{:?}",
                pair.left.globe.manifold_report()
            );
        }
    }

    #[test]
    fn an_eye_never_outgrows_the_head_it_is_in() {
        // An eye grows with the head it is in and never faster, so no build
        // reads as all eyes.
        let of = |height: f32, head_size: f32| {
            let plan = Archetype::Humanoid(HumanoidParams {
                height,
                head_size,
                ..Default::default()
            });
            let avatar = crate::Avatar::build_for_shape(&crate::AvatarRecord::new("Eyed", plan));
            let avatar = avatar.expect("a person builds");
            let eyes = avatar.parts.eyes.expect("a person has eyes");
            // The skull's reach over its joint.
            let crown = avatar.parts.body.bounds().1.y - avatar.rig.joints[eyes.head].position.y;
            (eyes.left.radius, crown)
        };
        for (what, small, large) in [
            ("a bigger head", of(1.75, -1.0), of(1.75, 1.0)),
            ("a taller body", of(1.3, 0.5), of(2.1, 0.5)),
        ] {
            let (eye, skull) = (large.0 / small.0, large.1 / small.1);
            println!("{what}: the skull grows {skull:.3}, the eye {eye:.3}");
            assert!(
                eye >= 1.0 && eye <= skull * 1.001,
                "{what}: {eye} against {skull}"
            );
        }
    }

    #[test]
    fn the_sliders_move_the_eyes_the_way_they_say() {
        let wide = eyes(&EyeParams {
            spacing: 1.0,
            ..Default::default()
        });
        let close = eyes(&EyeParams {
            spacing: -1.0,
            ..Default::default()
        });
        // Measured as the SEPARATION rather than as the signed `x` of one eye,
        // which is what the slider actually moves. Reading it off one eye's
        // coordinate meant this test was quietly asserting which side that eye
        // was on, and it failed when #142 corrected the answer — which is a
        // slider test failing over a naming change, so it was measuring the
        // wrong thing.
        let apart = |pair: &Eyes| (pair.left.pivot.x - pair.right.pivot.x).abs();
        assert!(apart(&wide) > apart(&close), "wider is wider");

        let big = eyes(&EyeParams {
            size: 1.0,
            ..Default::default()
        });
        let small = eyes(&EyeParams {
            size: 0.0,
            ..Default::default()
        });
        let grown = big.left.radius / small.left.radius;
        println!("the size axis makes an eye {grown:.3} of itself");
        assert!(grown > 1.05, "a large eye is {grown} of a small one");

        let sunken = eyes(&EyeParams {
            depth: 1.0,
            ..Default::default()
        });
        let bulging = eyes(&EyeParams {
            depth: -1.0,
            ..Default::default()
        });
        assert!(sunken.left.pivot.z < bulging.left.pivot.z);
    }

    #[test]
    fn lids_swing_further_above_the_eye_than_below_it() {
        // Real blinks are mostly the upper lid. Splitting the motion evenly is
        // the giveaway that nobody looked at one.
        let pair = eyes(&EyeParams::default());
        let eye = &pair.left;
        let upper = eye.lid_rotation(1.0, true).to_axis_angle().1;
        let lower = eye.lid_rotation(1.0, false).to_axis_angle().1;
        assert!(upper > lower * 2.0, "upper {upper:.2} vs lower {lower:.2}");
    }

    #[test]
    fn an_eye_looks_where_it_is_told_but_only_so_far() {
        let pair = eyes(&EyeParams::default());
        let eye = &pair.left;

        let ahead = eye.gaze_rotation(eye.pivot + Vec3::Z, 0.6);
        assert!(
            ahead.is_near_identity(),
            "looking straight ahead is no turn"
        );

        let aside = eye.gaze_rotation(eye.pivot + Vec3::new(1.0, 0.0, 1.0), 0.6);
        assert!((aside.to_axis_angle().1 - 0.6).abs() < 1e-4, "clamped");

        let slight = eye.gaze_rotation(eye.pivot + Vec3::new(0.1, 0.0, 1.0), 0.6);
        assert!(
            slight.to_axis_angle().1 < 0.6,
            "a small look is not clamped"
        );
    }

    #[test]
    fn sanitize_clamps_and_is_idempotent() {
        let mut params = EyeParams {
            size: 9.0,
            spacing: f32::NAN,
            depth: -7.0,
            aperture: f32::INFINITY,
            inner: [2.0, -1.0, f32::NAN],
            ..EyeParams::default()
        };
        params.sanitize();
        // Bounds are the exploration envelope (#160).
        assert_eq!(params.size, 2.0);
        assert_eq!(params.spacing, 0.0);
        assert_eq!(params.depth, -3.0);
        assert_eq!(params.aperture, 0.8);
        // A colour clamps to its channel range; NaN clamps to the floor.
        assert_eq!(params.inner[0], 1.0);
        assert_eq!(params.inner[1], 0.0);
        assert_eq!(params.inner[2], 0.0);

        let once = params;
        params.sanitize();
        assert_eq!(once, params);
    }

    /// Which colour band a direction from the pivot falls in, by asking the
    /// iris for its own pole colours rather than repeating its constants.
    fn is_pupil(iris: &Iris, polar: f32, azimuth: f32) -> bool {
        let params = EyeParams::default();
        let (sin, cos) = azimuth.sin_cos();
        let at = Vec3::new(polar.sin() * cos, polar.sin() * sin, polar.cos());
        iris.colour(at, &params) == iris.colour(Vec3::Z, &params)
    }

    #[test]
    fn a_slit_is_tall_and_a_bar_is_wide() {
        use std::f32::consts::FRAC_PI_2;
        let (slit, bar) = (Iris::beast(Pupil::Slit), Iris::beast(Pupil::Bar));
        // Three tenths of a radian off the gaze: up is still the slit's
        // pupil and across is already its iris, and the bar the other way.
        assert!(is_pupil(&slit, 0.3, FRAC_PI_2) && !is_pupil(&slit, 0.3, 0.0));
        assert!(is_pupil(&bar, 0.3, 0.0) && !is_pupil(&bar, 0.3, FRAC_PI_2));
        // And a round pupil is round.
        let round = Iris::beast(Pupil::Round);
        assert_eq!(is_pupil(&round, 0.2, 0.0), is_pupil(&round, 0.2, FRAC_PI_2));
    }

    #[test]
    fn a_beast_globe_carries_its_pupil_edge_on_a_ring_pair() {
        // Every vertex of the globe falls on the side of the slit's edge its
        // ring was laid on: the inner ring of the pair is all pupil and the
        // outer is all iris, at every azimuth round the ellipse.
        let iris = Iris::beast(Pupil::Slit);
        let mesh = beast_globe(1.0, &iris);
        let params = EyeParams::default();
        let pupil = iris.colour(Vec3::Z, &params);
        let (mut inside, mut outside) = (0, 0);
        for &point in &mesh.positions {
            let direction = point.normalize();
            let polar = direction.z.clamp(-1.0, 1.0).acos();
            let edge = iris.pupil_edge(direction.y.atan2(direction.x));
            let coloured = iris.colour(point, &params) == pupil;
            if (polar - edge).abs() < EDGE {
                assert_eq!(
                    coloured,
                    polar < edge,
                    "a vertex at {polar} beside an edge at {edge}"
                );
                if coloured {
                    inside += 1;
                } else {
                    outside += 1;
                }
            }
        }
        assert!(
            inside >= 24 && outside >= 24,
            "{inside} in and {outside} out at the edge"
        );
        assert!(mesh.is_closed_manifold());
    }
}
