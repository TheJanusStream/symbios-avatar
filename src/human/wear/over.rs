//! How far out the outermost cloth lies over every point of the skin, for
//! what is worn over the clothes: a bracer on a sleeve, a pack on a coat.

use glam::Vec3;

use crate::human::shape::Shaped;
use crate::human::template::Template;
use crate::mesh::PolyMesh;
use crate::rig::skin::Influence;

/// How far off the skin or the layer below it cloth still carries what is
/// strapped on over it, in metres. Cloth further off hangs free: a skirt
/// round a knee.
const CLOSE: f32 = 0.055;

/// How far off the skin cloth is looked for at all, in metres.
const REACH: f32 = 0.13;

/// How thick a slice of the body is that a triangle of cloth looks through.
const BAND: f32 = 0.02;

/// The joint a head turns on: what the scan counts as the head below it and
/// behind it is neck, and a collar stands round that.
const HEAD: usize = 15;

/// How far before that joint the throat begins, in metres.
const THROAT: f32 = 0.05;

/// The left thigh and shin: what swings free of them carries nothing of theirs.
const LEG: [u16; 2] = [3, 6];

/// The cloth met so far.
pub(super) struct Over<'a> {
    shaped: &'a Shaped,
    template: &'a Template,
    /// The points of the left half in slices from the soles up, so that a
    /// triangle only looks at the points beside it.
    bands: Vec<Vec<usize>>,
    /// Every point that met cloth, how far out, and how far off what lies
    /// below it that cloth may be and still count.
    met: Vec<(usize, f32, f32)>,
}

fn band(y: f32) -> usize {
    (y / BAND).clamp(0.0, 255.0) as usize
}

impl<'a> Over<'a> {
    pub fn of(shaped: &'a Shaped, template: &'a Template) -> Self {
        let mut bands: Vec<Vec<usize>> = vec![Vec::new(); 256];
        let turns = shaped.joints[HEAD];
        for at in 0..template.half {
            let (place, point) = (&template.places[at], shaped.points[at]);
            let neck = point.y < turns.y && point.z < turns.z + THROAT;
            if (!place.head || neck) && !place.inside {
                bands[band(point.y)].push(at);
            }
        }
        Self {
            shaped,
            template,
            bands,
            met: Vec::new(),
        }
    }

    /// Lays a garment over the body; a `free` one hangs clear of the legs. A
    /// `cloak` hangs clear of the back as well, and hair and packs still lie
    /// on it.
    pub fn lay(&mut self, cloth: &PolyMesh, free: bool, cloak: bool) {
        let close = if cloak { REACH } else { CLOSE };
        let leg = |at: usize| -> bool {
            let on = |held: &&Influence| LEG.contains(&held.joint);
            let skin = self.template.skin[at].iter().filter(on);
            skin.map(|held| held.weight).sum::<f32>() > 0.5
        };
        for face in &cloth.faces {
            let [a, b, c] = [face[0], face[1], face[2]].map(|at| cloth.positions[at as usize]);
            // Points on the midline look just past it.
            if a.x.max(b.x).max(c.x) < 0.0 {
                continue;
            }
            let (low, high) = (a.min(b).min(c) - REACH, a.max(b).max(c) + REACH);
            let (ab, ac) = (b - a, c - a);
            let facing = ab.cross(ac);
            for &at in self.bands[band(low.y)..=band(high.y)].iter().flatten() {
                let (from, out) = (self.shaped.points[at], self.shaped.normals[at]);
                if from.cmplt(low).any() || from.cmpgt(high).any() {
                    continue;
                }
                // Only cloth that faces the same way: not the lining, and not
                // the sleeve beside a chest.
                let det = facing.dot(out);
                if det <= 0.15 * facing.length() {
                    continue;
                }
                let from = Vec3::new(from.x.max(0.0004), from.y, from.z) - a;
                let far = -from.dot(facing) / det;
                if !(0.0..REACH).contains(&far) {
                    continue;
                }
                let hit = from + out * far;
                let all = facing.length_squared();
                let (v, w) = (
                    hit.cross(ac).dot(facing) / all,
                    ab.cross(hit).dot(facing) / all,
                );
                if v > -0.02 && w > -0.02 && v + w < 1.02 && !(free && leg(at)) {
                    self.met.push((at, far, close));
                }
            }
        }
    }

    /// For every point of the skin how far along its normal the outermost
    /// cloth lies, in metres; nought where it is bare.
    pub fn done(mut self) -> Vec<f32> {
        self.met
            .sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut over = vec![0.0f32; self.template.half];
        for (at, far, close) in self.met {
            if far - over[at] < close {
                over[at] = far;
            }
        }
        fill(&mut over, self.template);
        let images: Vec<f32> = self
            .template
            .image_of
            .iter()
            .map(|&of| over[usize::from(of)])
            .collect();
        over.extend(images);
        over
    }
}

/// Gives a point that looks out between two pieces of cloth what the points
/// round it have.
fn fill(over: &mut [f32], template: &Template) {
    let mut round = vec![(0.0f32, 0u32, 0u32); over.len()];
    for triangle in &template.triangles {
        let points = triangle.map(|corner| usize::from(template.corners[corner as usize].point));
        for at in points {
            for other in points {
                if at != other && at < over.len() && other < over.len() {
                    let (sum, clothed, all) = &mut round[at];
                    *all += 1;
                    if over[other] > 0.0 {
                        *sum += over[other];
                        *clothed += 1;
                    }
                }
            }
        }
    }
    for (own, (sum, clothed, all)) in over.iter_mut().zip(round) {
        if *own == 0.0 && clothed * 2 > all {
            *own = sum / clothed as f32;
        }
    }
}
