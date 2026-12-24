//! Parts built apart from the body must sit on it, not in it, and own a place
//! in its atlas: a bird's or a bat's toes, which are placed against the body
//! that was built rather than against the plan that asked for it.

use symbios_avatar::{
    Archetype, Avatar, AvatarRecord, PolyMesh, QuadrupedParams, Vec2, Vec3, WingedParams,
};

/// How many rerolled bodies each check runs over.
const SEEDS: i64 = 16;

/// What share of a part must stand outside the body. Not all of it: its root is
/// meant to be inside.
const MUST_SHOW: f32 = 0.25;

fn winged(seed: i64) -> Avatar {
    let plan = Archetype::Winged(WingedParams::default());
    Avatar::build_for_shape(&AvatarRecord::rolled("Sweep", plan, seed)).expect("the body builds")
}

/// What share of `part`'s vertices lie outside `body`.
fn proud(body: &PolyMesh, part: &PolyMesh, offset: Vec3) -> f32 {
    let outside = part
        .positions
        .iter()
        .filter(|point| !body.contains(**point + offset))
        .count();
    outside as f32 / part.positions.len() as f32
}

#[test]
fn no_attached_part_is_buried_in_the_body() {
    let mut seen = 0;
    for seed in 0..SEEDS {
        let avatar = winged(seed);
        for part in &avatar.parts.feet {
            let at = avatar.rig.joints[part.joint].position;
            let shows = proud(&avatar.parts.body, &part.mesh, at);
            assert!(
                shows >= MUST_SHOW,
                "seed {seed}: the {:?}'s toes are {:.0}% visible",
                part.limb,
                shows * 100.0
            );
            seen += 1;
        }
    }
    assert!(seen > 0, "nothing was attached to any body");
}

#[test]
fn containment_is_exact_on_a_closed_body() {
    // The sweep above is only worth anything if this primitive is right, and a
    // ray-crossing test fails in one interesting way: a ray that grazes a
    // shared edge counts it twice and reports an inside point as outside.
    let beast = Archetype::Quadruped(QuadrupedParams::default());
    let avatar = Avatar::build_for_shape(&AvatarRecord::new("Beast", beast)).expect("builds");
    let body = &avatar.parts.body;
    assert!(body.is_closed_manifold(), "the test's premise");

    let (lo, hi) = body.bounds();
    assert!(body.contains((lo + hi) * 0.5), "the centre of a body");
    assert!(!body.contains(hi + Vec3::splat(1.0)), "a point in the air");

    // Every vertex is on the boundary, so one pushed along its own normal
    // leaves the body within a couple of millimetres, or the normal is turned
    // in or the surface runs through itself.
    let normals = body.vertex_normals();
    let step = (hi - lo).max_element() * 0.0002;
    let buried: Vec<Vec3> = body
        .positions
        .iter()
        .zip(&normals)
        .filter(|(point, normal)| {
            (1..=10).all(|out| body.contains(**point + **normal * step * out as f32))
        })
        .map(|(point, _)| *point)
        .collect();
    assert!(buried.is_empty(), "buried in the body: {buried:?}");
}

#[test]
fn every_attached_part_owns_a_region_of_the_atlas() {
    // A part with no region can only be drawn flat. Each lands in the atlas, in
    // a place of its own.
    let corners = |mesh: &PolyMesh| {
        mesh.uvs.iter().fold(
            (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
            |(lo, hi), at| (lo.min(*at), hi.max(*at)),
        )
    };
    for seed in 0..SEEDS {
        let avatar = winged(seed);
        let parts = &avatar.parts;
        let regions: Vec<(Vec2, Vec2)> =
            parts.feet.iter().map(|part| corners(&part.mesh)).collect();
        for (index, (lo, hi)) in regions.iter().enumerate() {
            assert!(
                lo.min_element() >= 0.0 && hi.max_element() <= 1.0,
                "seed {seed}: part {index} is charted outside the atlas: {lo:?}..{hi:?}"
            );
            assert!(
                (*hi - *lo).min_element() > 1e-4,
                "seed {seed}: part {index} was given no area"
            );
            let apart = |low: Vec2, high: Vec2| {
                lo.x >= high.x || low.x >= hi.x || lo.y >= high.y || low.y >= hi.y
            };
            assert!(
                regions[index + 1..]
                    .iter()
                    .all(|(low, high)| apart(*low, *high)),
                "seed {seed}: part {index} overlaps another"
            );
            for chart in &parts.unwrap.charts {
                assert!(
                    apart(chart.rect.min, chart.rect.max),
                    "seed {seed}: part {index} overlaps the {:?} chart",
                    chart.zone
                );
            }
        }
    }
}
