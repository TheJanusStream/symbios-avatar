//! Hair and beards of a person: locks grown at build time on the head itself.
//!
//! A cut is a drawing: some tens of tapering locks, each a few points on or
//! beside the head ([`cuts`], [`beard`]), in the head's own measure
//! ([`skull`]). Growing it lays every lock on this person's skull, bends it
//! as the record's sliders ask, keeps it out of the skin, and sweeps it straight
//! into triangles ([`kit`]). There is no grid and no search, so a cut costs a
//! few milliseconds and may follow a slider.

pub(crate) mod beard;
pub(crate) mod clear;
pub(crate) mod cloud;
pub(crate) mod cuts;
pub(crate) mod kit;
pub(crate) mod skull;
pub(crate) mod tress;

use glam::Vec3;

use super::hat::{self, Hat};
use super::shape::Shaped;
use super::template::Template;
use crate::avatar::{AvatarMesh, MeshKind};
use crate::hair::{ChinStyle, Cut, FlankStyle, HairRecord, MoustacheStyle, ScalpStyle};
use crate::mesh::PolyMesh;
use clear::Clear;
use kit::{Kit, Tier};
use skull::Skull;

/// The joint a head turns on.
const HEAD: usize = 15;

/// The joint at the top of the chest, whose height says where hair lies on the
/// shoulders.
const GIRDLE: usize = 7;

/// The most triangles all of a person's hair may take.
const MOST: usize = 3400;

/// What else is on a body its hair grows on.
#[derive(Clone, Copy, Default)]
pub(crate) struct Around<'a> {
    /// What sits on the head, already built: hair lies flat under it and parts
    /// round it.
    pub pieces: &'a [AvatarMesh],
    /// How far off each point of the skin the outermost cloth lies: long hair
    /// runs down over that.
    pub over: Option<&'a [f32]>,
    /// A hat nobody built here.
    pub hat: Option<Hat>,
    /// One out of the wardrobe.
    pub worn: Option<&'a PolyMesh>,
}

/// What grew on a head: the hair, its far copy, and what of it hangs free.
pub(crate) struct Grown {
    pub near: Option<AvatarMesh>,
    pub far: Option<AvatarMesh>,
    /// The first so many points of either are the scalp's.
    scalp: [usize; 2],
    /// Where hair leaves the head, where what is short ends, and where the rest
    /// comes to lie on the shoulders.
    heights: [f32; 3],
    /// How high the head is.
    unit: f32,
}

impl Grown {
    /// Hangs what is long on joints of its own.
    pub fn hang(&mut self, rig: &mut crate::rig::Rig, shaped: &Shaped, over: Option<&[f32]>) {
        let mut hair: Vec<(&mut PolyMesh, usize)> = [&mut self.near, &mut self.far]
            .into_iter()
            .zip(self.scalp)
            .filter_map(|(grown, scalp)| grown.as_mut().map(|own| (&mut own.mesh, scalp)))
            .collect();
        tress::hang(rig, shaped, over, self.heights, self.unit, &mut hair);
    }
}

/// Everything that grows on a person's head, and its far copy when asked for.
pub(crate) fn grow(hair: &HairRecord, shaped: &Shaped, around: Around, far: bool) -> Grown {
    let skull = Skull::measure(shaped, &hair.regions.scalp, around.over);
    let hat = around.hat.and_then(|hat| {
        let joint = shaped.joints[HEAD];
        let line = hat::find(&shaped.points, skull.eyes[0].y, joint)?;
        Some((hat, joint.y + line.height))
    });
    let clear = Clear::of(&skull, around.pieces, hat, around.worn);
    let regions = &hair.regions;
    let all = |tier: Tier, coarse: f32| {
        let mut mesh = PolyMesh::default();
        let kit = |cut: &Cut, colours: [[f32; 3]; 2]| {
            let girdle = shaped.joints[GIRDLE].y;
            let mut kit = Kit::new(
                &skull,
                &clear,
                &Template::get().skin,
                cut,
                colours,
                girdle,
                tier,
            );
            kit.coarse = coarse;
            kit.low = skull.lowered(&regions.scalp);
            kit
        };
        let mut scalp = 0;
        let worn = &hair.scalp;
        if worn.style != ScalpStyle::None {
            let mut kit = kit(&worn.cut, [worn.roots, worn.tips]);
            cuts::cut(&mut kit, &worn.style);
            mesh.append(&kit.mesh);
            scalp = mesh.positions.len();
        }
        let mut beard = |cut: &Cut, colours: [[f32; 3]; 2], draw: &dyn Fn(&mut Kit)| {
            let mut kit = kit(cut, colours);
            kit.beard = true;
            kit.bend = kit.bend.bearded();
            draw(&mut kit);
            mesh.append(&kit.mesh);
        };
        let worn = &hair.flanks;
        if worn.style != FlankStyle::None {
            beard(&worn.cut, [worn.roots, worn.tips], &|kit| {
                beard::flanks(kit, worn.style, &regions.flanks);
            });
        }
        let worn = &hair.chin;
        if worn.style != ChinStyle::None {
            beard(&worn.cut, [worn.roots, worn.tips], &|kit| {
                // The longest reaches the belt.
                let long = kit.bend.long;
                kit.bend.long += 1.2 * (long - 1.0).max(0.0);
                beard::chin(kit, worn.style, &regions.chin);
            });
        }
        let worn = &hair.moustache;
        if worn.style != MoustacheStyle::None {
            beard(&worn.cut, [worn.roots, worn.tips], &|kit| {
                beard::moustache(kit, worn.style, &regions.moustache);
            });
        }
        (mesh, scalp)
    };
    let grown = |tier: Tier| {
        let most = if tier == Tier::Near { MOST } else { MOST / 4 };
        // Long, dense or curled past the budget: the same hair in fewer and
        // plainer locks.
        let (mut mesh, mut scalp) = all(tier, 1.0);
        for coarse in [1.12, 1.25, 1.32, 1.5, 1.8, 2.4, 3.2] {
            if mesh.faces.len() <= most {
                break;
            }
            (mesh, scalp) = all(tier, coarse);
        }
        if around.worn.is_some() {
            scalp = seen(&mut mesh, scalp, &|at| clear.hidden(&skull, at));
        }
        trailing(&mut mesh, shaped, skull.unit);
        faced(&mut mesh);
        let grown = (!mesh.faces.is_empty()).then_some(AvatarMesh {
            kind: MeshKind::Hair,
            mesh,
        });
        (grown, scalp)
    };
    let (near, close) = grown(Tier::Near);
    let (far, away) = if far { grown(Tier::Far) } else { (None, 0) };
    Grown {
        near,
        far,
        scalp: [close, away],
        heights: [
            skull.level(tress::LEAVES),
            skull.level(tress::SHORT),
            kit::shoulders(&skull, shaped.joints[GIRDLE].y)[1],
        ],
        unit: skull.unit,
    }
}

/// Leaves out what is `hidden` under a hat, and says how many of the first
/// `scalp` points are left.
fn seen(mesh: &mut PolyMesh, scalp: usize, hidden: &dyn Fn(Vec3) -> bool) -> usize {
    let under: Vec<bool> = mesh.positions.iter().map(|&at| hidden(at)).collect();
    mesh.faces
        .retain(|face| !face.iter().all(|&at| under[at as usize]));
    let mut place = vec![u32::MAX; mesh.positions.len()];
    mesh.faces
        .iter()
        .flatten()
        .for_each(|&at| place[at as usize] = 0);
    let mut kept = Vec::new();
    for (at, place) in place.iter_mut().enumerate().filter(|(_, own)| **own == 0) {
        *place = kept.len() as u32;
        kept.push(at);
    }
    fn only<T: Copy>(all: &mut Vec<T>, kept: &[usize]) {
        if !all.is_empty() {
            *all = kept.iter().map(|&at| all[at]).collect();
        }
    }
    only(&mut mesh.positions, &kept);
    only(&mut mesh.uvs, &kept);
    only(&mut mesh.normals, &kept);
    only(&mut mesh.skin, &kept);
    only(&mut mesh.colours, &kept);
    for at in mesh.faces.iter_mut().flatten() {
        *at = place[*at as usize];
    }
    kept.partition_point(|&at| at < scalp)
}

/// Hair longer than its person is tall bends at the floor and trails away from
/// the feet. `unit` is the height of the head.
fn trailing(mesh: &mut PolyMesh, shaped: &Shaped, unit: f32) {
    let floor = shaped.points.iter().fold(f32::MAX, |low, at| low.min(at.y));
    // Half as thick as a lock lies there, and how much higher one that hung
    // further out lies on the others.
    let (thick, over) = (0.03 * unit, 0.06);
    let bend = floor + thick;
    let middle = shaped.joints[GIRDLE];
    for (at, normal) in mesh.positions.iter_mut().zip(&mut mesh.normals) {
        let below = bend - at.y;
        if below <= 0.0 {
            continue;
        }
        let off = Vec3::new(at.x - middle.x, 0.0, at.z - middle.z);
        let away = off.try_normalize().unwrap_or(Vec3::NEG_Z);
        // What ran down now runs outward, and what faced outward faces up.
        let (outward, down) = (normal.dot(away), -normal.y);
        *normal += away * (down - outward) + Vec3::Y * (outward + down);
        // It comes to lie over the first of what it trails.
        let lies = (below / (4.0 * thick)).min(1.0);
        *at += away * below;
        at.y = bend + lies * (thick * outward + over * off.length());
    }
}

/// Winds every triangle toward the side its shading faces: a renderer turns
/// the normals of what it sees from behind.
pub(crate) fn faced(mesh: &mut PolyMesh) {
    for face in &mut mesh.faces {
        let [a, b, c] = [face[0], face[1], face[2]].map(|at| at as usize);
        let [p, q, r] = [a, b, c].map(|at| mesh.positions[at]);
        let shaded: Vec3 = mesh.normals[a] + mesh.normals[b] + mesh.normals[c];
        if (q - p).cross(r - p).dot(shaded) < 0.0 {
            face.swap(1, 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::HumanoidParams;
    use crate::{Archetype, AvatarRecord};

    /// Every style of the scalp, its axis in the middle.
    fn cuts() -> Vec<ScalpStyle> {
        ScalpStyle::NAMES
            .iter()
            .filter(|name| **name != "none")
            .map(|name| {
                let mut wire = serde_json::json!({ "name": name });
                for axis in [
                    "fringe", "weight", "tail", "curl", "volume", "length", "height", "size",
                    "rows",
                ] {
                    wire[axis] = 500.into();
                }
                serde_json::from_value(wire).expect("a style reads")
            })
            .collect()
    }

    fn bearded(style: ScalpStyle) -> HairRecord {
        let mut hair = HairRecord::default();
        hair.scalp.style = style;
        hair.moustache.style = MoustacheStyle::Handlebar { sweep: 1.0 };
        hair.chin.style = ChinStyle::Full;
        hair.flanks.style = FlankStyle::FullConnect { reach: 0.5 };
        hair
    }

    /// A plain body, a huge head, a tiny one, a heavy body, and a cartoon.
    fn bodies() -> Vec<Shaped> {
        [
            (0.0, 0.0, 0.0),
            (3.0, 0.0, 0.0),
            (-3.0, 0.0, 0.0),
            (0.0, 3.0, 0.0),
            (0.0, 0.0, 3.0),
        ]
        .into_iter()
        .map(|(head_size, mass, style)| {
            let params = HumanoidParams {
                head_size,
                ..HumanoidParams::default()
            };
            let mut record = AvatarRecord::new("Worn", Archetype::Humanoid(params));
            record.composites.mass = mass;
            record.composites.body_fat = mass;
            record.face.style = style;
            Shaped::of(&record, &params)
        })
        .collect()
    }

    #[test]
    fn every_cut_is_whole_and_within_its_budget_whatever_the_sliders_say() {
        let bodies = bodies();
        let ends = [
            Cut::default(),
            Cut {
                length: 1.0,
                thickness: 1.0,
                density: 1.0,
                droop: 0.0,
            },
            Cut {
                length: 0.0,
                thickness: 0.0,
                density: 0.0,
                droop: 1.0,
            },
        ];
        for style in cuts() {
            for (body, shaped) in bodies.iter().enumerate() {
                for cut in ends {
                    let mut hair = bearded(style);
                    hair.scalp.cut = cut;
                    hair.chin.cut = cut;
                    let Grown { near, far, .. } = grow(&hair, shaped, Around::default(), true);
                    let (near, far) = (near.expect("locks").mesh, far.expect("far locks").mesh);
                    let told = format!("{style:?} on body {body} at {cut:?}");
                    assert!(near.faces.len() <= MOST, "{told}: {}", near.faces.len());
                    assert!(
                        far.faces.len() * 5 <= MOST * 2,
                        "{told}: {} far",
                        far.faces.len()
                    );
                    for mesh in [&near, &far] {
                        let count = mesh.positions.len();
                        assert!(mesh.positions.iter().all(|at| at.is_finite()), "{told}");
                        assert!(
                            mesh.normals
                                .iter()
                                .all(|n| (n.length() - 1.0).abs() < 1.0e-2),
                            "{told}"
                        );
                        for own in [
                            mesh.normals.len(),
                            mesh.colours.len(),
                            mesh.uvs.len(),
                            mesh.skin.len(),
                        ] {
                            assert_eq!(own, count, "{told}");
                        }
                        assert!(mesh.skin.iter().all(|held| {
                            let sum: f32 = held.iter().map(|one| one.weight).sum();
                            (sum - 1.0).abs() < 1.0e-3
                        }));
                        assert!(mesh.faces.iter().flatten().all(|&at| (at as usize) < count));
                    }
                }
            }
        }
    }

    /// None worth counting, but for the heaviest body there is, whose nape is a
    /// fold.
    #[test]
    fn hair_stays_out_of_the_body() {
        for style in cuts() {
            for (body, shaped) in bodies().iter().enumerate() {
                let mut hair = HairRecord::default();
                hair.scalp.style = style;
                let skull = Skull::measure(shaped, &hair.regions.scalp, None);
                let Grown { near, .. } = grow(&hair, shaped, Around::default(), false);
                let mesh = near.expect("locks").mesh;
                let deep = mesh
                    .positions
                    .iter()
                    .filter(|&&at| {
                        skull
                            .off_skin(at)
                            .is_some_and(|(off, _)| off < -0.06 * skull.unit)
                    })
                    .count();
                let most = if body == 3 { 15 } else { 50 };
                assert!(
                    deep * most <= mesh.positions.len(),
                    "{style:?} on body {body}: {deep} of {} points lie in the skin",
                    mesh.positions.len()
                );
            }
        }
    }

    #[test]
    fn a_moustache_leaves_the_lips_free_and_a_beard_opens_with_the_jaw() {
        let shaped = &bodies()[0];
        let lip = shaped.points[Template::get().mark("lip_top")];
        let mut hair = HairRecord::default();
        hair.scalp.style = ScalpStyle::None;
        hair.moustache.style = MoustacheStyle::Chevron;
        let Grown { near, .. } = grow(&hair, shaped, Around::default(), false);
        for at in &near.expect("a moustache").mesh.positions {
            assert!(
                at.x.abs() > 0.018 || at.y > lip.y,
                "{at} hangs over the lip at {lip}"
            );
        }
        let mut hair = HairRecord::default();
        hair.scalp.style = ScalpStyle::None;
        hair.chin.style = ChinStyle::Full;
        let Grown { near, .. } = grow(&hair, shaped, Around::default(), false);
        let mesh = near.expect("a beard").mesh;
        // The jaw, and the lower lip's corners that hang on it.
        let jaw = |held: &crate::mesh::VertexSkin| {
            held.iter()
                .filter(|one| [23, 83, 84].contains(&one.joint))
                .map(|one| one.weight)
                .sum::<f32>()
        };
        let mean = mesh.skin.iter().map(jaw).sum::<f32>() / mesh.skin.len() as f32;
        assert!(mean > 0.6, "a chin's beard is only {mean} the jaw's");
    }

    #[test]
    fn a_hairline_slider_moves_the_locks_with_the_paint() {
        let shaped = &bodies()[0];
        let front = |line: f32| {
            let mut hair = HairRecord::default();
            hair.scalp.style = ScalpStyle::SlickBack { volume: 0.2 };
            hair.regions.scalp.line = line;
            let Grown { near, .. } = grow(&hair, shaped, Around::default(), false);
            near.expect("locks")
                .mesh
                .positions
                .iter()
                .filter(|at| at.x.abs() < 0.02 && at.z > 0.06)
                .map(|at| at.y)
                .fold(f32::MAX, f32::min)
        };
        assert!(
            front(1.0) + 0.012 < front(-1.0),
            "{} against {}",
            front(1.0),
            front(-1.0)
        );
    }

    /// How many of a grid of looks into an eye, from before the face and from
    /// a little to both sides, some hair is in the way of.
    fn hidden(mesh: &PolyMesh, eye: Vec3, globe: f32) -> f32 {
        let (mut met, mut all) = (0, 0);
        for turn in [-0.35f32, 0.0, 0.35] {
            let way = Vec3::new(turn, 0.0, 1.0).normalize();
            for step in 0..9 {
                let aside = Vec3::new((step % 3) as f32 - 1.0, (step / 3) as f32 - 1.0, 0.0);
                let from = eye + aside * Vec3::new(0.8, 0.45, 0.0) * globe + way * globe;
                all += 1;
                met += usize::from(mesh.faces.iter().any(|face| {
                    let [a, b, c] =
                        [face[0], face[1], face[2]].map(|at| mesh.positions[at as usize]);
                    let (ab, ac) = (b - a, c - a);
                    let p = way.cross(ac);
                    let area = ab.dot(p);
                    let off = from - a;
                    let u = off.dot(p) / area;
                    let q = off.cross(ab);
                    let v = way.dot(q) / area;
                    area.abs() > 1.0e-12
                        && u >= 0.0
                        && v >= 0.0
                        && u + v <= 1.0
                        && ac.dot(q) / area > 0.0
                }));
            }
        }
        met as f32 / all as f32
    }

    #[test]
    fn a_rolled_person_sees_out_of_both_eyes() {
        let mut worst = Vec::new();
        for seed in 0..400 {
            let mut record = AvatarRecord::default();
            record.reroll(seed);
            let Archetype::Humanoid(params) = record.archetype else {
                continue;
            };
            let shaped = Shaped::of(&record, &params);
            let Grown {
                near: Some(near), ..
            } = grow(&record.hair, &shaped, Around::default(), false)
            else {
                continue;
            };
            let skull = Skull::measure(&shaped, &record.hair.regions.scalp, None);
            for eye in skull.eyes {
                let share = hidden(&near.mesh, eye, skull.globe);
                if share > 0.12 {
                    worst.push((seed, record.hair.scalp.style, share));
                }
            }
        }
        assert!(worst.is_empty(), "hair before the eyes: {worst:?}");
    }

    /// How far off the skull the outermost hair in a direction from its middle
    /// lies, in the head's own units.
    fn outermost(mesh: &PolyMesh, skull: &Skull, way: Vec3) -> f32 {
        let far = mesh.faces.iter().filter_map(|face| {
            let [a, b, c] = [face[0], face[1], face[2]].map(|at| mesh.positions[at as usize]);
            let (ab, ac) = (b - a, c - a);
            let p = way.cross(ac);
            let area = ab.dot(p);
            let off = skull.middle - a;
            let u = off.dot(p) / area;
            let q = off.cross(ab);
            let v = way.dot(q) / area;
            let far = ac.dot(q) / area;
            (area.abs() > 1.0e-12 && u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 0.0)
                .then_some(far)
        });
        let skin = (skull.scalp(way, 0.0) - skull.middle).length();
        (far.fold(0.0, f32::max) - skin) / skull.unit
    }

    #[test]
    fn the_shortest_cut_leaves_no_bare_mass_at_the_back() {
        let shaped = &bodies()[0];
        let mut hair = HairRecord::default();
        hair.scalp.cut.length = 0.0;
        for style in [
            ScalpStyle::Bob { fringe: 0.5 },
            ScalpStyle::Long { weight: 0.5 },
            ScalpStyle::Bell { length: 0.5 },
            ScalpStyle::Tucked,
            ScalpStyle::Fringe,
        ] {
            hair.scalp.style = style;
            let skull = Skull::measure(shaped, &hair.regions.scalp, None);
            let Grown { near, .. } = grow(&hair, shaped, Around::default(), false);
            let mesh = near.expect("locks").mesh;
            for round in [150.0, 165.0, 180.0, 195.0, 210.0] {
                for above in [42.0, 55.0, 70.0] {
                    let way = skull::dir(round, skull.hairline(round) + above);
                    let off = outermost(&mesh, &skull, way);
                    assert!(
                        off > 0.05,
                        "{style:?}: bare at {round} round, {above} above the hairline ({off})"
                    );
                }
            }
        }
    }

    #[test]
    fn the_longest_hair_reaches_the_hips_and_lies_on_the_coat() {
        let shaped = &bodies()[0];
        // A coat three centimetres off the skin from the neck down.
        let neck = shaped.joints[GIRDLE].y + 0.06;
        let over: Vec<f32> = shaped
            .points
            .iter()
            .map(|at| if at.y < neck { 0.03 } else { 0.0 })
            .collect();
        let mut hair = HairRecord::default();
        hair.scalp.style = ScalpStyle::Long { weight: 0.5 };
        hair.scalp.cut.length = 1.0;
        let skull = Skull::measure(shaped, &hair.regions.scalp, Some(&over));
        let Grown { near, .. } = grow(
            &hair,
            shaped,
            Around {
                over: Some(&over),
                ..Around::default()
            },
            false,
        );
        let mesh = near.expect("locks").mesh;
        let lowest = mesh
            .positions
            .iter()
            .map(|at| at.y)
            .fold(f32::MAX, f32::min);
        let hips = shaped.joints[1].y;
        assert!(lowest < hips, "it ends at {lowest}, the hips are at {hips}");
        let below: Vec<Vec3> = mesh
            .positions
            .iter()
            .copied()
            .filter(|at| at.y < neck - 0.03)
            .collect();
        let within = below
            .iter()
            .filter(|&&at| skull.off_skin(at).is_some_and(|(off, _)| off < -0.012))
            .count();
        assert!(
            within * 25 <= below.len(),
            "{within} of {} points lie in the coat",
            below.len()
        );
    }

    #[test]
    fn hair_longer_than_its_person_trails_on_the_floor() {
        let mut hair = HairRecord::default();
        hair.scalp.style = ScalpStyle::Long { weight: 1.0 };
        hair.scalp.cut = Cut {
            length: 1.0,
            density: 1.0,
            thickness: 1.0,
            droop: 1.0,
        };
        for (body, trails) in bodies().iter().zip([false, true]) {
            let Grown { near: grown, .. } = grow(&hair, body, Around::default(), false);
            let mesh = grown.unwrap().mesh;
            let floor = body.points.iter().fold(f32::MAX, |low, at| low.min(at.y));
            let lying = mesh
                .positions
                .iter()
                .filter(|at| at.y < floor + 0.10)
                .count();
            assert_eq!(lying > 100, trails, "{lying} points at the floor");
            assert!(mesh.positions.iter().all(|at| at.y >= floor));
            assert!(
                mesh.normals
                    .iter()
                    .all(|normal| (normal.length() - 1.0).abs() < 0.02)
            );
        }
    }

    #[test]
    fn hair_lies_flat_under_a_helmet_and_is_itself_below_it() {
        let shaped = &bodies()[0];
        let mut hair = HairRecord::default();
        for style in [
            ScalpStyle::Afro { size: 0.6 },
            ScalpStyle::Long { weight: 0.5 },
        ] {
            hair.scalp.style = style;
            let skull = Skull::measure(shaped, &hair.regions.scalp, None);
            let mesh = |hat: Option<Hat>| {
                let around = Around {
                    hat,
                    ..Around::default()
                };
                let Grown { near, .. } = grow(&hair, shaped, around, false);
                near.expect("locks").mesh
            };
            let (free, under) = (mesh(None), mesh(Some(Hat::Cap)));
            let line = hat::find(&shaped.points, skull.eyes[0].y, shaped.joints[HEAD]);
            let band = shaped.joints[HEAD].y + line.expect("a head").height;
            // How far off the scalp hair stands above the band, and the hair
            // well below it.
            let most = |mesh: &PolyMesh| {
                let off = mesh.positions.iter().filter(|at| at.y > band).map(|&at| {
                    let way = at - skull.middle;
                    way.length() - (skull.scalp(way, 0.0) - skull.middle).length()
                });
                off.fold(0.0, f32::max)
            };
            assert!(most(&free) > 0.015, "{style:?} stands {}", most(&free));
            assert!(
                most(&under) < 0.015,
                "{style:?} stands {} under it",
                most(&under)
            );
            let low = |mesh: &PolyMesh| {
                mesh.positions
                    .iter()
                    .map(|at| at.y)
                    .fold(f32::MAX, f32::min)
            };
            assert!(
                (low(&free) - low(&under)).abs() < 0.03,
                "{style:?} ends elsewhere"
            );
        }
    }

    #[test]
    fn hair_lies_under_a_band_round_the_head() {
        let shaped = &bodies()[0];
        let mut hair = HairRecord::default();
        for style in [
            ScalpStyle::Afro { size: 1.0 },
            ScalpStyle::Long { weight: 0.5 },
            ScalpStyle::SlickBack { volume: 0.8 },
        ] {
            hair.scalp.style = style;
            let skull = Skull::measure(shaped, &hair.regions.scalp, None);
            let mut band = PolyMesh::default();
            const AROUND: u32 = 48;
            for step in 0..AROUND {
                let round = step as f32 / AROUND as f32 * 360.0;
                for up in [40.0, 48.0] {
                    let at = skull.scalp(skull::dir(round, up), 0.06);
                    band.positions.push(at);
                }
                let (a, b) = (step * 2, (step + 1) % AROUND * 2);
                band.faces.push(vec![a, b, a + 1]);
                band.faces.push(vec![b, b + 1, a + 1]);
            }
            let piece = AvatarMesh {
                kind: MeshKind::Extra,
                mesh: band,
            };
            let over = |pieces: &[AvatarMesh]| {
                let Grown { near, .. } = grow(
                    &hair,
                    shaped,
                    Around {
                        pieces,
                        ..Around::default()
                    },
                    false,
                );
                let mesh = near.expect("locks").mesh;
                let on = |at: &&Vec3| {
                    let way = **at - skull.middle;
                    let up = skull::angles(way).y;
                    let skin = (skull.scalp(way, 0.0) - skull.middle).length();
                    (42.0..46.0).contains(&up) && way.length() > skin + 0.10 * skull.unit
                };
                mesh.positions.iter().filter(on).count()
            };
            let (free, under) = (over(&[]), over(&[piece]));
            assert!(
                under * 10 <= free,
                "{style:?}: {under} points over the band, {free} without it"
            );
        }
    }

    #[test]
    fn a_record_grows_the_same_hair_twice() {
        let shaped = &bodies()[0];
        let hair = bearded(ScalpStyle::Curly { curl: 0.7 });
        let Grown { near: one, .. } = grow(&hair, shaped, Around::default(), false);
        let Grown { near: other, .. } = grow(&hair, shaped, Around::default(), false);
        assert_eq!(one.expect("locks").mesh, other.expect("locks").mesh);
    }
}
