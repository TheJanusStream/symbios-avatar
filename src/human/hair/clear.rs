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

/// How high over the scalp hair may stand, by direction.
pub(crate) struct Clear(Option<Vec<f32>>);

impl Clear {
    /// `hat` is what else is worn on the head, and how high its band sits.
    pub fn of(skull: &Skull, pieces: &[AvatarMesh], hat: Option<(Hat, f32)>) -> Self {
        let mut room = vec![FREE; ROUND * UP];
        let near = 1.1 * skull.unit;
        let mut any = hat.is_some();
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
            return Self(None);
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
        Self(Some(room))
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
        let Some(room) = &self.0 else { return FREE };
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
        if self.0.is_none() || at.y < skull.chin {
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
        self.0.is_some() && self.room(way) < off
    }
}
