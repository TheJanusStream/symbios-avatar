//! Whether a point is inside a globe, which much is measured by, and whether the
//! surface of one runs through itself.

use symbios_avatar::{Avatar, Vec3};

use crate::kinds::animal;

#[test]
fn containment_is_exact_on_a_closed_body() {
    // A sweep of what is buried is only worth anything if this primitive is right, and a
    // ray-crossing test fails in one interesting way: a ray that grazes a
    // shared edge counts it twice and reports an inside point as outside.
    let avatar = Avatar::build_for_shape(&animal("wolf")).expect("builds");
    let globe = &avatar.parts.eyes.as_ref().expect("eyes").left.globe;
    assert!(globe.is_closed_manifold(), "the test's premise");

    let (lo, hi) = globe.bounds();
    assert!(globe.contains((lo + hi) * 0.5), "its centre");
    assert!(!globe.contains(hi + Vec3::splat(1.0)), "a point in the air");

    // Every vertex is on the boundary, so one pushed along its own normal
    // leaves it within a couple of millimetres, or the normal is turned
    // in or the surface runs through itself.
    let normals = globe.vertex_normals();
    let step = (hi - lo).max_element() * 0.0002;
    let buried: Vec<Vec3> = globe
        .positions
        .iter()
        .zip(&normals)
        .filter(|(point, normal)| {
            (1..=10).all(|out| globe.contains(**point + **normal * step * out as f32))
        })
        .map(|(point, _)| *point)
        .collect();
    assert!(buried.is_empty(), "buried in the globe: {buried:?}");
}
