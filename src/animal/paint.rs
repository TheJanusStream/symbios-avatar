//! The coat, painted on the sheet: every texel by where on the neutral animal
//! it lies, with the hair drawn along the way it lies there.

use glam::{Vec2, Vec3};
use symbios_texture::generator::TextureMap;
use symbios_texture::normal::{BoundaryMode, height_to_normal};

use super::Animal;
use super::coat::{Chart, Coat, Hair, Ink, Place, Seen, Spot, step};
use super::parts::{Nose, Part};
use super::plumes::{Feather, Plumage, scales};
use super::sizes::with_sizes;
use super::skin::Skin;
use crate::det::DetMath;
use crate::texture::shade::srgb;

/// How far past a triangle's edge its paint is carried, in texels.
const BLEED: f32 = 2.5;

/// A triangle of the neutral animal on the sheet.
pub(super) struct Facet {
    /// Its corners in texels.
    uv: [Vec2; 3],
    pub(super) points: [usize; 3],
    /// How the shares of its corners change along the sheet.
    turn: [Vec2; 3],
    /// What a step along the sheet is on the animal, for a step across and one
    /// down.
    step: [Vec3; 2],
}

fn facet(skin: &Skin, triangle: [u32; 3], size: f32) -> Option<Facet> {
    let uv = triangle.map(|corner| skin.corners[corner as usize].uv * size);
    let points = skin.points_of(triangle);
    Facet::of(uv, points, points.map(|point| skin.points[point]))
}

impl Facet {
    /// A triangle by its corners on the sheet, in texels, and in space.
    pub(super) fn of(uv: [Vec2; 3], points: [usize; 3], at: [Vec3; 3]) -> Option<Self> {
        let (a, b) = (uv[1] - uv[0], uv[2] - uv[0]);
        let twice = a.perp_dot(b);
        if twice.abs() < 1e-6 {
            return None;
        }
        let second = Vec2::new(b.y, -b.x) / twice;
        let third = Vec2::new(-a.y, a.x) / twice;
        let turn = [-(second + third), second, third];
        let run = |axis: usize| (0..3).map(|k| at[k] * turn[k][axis]).sum::<Vec3>();
        Some(Facet {
            uv,
            points,
            turn,
            step: [run(0), run(1)],
        })
    }

    pub(super) fn shares(&self, at: Vec2) -> [f32; 3] {
        let off = at - self.uv[0];
        let [second, third] = [self.turn[1].dot(off), self.turn[2].dot(off)];
        [1.0 - second - third, second, third]
    }

    /// How far a place on the sheet lies outside, in texels: nought inside.
    fn off(&self, shares: [f32; 3]) -> f32 {
        (0..3)
            .map(|k| -shares[k] / self.turn[k].length())
            .fold(0.0, f32::max)
    }

    /// The way along the sheet that a way along the animal goes, as long as
    /// one texel.
    pub(super) fn along(&self, way: Vec3) -> Vec2 {
        let [x, y] = self.step;
        let (a, b, c) = (x.length_squared(), x.dot(y), y.length_squared());
        let (u, v) = (x.dot(way), y.dot(way));
        let whole = (a * c - b * b).max(1e-20);
        Vec2::new((u * c - v * b) / whole, (v * a - u * b) / whole).normalize_or(Vec2::Y)
    }
}

/// The whole sheet: which facet each texel lies on.
pub(super) fn lay(facets: &[Option<Facet>], side: usize) -> Vec<u16> {
    let mut owner = vec![u16::MAX; side * side];
    let mut off = vec![BLEED; side * side];
    for (own, facet) in facets.iter().enumerate() {
        let Some(facet) = facet else { continue };
        let low = facet.uv[0].min(facet.uv[1]).min(facet.uv[2]) - BLEED;
        let high = facet.uv[0].max(facet.uv[1]).max(facet.uv[2]) + BLEED;
        let to = |at: f32| (at.max(0.0) as usize).min(side);
        for y in to(low.y)..to(high.y.ceil()) {
            for x in to(low.x)..to(high.x.ceil()) {
                let shares = facet.shares(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                let far = facet.off(shares);
                let texel = y * side + x;
                if far < off[texel] {
                    off[texel] = far;
                    owner[texel] = own as u16;
                }
            }
        }
    }
    owner
}

/// A number between -1 and 1 for a texel.
pub(super) fn grain(x: i32, y: i32) -> f32 {
    let mut h =
        (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)).cast_unsigned() ^ 0x9e37_79b9;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 32767.5 - 1.0
}

/// Hair drawn along `way` over a texel: `long` texels of it, fine strands and
/// the locks they lie in, `wide` texels each.
pub(super) fn strands(at: Vec2, way: Vec2, long: f32, wide: f32) -> [f32; 2] {
    let half = (long * 0.5).round().max(1.0) as i32;
    let (mut fine, mut lock) = (0.0, 0.0);
    for k in -half..=half {
        let to = at + way * k as f32;
        fine += grain(to.x.floor() as i32, to.y.floor() as i32);
    }
    for k in -half..=half {
        let to = (at + way * (k as f32 * 2.0)) / wide;
        lock += grain(to.x.floor() as i32 + 4096, to.y.floor() as i32);
    }
    let even = ((2 * half + 1) as f32).sqrt().recip() * 1.4;
    [fine * even, lock * even]
}

/// How wide a lock is, in texels of a sheet of [`WHOLE`] a side: it is as wide
/// on the animal on a smaller sheet, down to [`NARROW`] texels.
const LOCK: f32 = 3.5;
const NARROW: f32 = 1.75;
/// The sheet the hair was drawn for.
const WHOLE: f32 = 1024.0;

/// What a spot is painted.
struct Painted {
    colour: Vec3,
    height: f32,
    rough: f32,
    /// How far up the hair reaches here, from nought to one: what cuts the
    /// layers of [`super::pelt`] into locks.
    reach: f32,
}

/// A bird's bare skin, where its coat says nothing of it.
const SHANK: Vec3 = Vec3::new(0.50, 0.265, 0.042);

/// A nail that is no claw: an elephant's.
const NAIL: Vec3 = Vec3::new(0.42, 0.35, 0.26);

/// The skin of a cat's nose.
const ROSY: Vec3 = Vec3::new(0.27, 0.120, 0.100);

struct Painter<'a> {
    chart: Chart,
    coat: &'a Coat,
    hair: &'a Hair,
    inks: [Vec3; 5],
    /// Texels to a withers' height.
    fine: f32,
    /// How far apart the locks reach, one on a whole sheet. On a small one they
    /// are too wide to pass for hair, and layers cut by them alone look
    /// coarse: there they stand more alike, and single hairs do the cutting.
    uneven: f32,
    /// Whether its nose is a cat's.
    rosy: bool,
    /// Whether its nostrils are at the end of a trunk.
    trunk: bool,
    /// How its feathers are rimmed if they are scales: in which ink and how much.
    mail: Option<(Ink, f32)>,
}

impl Painter<'_> {
    fn ink(&self, ink: Ink) -> Vec3 {
        self.inks[ink as usize]
    }

    /// What a spot is painted, under the `feather` lying there.
    fn at(
        &self,
        seen: &Seen,
        spot: &Spot,
        feather: Option<&Feather>,
        strand: impl Fn(f32) -> [f32; 2],
    ) -> Painted {
        let horn = if spot.part == Part::Foot {
            spot.on.x
        } else {
            0.0
        };
        let long = self.chart.length(self.hair, seen);
        let [fine, lock] = strand((long * self.fine * 0.8).clamp(3.0, 15.0));
        let mut colour = self.ink(Ink::Ground);
        let bare = if feather.is_some() {
            0.0
        } else {
            self.chart.scales(seen)
        };
        colour = colour.lerp(SHANK, bare);
        // A feather is of one colour.
        let asked = feather.map_or(seen, |feather| feather.seen);
        for stroke in self.coat.strokes {
            let mut much = self.chart.much(stroke.place, asked);
            if stroke.place != Place::Scales {
                much *= 1.0 - bare;
            }
            if stroke.place == Place::Ticks {
                much = step(0.25, 0.9, fine * 0.6 + lock * 0.4);
            } else if much > 0.0 && much < 1.0 {
                // A border runs out hair by hair.
                much = (much + (fine * 0.16 + lock * 0.12) * (much * (1.0 - much) * 4.0))
                    .clamp(0.0, 1.0);
            }
            if much > 0.0 {
                colour = colour.lerp(self.ink(stroke.ink), much * stroke.much);
            }
        }
        // Long hair lies in locks with shade between them.
        let shag = step(0.004, 0.035, long);
        let mut colour = colour * light_of(fine, lock, shag);
        let mut height = fine * (0.25 + 0.25 * shag) + lock * (0.1 + 0.6 * shag);
        let mut rough = 0.84;
        // Short hair stands even: cut by its locks it would lie in clods.
        let uneven = self.uneven * (0.30 + 0.70 * step(0.006, 0.026, long));
        let mut reach = 0.5 + 0.20 * (1.0 - uneven) + (0.30 * fine + 0.28 * lock) * uneven;
        if let Some(feather) = feather {
            let Feather {
                along, aside, own, ..
            } = *feather;
            let edge = aside.abs();
            // Dark where the next one lies over it, light along its rim, and a
            // shaft down its middle.
            let rim = step(0.70, 0.96, edge.max((along - 0.72) / 0.28));
            let shaft = step(0.13, 0.04, edge) * step(0.98, 0.80, along);
            let barbs = fine * 0.05 + ((along * 34.0 - edge * 9.0) * 1.6).det_sin() * 0.030;
            let light = (0.62 + 0.42 * step(0.10, 0.62, along)) * (0.90 + 0.20 * own) + 0.16 * rim
                - 0.12 * shaft
                + barbs;
            colour = colour / light_of(fine, lock, shag) * light.max(0.3);
            height = 1.5 * along * (1.0 - 0.30 * edge * edge) + 0.10 * shaft + 0.10 * fine;
            rough = 0.70;
            reach = 0.18 + 0.62 * along * (1.0 - 0.45 * edge * edge);
            if let Some((ink, much)) = self.mail {
                // A scale is smooth and arched, and its rim is what shines.
                let rim = step(0.66, 0.92, edge.max((along - 0.60) / 0.40));
                colour = colour * (1.05 - 0.10 * barbs) / light.max(0.3);
                colour *= 0.55 + 0.55 * step(0.05, 0.60, along);
                colour = colour.lerp(self.ink(ink) * (0.85 + 0.25 * own), rim * much);
                height = 1.7 * along * (1.0 - 0.55 * edge * edge);
                rough = 0.40;
            }
        }
        if bare > 0.0 {
            let [light, high] = scales(spot);
            colour = colour.lerp(colour * light, bare);
            height += (0.8 * high - height) * bare;
            rough += (0.55 - rough) * bare;
        }
        if let Some(high) = super::wilds::relief(self.coat, seen) {
            // Bare skin has its folds and no grain of hair.
            colour /= light_of(fine, lock, shag);
            height = 1.2 * high + 0.06 * fine;
            rough = 0.72;
        }
        if spot.part == Part::Ear && spot.on.z > 0.5 {
            // It is dark down in an ear.
            let deep = step(0.95, 0.20, spot.on.x) * step(0.95, 0.40, spot.on.y.abs());
            colour *= Vec3::ONE.lerp(Vec3::new(0.30, 0.22, 0.20), deep);
        }

        if spot.part == Part::Trunk {
            // Rosy at the rim of its end and dark within.
            let within = step(0.10, 0.55, spot.on.z);
            colour = colour.lerp(Vec3::new(0.030, 0.018, 0.016), within);
        }

        // What bare skin there is.
        let leather = self.ink(Ink::Leather);
        let mut lips = self.chart.lips(seen);
        if self.rosy {
            // A cat shows a line and no lip.
            lips = step(0.35, 0.95, lips);
        }
        let nose = self.chart.nose(seen);
        let dusk = self.chart.dusk(seen);
        colour = colour.lerp(leather * 1.6 + colour * 0.22, 0.75 * dusk);
        height *= 1.0 - 0.6 * dusk;
        colour = colour.lerp(leather, 0.6 * self.chart.whisker(seen));
        let bare = nose.max(lips).max(self.chart.rims(seen));
        let nostril = if self.trunk {
            0.0
        } else {
            self.chart.nostril(seen)
        };
        if bare > 0.0 {
            // A cat's is rosy where it is not at its edge.
            let rosy = if self.rosy {
                step(0.80, 1.0, nose)
            } else {
                0.0
            };
            let mut skin = leather.lerp(ROSY, 0.75 * rosy * (1.0 - lips));
            if self.rosy {
                skin *= 1.0 - 0.60 * lips;
            }
            colour = colour.lerp(skin * (1.0 + 0.10 * fine), bare);
            height *= 1.0 - 0.8 * bare;
            // Lips are drier than a nose: they would glint along their groove.
            rough += (0.38 + 0.40 * lips - rough) * bare;
        }
        colour *= 1.0 - 0.85 * nostril * bare.max(dusk);
        let within = self.chart.within(seen);
        if within > 0.0 {
            let eye = self.chart.rims(seen);
            let deep = step(-0.004, -0.016, spot.on.x);
            let gum = Vec3::new(0.24, 0.085, 0.075).lerp(Vec3::new(0.17, 0.045, 0.045), deep);
            colour = colour.lerp(gum.lerp(leather, eye.max(1.0 - deep)), within);
            height *= 1.0 - within;
            rough += (0.30 - rough) * within;
        }
        if horn > 0.0 {
            let nail = self.ink(Ink::Ground).lerp(NAIL, 0.6);
            let shell = Vec3::new(0.045, 0.038, 0.032).lerp(nail, spot.on.z);
            let shell = shell * (1.0 + 0.15 * lock);
            colour = colour.lerp(shell, horn);
            height *= 1.0 - 0.8 * horn;
            rough += (0.45 - rough) * horn;
        }
        Painted {
            colour,
            height,
            rough,
            reach,
        }
    }
}

/// How light hair is where its fine strands and the locks they lie in are so
/// high.
fn light_of(fine: f32, lock: f32, shag: f32) -> f32 {
    (1.0 + fine * (0.07 + 0.05 * shag) + lock * (0.03 + 0.11 * shag)).max(0.35)
}

/// Paints an animal's coat on a square sheet of `side` texels, with its
/// smaller sizes; `neutral` is the neutral animal with its feet.
pub(super) fn paint(animal: &Animal, neutral: &Skin, side: u32) -> TextureMap {
    let (coat, hair) = (&animal.coat, &animal.hair);
    let size = side as usize;
    let facets: Vec<Option<Facet>> = neutral
        .triangles
        .iter()
        .map(|&triangle| facet(neutral, triangle, side as f32))
        .collect();
    let owner = lay(&facets, size);
    let painter = Painter {
        chart: Chart::new(hair, animal.nose, animal.marks),
        coat,
        hair,
        inks: coat.inks.map(Vec3::from),
        fine: 0.4 * side as f32,
        rosy: animal.nose == Nose::Triangle,
        trunk: neutral.at.iter().any(|&(part, _)| part == Part::Trunk),
        mail: super::wilds::mail(coat),
        uneven: (side as f32 / WHOLE).min(1.0).sqrt(),
    };
    let lies: Vec<Vec3> = (0..neutral.points.len())
        .map(|point| {
            let (part, on) = neutral.at[point];
            painter.chart.lie(&Spot {
                part,
                on,
                at: neutral.points[point],
                out: neutral.normals[point],
            })
        })
        .collect();
    let plumage = Plumage::of(&painter.chart, neutral, &lies);
    let wide = (LOCK * side as f32 / WHOLE).clamp(NARROW, LOCK);
    let plain = Painted {
        colour: painter.ink(Ink::Ground),
        height: 0.0,
        rough: 0.84,
        reach: 0.5,
    };
    let count = size * size;
    let mut albedo = Vec::with_capacity(count * 4);
    let mut orm = Vec::with_capacity(count * 4);
    let mut heights = Vec::with_capacity(count);
    for (texel, &own) in owner.iter().enumerate() {
        let painted = facets
            .get(usize::from(own))
            .and_then(Option::as_ref)
            .map(|facet| {
                let on = Vec2::new((texel % size) as f32 + 0.5, (texel / size) as f32 + 0.5);
                let shares = facet.shares(on).map(|share| share.clamp(0.0, 1.0));
                let whole = shares.iter().sum::<f32>().recip();
                let mixed = |of: &dyn Fn(usize) -> Vec3| {
                    (0..3)
                        .map(|k| of(facet.points[k]) * (shares[k] * whole))
                        .sum::<Vec3>()
                };
                let (part, _) = neutral.at[facet.points[0]];
                let spot = Spot {
                    part,
                    on: mixed(&|point| neutral.at[point].1),
                    at: mixed(&|point| neutral.points[point]),
                    out: mixed(&|point| neutral.normals[point]).normalize_or(Vec3::Y),
                };
                let seen = painter.chart.see(spot);
                let way = facet.along(mixed(&|point| lies[point]));
                let feather = plumage
                    .as_ref()
                    .filter(|_| part == Part::Hide && spot.on.x > -0.0004)
                    .and_then(|all| all.at(facet.points[0], &spot));
                painter.at(&seen, &spot, feather.as_ref(), |long| {
                    strands(on, way, long, wide)
                })
            });
        let painted = painted.as_ref().unwrap_or(&plain);
        let rgb = srgb(painted.colour.clamp(Vec3::ZERO, Vec3::ONE)) * 255.0;
        let reach = painted.reach.clamp(0.0, 1.0) * 255.0;
        albedo.extend([rgb.x as u8, rgb.y as u8, rgb.z as u8, reach as u8]);
        orm.extend([255, (painted.rough * 255.0) as u8, 0, 255]);
        heights.push(f64::from(painted.height));
    }
    with_sizes(TextureMap {
        albedo,
        normal: height_to_normal(&heights, side, side, 0.11, BoundaryMode::Clamp),
        roughness: orm,
        emissive: None,
        width: side,
        height: side,
        mip_level_count: 1,
    })
}
