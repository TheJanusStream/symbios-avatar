//! Fur that stands: the painted skin drawn over again a few times, each a
//! little further out along the hair, and cut to the hairs that reach so far.
//!
//! It is an ordinary skinned mesh in one draw. Two pictures cut it: the painted
//! sheet's alpha, which has the locks as they lie along the skin, and one small
//! picture for all fur there is ([`tile`]), which has single hairs on a square of
//! skin [`TILE`] metres wide. A renderer keeps a texel of a layer where
//! [`reach`] is higher than the layer, and takes the colour from the sheet,
//! darker toward the roots.

use glam::{Vec2, Vec3};

use super::skin::Skin;
use crate::mesh::PolyMesh;
use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// How wide the square of skin is that [`tile`] shows, in metres.
pub const TILE: f32 = 0.10;

/// How many texels a side of [`tile`] has.
pub const TEXELS: usize = 256;

/// How long the shortest hair is that is worth a layer, in metres.
const WORTH: f32 = 0.0035;

/// The longest hair of an animal, in metres, from which on it stands as thick as
/// [`tile`] has it, and how much finer the shortest may be.
const LONG: f32 = 0.028;
const FINEST: f32 = 2.4;

/// The fur over a drawn skin: an entry for each of its vertices.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Pelt {
    /// How far out the hair stands over what is painted, in metres.
    pub long: Vec<f32>,
    /// Which way it lies, along the skin.
    pub lie: Vec<Vec3>,
    /// Where on an endless fur the vertex lies, in metres.
    pub strand: Vec<Vec2>,
    /// The triangles its layers are made of, between some of the skin's
    /// vertices: far fewer than the skin's own, because nobody sees the shape
    /// of a net that is cut to hairs. None from a build that had no such net:
    /// then the skin's.
    #[cfg_attr(feature = "serde-avatar", serde(default))]
    pub net: Vec<[u32; 3]>,
}

/// The layers of a fur, ready to draw: innermost first, every one of them the
/// same vertices and triangles again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shells {
    /// Where the vertices lie.
    pub positions: Vec<Vec3>,
    /// Which way the skin under each faces.
    pub normals: Vec<Vec3>,
    /// The skin's own texture coordinates.
    pub uvs: Vec<Vec2>,
    /// What holds each, as it does the skin.
    pub skin: Vec<[Influence; MAX_INFLUENCES]>,
    /// How high in the hair each vertex lies: nought at the root, one at the
    /// tip.
    pub high: Vec<f32>,
    /// Where on [`tile`] each lies: it is repeated without end.
    pub strand: Vec<Vec2>,
    /// The triangles, three vertices each.
    pub indices: Vec<u32>,
}

/// How high the hair stands where the sheet's alpha is `lock` and the tile's red
/// `hair`: the rule a renderer's shader cuts the layers by.
#[must_use]
pub fn reach(lock: f32, hair: f32) -> f32 {
    0.12 + 0.72 * lock + 0.36 * hair
}

/// How far the hair's tip has gone along the skin when it stands one off it.
const LEAN: f32 = 1.1;

impl Pelt {
    /// The layers over `skin`, the mesh this fur belongs to: at most `count`,
    /// and the skin between them only where there is hair to see. `from` is
    /// how high in the hair the skin itself was painted.
    #[must_use]
    pub fn shells(&self, skin: &PolyMesh, count: usize, from: f32) -> Shells {
        let worth = WORTH / finer(&self.long, 1.0 / (1.0 - super::UNDER));
        let hairy = |at: u32| self.long[at as usize] > worth;
        let mut kept: Vec<u32> = Vec::with_capacity(self.net.len() * 3);
        if self.net.is_empty() {
            let faces = skin.faces.iter().filter(|face| face.len() == 3);
            kept.extend(
                faces
                    .filter(|face| face.iter().any(|&at| hairy(at)))
                    .flatten(),
            );
        } else {
            let net = self.net.iter().filter(|t| t.iter().any(|&at| hairy(at)));
            kept.extend(net.flatten());
        }
        // Numbered as the triangles come to them, so that what is used together
        // lies together.
        let mut place = vec![u32::MAX; skin.positions.len()];
        let mut used = Vec::new();
        for at in &mut kept {
            let own = &mut place[*at as usize];
            if *own == u32::MAX {
                *own = used.len() as u32;
                used.push(*at as usize);
            }
            *at = *own;
        }
        let lifts = if self.net.is_empty() {
            vec![0.0; used.len()]
        } else {
            lifts(skin, &kept, &used)
        };
        // Where the hair gets too short to see it thins out, or it would end
        // in a line.
        let thin = |long: f32| (1.0 - (long - worth * 0.5) / (worth * 1.5)).clamp(0.0, 1.0);
        let every = used.len() * count;
        let mut out = Shells {
            positions: Vec::with_capacity(every),
            normals: Vec::with_capacity(every),
            uvs: Vec::with_capacity(every),
            skin: Vec::with_capacity(every),
            high: Vec::with_capacity(every),
            strand: Vec::with_capacity(every),
            indices: Vec::with_capacity(kept.len() * count),
        };
        for layer in 1..=count {
            let share = layer as f32 / count as f32;
            let high = from + (1.0 - from) * share;
            let lean = LEAN * (high * high - from * from) / (1.0 - from);
            let first = out.positions.len() as u32;
            for (&at, lift) in used.iter().zip(&lifts) {
                let (long, normal) = (self.long[at], skin.normals[at]);
                let off = (normal * share + self.lie[at] * lean) * long + normal * *lift;
                out.positions.push(skin.positions[at] + off);
                out.normals.push(normal);
                out.uvs.push(skin.uvs[at]);
                out.skin.push(skin.skin[at]);
                out.high.push(high + thin(long));
                out.strand.push(self.strand[at] / TILE);
            }
            out.indices.extend(kept.iter().map(|at| at + first));
        }
        out
    }
}

/// How far each vertex of a coarse net has to stand off the skin so that the
/// net lies on it on the whole, and not under it wherever it is round: hair
/// shorter than that would be gone. `kept` names the triangles' vertices by
/// their place in `used`, which names the skin's.
///
/// An edge under a curve is deepest in its middle, by an eighth of its length
/// times how far the skin turns along it.
fn lifts(skin: &PolyMesh, kept: &[u32], used: &[usize]) -> Vec<f32> {
    let mut sums = vec![(0.0f32, 0.0f32); used.len()];
    for t in kept.as_chunks::<3>().0 {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let [p, q] = [a, b].map(|own| used[own as usize]);
            let turned = skin.normals[p] - skin.normals[q];
            let under = turned.dot(skin.positions[p] - skin.positions[q]) / 8.0;
            for own in [a, b] {
                let sum = &mut sums[own as usize];
                *sum = (sum.0 + under, sum.1 + 1.0);
            }
        }
    }
    sums.iter()
        .map(|(under, count)| (under / count).max(0.0))
        .collect()
}

/// How much closer together the hairs of an animal `tall` metres high stand
/// than [`tile`] has them, when its hair is `long` point for point: a lock as
/// wide as it is long is a flake, and a small animal's hair is finer.
pub(super) fn finer(long: &[f32], tall: f32) -> f32 {
    let mut own: Vec<f32> = long.iter().map(|long| long * tall).collect();
    own.sort_by(f32::total_cmp);
    let most = own[own.len() * 9 / 10];
    (LONG / most.max(1e-4)).clamp(1.0, FINEST)
}

/// Which way hair that lies along `lies` on one net lies on another with the
/// same triangles, at every point.
pub(super) fn carried(from: &Skin, to: &Skin, lies: &[Vec3]) -> Vec<Vec3> {
    let mut sum = vec![Vec3::ZERO; to.points.len()];
    for &triangle in &from.triangles {
        let t = from.points_of(triangle);
        let edges = |skin: &Skin| {
            let [a, b, c] = t.map(|point| skin.points[point]);
            [b - a, c - a]
        };
        let ([p, q], [p2, q2]) = (edges(from), edges(to));
        let (a, b, c) = (p.length_squared(), p.dot(q), q.length_squared());
        let whole = a * c - b * b;
        if whole < 1e-16 {
            continue;
        }
        for point in t {
            let way = lies[point];
            let (u, v) = (p.dot(way), q.dot(way));
            let on = p2 * ((u * c - v * b) / whole) + q2 * ((v * a - u * b) / whole);
            sum[point] += on.normalize_or_zero() * whole.sqrt();
        }
    }
    sum.iter()
        .zip(&to.normals)
        .map(|(&way, &out)| (way - out * way.dot(out)).normalize_or_zero())
        .collect()
}

fn chance(x: i32, y: i32, of: i32) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393)
        ^ y.wrapping_mul(668_265_263)
        ^ of.wrapping_mul(1_274_126_177))
    .cast_unsigned();
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// How many hairs - locks of a few hairs each - stand along a side of the tile.
const HAIRS: i32 = 44;

/// The picture that cuts fur, [`TEXELS`] by [`TEXELS`] and repeating: for each
/// texel how high the hair stands there, how light that hair is among its
/// neighbours, and nought twice.
///
/// Hair by hair, each over the few texels it covers.
#[must_use]
pub fn tile() -> Vec<[u8; 4]> {
    let mut high = vec![0.0f32; TEXELS * TEXELS];
    let mut light = vec![0.5f32; TEXELS * TEXELS];
    let fine = HAIRS as f32 / TEXELS as f32;
    // The texels whose middles may lie within `thick` of a root.
    let covered = |root: f32, thick: f32| {
        let to = |at: f32| (at.max(0.0) as usize).min(TEXELS);
        to((root - thick) / fine - 1.0)..to((root + thick) / fine + 1.0)
    };
    // Those of the tile's own edge hang over the other one.
    for j in -2..HAIRS + 2 {
        for i in -2..HAIRS + 2 {
            let (a, b) = (i.rem_euclid(HAIRS), j.rem_euclid(HAIRS));
            let root = Vec2::new(i as f32 + chance(a, b, 1), j as f32 + chance(a, b, 2));
            let thick = 0.55 + 0.75 * chance(a, b, 3);
            let tall = 0.55 + 0.45 * chance(a, b, 4).sqrt();
            let shade = chance(a, b, 5);
            for y in covered(root.y, thick) {
                for x in covered(root.x, thick) {
                    let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * fine;
                    let off = (at - root).length() / thick;
                    // A hair is thick to beyond its middle and then tapers.
                    let stands = tall * (1.0 - off * off);
                    let texel = y * TEXELS + x;
                    if stands > high[texel] {
                        high[texel] = stands;
                        light[texel] = shade;
                    }
                }
            }
        }
    }
    high.iter()
        .zip(&light)
        .map(|(high, light)| [(high * 255.0) as u8, (light * 255.0) as u8, 0, 0])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::hide::Hide;
    use super::super::species::{self, GREY_WOLF};
    use super::super::{Animal, Traits, UNDER};
    use super::*;
    use crate::avatar::{Avatar, AvatarConfig};
    use std::collections::{HashMap, HashSet};

    fn built(animal: &Animal) -> Avatar {
        let config = AvatarConfig {
            atlas: 8,
            ..AvatarConfig::default()
        };
        animal.build(&config).expect("it builds")
    }

    /// Every species, and the wolf with its hair and more at both ends.
    fn all() -> Vec<(String, Animal)> {
        let mut all: Vec<(String, Animal)> = species::beasts()
            .map(|own| (own.name.to_owned(), Animal::of(own, &own.coats[0])))
            .collect();
        for much in [-1.0, 1.0] {
            let by = Traits {
                fur: much,
                neck: much,
                legs: much,
                tail: much,
                ..Traits::default()
            };
            let wolf = Animal::of(&GREY_WOLF, &GREY_WOLF.coats[0]).bent(&by);
            all.push((format!("wolf at {much}"), wolf));
            let many = Animal {
                heads: 4,
                tails: 9,
                ..wolf
            };
            all.push((format!("many of a wolf at {much}"), many));
        }
        all
    }

    #[test]
    fn the_picture_of_hairs_is_the_one_it_was() {
        // Each texel's highest hair among the 25 round it, as it was made
        // first; what is drawn hair by hair has to be that to the byte.
        let tile = tile();
        let fine = HAIRS as f32 / TEXELS as f32;
        for (texel, &made) in tile.iter().enumerate() {
            let (x, y) = (texel % TEXELS, texel / TEXELS);
            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * fine;
            let (mut high, mut light) = (0.0f32, 0.5f32);
            for own in 0..25 {
                let (i, j) = (at.x as i32 + own % 5 - 2, at.y as i32 + own / 5 - 2);
                let (a, b) = (i.rem_euclid(HAIRS), j.rem_euclid(HAIRS));
                let root = Vec2::new(i as f32 + chance(a, b, 1), j as f32 + chance(a, b, 2));
                let thick = 0.55 + 0.75 * chance(a, b, 3);
                let off = (at - root).length() / thick;
                let stands = (0.55 + 0.45 * chance(a, b, 4).sqrt()) * (1.0 - off * off);
                if stands > high {
                    (high, light) = (stands, chance(a, b, 5));
                }
            }
            let asked = [(high * 255.0) as u8, (light * 255.0) as u8, 0, 0];
            assert_eq!(made, asked, "at {x}, {y}");
        }
    }

    #[test]
    fn the_coarse_net_is_far_smaller_and_reaches_all_long_hair() {
        for (name, animal) in all() {
            let avatar = built(&animal);
            let skin = &avatar.meshes[0].mesh;
            let pelt = avatar.pelt.expect("a pelt");
            let names: HashSet<u32> = skin.faces.iter().flatten().copied().collect();
            assert!(
                pelt.net.iter().flatten().all(|at| names.contains(at)),
                "{name}: the net names a vertex no triangle of the skin has"
            );
            let coarse = pelt.shells(skin, 1, UNDER);
            let fine = Pelt {
                net: Vec::new(),
                ..pelt.clone()
            }
            .shells(skin, 1, UNDER);
            if fine.indices.is_empty() {
                assert!(coarse.indices.is_empty(), "{name}");
                continue;
            }
            assert!(
                coarse.indices.len() * 2 < fine.indices.len()
                    && coarse.positions.len() * 2 < fine.positions.len(),
                "{name}: {} vertices of {}",
                coarse.positions.len(),
                fine.positions.len()
            );
            // However it was thinned, the hair that covers a body covers as
            // much of it: by area, and nowhere further off than an edge.
            let area = |shells: &Shells| -> f32 {
                let t = shells.indices.as_chunks::<3>().0.iter();
                t.map(|t| {
                    let [a, b, c] = t.map(|at| shells.positions[at as usize]);
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum()
            };
            let share = area(&coarse) / area(&fine);
            assert!((0.86..1.10).contains(&share), "{name}: {share} of the area");
            // A corgi is long for its height and an otter five times as long, and so
            // are the net's edges.
            let edge = coarse.indices.as_chunks::<3>().0.iter();
            let edge = edge
                .map(|t| {
                    let [a, b, c] = t.map(|at| coarse.positions[at as usize]);
                    a.distance(b).max(b.distance(c)).max(c.distance(a))
                })
                .fold(0.0, f32::max);
            for (&at, &long) in fine.positions.iter().zip(&fine.high) {
                // Past the tip nothing is kept: the hair is too short there.
                if long > 1.05 {
                    continue;
                }
                let near = coarse.positions.iter().map(|to| to.distance(at));
                let near = near.fold(f32::INFINITY, f32::min);
                assert!(
                    near < (0.14 * animal.tall).max(0.6 * edge),
                    "{name}: bare by {near} at {at}, an edge is {edge}"
                );
            }
        }
    }

    #[test]
    fn the_coarse_net_closes_where_the_fine_one_does() {
        let hide = Hide::get();
        let edges = |triangles: &[[u32; 3]]| {
            let mut edges: HashMap<(u16, u16), usize> = HashMap::new();
            for t in triangles {
                let t = t.map(|corner| hide.corners[corner as usize].point);
                assert!(t[0] != t[1] && t[1] != t[2] && t[2] != t[0]);
                for i in 0..3 {
                    *edges.entry((t[i], t[(i + 1) % 3])).or_insert(0) += 1;
                }
            }
            edges
        };
        let open = |triangles: &[[u32; 3]]| -> HashSet<(u16, u16)> {
            let edges = edges(triangles);
            let one = edges.keys().copied();
            one.filter(|&(a, b)| !edges.contains_key(&(b, a))).collect()
        };
        assert!(hide.coarse.len() * 2 < hide.triangles.len());
        assert_eq!(open(&hide.coarse), open(&hide.triangles));
        let fine = edges(&hide.triangles);
        for (edge, count) in edges(&hide.coarse) {
            let was = fine.get(&edge).copied().unwrap_or(1);
            assert!(count <= was, "{edge:?} is walked {count} times one way");
        }
        for foot in &hide.feet {
            assert!(foot.coarse.len() < foot.triangles.len());
            let corners = foot.corners.len() as u32;
            assert!(foot.coarse.iter().flatten().all(|&at| at < corners));
        }
    }

    #[test]
    fn a_body_from_a_build_without_a_coarse_net_has_its_layers() {
        let mut avatar = built(&Animal::of(&GREY_WOLF, &GREY_WOLF.coats[0]));
        let pelt = avatar.pelt.as_mut().expect("a pelt");
        pelt.net.clear();
        let skin = &avatar.meshes[0].mesh;
        let shells = pelt.shells(skin, 2, UNDER);
        assert_eq!(shells.indices.len() % 6, 0);
        // The layers are the same net twice.
        let (one, two) = shells.indices.split_at(shells.indices.len() / 2);
        let count = shells.positions.len() as u32 / 2;
        assert!(one.iter().zip(two).all(|(a, b)| a + count == *b));
    }
}
