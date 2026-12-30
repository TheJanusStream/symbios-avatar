//! How a dinosaur's own surfaces are painted: a mosaic of scales with large round
//! ones among the small, and the horn of horns, spikes and beaks.

use glam::Vec3;

use super::super::super::coat::{noise, step};
use super::super::super::marks::Own;
use super::super::coat::seeds;
use super::super::net::Part;
use crate::det;

/// One place of the mosaic: how high it stands, how light it is, a number of its
/// scale's own, and how far off the scale's middle it lies.
pub(in super::super) fn mosaic(own: &Own, u: f32, v: f32) -> [f32; 4] {
    // Skin prints show it: a large round scale every few, and small ones that fit
    // into each other round it.
    let [large, _, which] = seeds(own, Vec3::new(u / 5.2, v / 5.2, 6.0), 0.75);
    let radius = 0.13 + 0.11 * which;
    if which < 0.62 && large < radius {
        let on = large / radius;
        let edge = step(1.0, 0.80, on);
        return [
            edge * (0.62 + 0.38 * (1.0 - on * on)),
            (0.58 + 0.42 * edge) * (0.98 + 0.12 * which) + 0.05 * (1.0 - on),
            which,
            on,
        ];
    }
    let [near, second, chance] = seeds(own, Vec3::new(u, v, 0.0), 0.92);
    let edge = step(0.02, 0.24, second - near);
    [
        edge * (0.46 + 0.14 * chance + 0.10 * (1.0 - near)),
        (0.68 + 0.32 * edge) * (0.90 + 0.18 * chance),
        chance,
        near,
    ]
}

/// The horn of a horn, a spike or a beak: its colour before the coat has its say,
/// how high it stands and how rough it is.
pub(in super::super) fn horny(part: Part, on: Vec3) -> (Vec3, f32, f32) {
    let (sin, cos) = det::sin_cos(on.y * std::f32::consts::TAU);
    let fibre = noise(Vec3::new(sin * 3.2 + on.z * 17.0, cos * 3.2, on.x * 1.6));
    let fine = noise(Vec3::new(on.y * 46.0, on.x * 3.0, on.z * 9.0));
    if part == Part::Beak {
        let (dark, pale) = (
            Vec3::new(0.050, 0.042, 0.034),
            Vec3::new(0.21, 0.165, 0.105),
        );
        let pale = pale * (0.75 + 0.5 * fibre);
        let colour = pale.lerp(dark, 0.80 * step(0.25, 0.95, on.x));
        // Its root is worn into the skin's edge.
        let root = step(0.0, 0.10, on.x);
        return (
            colour * (0.62 + 0.38 * root) * (0.9 + 0.2 * fine),
            0.25 * fibre + 0.2 * fine + 0.3 * root,
            0.48,
        );
    }
    let (root, middle, tip) = (
        Vec3::new(0.20, 0.155, 0.105),
        Vec3::new(0.46, 0.375, 0.255),
        Vec3::new(0.070, 0.055, 0.042),
    );
    let colour = root
        .lerp(middle, step(0.0, 0.30, on.x))
        .lerp(tip, step(0.52, 1.0, on.x + 0.10 * (fibre - 0.5)));
    // Rings at the root, where it grows, and fibres toward the tip.
    let ring = noise(Vec3::new(on.x * 26.0, 2.0 * fibre, on.z * 5.0)) * step(0.55, 0.0, on.x);
    (
        colour * (0.72 + 0.40 * fibre) * (0.92 + 0.16 * fine) * (1.0 - 0.22 * ring),
        0.30 * fibre + 0.20 * fine - 0.25 * ring,
        0.42,
    )
}

/// A feather's own light and how high it stands: a pale shaft, and barbs that run
/// out from it to a worn edge.
pub(in super::super) fn plume(on: Vec3) -> (f32, f32) {
    let across = on.y.abs();
    let shaft = step(0.13, 0.05, across) * step(1.0, 0.55, on.x);
    let slant = on.x * 26.0 - across * 5.0;
    let barbs = noise(Vec3::new(slant * 2.2, on.y.signum() * 3.0, on.z * 19.0));
    let edge = step(1.0, 0.70, across);
    (
        (0.72 + 0.36 * barbs) * (0.80 + 0.20 * edge) + 0.40 * shaft,
        0.30 * barbs + 0.45 * shaft,
    )
}
