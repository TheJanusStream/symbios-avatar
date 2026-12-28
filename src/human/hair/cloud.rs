//! Hair too tightly curled to fall in locks: one closed, swelling body whose
//! surface is broken by many small soft bumps, and little curls standing out
//! of it, so that its outline is wool and not a ball.

use std::collections::HashMap;

use glam::{Vec2, Vec3};

use super::kit::Kit;
use super::skull::{angles, dir, smooth};
use crate::det::DetMath;
use crate::hair::mask::EVEN;

/// What a cloud is.
#[derive(Clone, Copy)]
pub(crate) struct Cloud {
    /// How far its body stands off the scalp, in the head's units.
    pub off: f32,
    /// Into how many parts an edge of its lattice is cut, a multiple of three:
    /// each third point is the top of a bump.
    pub fine: usize,
    /// How deep the hollows between the bumps are.
    pub deep: f32,
    /// How many little curls stand out of it, and how long and wide they are.
    pub curls: usize,
    pub long: f32,
    pub half: f32,
    /// How far one share of the surface leans from its neighbours, for the
    /// light: at nothing it is a ball, at one wool.
    pub rough: f32,
    /// How many degrees in from the hairline it has its full height.
    pub edge: f32,
}

impl Kit<'_> {
    /// How high a cloud stands in a direction, in the head's units, and how
    /// many degrees inside the hairline that is.
    fn swell(&self, cloud: &Cloud, way: Vec3) -> (f32, f32) {
        let to = angles(way);
        let inside = to.y - self.skull.hairline(to.x) - 1.0;
        let edge = (inside / cloud.edge).clamp(0.0, 1.0);
        let rounds = (1.0 - (1.0 - edge) * (1.0 - edge)).max(0.0).sqrt();
        // Never a perfect ball: a few slow waves of its own.
        let slow = 1.0
            + 0.05 * (way.x * 5.1 + way.y * 3.7 + 0.6).det_sin()
            + 0.05 * (way.z * 5.9 - way.x * 4.3 + 1.9).det_sin();
        (cloud.off * self.piled(to.y) * rounds * slow, inside)
    }

    /// Draws a direction near the hairline nearer to it: there the body stands
    /// up steeply, and wants more points than its share of the head.
    fn nearer(&self, cloud: &Cloud, way: Vec3) -> Vec3 {
        let to = angles(way);
        let line = self.skull.hairline(to.x) + 1.0;
        let share = (to.y - line) / cloud.edge;
        if !(0.0..1.0).contains(&share) {
            return way;
        }
        dir(to.x, line + cloud.edge * share.det_powf(1.6))
    }

    /// Which way the body's surface faces there: up its own steep edge at the
    /// hairline, not straight off the head.
    fn faces(&self, cloud: &Cloud, way: Vec3) -> Vec3 {
        let to = angles(way);
        let at = |round: f32, up: f32| {
            let way = dir(to.x + round, to.y + up);
            self.skull.scalp(way, self.swell(cloud, way).0)
        };
        let wide = 2.0 / dir(0.0, to.y).z.max(0.2);
        let across = at(wide, 0.0) - at(-wide, 0.0);
        let along = at(0.0, 3.0) - at(0.0, -0.5);
        let out = across.cross(along).normalize_or(way);
        (if out.dot(way) < 0.0 { -out } else { out } + way * 0.25).normalize_or(way)
    }

    /// Grows a cloud.
    pub fn cloud(&mut self, cloud: &Cloud) {
        self.body(cloud);
        if !self.far() {
            self.curls(cloud);
        }
    }

    fn body(&mut self, cloud: &Cloud) {
        const TURN: f32 = 1.618_034;
        const CORNERS: [[f32; 3]; 12] = [
            [-1.0, TURN, 0.0],
            [1.0, TURN, 0.0],
            [-1.0, -TURN, 0.0],
            [1.0, -TURN, 0.0],
            [0.0, -1.0, TURN],
            [0.0, 1.0, TURN],
            [0.0, -1.0, -TURN],
            [0.0, 1.0, -TURN],
            [TURN, 0.0, -1.0],
            [TURN, 0.0, 1.0],
            [-TURN, 0.0, -1.0],
            [-TURN, 0.0, 1.0],
        ];
        const SIDES: [[usize; 3]; 20] = [
            [0, 11, 5],
            [0, 5, 1],
            [0, 1, 7],
            [0, 7, 10],
            [0, 10, 11],
            [1, 5, 9],
            [5, 11, 4],
            [11, 10, 2],
            [10, 7, 6],
            [7, 1, 8],
            [3, 9, 4],
            [3, 4, 2],
            [3, 2, 6],
            [3, 6, 8],
            [3, 8, 9],
            [4, 9, 5],
            [2, 4, 11],
            [6, 2, 10],
            [8, 6, 7],
            [9, 8, 1],
        ];
        let fine = cloud.fine;
        let apart = 1.1 / fine as f32;
        // Every point of the lattice once, known by its shares of the corners.
        let mut known: HashMap<[u16; 12], usize> = HashMap::new();
        let mut ways: Vec<(Vec3, bool)> = Vec::new();
        let mut faces: Vec<[usize; 3]> = Vec::new();
        for side in SIDES {
            let mut point = |i: usize, j: usize| {
                let shares = [fine - i - j, i, j];
                let mut key = [0u16; 12];
                for (corner, share) in side.iter().zip(shares) {
                    key[*corner] = share as u16;
                }
                *known.entry(key).or_insert_with(|| {
                    let at: Vec3 = side
                        .iter()
                        .zip(shares)
                        .map(|(&corner, share)| Vec3::from(CORNERS[corner]) * share as f32)
                        .sum();
                    let top = shares.iter().all(|share| share % 3 == shares[0] % 3);
                    ways.push((at.normalize(), top));
                    ways.len() - 1
                })
            };
            for i in 0..fine {
                for j in 0..fine - i {
                    faces.push([point(i, j), point(i + 1, j), point(i, j + 1)]);
                    if i + j + 1 < fine {
                        faces.push([point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)]);
                    }
                }
            }
        }
        // Off the even lattice, which would show.
        let ways: Vec<(Vec3, bool, [f32; 4])> = ways
            .into_iter()
            .map(|(way, top)| {
                let aside: [f32; 4] = std::array::from_fn(|_| self.draw() - 0.5);
                let moved = way + Vec3::new(aside[0], aside[1], aside[2]) * apart * 0.62;
                (self.nearer(cloud, moved.normalize()), top, aside)
            })
            .collect();
        let inside: Vec<f32> = ways
            .iter()
            .map(|&(way, ..)| self.swell(cloud, way).1)
            .collect();
        let (from, to) = crate::hair::StrandMask::lane_span(1);
        let uv = Vec2::new((from + to) * 0.5, EVEN);
        let mut placed: Vec<Option<u32>> = vec![None; ways.len()];
        for face in faces {
            if face.iter().all(|&at| inside[at] <= 0.0) {
                continue;
            }
            let corners = face.map(|at| {
                if let Some(known) = placed[at] {
                    return known;
                }
                let (way, top, aside) = ways[at];
                let to = angles(way);
                // What would lie past the hairline ends on it, in the skin.
                let way = if inside[at] < 0.0 {
                    dir(to.x, to.y - inside[at])
                } else {
                    way
                };
                let (high, within) = self.swell(cloud, way);
                let full = smooth(0.0, 14.0, within);
                let bump = if top { 0.5 } else { -0.5 } + 0.9 * aside[3];
                let off = if within < 0.6 {
                    -0.012
                } else {
                    // Under the curls, which are what is seen of it.
                    high + cloud.deep * (bump - 0.7) * full + 0.006
                };
                let place = self
                    .clear
                    .under(self.skull, self.skull.scalp(way, off), 0.0);
                let out = self.faces(cloud, way);
                // Wool has no one way it faces.
                let lean = Vec3::new(aside[1], aside[2], aside[0]) * 2.0 * cloud.rough;
                let normal = (out + lean * full).normalize_or(out);
                let light = 0.62 + 0.46 * (bump + 0.5).clamp(0.0, 1.0);
                let colour = self.colour(0.5, 0.42) * light;
                let held = self.hold(place);
                let point = self.push(place, normal, colour, uv, held);
                placed[at] = Some(point);
                point
            });
            if corners[0] != corners[1] && corners[1] != corners[2] && corners[2] != corners[0] {
                self.mesh.faces.push(corners.to_vec());
            }
        }
    }

    /// Little curls all over it: each a tapering ribbon that leaves the body
    /// and bends back to it.
    fn curls(&mut self, cloud: &Cloud) {
        let unit = self.skull.unit;
        let (from, to) = crate::hair::StrandMask::lane_span(2);
        let uv = Vec2::new((from + to) * 0.5, EVEN);
        // Some of them stand along the hairline, where the body begins.
        let rim = cloud.curls / 7;
        let count = cloud.curls - rim;
        for i in 0..cloud.curls {
            let turn = i as f32 * 0.618_034;
            let round = 360.0 * (turn - turn.floor()) + 14.0 * (self.draw() - 0.5);
            let up = if i < count {
                (1.0 - (i as f32 + 0.5) / count as f32 * 1.75)
                    .det_asin()
                    .to_degrees()
            } else {
                self.skull.hairline(round) + 1.6 + 0.22 * cloud.edge * self.draw()
            };
            let [bend, size, shade] = [self.draw(), self.draw(), self.draw()];
            let way = self.nearer(cloud, dir(round, up));
            let (high, within) = self.swell(cloud, way);
            if within < 0.4 || self.clear.taken(way, 0.035) {
                continue;
            }
            let root = self.skull.scalp(way, high - cloud.deep * 0.8);
            // Pressed under a piece, and the smaller for it.
            let was = root.distance(self.skull.middle);
            let root = self.clear.under(self.skull, root, cloud.long * 0.3);
            let pressed = (was - root.distance(self.skull.middle)) / self.skull.unit;
            let out = self.faces(cloud, way);
            let side = out.any_orthonormal_vector();
            let turn = (bend * 360.0).to_radians();
            let along = side * turn.det_cos() + out.cross(side) * turn.det_sin();
            let across = out.cross(along);
            // Small where the cloud thins out to the hairline.
            let size = (0.70 + 0.60 * size)
                * (0.62 + 0.38 * smooth(0.0, 12.0, within))
                * (1.0 - 0.30 * smooth(0.0, 0.10, pressed))
                * unit;
            let (long, half) = (cloud.long * size, cloud.half * size);
            // Up, over, and in again: how far out, how far along, how wide.
            let line = [
                (0.00, 0.00, 0.80),
                (0.48, 0.20, 1.00),
                (0.60, 0.66, 0.74),
                (0.26, 1.00, 0.0),
            ];
            let held = self.hold(root);
            let colour = self.colour(0.75, 0.46 + 0.42 * shade);
            let mut before: Option<[u32; 2]> = None;
            for (step, (high, far, wide)) in line.into_iter().enumerate() {
                let middle = root + (out * high + along * far) * long;
                let light = 0.66 + 0.60 * high;
                let normal = |aside: f32| {
                    (out + along * (far - 0.4) * 0.9 + across * aside * 0.7).normalize_or(out)
                };
                if step + 1 == line.len() {
                    let tip = self.push(middle, normal(0.0), colour * light, uv, held);
                    if let Some([a, b]) = before {
                        self.mesh.faces.push(vec![a, tip, b]);
                    }
                    break;
                }
                let [a, b] = [-1.0f32, 1.0].map(|aside| {
                    let at = middle + across * aside * half * wide;
                    self.push(at, normal(aside), colour * light, uv, held)
                });
                if let Some([c, d]) = before {
                    self.mesh.faces.push(vec![c, a, d]);
                    self.mesh.faces.push(vec![d, a, b]);
                }
                before = Some([a, b]);
            }
        }
    }
}
