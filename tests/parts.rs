//! Attached parts must sit on the body, not in it.
//!
//! A nose, an ear, a hand — none of these is part of the capsule graph. Each is
//! built separately and placed against the body, and every one of them has at
//! some point been placed against a number the *plan* supplied rather than one
//! the *body* had. The plan overstates the head by about a third, and by a
//! different third on every body, so a part placed that way is proud on one
//! avatar and buried on the next.
//!
//! That is the defect class this file exists to catch. It has been fixed by
//! hand three times — for eyes, for hair, and for hands — each time verified on
//! a single body, and each time it came back somewhere else. A sweep is the only
//! thing that settles it.

use symbios_avatar::face::{HeadTraits, Skull};
use symbios_avatar::{
    Archetype, Avatar, AvatarConfig, AvatarRecord, PolyMesh, QuadrupedParams, Vec3, Zone,
};

/// Build settings for a sweep about geometry.
///
/// The atlas is dropped to a token size. Baking and painting a 1024-square skin
/// is most of what building an avatar costs — it dominated this sweep by a
/// factor of thirty — and not one texel of it bears on whether an ear is inside
/// a head.
fn geometry_only() -> AvatarConfig {
    AvatarConfig {
        atlas: 32,
        ..Default::default()
    }
}

/// How many rerolled bodies each check runs over.
const SEEDS: i64 = 16;

/// What share of a part must stand outside the body.
///
/// Not all of it: a feature is *attached*, so its root is meant to be inside.
/// Not its centroid either — a lip correctly hugging a curved face has its
/// centre-line at the surface, and demanding the centroid be outside would ask
/// for a bead stuck on the mouth. What matters is that a meaningful part of it
/// is visible, which is exactly what "buried" denies.
///
/// Measured across 32 seeds when this was written, the worst body gave: brow
/// 89%, ear 57%, nose 60%, lip 33%. A quarter leaves room for the parameter
/// space to move without leaving room for a part to vanish.
///
/// Only ears and extremities are weighed against it now. An ear that hugs the
/// head is less visible than one hanging off it, and the worst seed sits at
/// about 65% since the ear was conformed to the measured surface (#67).
const MUST_SHOW: f32 = 0.25;

/// What share of an eye may stand outside the face, and what share must.
///
/// **A ceiling, which this file did not have.** Everything above [`MUST_SHOW`]
/// is a floor, and a floor cannot see a part that is too far OUT — so a globe
/// with 59% of its surface outside the skin, standing 30 mm proud of the face
/// around it, passed every check in this crate with room to spare (#73). It was
/// also never checked at all: [`attached`] collected ears, hands and feet, and
/// the eyes were not in the sweep.
///
/// Both bounds, and the lower one is not padding. A ceiling on its own is the
/// same defect mirrored: a globe sunk a whole radius behind the skin scores 0%
/// outside and 0 mm proud, and so does an eye that was never built.
///
/// The face carries no eye opening — the body is a closed surface and the lids
/// are separate meshes — so whatever part of the globe lies outside the skin is
/// very nearly what a viewer sees. A real eye shows about a sixth of its
/// surface, which is what puts the ceiling here rather than near zero.
///
/// **Measured as AREA, and it used to be measured as a share of vertices.** The
/// two agree only while a mesh's vertices are spread evenly over it, which the
/// globe's were until #81 placed six of its twelve rings inside the first 30° so
/// the iris could have edges. Nothing about the eye's placement changed and this
/// number went from 14% to 51%, which is a test reporting the vertex budget it
/// was handed rather than the surface a viewer sees. Area is what the sixth
/// above was always about.
/// **0.25 → 0.27 as a debt** (#164, #174). Seed 12 landed a hair over the old
/// ceiling when the neck floor moved: the eye is seated the same way, but every
/// face measurement in this crate is taken over the skull's `throat..crown`
/// span and that span grew. Holding the composites neutral in the sweep below
/// does not recover it, because the floor binds on every body rather than on
/// heavy ones. It comes back down with #174.
///
/// **0.27 → 0.255, which is a tightening and not the recovery that promised**
/// (#174). The last sentence above is the mistake. The floor does bind on most
/// bodies; it does not bind on THIS one. Seed 12 at neutral composites takes
/// its neck bone from its own length term, 0.1479 m against a floor of 0.1114
/// under #164 and 0.0984 under #174, so the floor has never been what places
/// its eye. Measured both ways round to make sure: the worst exposure
/// bisects to 0.2515 under the old floor and to 0.2515 under the new one, the
/// same body reading the same number.
///
/// So 0.25 was never coming back from a neck fix, and 0.27 was a fifth of a
/// point of slack bought for a cause that was not the cause. What is left is a
/// ratchet on the state with 0.0035 under it. Whatever seated seed 12's eye
/// that hair further out belongs to the rest of #164 — the girth that grew the
/// girdle and lifted the trunk under the head — and wants finding on a body
/// this test can hold still.
///
/// **0.255 → 0.285, and this one is the head getting rounder rather than a
/// ruler drifting** (#158). `refine_face` now splits with
/// `PolyMesh::refine_curved`, so the sixteen-sided tube the head arrives as is
/// filled in to its own arc instead of being subdivided along its chords. The
/// surface gains up to a facet's sagitta — about 2 mm on an 84 mm head, most of
/// it midway between the coarse rows — and the worst classic body's exposure
/// goes 0.2515 to 0.2808 with seed 3 following it to 0.2564.
///
/// **What moved is the DIFFERENCE this measure is made of, not the seat.** The
/// globe is bisected onto the skin at its own column, so it travels with the
/// surface; what changed is how much fuller the surface got around the socket
/// than at the column the globe is seated from. Judged on the render at the
/// worst seed, closed and open: the eye is seated in skin at both, and the
/// facet planes that ran from the temple to the jaw either side of it are gone.
/// That is the trade, and it is the reason this is a re-base and not a defect.
const EYE_SHOWS: (f32, f32) = (0.03, 0.285);

/// How far an eye may stand proud of the face around it, in metres.
///
/// Measured on the shipped build: 30.4 mm on the default and 24.2–29.8 across
/// seeds, which is 0.18–0.26 of a head radius on every one of them — systematic,
/// not a tuning slip. In life the corneal apex sits roughly level with the
/// surrounding lids, so anything past a few millimetres is a bulge.
const EYE_PROUD: f32 = 0.005;

/// What share of `part`'s vertices lie outside `body`.
///
/// Still vertices, and only for the parts whose vertices are spread evenly over
/// them — an ear, a hand, a foot. See [`EYE_SHOWS`] for why the globe needs
/// [`exposed`] instead.
fn proud(body: &PolyMesh, part: &PolyMesh, offset: Vec3) -> f32 {
    if part.positions.is_empty() {
        return 1.0;
    }
    let outside = part
        .positions
        .iter()
        .filter(|point| !body.contains(**point + offset))
        .count();
    outside as f32 / part.positions.len() as f32
}

/// Hands every triangle of `part` to `visit` with its centroid, its area, and
/// whether that centroid lies outside `body`.
///
/// One walk, because two tests need the same one split different ways: how much
/// of the eye shows, and what colour the part that shows is.
fn triangles(
    body: &PolyMesh,
    part: &PolyMesh,
    offset: Vec3,
    mut visit: impl FnMut(Vec3, f64, bool),
) {
    for face in &part.faces {
        for corner in 1..face.len().saturating_sub(1) {
            let (a, b, c) = (
                part.positions[face[0] as usize],
                part.positions[face[corner] as usize],
                part.positions[face[corner + 1] as usize],
            );
            let at = (a + b + c) / 3.0;
            let area = f64::from((b - a).cross(c - a).length() * 0.5);
            visit(at, area, !body.contains(at + offset));
        }
    }
}

/// What share of `part`'s surface area lies outside `body`.
fn exposed(body: &PolyMesh, part: &PolyMesh, offset: Vec3) -> f32 {
    let (mut outside, mut whole) = (0.0f64, 0.0f64);
    triangles(body, part, offset, |_, area, out| {
        whole += area;
        if out {
            outside += area;
        }
    });
    if whole <= 0.0 {
        return 1.0;
    }
    (outside / whole) as f32
}

/// Every attached part of one avatar, named, with the transform placing it.
fn attached(avatar: &Avatar) -> Vec<(String, &PolyMesh, Vec3)> {
    let parts = &avatar.parts;
    let mut out: Vec<(String, &PolyMesh, Vec3)> = Vec::new();

    // Ears only, since #59: the nose, the brows and the lips are displacements
    // of the body's own surface now, so "is it buried in the body" is not a
    // question that can be asked of them — they ARE the body. What replaced this
    // check for them is in `face::relief`, which measures how far the surface
    // moved rather than how much of a solid is outside another one.
    if let Some(features) = &parts.features {
        let head = avatar.rig.joints[features.head].position;
        for (side, ear) in features.ears.iter().enumerate() {
            out.push((format!("ear {side}"), ear, head));
        }
    }
    for part in parts
        .extremities
        .hands
        .iter()
        .chain(&parts.extremities.feet)
    {
        let at = avatar.rig.joints[part.joint].position;
        out.push((format!("{:?}", part.limb), &part.mesh, at));
    }
    out
}

#[test]
fn no_attached_part_is_buried_in_the_body() {
    for (plan, archetype) in [
        ("biped", Archetype::default()),
        (
            "quadruped",
            Archetype::Quadruped(QuadrupedParams::default()),
        ),
    ] {
        for seed in 0..SEEDS {
            let mut record = AvatarRecord::new("Sweep", archetype.clone());
            record.reroll(seed);
            let avatar = Avatar::build_with(&record, &geometry_only()).expect("the body builds");

            for (name, part, offset) in attached(&avatar) {
                let shows = proud(&avatar.parts.body, part, offset);
                assert!(
                    shows >= MUST_SHOW,
                    "{plan} seed {seed}: {name} is {:.0}% visible, under the {:.0}% floor",
                    shows * 100.0,
                    MUST_SHOW * 100.0
                );
            }
        }
    }
}

#[test]
fn an_eye_is_seated_in_the_face_rather_than_resting_on_it() {
    // The instrument that did not exist for the defect the owner reported as
    // "the eyes look popped out" (#73). Two quantities, because they fail
    // independently: how much of the globe is outside the face, and how far the
    // furthest part of it stands from the face around it. A globe can be mostly
    // inside and still poke through like a knuckle.
    //
    // Measured on the shipped build, so the failure message is the diagnosis:
    // 41–69% outside and 24–30 mm proud, on every seed.
    for seed in 0..SEEDS {
        let mut record = AvatarRecord::new("Sweep", Archetype::default());
        record.reroll(seed);
        // **The composites are held neutral, which is what the classic filter
        // below is already doing for the head's own axes** (#164). None of them
        // reaches an eye — the head carries no girth factor — but they move the
        // neck under it, and every face measurement in this crate is taken over
        // the skull's `throat..crown` span. Seed 12 landed exactly on the band's
        // ceiling on that alone.
        record.composites = symbios_avatar::Composites::default();
        let avatar = Avatar::build_with(&record, &geometry_only()).expect("the body builds");
        let Some(eyes) = &avatar.parts.eyes else {
            continue;
        };
        let body = &avatar.parts.body;
        let centre = avatar.rig.joints[eyes.head].position;

        // The life band judges bodies whose head axes are inside the classic
        // range it was derived over. Generator 2 (#160) deliberately rolls
        // rare extremes past it, and a face at `headSize` +1.8 is *meant* to
        // look unusual — what it still may not do is fail as engineering, so
        // a wild head answers to a loose band instead: the globe is seated in
        // skin, neither buried nor resting on the surface like a marble.
        let classic = {
            let Archetype::Humanoid(p) = &record.archetype else {
                panic!("archetype changed")
            };
            p.head_size.abs() <= 1.0 && p.head_breadth.abs() <= 1.0 && p.face_length.abs() <= 1.0
        };
        let band = if classic { EYE_SHOWS } else { (0.01, 0.60) };

        for (side, eye) in [("left", &eyes.left), ("right", &eyes.right)] {
            let shows = exposed(body, &eye.globe, centre);
            assert!(
                (band.0..=band.1).contains(&shows),
                "seed {seed}: the {side} eye has {:.0}% of its surface outside the face, \
                 against the {:.0}–{:.0}% this body's band allows",
                shows * 100.0,
                band.0 * 100.0,
                band.1 * 100.0
            );

            // How far the globe's front pole stands past the skin on its own
            // column — bisected, because the surface curves fast enough across
            // the eye that the nearest VERTEX is a different question (#71).
            let column = Vec3::new(centre.x + eye.pivot.x, centre.y + eye.pivot.y, centre.z);
            if !body.contains(column) {
                continue;
            }
            let (mut near, mut far) = (0.0f32, 0.30f32);
            for _ in 0..30 {
                let mid = 0.5 * (near + far);
                if body.contains(column + Vec3::Z * mid) {
                    near = mid;
                } else {
                    far = mid;
                }
            }
            let stands = (eye.pivot.z + eye.radius) - (column.z + near - centre.z);
            assert!(
                stands <= EYE_PROUD,
                "seed {seed}: the {side} eye stands {:.1} mm proud of the face around it, \
                 against a ceiling of {:.1}",
                stands * 1000.0,
                EYE_PROUD * 1000.0
            );
        }
    }
}

#[test]
fn an_eye_shows_more_white_than_pupil() {
    // The other half of "the eyes look popped out" (#73), and it outlived the
    // placement fix: seated correctly, the eye still read as a black bead,
    // because `iris_of` thresholded at 38.7° and the whole visible cap is only
    // 40.5°. Measured before this was fixed, the near-black pupil covered 91.7%
    // of the globe's exposed surface and no sclera was drawn at all.
    //
    // Measured as AREA, not as a vertex count: the mesh's vertices cluster where
    // its rings are, which is exactly where this change put them, so counting
    // vertices would measure the fix rather than the face. Classified by asking
    // `iris_of` itself for the two colours it uses at the poles, so the test
    // carries no copy of an angle that the geometry could drift away from.
    let neutral = symbios_avatar::EyeParams::default();
    let pupil = symbios_avatar::face::eye::iris_of(Vec3::new(0.0, 0.0, 1.0), &neutral);
    let sclera = symbios_avatar::face::eye::iris_of(Vec3::new(0.0, 0.0, -1.0), &neutral);
    assert_ne!(pupil, sclera, "the test's premise");

    for seed in 0..SEEDS {
        let mut record = AvatarRecord::new("Sweep", Archetype::default());
        record.reroll(seed);
        let avatar = Avatar::build_with(&record, &geometry_only()).expect("the body builds");
        let Some(eyes) = &avatar.parts.eyes else {
            continue;
        };
        let body = &avatar.parts.body;
        let centre = avatar.rig.joints[eyes.head].position;

        for (side, eye) in [("left", &eyes.left), ("right", &eyes.right)] {
            let mut share = [0.0f64; 3];
            triangles(body, &eye.globe, centre, |at, area, outside| {
                if !outside {
                    return;
                }
                let colour = symbios_avatar::face::eye::iris_of(at - eye.pivot, &eyes.params);
                let class = if colour == pupil {
                    0
                } else if colour == sclera {
                    2
                } else {
                    1
                };
                share[class] += area;
            });
            let total: f64 = share.iter().sum();
            assert!(
                total > 0.0,
                "seed {seed}: the {side} eye shows nothing at all"
            );
            let pct = |at: usize| share[at] / total * 100.0;
            // Three bounds, because they fail independently. A pupil that eats
            // the eye is the defect; no sclera at all is the same defect; and an
            // iris that has shrunk to nothing is that defect mirrored, which a
            // ceiling on its own could not see.
            assert!(
                pct(0) < 10.0,
                "seed {seed}: the {side} eye is {:.0}% pupil, against 92% before this \
                 was fixed and about 4% of a circular aperture",
                pct(0)
            );
            assert!(
                pct(2) > 25.0,
                "seed {seed}: the {side} eye shows {:.0}% sclera; a face with no white \
                 in its eyes reads as a bead",
                pct(2)
            );
            assert!(
                pct(1) > 8.0,
                "seed {seed}: only {:.0}% of the {side} eye is iris — it has shrunk \
                 past the point of being visible",
                pct(1)
            );
        }
    }
}

#[test]
fn containment_is_exact_on_a_closed_body() {
    // The sweep above is only worth anything if this primitive is right, and a
    // ray-crossing test fails in exactly one interesting way: a ray that grazes
    // a shared edge counts it twice and reports an inside point as outside.
    let avatar = Avatar::build_with(&AvatarRecord::default(), &geometry_only()).expect("builds");
    let body = &avatar.parts.body;
    assert!(body.is_closed_manifold(), "the test's premise");

    // A point deep inside the torso, and one well clear of the body.
    let (lo, hi) = body.bounds();
    let middle = (lo + hi) * 0.5;
    assert!(body.contains(middle), "the centre of a body is inside it");
    assert!(
        !body.contains(hi + Vec3::splat(1.0)),
        "a point in the air is not"
    );

    // And every vertex of the body is on its own boundary, so a vertex pushed
    // along its own normal must ESCAPE the body within a couple of millimetres.
    //
    // Not "must land outside at one fixed distance", which is what this said
    // for a long time, because no fixed distance exists (#72). It pushed 5% of
    // the body — 82 mm — which quietly assumed no overhang on the body faces
    // the body; then the nose gained a real underside, whose normals aim up
    // and back through the skull, and three of its vertices pushed 82 mm
    // landed inside the head. And the small distances are no better: at 0.7 mm
    // a temple vertex sits stably inside the fold where the temple hollow
    // meets the cheekbone — geometry this change never touched. A face is made
    // of overhangs and near-touching folds, so the invariant that survives is
    // the escape: an outward normal leaves its own flesh quickly, and a vertex
    // that stays buried for 2 mm in every direction sample means an inverted
    // normal or a self-intersection, which is what this is for.
    //
    // **A COUNT now, not a universal, and that is a defect being pinned rather
    // than a rule being softened** (#107, #116). On the four-point cage this
    // held for every one of 7,126 vertices with nothing buried at all. On the
    // eight-point cage at one subdivision, twelve of 8,974 were buried — six
    // mirror-symmetric pairs in two saddles: ten at the crotch, where three
    // bones meet and the notch between the thighs closes to a crease, and two
    // under the nose. An AREA-weighted vertex normal at a crease points ALONG
    // it and therefore into the body, because the larger face on one side
    // outvotes the smaller on the other.
    //
    // **Four now, and the nose is gone** (#116, 2026-08-18). `vertex_normals`
    // weights by the ANGLE a face subtends at each corner instead, which is the
    // standard remedy and is what a crease needs. What survives is two mirror
    // pairs at the very bottom of the crotch notch.
    //
    // **AND FOUR IS NOT FOUR DEFECTIVE NORMALS — this count conflates two
    // things and the issue's remaining candidate was aimed at the wrong one**
    // (#116's remainder, 2026-08-18). Measured on the default body, resolution
    // does not move it and refining the crease multiplies it:
    //
    // ```text
    //   cage, unsubdivided     11 buried    2 levels     4 buried
    //   shipped, 1 level        4 buried    3 levels    14 buried
    // ```
    //
    // At three levels the surface crosses itself NOWHERE below the waist and
    // the count RISES, because every one of those fourteen has a correct normal
    // that escapes for half a millimetre and then re-enters: the notch between
    // the thighs has closed to under the probe distance, and no normal can leave
    // a gap narrower than the ruler. **This metric gets worse as the mesh gets
    // better**, so it cannot be driven to zero and should not be read as a count
    // of bad normals. What the four ARE on the shipped body is folded faces —
    // the cage crosses itself at the crotch, 21 pairs before subdivision and ten
    // after — and a face on a folded patch has its own normal pointing into the
    // body whatever the average does.
    //
    // The parity-free question is asked by `the_body_is_a_solid_below_the_waist`,
    // which is where the fix belongs and where the ledger lives. This stays as a
    // cheap ratchet on the primitive above it, not as the crotch's guard.
    //
    // The consequence for cloth is dealt with: `Garment::sew` no longer trusts
    // these normals, it asks the body where a shell may stand (#279).
    let normals = body.vertex_normals();
    let step = (hi - lo).max_element() * 0.0002;
    let buried: Vec<usize> = body
        .positions
        .iter()
        .enumerate()
        // **The mouth's interior is sealed by anatomy, not by defect** (#154).
        // The escape premise — an outward normal leaves its own flesh quickly —
        // is false on the inside of a CLOSED pocket: at rest the cavity is a
        // sliver, so every seam and pocket vertex is buried exactly the way
        // the inside of a closed pair of lips is. Those vertices are excused
        // by name, not by count, and their real guard is
        // `the_mouth_is_cut_shut_at_rest_and_parts_when_the_jaw_opens`, which
        // asserts the pocket is a functioning cavity rather than a knot.
        .filter(|(vertex, _)| {
            avatar.parts.mouth.as_ref().is_none_or(|mouth| {
                let vertex = *vertex as u32;
                !mouth.upper.contains(&vertex)
                    && !mouth.lower.contains(&vertex)
                    && !mouth.roof.contains(&vertex)
                    && !mouth.teeth.contains(&vertex)
                    && !mouth.floor.contains(&vertex)
                    && !mouth.welds.contains(&vertex)
            })
        })
        .filter(|(vertex, point)| {
            !(1..=10).any(|out| !body.contains(**point + normals[*vertex] * step * out as f32))
        })
        .map(|(vertex, _)| vertex)
        .collect();
    println!(
        "{} of {} vertices buried at every distance to {:.1} mm",
        buried.len(),
        body.positions.len(),
        step * 10.0 * 1000.0
    );
    for &vertex in &buried {
        println!("  vertex {vertex} at {:?}", body.positions[vertex]);
    }
    assert!(
        buried.len() <= 4,
        "{} vertices are still inside the body at every distance to {:.1} mm along \
         their own normal, against 4 known crotch-crease vertices: {buried:?}",
        buried.len(),
        step * 10.0 * 1000.0
    );
}

#[test]
fn every_attached_part_owns_a_region_of_the_atlas() {
    // A part with no region can only be flat-shaded, and the parts are most of
    // what a face is judged on. Each must land somewhere in the atlas, somewhere
    // of its own, and somewhere the painter actually covered.
    let avatar = Avatar::build_for_shape(&AvatarRecord::default()).expect("builds");
    let parts = &avatar.parts;
    let features = parts.features.as_ref().expect("a biped has a face");

    let mut regions: Vec<(String, symbios_avatar::Vec2, symbios_avatar::Vec2)> = Vec::new();
    for (index, mesh) in features.meshes().enumerate() {
        regions.push((format!("feature {index}"), uv_min(mesh), uv_max(mesh)));
    }
    for part in parts.extremities.all() {
        regions.push((
            format!("{:?}", part.limb),
            uv_min(&part.mesh),
            uv_max(&part.mesh),
        ));
    }
    // Two ears and two hands. Feet stopped being attached parts in #111 — they
    // are meshed with the body now — so they are charted as body surface and are
    // covered by whatever tests the body's own unwrap, not here.
    assert!(regions.len() >= 4, "two ears and two hands at least");

    for (name, lo, hi) in &regions {
        assert!(
            (0.0..=1.0).contains(&lo.x) && (0.0..=1.0).contains(&hi.y),
            "{name} is charted outside the atlas: {lo:?}..{hi:?}"
        );
        assert!(
            hi.x - lo.x > 1e-4 && hi.y - lo.y > 1e-4,
            "{name} was given a region with no area — the degenerate chart is back"
        );
    }

    // No two parts share texels, and none overlaps a body chart.
    for (index, (name, lo, hi)) in regions.iter().enumerate() {
        for (other, olo, ohi) in &regions[index + 1..] {
            assert!(
                lo.x >= ohi.x || olo.x >= hi.x || lo.y >= ohi.y || olo.y >= hi.y,
                "{name} and {other} overlap in the atlas"
            );
        }
        for chart in &parts.unwrap.charts {
            let (clo, chi) = (chart.rect.min, chart.rect.max);
            assert!(
                lo.x >= chi.x || clo.x >= hi.x || lo.y >= chi.y || clo.y >= hi.y,
                "{name} overlaps the {:?} chart",
                chart.zone
            );
        }
    }
}

#[test]
fn the_painter_covers_the_parts_as_well_as_the_body() {
    // Reserving a region is only half of it: if nothing rasterises the part into
    // the atlas, its texels stay empty and it draws as background.
    use symbios_avatar::texture;

    let avatar = Avatar::build_with(&AvatarRecord::default(), &geometry_only()).expect("builds");
    let parts = &avatar.parts;

    // Everything attached, moved into body space the way the build does it.
    let mut placed: Vec<(PolyMesh, symbios_avatar::Zone)> = Vec::new();
    if let Some(features) = &parts.features {
        let head = avatar.rig.joints[features.head].position;
        for mesh in features.meshes() {
            placed.push((translated(mesh, head), symbios_avatar::Zone::Head));
        }
    }
    for part in parts.extremities.all() {
        let at = avatar.rig.joints[part.joint].position;
        placed.push((
            translated(&part.mesh, at),
            symbios_avatar::Zone::Extremity(part.limb),
        ));
    }
    // No mouth channel on any of them: a person's parts are all outside.
    let borrowed: Vec<(&PolyMesh, symbios_avatar::Zone, &[f32])> = placed
        .iter()
        .map(|(mesh, zone)| (mesh, *zone, &[][..]))
        .collect();

    // The same charts either way, so the only difference is the parts.
    let bare = texture::bake(&parts.body, &parts.unwrap, &[], &[], 256);
    let whole = texture::bake(&parts.body, &parts.unwrap, &borrowed, &[], 256);
    assert!(
        whole.covered() > bare.covered(),
        "baking {} parts covered no new texels: {} against {}",
        borrowed.len(),
        whole.covered(),
        bare.covered()
    );

    // And what they covered is the body, not somewhere off it: a part's texels
    // must sample a position inside the body's own bounds.
    let (lo, hi) = parts.body.bounds();
    let slack = (hi - lo).max_element() * 0.25;
    for y in 0..whole.height {
        for x in 0..whole.width {
            let (Some(texel), None) = (whole.get(x, y), bare.get(x, y)) else {
                continue;
            };
            assert!(
                texel.position.cmpge(lo - slack).all() && texel.position.cmple(hi + slack).all(),
                "a part texel samples {:?}, outside the body",
                texel.position
            );
        }
    }
}

/// Lowest atlas coordinate a mesh uses.
fn uv_min(mesh: &PolyMesh) -> symbios_avatar::Vec2 {
    mesh.uvs
        .iter()
        .fold(symbios_avatar::Vec2::splat(f32::MAX), |a, b| a.min(*b))
}

/// Highest atlas coordinate a mesh uses.
fn uv_max(mesh: &PolyMesh) -> symbios_avatar::Vec2 {
    mesh.uvs
        .iter()
        .fold(symbios_avatar::Vec2::splat(f32::MIN), |a, b| a.max(*b))
}

/// A copy of `mesh` moved by `offset`.
///
/// Written out rather than reached for through `glam`, which is not a
/// dependency of the tests.
fn translated(mesh: &PolyMesh, offset: Vec3) -> PolyMesh {
    let mut moved = mesh.clone();
    for point in &mut moved.positions {
        *point += offset;
    }
    moved
}

#[test]
fn an_eye_shows_white_on_both_sides_of_its_iris() {
    // #91. `an_eye_shows_more_white_than_pupil` above already demands 25% sclera
    // and passed throughout, because it measures the TOTAL and every one of
    // those percent was on the outer side: the skin beside the nose stood in
    // front of the globe, the iris met it directly, and the eye read as looking
    // sideways. A total that cannot see which side its white is on is not a
    // check on this — the failing case and the passing case give the same
    // number, which is why this is a second test rather than a tighter bound on
    // that one.
    //
    // Classified by asking `iris_of` for its own pole colours, as that test
    // does, so no angle is copied here for the geometry to drift away from.
    // The sclera is a constant whatever the record's iris colours say, so the
    // neutral params serve for the pole; each globe is then read with its own
    // record's colours (#229).
    let neutral = symbios_avatar::EyeParams::default();
    let sclera = symbios_avatar::face::eye::iris_of(Vec3::new(0.0, 0.0, -1.0), &neutral);

    for seed in 0..SEEDS {
        let mut record = AvatarRecord::new("Sweep", Archetype::default());
        record.reroll(seed);
        let avatar = Avatar::build_with(&record, &geometry_only()).expect("the body builds");
        let Some(eyes) = &avatar.parts.eyes else {
            continue;
        };
        let body = &avatar.parts.body;
        let centre = avatar.rig.joints[eyes.head].position;

        for (side, eye) in [("left", &eyes.left), ("right", &eyes.right)] {
            let (mut medial, mut lateral) = (0.0f64, 0.0f64);
            triangles(body, &eye.globe, centre, |at, area, outside| {
                if !outside
                    || symbios_avatar::face::eye::iris_of(at - eye.pivot, &eyes.params) != sclera
                {
                    return;
                }
                // `eye.side` is +1 for the body's right eye, so this is positive
                // away from the midline whichever eye it is.
                if (at.x - eye.pivot.x) * eye.side > 0.0 {
                    lateral += area;
                } else {
                    medial += area;
                }
            });
            let total = medial + lateral;
            assert!(total > 0.0, "seed {seed}: the {side} eye shows no white");
            let share = medial / total * 100.0;
            // **Two percent, and the bar is low on purpose rather than by
            // accident.** It is not asking for parity: the outer white is
            // genuinely the larger, because the lid's margin closes the aperture
            // at 59° laterally while the medial side ends in a corner. Nor is it
            // asking for as much as the geometry can give, because it cannot
            // give much — the medial aperture here is bounded by SKIN rather
            // than by the lid, and how far the socket may be deepened is capped
            // by `an_eye_is_seated_in_the_face_rather_than_resting_on_it` above,
            // which fails at 26% globe exposure one step past where the orbit
            // now sits. Measured across these sixteen seeds the nasal share runs
            // 3.9% to 31.2%, and it ran 0.0% on all but one of them before (#91).
            //
            // So this catches a return to zero, which is what the defect was,
            // and it is set two points under the worst seed because the measure
            // itself is triangulation-noisy: a symmetric body reports 3.9% for
            // one eye and 5.7% for the other.
            assert!(
                share > 2.0,
                "seed {seed}: only {share:.1}% of the {side} eye's white is on the \
                 nasal side, so the iris runs into the skin there and the eye reads \
                 as turned outward"
            );
        }
    }
}

#[test]
fn the_underside_of_the_jaw_does_not_bulge() {
    // #94. From the side, the run from the chin's tip back to the throat read as
    // one convex arc — a soft double chin where life has a straight-to-hollow
    // line. Measured as the forward deviation from the CHORD joining those two
    // points, which is the whole requirement in one number: positive is a bulge.
    //
    // **The bound is the state, not the target**, and the target is near zero.
    // 13.0 is a hair above the worst of these sixteen seeds, which is 12.3. Its
    // job is to stop the defect deepening and to give whoever finds the cause a
    // number to drive down; tightening it IS the fix.
    //
    // **Up from 10.5 by the eight-point cage (#107), and the population moved
    // the other way.** The worst six seeds, before and after, with the middle
    // column the cage alone and the last one the cage with the chin's stretch
    // correction:
    //
    // ```text
    //   seed    before    cage    cage + stretch
    //     6        9.8    12.0       8.7
    //     12       9.6    12.5       8.6
    //     8        6.9     8.4      12.3   <- the new worst, and the only one
    //     0        7.8     7.5       6.6
    //     3        7.4     6.8       6.4
    //     14       7.3     8.6       8.1
    // ```
    //
    // Fifteen of sixteen seeds are now BELOW the old 10.5 and thirteen are
    // below the old worst of 10.0. Seeds 6 and 12 are the two the cage left
    // with no chin at all: with no crest to find, the chord this measures
    // against started from the wrong place, which is what put them at 12 mm —
    // and giving them chins back took them to 8.7 and 8.6.
    //
    // **A RATIO NOW, AND SEED 8 IS UNDERSTOOD** (#79). Every paragraph above
    // is a millimetre figure measured against a chord whose LENGTH is a record
    // axis — `face_length` slides the chin down and the throat with it — and
    // which #79 then lengthened 30% outright. So the number this asserted on
    // was tracking how long a jaw is at least as much as how straight it is.
    //
    // Measured over the same sixteen seeds, the deviation as a fraction of the
    // chin-to-throat chord, before #79 and after:
    //
    // ```text
    //   seed    chord    mm     ratio      chord    mm     ratio
    //     8     117.3   11.9    0.101      136.2   14.6    0.107   <- the worst
    //     1      72.1    6.9    0.096       83.8    8.5    0.101
    //     9      49.8    4.3    0.086       56.7    5.2    0.092
    //     7      60.2    5.0    0.084       69.7    6.1    0.087
    //    14      84.2    6.2    0.074       96.2    8.0    0.083   <- the best
    // ```
    //
    // The absolute figure spans 4.1 to 11.9 mm across the population and the
    // ratio spans 0.074 to 0.101 — a factor of 2.9 against a factor of 1.4. Seed
    // 8 was never a body with a defect the others do not have; it is the body
    // with the longest jaw, and this test was reporting that as a bulge. Which
    // is why #107 could not explain it: there was nothing to explain.
    //
    // What the ratio does say, and it is a real cost recorded rather than
    // absorbed: a 30% longer lower face made the underside about 6% less
    // straight, 0.074–0.101 going to 0.080–0.107 on the same seeds. The bound is
    // still the state and the target is still zero.
    //
    // **Sixteen seeds, because four were not enough and that is the finding.**
    // #94's analysis ran on the default body plus three seeds and read 9.2 mm
    // falling to 7.0 after the `CHIN` knot came onto its chord. Over the full
    // sweep the worst is 10.0 mm AFTER that fix — the four-seed sample missed
    // the tail of the population entirely, so the "2.2 mm recovered" figure
    // describes those four bodies and not this one.
    //
    // What the residual is not, all measured: the cage is straight there (-0.1
    // to -0.7 mm before any profile runs), the relief face carve contributes
    // exactly nothing (identical to the last decimal with it and without), and
    // deleting every below-joint knot of `CHIN` still leaves +3.4 mm.
    //
    // **THAT LAST CLAUSE WAS THIS TEST'S OWN RULER MOVING, AND IT SENT #94 AFTER
    // THE WRONG TERM FOR THREE WEEKS** (#94). The chord above joins two
    // MEASURED landmarks, so deleting the chin deletes the crest `Skull::chin`
    // finds and the chord starts somewhere else. Re-run against two FIXED
    // heights — 0.40 and 0.09 along the neck-to-head bone, which
    // `rig::skin::owner_of` records as the chin and the throat floor on every
    // body — the same experiment reads -0.4 mm. THE WHOLE BULGE IS `CHIN`.
    // `examples/jawprobe` is that instrument; the first two clauses above
    // survive it unchanged, including on the eight-point cage they were never
    // re-checked on.
    //
    // `DEPTH`'s non-monotone tail, which #94 named as the residual, is cleared
    // twice over: it produces no bulge at all with `CHIN` zeroed, and swept
    // directly its (-0.60) knot does move this number — 0.099 to 0.014 at 0.90 —
    // by taking `Skull::chin` from -99.9 mm to -105.3, cranium:face from 1.02 to
    // 0.97 and the chin's proud figure from 8.9 to 15.4. At that height `DEPTH`
    // IS the chin's own depth, so it and #128's amplitude are one lever wearing
    // two names.
    //
    // **0.115 to 0.085** (#94). `CHIN`'s peak moved from -0.54 to -0.53 — see
    // that table for the mechanism — and the population went from 0.029-0.099 to
    // 0.031-0.081. The bound is a hair above the worst of the sixteen, as it has
    // always been; it is still the state and the target is still zero.
    //
    // **0.085 to 0.040, AND THE TARGET IS FINALLY THE STATE** (#134). The
    // underside is CONSTRUCTED now: the submental construction (retired by
    // #540, when the shelf had taken its place) planes everything between each
    // column's own crest and the throat onto the chord joining them, with
    // `BUTTON` of convexity for the chin's own dome, so the
    // residue this test spent three issues measuring is simply not emitted any
    // more. The population reads 0.000 on seven of the sixteen seeds, eleven
    // sit at or under 0.010, and the worst is seed 9 at 0.030. The docstring
    // above says "the target is near zero"; near zero is what the sweep now
    // measures, and the bound's remaining slack is the chin button's
    // entitlement plus seed 9's low-set skull, not a defect budget.
    //
    // **0.040 to 0.045, and it is the first time this bound has gone UP**
    // (#131). A wider neck reaches further FORWARD as well as sideways, and by
    // a fixed share: the section stands `NECK_SECTION.y − NECK_LOBE` in front of
    // its own sweep and the node sits `NECK_BACK` behind the midline, which nets
    // to 0.59 neck radii of forward reach. Growing the radius by a third
    // therefore carries the throat about ten millimetres forward at mid-neck,
    // and the blend hands a little over a millimetre of that to the surface just
    // under the chin.
    //
    // **The population did not get worse; its worst case moved.** Over the
    // sixteen, before and after:
    //
    // ```text
    //   seed      0     1     2     3     4     5     6     7
    //   before  .000  .001  .000  .000  .009  .003  .000  .010
    //   after   .000  .000  .000  .002  .011  .000  .003  .011
    //   seed      8     9    10    11    12    13    14    15
    //   before  .000  .030  .000  .004  .001  .009  .000  .022
    //   after   .000  .000  .007  .007  .000  .002  .000  .044
    // ```
    //
    // Summed it is 0.089 against 0.087 — the same body of residue, moved about.
    // Seed 9, which set the last bound, is now flat; seed 15 doubled to 2.48 mm
    // on a 56 mm chord and sets this one. The landmarks did not move to do it:
    // seed 15's chin went −75.5 mm to −74.6 and its throat −111.2 to −111.9, so
    // this is surface and not a shifted ruler.
    //
    // And the direction is not all bad, which is why it was accepted here rather
    // than paid for in the neck's own constants: `examples/column` reads the
    // same forward creep at mid-neck as a move TOWARD the reference — the front
    // of our column 40 mm under the chin goes 36.1 mm to 41.9 against its 42.2.
    // What it worsens is the band just under the jaw, which is #74 and #128's
    // rate finding rather than this one.
    //
    // **0.045 → 0.050, and this bound is no longer the one to drive** (#94).
    // `face::skull`'s submental ceiling is shaped now rather than straight (see
    // `SUBMENTAL_SPEND`, retired by #540), and A SHELF NECESSARILY STANDS PROUD
    // OF A CHORD THAT CUTS THE CORNER UNDER IT. That is what a jaw is: the
    // reference holds its forward reach for a centimetre and then gives up 35 mm
    // in the next one, and no straight line through the two ends of that
    // describes it.
    //
    // Measured over the sixteen, before and after, worst deviation as a share of
    // the chord:
    //
    // ```text
    //   seed      0     3     5     6     8    10    11    12    14    15
    //   before  .000  .009  .000  .000  .000  .042  .002  .000  .043  .004
    //   after   .011  .013  .014  .004  .002  .049  .012  .002  .048  .018
    // ```
    //
    // The two that set the bound did not move to a new place — seed 10's worst
    // is at −115.1 mm before and after and seed 14's at −113.5 — they are the
    // same feature half a millimetre prouder on an 87 mm chord. Rendered bare
    // and close at both: no lump, and the jaw line reads crisper than it did.
    //
    // What this test still catches is a lump, which is what it was built for and
    // what #94's original report was. What it CANNOT catch is the shape of the
    // run — it is a maximum over signed deviations initialised at `0.0`, so it
    // reports bulges and is blind to hollows, shelves and ramps. That was
    // `the_jaw_gives_up_its_reach_where_the_reference_does` (deleted with the
    // rest of the jaw-band rulers, #196 — under #193's order the render is the
    // authority in this band), and the sentence at the top of this comment —
    // that tightening this IS the fix — has not been true since #134
    // constructed the underside.
    //
    // **0.050 → 0.075, and the shape is the owner's rather than the chord's**
    // (#193). The mandible-to-throat band is FAIRED now — `face::neck::fair`,
    // by explicit render-first decision — and a fair curve stands off a
    // straight chord by construction. Measured over the sixteen after the
    // fairing and the softened spend landed: nine of the sixteen read 0.000,
    // five read 0.002–0.016, and seeds 3 and 9 read 0.057 and 0.071; rendered
    // bare from the side those two are one smooth diagonal from chin to throat
    // with no lump anywhere on them — seed 3 carries the longest jaw of the
    // sixteen and seed 9 the low-set skull the column has all but swallowed,
    // which is the body every ruler in this file has to name separately. The old bound was written for a chord the surface aimed
    // at; the surface aims at a curve now, so the bound's job narrows to the
    // failure the render can still show: a LUMP, which on this ruler is a
    // deviation well past the arc's own. A hair above the measured arc, as the
    // bound here has always been a hair above the measured state.
    //
    // **Seed 15 is seed 16 since generation 12** (#486), which re-rolled every
    // person. Seed 15's new body reads 0.108: a long thick neck that takes the
    // jaw in one smooth diagonal, with no lump on the `--head --bare` render.
    // That is this instrument flagging a shape it was not built for, filed as
    // #487: over the first 80 seeds it reads HEAD's seed 48 at 0.087 and
    // generation 12's seeds 15 at 0.108 and 46 at 0.080. Seed 16 reads 0.000,
    // in line with the rest of the sixteen; seed 46 is not among them.
    //
    // **0.080 -> 0.010, and a floor on the corner under the chin, fitted to the
    // agreed shelf** (#523, review 512). Since #514's shelf and #515's pad,
    // judged by render (the owner, 2026-12-06), the run turns under the chin
    // into a corner, and on this ruler it stands BEHIND its chord at every step
    // of every one of the sixteen: the bulge reads 0.000 on all of them, the
    // nearest step 0.9 mm behind (seed 10's first), and the deepest point stands
    // 0.330 (seed 9) to 0.443 (seed 7) of the chord behind it. The ramp before
    // the milestone read 0.094 to 0.253 there on the same sixteen (c98467f), and
    // stood proud of the chord on eleven of them, 0.006 to 0.059, ten of those
    // past 0.010. Over the first 80 rolled seeds the ramp's deepest was 0.298
    // (seed 69) and the shelf's shallowest is 0.309 (seed 76). So the lump this
    // test was written for is bounded at 0.010, and the corner is held by a
    // floor of 0.30, which every one of the sixteen fails on the tree before
    // the shelf. A double chin fills that corner before it stands proud of the
    // chord, so the floor sees it first.
    //
    // **Seed 15 is back, under the bulge bound alone** (#487). It stayed out
    // because of its landmark: its chin's front climbs from the turn to the
    // lower lip, so the first crest walking up from the throat was the lip, and
    // `Skull::chin` landed there, 46.7 mm under the joint where the chin turns
    // at 66.0. The chord started at the lip and the chin stood proud of it,
    // 0.107 proud and 0.117 behind. `Skull::chin` reads the turn now, and seed
    // 15 reads 0.000 proud and 0.235 behind: no lump, but the ramp the floor
    // was set against, since the shelf and the pad both started from the
    // chin's crest and this chin has none.
    //
    // **And under the floor with the rest since #541**, which hangs the shelf
    // and the pad from a chin's turn when it has no crest
    // (`face::skull::shape_submental`, `shape_chin_pad`), with #540's
    // construction retired. Seed 15 reads 0.000 proud and 0.328 behind, and
    // the other sixteen 0.332 (seed 9) to 0.444 (seed 7).
    //
    // **The floor gives way to fat** (#526). Fat now reaches the underside of
    // the chin (`face::skull`'s `SUBMENTAL_PAD`): a double chin, by design, and
    // it fills the corner as the paragraph above says a double chin does, in
    // proportion to the body's padding (`HeadTraits::padding`). Of the
    // seventeen, the six that carry a padding past 0.1 lost 0.30 to 0.40 of the
    // chord per unit of it at #526 (seeds 4 and 6 carry next to none): seed 9,
    // at 0.38, from 0.332 to 0.190, where the corner has opened into the
    // straight run under a fat chin; seed 10 from 0.377 to 0.246, seed 16 from
    // 0.398 to 0.263, seed 12 from 0.372 to 0.282 and seed 5 from 0.345 to
    // 0.302. So the floor stands 0.45 lower per unit of padding, the steepest
    // of those losses and 0.05 more, and on every body no fatter than the
    // default it is 0.30 as it was.
    //
    // **Confirmed on the agreed shape** (#546, on 0.26.0), over these
    // seventeen and over rolled seeds 0 to 80. The least margin anywhere is the
    // unpadded floor's own, seed 46 at 0.309, and the slope's least are seed 76
    // (0.286 at a padding of 0.06, 0.013 over its floor), seed 67 (0.279 at
    // 0.09, 0.020) and seed 9 (0.187 at 0.38, 0.058). A shallower slope buys
    // nothing where the margin binds (at 0.37 seed 76 keeps 0.008), and one
    // under the steepest loss would fail a body that starts at the shelf's
    // least, 0.309, once its padding passed 0.009 / (0.40 - slope): 0.3 at a
    // slope of 0.37.
    let mut population = Vec::new();
    for seed in 0..=SEEDS {
        let mut record = AvatarRecord::new("Jaw", Archetype::default());
        record.reroll(seed);
        let padding = HeadTraits::of(&record.composites).padding;
        let avatar = Avatar::build_with(&record, &geometry_only()).expect("the body builds");
        let body = &avatar.parts.body;
        let Some(head) = avatar.rig.in_zone(Zone::Head).first().copied() else {
            continue;
        };
        let at = avatar.rig.joints[head].position;
        let Some(skull) = Skull::measure(body, &avatar.rig) else {
            continue;
        };

        // How far the midline surface reaches forward at a height, bisected —
        // never binned, for the reason the head audit gives.
        let reach = |y: f32| -> Option<f32> {
            if !body.contains(Vec3::new(at.x, y, at.z)) {
                return None;
            }
            let (mut inside, mut outside) = (at.z, at.z + 0.40);
            for _ in 0..32 {
                let mid = 0.5 * (inside + outside);
                if body.contains(Vec3::new(at.x, y, mid)) {
                    inside = mid;
                } else {
                    outside = mid;
                }
            }
            Some(inside)
        };

        let chin_y = at.y + skull.chin();
        let throat_y = at.y + skull.throat_and_crown().0;
        let (Some(chin_z), Some(throat_z)) = (reach(chin_y), reach(throat_y)) else {
            continue;
        };

        // The furthest the midline stands in front of the chord (a bulge) and
        // the furthest it stands behind it (the corner under the chin).
        let (mut proud, mut behind) = (0.0f32, 0.0f32);
        for step in 1..20 {
            let t = step as f32 / 20.0;
            let y = chin_y + (throat_y - chin_y) * t;
            if let Some(z) = reach(y) {
                let off = (z - (chin_z + (throat_z - chin_z) * t)) * 1000.0;
                proud = proud.max(off);
                behind = behind.max(-off);
            }
        }
        let chord = (chin_y - throat_y).hypot(chin_z - throat_z) * 1000.0;
        if chord > f32::EPSILON {
            population.push((seed, proud / chord, behind / chord, padding));
        }
    }

    // The whole population in every failure, the way the spend guard below
    // reports — a per-seed assert stops at the first body and hides whether the
    // bound was missed by one seed or by all sixteen (`docs/instruments.md`
    // rule 5, and #94 was mis-diagnosed twice off a four-seed sample).
    assert!(!population.is_empty(), "no seed built a jaw to measure");
    let report = population
        .iter()
        .map(|(seed, proud, behind, padding)| {
            format!("{seed}: {proud:.3}/{behind:.3} ({padding:.2})")
        })
        .collect::<Vec<_>>()
        .join("  ");
    println!("the jaw's bulge/hollow (padding), per seed: {report}");
    for (seed, proud, behind, padding) in &population {
        assert!(
            *proud < 0.010,
            "seed {seed}: the underside of the jaw stands {proud:.3} of its own \
             chin-to-throat chord forward of that chord, where the shelf under the chin \
             stands behind it at every step: a lump. All seventeen, bulge/hollow (padding): {report}"
        );
        let floor = 0.30 - 0.45 * padding;
        assert!(
            *behind > floor,
            "seed {seed}: the run under the jaw reaches only {behind:.3} of its own \
             chin-to-throat chord behind that chord, under its floor of {floor:.3} ({padding:.2} \
             of padding), where the shelf and the corner under the chin reach 0.33 or more \
             and the ramp before them 0.25 at most. All seventeen, bulge/hollow (padding): {report}"
        );
    }
}

#[test]
fn the_body_is_a_solid_below_the_waist() {
    // **The defect under #116, finally named.** That issue counts vertices
    // buried inside the body along their own normal and blames an averaged
    // vertex normal at a crease; its remaining candidate was to REFINE the
    // crotch so the saddle resolves. Measured before building it, on the
    // default body:
    //
    // ```text
    //   configuration            tris    buried   crossing pairs below the waist
    //   cage, unsubdivided        748       11       21
    //   shipped, 1 level       18,712        4       10
    //   2 levels               75,610        4        0
    //   3 levels              293,988       14        0
    //   1 level + 1 crease pass 20,178       21       45
    //   1 level + 2 crease passes 21,002     73       94
    // ```
    //
    // Candidate (b) is refuted twice over. Four times the resolution everywhere
    // leaves the buried count exactly where it was, so cell size is not the
    // mechanism; and refining the crease itself MULTIPLIES it, because
    // `refine_curved` bows a new point outward and in a notch that tight
    // outward is through the far wall.
    //
    // What the numbers do show is the cage crossing ITSELF at the crotch, 21
    // pairs before a single subdivision, and one subdivision smoothing that to
    // ten rather than to none. A face on a folded patch has its own normal
    // pointing into the body, which is why the four vertices there are buried
    // whatever weighting the average uses — #116 was reading a symptom.
    //
    // **And the buried count is not a normals metric.** At three levels the
    // surface crosses itself nowhere below the waist and the buried count RISES
    // to fourteen, every one of them with a correct normal that escapes for
    // half a millimetre and then re-enters — because the notch between the
    // thighs has closed to under the probe distance and no normal can leave a
    // gap narrower than the ruler. It gets worse as the mesh gets better.
    //
    // So this asks the parity-free question instead: does the surface cross
    // itself? No ray, no normal, no averaging — two triangles that share no
    // vertex either intersect or they do not.
    //
    // Below the waist only, because the head carries the mouth, and the mouth
    // is a sealed pocket whose two surfaces near-touch on purpose (#154).
    //
    // The ledger the issue opened with (#281, 2026-08-18), on the shipped
    // subdivision, `Avatar::build` as it ships, below 1 m:
    //
    // ```text
    //   default        10      seed 9          22
    //   seed 1          0      seed 12         18
    //   seed 2          0      fem+1 mass+1    18
    //   seed 4         12      fem-1 mass+1    22
    //   seed 7         24      fem+1 mass-1   125
    //                          fem-1 mass-1   102
    // ```
    //
    // Re-measured on 2026-11-12, before the fix: the lean corners' toes and
    // seed 7 had gone to zero with the feet's rework (#303-#306), and every
    // pair left was at the CROTCH, on the inner wall of a thigh just under
    // the pelvis - default 10, seed 4 12, seed 9 22, seed 12 18, the two heavy
    // corners 18 and 22, and the worst of a wider sweep seed 16 24, a heavy
    // masculine corner 36 and the narrowest hips 52, thirty of which
    // were the two thighs crossing each other. 98 of 200 rolls carried some.
    //
    // **Born in the cage, and why:** the hip ring is laid on the bisector of
    // the turn from the hip socket, which faces almost straight out of the
    // pelvis, to the thigh, which falls to the knee - 65 degrees, with the
    // socket under 20 mm short of a ring 190 mm across - so its inner side
    // swung back behind the socket, over the floor of the pelvis's hull, and the thigh's
    // inner wall ran up through that floor before it turned down. 21 pairs on
    // the default body's cage, ten after one subdivision; on seed 9, 22 after
    // one and 38 after a second, so resolution was never going to clear it.
    // `cage::limb::clear_sockets` holds each ring beside a hip socket in front
    // of that socket's plane, and the count is zero on every body below - and on
    // 200 rolls, 125 composite corners and every humanoid slider at its ends,
    // swept when it landed.
    //
    // Below the WAIST, the body's own abdomen joint, rather than below a metre:
    // a short body's mouth sits under a metre (seeds 26, 30 and 113 counted
    // their lips there), and the head is not what this asks about.

    // THE CONTROL, and it runs first, because a crossing sweep that finds pairs
    // on a surface which has none is measuring its own arithmetic and every
    // number above would be worthless. A cube subdivided to a ball is convex,
    // closed, and cannot cross itself at any level.
    let mut cube = PolyMesh::new();
    for corner in 0..8 {
        cube.push_vertex(Vec3::new(
            if corner & 1 == 0 { -0.5 } else { 0.5 },
            if corner & 2 == 0 { -0.5 } else { 0.5 },
            if corner & 4 == 0 { -0.5 } else { 0.5 },
        ));
    }
    for face in [
        [0u32, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ] {
        cube.push_face(face);
    }
    for level in 0..=3 {
        let ball = symbios_avatar::catmull_clark(&cube, level);
        assert!(
            crossings_below(&ball, f32::MAX).is_empty(),
            "the control: a subdivided cube at {level} levels cannot cross itself"
        );
    }

    let mut records: Vec<(String, AvatarRecord)> =
        vec![("default".to_string(), AvatarRecord::default())];
    for seed in [1i64, 2, 4, 7, 9, 12] {
        let mut record = AvatarRecord::new("Rolled", Archetype::default());
        record.reroll(seed);
        records.push((format!("seed {seed}"), record));
    }
    // Both ends of the two composite axes that reshape a trunk and a limb. The
    // lean corners are not reachable by rerolling and they are the worst bodies
    // this crate builds.
    for (femininity, mass, fat) in [
        (1.0f32, 1.0f32, 0.60f32),
        (-1.0, 1.0, 0.60),
        (1.0, -1.0, 0.03),
        (-1.0, -1.0, 0.03),
    ] {
        let mut record = AvatarRecord::new("Extreme", Archetype::default());
        record.composites.femininity = femininity;
        record.composites.mass = mass;
        record.composites.body_fat = fat;
        record.sanitize();
        records.push((
            format!("fem {femininity:+.0} mass {mass:+.0} fat {fat:.2}"),
            record,
        ));
    }
    // And the worst of the wider sweep the fix was measured on: two rolls, a
    // heavy masculine corner, and the narrowest hips the slider builds,
    // whose two thighs crossed each other as well as themselves.
    for seed in [10i64, 16] {
        let mut record = AvatarRecord::new("Rolled", Archetype::default());
        record.reroll(seed);
        records.push((format!("seed {seed}"), record));
    }
    let mut record = AvatarRecord::new("Extreme", Archetype::default());
    record.composites.femininity = -1.0;
    record.composites.mass = 3.0;
    record.composites.body_fat = 0.2;
    record.sanitize();
    records.push(("fem -1 mass +3 fat 0.20".to_string(), record));
    let mut record = AvatarRecord::default();
    if let Archetype::Humanoid(params) = &mut record.archetype {
        params.hip_width = -3.0;
    }
    record.sanitize();
    records.push(("hipWidth -3".to_string(), record));

    let mut report = Vec::new();
    let mut crossed = Vec::new();
    for (name, record) in &records {
        let avatar = Avatar::build_with(record, &geometry_only()).expect("builds");
        let waist = avatar.rig.joints[avatar.rig.in_zone(Zone::Abdomen)[0]]
            .position
            .y;
        let found = crossings_below(&avatar.parts.body, waist);
        report.push(format!("{name}: {}", found.len()));
        // Where, by the zones of the two triangles and the middle of the pair
        // in millimetres, so a failure names the place as well as the count.
        let zone = |corners: &[u32; 3]| avatar.parts.zones[corners[0] as usize];
        crossed.extend(found.iter().take(4).map(|(at, first, second)| {
            format!(
                "{name}: {:?} through {:?} at ({:.0}, {:.0}, {:.0}) mm",
                zone(first),
                zone(second),
                at.x * 1000.0,
                at.y * 1000.0,
                at.z * 1000.0
            )
        }));
    }
    // Printed whether it passes or not, which is `docs/instruments.md` rule 9:
    // a passing test that prints nothing is how a distribution drifts unseen.
    println!(
        "crossing triangle pairs below the waist - {}",
        report.join(", ")
    );
    assert!(
        crossed.is_empty(),
        "the body surface crosses itself below the waist, which a closed body may not do \
         anywhere: {report:?}. The first of each body's: {crossed:#?}"
    );
}

/// The clips the posed crotch is asked of, in the order [`POSED_BEFORE`]
/// lists them: the first three from the shipped artifact, the rest retargeted
/// from the CC0 library beside this checkout when it is there.
const POSED_CLIPS: [&str; 8] = [
    "Walk",
    "Sprint",
    "Sitting_Idle",
    "Fixing_Kneeling",
    "Crouch_Idle",
    "Meditate",
    "Jumping Jacks",
    "Strafe_left",
];

/// Crossing triangle pairs at the crotch over eight frames of each of
/// [`POSED_CLIPS`], on the tree before #281's hip pass (c9de995), per body.
///
/// The baseline the pass is held to: a fix for the standing crotch may not
/// make the moving one worse.
const POSED_BEFORE: [(&str, [usize; 8]); 11] = [
    ("default", [65, 181, 400, 188, 496, 504, 15, 84]),
    ("seed 6", [3, 162, 376, 183, 430, 448, 0, 39]),
    ("seed 9", [199, 300, 496, 398, 668, 640, 179, 225]),
    ("seed 10", [195, 273, 464, 297, 670, 624, 98, 189]),
    ("seed 11", [125, 222, 416, 195, 381, 504, 45, 113]),
    ("seed 14", [137, 248, 432, 174, 484, 496, 54, 138]),
    ("hipWidth -3", [379, 485, 760, 587, 679, 1112, 387, 513]),
    (
        "fem -1 mass +3 fat 0.20",
        [287, 368, 304, 430, 592, 1264, 270, 266],
    ),
    (
        "fem -1 mass -1 fat 0.03",
        [6, 173, 360, 176, 500, 688, 1, 99],
    ),
    (
        "fem +1 mass -1 fat 0.03",
        [33, 221, 744, 238, 514, 456, 59, 133],
    ),
    ("fem +1 mass +3 fat 1.00", [6, 98, 0, 141, 53, 464, 0, 0]),
];

/// [`POSED_BEFORE`]'s bodies, by its names.
fn posed_body(name: &str) -> AvatarRecord {
    if let Some(seed) = name.strip_prefix("seed ") {
        let mut record = AvatarRecord::new("Rolled", Archetype::default());
        record.reroll(seed.parse().expect("a seed"));
        return record;
    }
    let mut record = AvatarRecord::default();
    match name {
        "default" => {}
        "hipWidth -3" => {
            if let Archetype::Humanoid(params) = &mut record.archetype {
                params.hip_width = -3.0;
            }
        }
        corner => {
            let read = |at: usize| -> f32 {
                corner
                    .split(' ')
                    .nth(at)
                    .expect("a figure")
                    .parse()
                    .expect("a number")
            };
            record.composites.femininity = read(1);
            record.composites.mass = read(3);
            record.composites.body_fat = read(5);
        }
    }
    record.sanitize();
    record
}

#[test]
fn the_crotch_stays_a_solid_in_motion() {
    // **The other half of #281: a fix for the standing crotch, asked of the
    // moving one.** The hip pass carries the inner wall of each groin out of
    // the pelvis by up to 91 mm on the cage, and skin that has moved has to
    // be held by the right bones or the first raised knee folds it through
    // its neighbours. Bound where the pass left it, the inner groin's skin
    // went from half thigh to nine tenths, and a sprint drove a thin sliver
    // of it through the belly (seed 9, from below), a kneel a slit into the
    // fold: the critic counted the crossings and found deep flexion WORSE
    // than before the pass on several bodies. Measured the critic's way:
    // triangles touching the pelvis or a thigh, crossing pairs sharing no
    // vertex, eight frames across each clip, each foot levelled on the floor
    // and none planted - so the count is the clip's and the skin's, not the
    // foot solver's, which drags a crossed leg to the floor in a sit.
    //
    // ```text
    //              before the pass   pass, skin bound where it stands   now
    //   seed 9   Sprint   300            113                            75
    //   seed 6   Sitting  376            392                           352
    //   heavy f+1 Kneel   141            167                           149
    //   heavy f-1 Sit-x  1264           1288                          1272
    //   walk, jumping jacks: 0 on nine of the eleven bodies (3 to 387 before)
    // ```
    //
    // **The bar is the tree before the pass, plus one crossing a frame**, and
    // two cells use some of that: the heaviest feminine corner's kneel (141
    // to 149) and the heavy masculine corner's cross-legged sit (1264 to
    // 1272), both on the surface the push itself moved, whatever the skin is
    // bound to (10 to 20 mm of bind-back all read 149 and 1272 to 1280). And
    // walk and jumping jacks keep the zero the pass gave them, but for two
    // pairs that are not the crotch: the heaviest feminine corner's thigh
    // against its own calf in a stride, 6 as before, and the lean feminine
    // corner's two thighs meeting as the jack closes, 24 (59 before).
    //
    // The library is a sibling checkout, not vendored (`examples/render`'s
    // `LIBRARY`), so without it this asks the three shipped clips only.
    let shipped = symbios_avatar::ClipLibrary::read(
        &std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/clips.bin"))
            .expect("assets/clips.bin is checked in"),
    )
    .expect("the artifact parses");
    let library: Vec<symbios_avatar::gltf::Gltf> = [
        "../mesh2motion-app/static/animations/human-base-animations.glb",
        "../mesh2motion-app/static/animations/human-addon-animations.glb",
    ]
    .iter()
    .filter_map(|path| std::fs::read(path).ok())
    .map(|bytes| symbios_avatar::gltf::Gltf::read(&bytes).expect("a library reads"))
    .collect();
    if library.is_empty() {
        eprintln!("the CC0 library is not checked out beside this repository: shipped clips only");
    }
    let near = [
        Zone::Pelvis,
        Zone::UpperLimb(symbios_avatar::Limb::HindLeft),
        Zone::UpperLimb(symbios_avatar::Limb::HindRight),
    ];
    const FRAMES: usize = 8;

    let mut report = Vec::new();
    let mut worse = Vec::new();
    for (name, before) in POSED_BEFORE {
        let avatar = Avatar::build_with(&posed_body(name), &geometry_only()).expect("builds");
        let rig = &avatar.rig;
        let mut clips: Vec<symbios_avatar::PoseClip> = POSED_CLIPS[..3]
            .iter()
            .map(|clip| shipped.get(clip).expect("a curated clip").clone())
            .collect();
        for library in &library {
            let skin = library.skin(0).expect("the library's skin");
            let matched = symbios_avatar::retarget::Correspondence::human(rig, library, &skin)
                .expect("a person matches the library");
            for wanted in &POSED_CLIPS[3..] {
                if let Some(animation) = library.clip(wanted) {
                    clips.push(
                        symbios_avatar::retarget::clip(
                            rig, library, &matched, animation, 30.0, false,
                        )
                        .expect("a clip retargets"),
                    );
                }
            }
        }
        let mut crotch = avatar.parts.body.clone();
        crotch.faces.retain(|face| {
            face.iter()
                .any(|&corner| near.contains(&avatar.parts.zones[corner as usize]))
        });
        let mut line = Vec::new();
        for clip in &clips {
            let column = POSED_CLIPS
                .iter()
                .position(|wanted| *wanted == clip.name)
                .expect("one of the clips asked for");
            let mut found = 0;
            for frame in 0..FRAMES {
                let mut pose = clip.pose(rig, clip.duration() * frame as f32 / FRAMES as f32);
                // Feet levelled, none planted: see above.
                symbios_avatar::anim::plant_feet_of(
                    rig,
                    &mut pose,
                    &[],
                    |foot| {
                        Some(symbios_avatar::Ground::level(Vec3::new(
                            foot.x, 0.0, foot.z,
                        )))
                    },
                    &symbios_avatar::FootingConfig::default(),
                );
                let mut posed = crotch.clone();
                posed.positions = pose.forward(rig).deform(
                    rig,
                    &avatar.parts.body.positions,
                    &avatar.parts.weights,
                );
                found += crossings_below(&posed, f32::MAX).len();
            }
            line.push(format!("{} {found} ({})", clip.name, before[column]));
            let bar = before[column] + FRAMES;
            if found > bar {
                worse.push(format!(
                    "{name}, {}: {found} crossing pairs over {FRAMES} frames, against {} before \
                     the hip pass",
                    clip.name, before[column]
                ));
            }
            let kept_at_zero = match (name, clip.name.as_str()) {
                ("fem +1 mass +3 fat 1.00", "Walk") => Some(6),
                ("fem +1 mass -1 fat 0.03", "Jumping Jacks") => Some(24),
                (_, "Walk" | "Jumping Jacks") => Some(0),
                _ => None,
            };
            if let Some(most) = kept_at_zero
                && found > most
            {
                worse.push(format!(
                    "{name}, {}: {found} crossing pairs, where the hip pass left {most}",
                    clip.name
                ));
            }
        }
        report.push(format!("{name}: {}", line.join(", ")));
    }
    println!(
        "crossing pairs at the crotch, eight frames a clip (before the hip pass):\n  {}",
        report.join("\n  ")
    );
    assert!(
        worse.is_empty(),
        "the crotch crosses itself in motion more than it did: {worse:#?}"
    );
}

/// Pairs of triangles that cross, sharing no vertex, below `ceiling` in `y`:
/// for each, the middle of the pair and the corners of its two triangles.
///
/// Binned into a uniform grid first, so this is near-linear in the triangle
/// count rather than the two hundred million pair tests a body would otherwise
/// need. Sharing a vertex is excluded because two triangles of the same fan
/// meet along an edge by construction and that is not a crossing.
fn crossings_below(mesh: &PolyMesh, ceiling: f32) -> Vec<(Vec3, [u32; 3], [u32; 3])> {
    let mut tris: Vec<([Vec3; 3], [u32; 3])> = Vec::new();
    for face in &mesh.faces {
        for at in 1..face.len().saturating_sub(1) {
            tris.push((
                [
                    mesh.positions[face[0] as usize],
                    mesh.positions[face[at] as usize],
                    mesh.positions[face[at + 1] as usize],
                ],
                [face[0], face[at], face[at + 1]],
            ));
        }
    }
    let (lo, hi) = mesh.bounds();
    let cell = ((hi - lo).max_element() / 96.0).max(f32::EPSILON);
    let key = |point: Vec3| {
        (
            ((point.x - lo.x) / cell) as i32,
            ((point.y - lo.y) / cell) as i32,
            ((point.z - lo.z) / cell) as i32,
        )
    };
    let mut bins: std::collections::HashMap<(i32, i32, i32), Vec<usize>> =
        std::collections::HashMap::new();
    for (index, (points, _)) in tris.iter().enumerate() {
        let low = points[0].min(points[1]).min(points[2]);
        let high = points[0].max(points[1]).max(points[2]);
        let (a, b) = (key(low), key(high));
        for x in a.0..=b.0 {
            for y in a.1..=b.1 {
                for z in a.2..=b.2 {
                    bins.entry((x, y, z)).or_default().push(index);
                }
            }
        }
    }
    let mut found: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    let mut pairs = Vec::new();
    for bucket in bins.values() {
        for (at, &left) in bucket.iter().enumerate() {
            for &right in &bucket[at + 1..] {
                let (first, second) = (left.min(right), left.max(right));
                if found.contains(&(first, second)) {
                    continue;
                }
                let (a, corners) = &tris[first];
                let (b, others) = &tris[second];
                if corners.iter().any(|corner| others.contains(corner)) {
                    continue;
                }
                let height = (a[0].y + a[1].y + a[2].y) / 3.0;
                if height >= ceiling {
                    continue;
                }
                if pierces(a, b) || pierces(b, a) {
                    found.insert((first, second));
                    let middle = (a[0] + a[1] + a[2] + b[0] + b[1] + b[2]) / 6.0;
                    pairs.push((middle, *corners, *others));
                }
            }
        }
    }
    pairs
}

/// Whether any edge of `edges` passes through the triangle `face`.
fn pierces(edges: &[Vec3; 3], face: &[Vec3; 3]) -> bool {
    (0..3).any(|at| {
        let (from, to) = (edges[at], edges[(at + 1) % 3]);
        let along = to - from;
        let (first, second) = (face[1] - face[0], face[2] - face[0]);
        let across = along.cross(second);
        let det = first.dot(across);
        if det.abs() < 1e-12 {
            return false;
        }
        let inverse = 1.0 / det;
        let offset = from - face[0];
        let u = offset.dot(across) * inverse;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let q = offset.cross(first);
        let v = along.dot(q) * inverse;
        if v < 0.0 || u + v > 1.0 {
            return false;
        }
        let travel = second.dot(q) * inverse;
        (1e-6..=1.0 - 1e-6).contains(&travel)
    })
}
