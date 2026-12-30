//! What the pieces on a head leave of the room over its scalp: hair lies flat
//! under a crown's band or a strap, and parts round a horn or a wolf's ear.
//!
//! Nothing here knows one kind of piece from another. Whatever sits close on
//! the head lowers the hair under it to where it sits, and beside it the hair
//! rises again.

use glam::Vec3;

use super::skull::{Skull, angles, dir, smooth};
use crate::avatar::AvatarMesh;
use crate::human::hat::Hat;
use crate::mesh::PolyMesh;

/// Degrees between two directions of the table.
const STEP: f32 = 5.0;
const ROUND: usize = 72;
const UP: usize = 35;
const LOWEST: f32 = -80.0;

/// A piece further off the skin than this, in the head's units, does not sit on
/// it: a halo, or the tip of a horn.
const SITS: f32 = 0.16;
/// How far off the scalp hair may stand under a hat, in the head's units: no
/// further than its band ([`crate::human::hat::HatLine::size`]).
const UNDER: f32 = 0.020;
/// Half the breadth of a band, and how far below its band a cap holds the hair
/// down, in the head's units.
const BAND: f32 = 0.07;
const RIM: f32 = 0.13;
/// How fast hair rises again beside a piece, by the way along the head.
const RISES: f32 = 0.80;
/// No limit at all.
const FREE: f32 = 9.0;

/// How near a worn hat lies to the scalp where it sits on the head, in the
/// head's units: its brim and the top of a tall one lie further off.
const CLOSE: f32 = 0.20;
/// How many directions below its rim a worn hat holds the hair down.
const BELOW: usize = 2;

/// How high over the scalp hair may stand, by direction.
pub(crate) struct Clear {
    room: Option<Vec<f32>>,
    /// The directions a worn hat covers.
    capped: Option<Vec<bool>>,
}

impl Clear {
    /// `hat` is what else is worn on the head, and how high its band sits.
    /// `worn` is a hat out of the wardrobe, which is there to be asked.
    pub fn of(
        skull: &Skull,
        pieces: &[AvatarMesh],
        hat: Option<(Hat, f32)>,
        worn: Option<&PolyMesh>,
    ) -> Self {
        let mut room = vec![FREE; ROUND * UP];
        let near = 1.1 * skull.unit;
        let mut any = hat.is_some() || worn.is_some();
        let capped = worn.map(|worn| capped(skull, worn));
        if let Some(capped) = &capped {
            for (at, _) in capped.iter().enumerate().filter(|(_, own)| **own) {
                let lowest = at - (at % UP).min(BELOW);
                room[lowest..=at].fill(UNDER);
            }
        }
        if let Some((hat, band)) = hat {
            for round in 0..ROUND {
                for up in 0..UP {
                    let way = dir(round as f32 * STEP, LOWEST + up as f32 * STEP);
                    let over = (skull.scalp(way, 0.0).y - band) / skull.unit;
                    let under = match hat {
                        Hat::Band => over.abs() < BAND,
                        Hat::Cap => over > -RIM,
                    };
                    if under {
                        room[round * UP + up] = UNDER;
                    }
                }
            }
        }
        for mesh in pieces.iter().map(|piece| &piece.mesh) {
            let close: Vec<bool> = mesh
                .positions
                .iter()
                .map(|at| at.y > skull.chin && at.distance(skull.middle) < near)
                .collect();
            for face in &mesh.faces {
                for i in 1..face.len().saturating_sub(1) {
                    let corners = [face[0], face[i], face[i + 1]].map(|at| at as usize);
                    if !corners.iter().all(|&at| close[at]) {
                        continue;
                    }
                    let [a, b, c] = corners.map(|at| mesh.positions[at]);
                    let long = (b - a).length().max((c - a).length()).max((c - b).length());
                    let steps = ((long / (0.035 * skull.unit)).ceil() as usize).clamp(1, 24);
                    for u in 0..=steps {
                        for v in 0..=steps - u {
                            let at = a
                                + (b - a) * (u as f32 / steps as f32)
                                + (c - a) * (v as f32 / steps as f32);
                            any |= Self::sit(&mut room, skull, at);
                        }
                    }
                }
            }
        }
        if !any {
            return Self { room: None, capped };
        }
        // Rising from every piece on all sides.
        for _ in 0..8 {
            let old = room.clone();
            for round in 0..ROUND {
                for up in 0..UP {
                    let here = round * UP + up;
                    let tall = (LOWEST + up as f32 * STEP).to_radians();
                    let along = 0.5 * STEP.to_radians() * RISES;
                    let across = along * crate::det::DetMath::det_cos(tall).max(0.05);
                    let sides = [(round + 1) % ROUND, (round + ROUND - 1) % ROUND];
                    let mut least = old[here];
                    for side in sides {
                        least = least.min(old[side * UP + up] + across);
                    }
                    if up > 0 {
                        least = least.min(old[here - 1] + along);
                    }
                    if up + 1 < UP {
                        least = least.min(old[here + 1] + along);
                    }
                    room[here] = least;
                }
            }
        }
        Self {
            room: Some(room),
            capped,
        }
    }

    /// Whether a place lies so far under a worn hat that nobody sees it.
    pub fn hidden(&self, skull: &Skull, at: Vec3) -> bool {
        let Some(capped) = &self.capped else {
            return false;
        };
        let to = angles(at - skull.middle);
        let round = to.x.rem_euclid(360.0) / STEP;
        let up = (to.y - LOWEST) / STEP;
        if up < 1.0 {
            return false;
        }
        // All of the directions round it, and the ones below those.
        let (i, j) = (round as usize, up as usize);
        [i, i + 1]
            .iter()
            .all(|i| (j - 1..=j + 1).all(|j| capped[(i % ROUND) * UP + j.min(UP - 1)]))
    }

    /// Notes that a piece is at a place, and says whether it sits there.
    fn sit(room: &mut [f32], skull: &Skull, at: Vec3) -> bool {
        let way = at - skull.middle;
        let to = angles(way);
        let off = (way.length() - (skull.scalp(way, 0.0) - skull.middle).length()) / skull.unit;
        if !(-0.12..SITS).contains(&off) {
            return false;
        }
        let round = ((to.x.rem_euclid(360.0) / STEP).round() as usize) % ROUND;
        let up = (((to.y - LOWEST) / STEP).round().max(0.0) as usize).min(UP - 1);
        let here = &mut room[round * UP + up];
        *here = here.min(off.max(0.0));
        true
    }

    /// How high hair may stand in a direction, in the head's units.
    fn room(&self, way: Vec3) -> f32 {
        let Some(room) = &self.room else {
            return FREE;
        };
        let to = angles(way);
        let (u, v) = (
            to.x.rem_euclid(360.0) / STEP,
            ((to.y - LOWEST) / STEP).clamp(0.0, UP as f32 - 1.0),
        );
        let (i, j) = (u as usize % ROUND, (v as usize).min(UP - 2));
        let (u, v) = (u.fract(), v - j as f32);
        let at = |i: usize, j: usize| room[(i % ROUND) * UP + j];
        let low = at(i, j) + (at(i + 1, j) - at(i, j)) * u;
        let high = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * u;
        low + (high - low) * v
    }

    /// A place in the hair, `thick` units of it above, brought down under
    /// whatever sits there.
    pub fn under(&self, skull: &Skull, at: Vec3, thick: f32) -> Vec3 {
        if self.room.is_none() || at.y < skull.chin {
            return at;
        }
        let way = at - skull.middle;
        let long = way.length();
        // Only over the head itself: hair hanging free below it is not under
        // anything.
        let own = smooth(skull.chin, skull.level(0.25), at.y);
        let most = self.room(way);
        if most >= FREE * 0.5 {
            return at;
        }
        let skin = (skull.scalp(way, 0.0) - skull.middle).length();
        let allowed = skin + (most - thick).max(-0.03) * skull.unit;
        if long <= allowed {
            return at;
        }
        skull.middle + way * ((long + (allowed - long) * own) / long)
    }

    /// Whether a piece leaves less than `off` units of room there.
    pub fn taken(&self, way: Vec3, off: f32) -> bool {
        self.room.is_some() && self.room(way) < off
    }
}

/// The directions a hat covers: those that meet it, from the lowest up in which
/// it lies close to the head. A brim met below that covers nothing.
fn capped(skull: &Skull, hat: &PolyMesh) -> Vec<bool> {
    let mut far = vec![f32::MAX; ROUND * UP];
    for face in &hat.faces {
        for i in 1..face.len().saturating_sub(1) {
            let [a, b, c] = [face[0], face[i], face[i + 1]].map(|at| hat.positions[at as usize]);
            let long = (b - a).length().max((c - a).length()).max((c - b).length());
            let steps = ((long / (0.030 * skull.unit)).ceil() as usize).clamp(1, 24);
            for u in 0..=steps {
                for v in 0..=steps - u {
                    let at = a
                        + (b - a) * (u as f32 / steps as f32)
                        + (c - a) * (v as f32 / steps as f32);
                    let way = at - skull.middle;
                    let to = angles(way);
                    let round = ((to.x.rem_euclid(360.0) / STEP).round() as usize) % ROUND;
                    let up = (((to.y - LOWEST) / STEP).round().max(0.0) as usize).min(UP - 1);
                    let own = &mut far[round * UP + up];
                    *own = own.min(way.length());
                }
            }
        }
    }
    let mut capped = vec![false; ROUND * UP];
    for round in 0..ROUND {
        let mut on = false;
        for up in 0..UP {
            let at = round * UP + up;
            let way = dir(round as f32 * STEP, LOWEST + up as f32 * STEP);
            let skin = (skull.scalp(way, 0.0) - skull.middle).length();
            on |= far[at] - skin < CLOSE * skull.unit;
            capped[at] = on && far[at] < f32::MAX;
        }
        // Straight up all directions are one.
        capped[round * UP + UP - 1] = on;
    }
    capped
}
