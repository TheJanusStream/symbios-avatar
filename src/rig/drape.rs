//! Cloth that hangs free: skirts, the tails of coats and robes, cloaks.
//!
//! Such cloth goes with no single bone. A skirt goes where the legs push it
//! and hangs down from there, on every side from another leg. So it has joints
//! of its own: a ring of panels, each a chain of two, hung from the pelvis (a
//! cloak's from the shoulders), and [`Rig::drape`] turns them after everything
//! else is posed. It reads the pose and nothing else, no time and no frame
//! before: the same pose always hangs the same way.
//!
//! A panel's first joint stands at the height and depth of the hips' and its
//! second at the knees', so cloth in front of a leg that swings forward moves
//! exactly as that leg does and is never passed by it.
//!
//! Whoever sits, both thighs lifted, has the front of a skirt lying in the lap
//! and sits on its back: that goes along under the thighs and hangs down at the
//! knees. Whoever lies down has the side that looks up lying on the legs.
//!
//! A cloak is hung last: arms, legs and the back of a skirt under it push it back.

use glam::{Quat, Vec3};

use super::Rig;
use crate::anim::{Pose, Posed};
use crate::det::{DetMath, Rot};

/// Free cloth on a body: which joints carry it, and what pushes them.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Drape {
    /// The joint the panels hang from.
    pub from: usize,
    /// The panels.
    pub panels: Vec<Panel>,
    /// The left and the right leg: hip, knee, ankle and heel.
    pub legs: [[usize; 4]; 2],
    /// The left and the right arm, elbow, wrist and hand, where the cloth
    /// hangs behind them: a cloak's. `None` is a skirt.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub arms: Option<[[usize; 3]; 2]>,
    /// How far below the lower joints the longest hem reaches, in metres: below
    /// `0` it ends above them, as a short skirt does.
    pub below: f32,
}

/// One panel of free cloth.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Panel {
    /// The upper joint and the lower one.
    pub joints: [usize; 2],
    /// Which leg it stands in line with: `1` the left, `-1` the right, `0`
    /// neither.
    pub side: f32,
    /// Where it looks: `1` the front, `-1` the back, `0` straight out to its
    /// side.
    pub face: f32,
    /// How far behind its joints a cloak's cloth hangs at rest, and how far outside
    /// the leg a skirt's, the way it looks: at the upper joint, at the lower one, and
    /// at the hem, in metres.
    #[cfg_attr(feature = "serde-avatar", serde(default))]
    pub behind: [f32; 3],
}

/// How far off the skin cloth lies in a lap, in metres on a grown person: there may
/// be trousers under it, and the inside of its own folds.
const LAP: f32 = 0.058;

/// The larger of two angles, without a corner where they pass each other;
/// where both are equal it is exactly that.
fn above(a: f32, b: f32) -> f32 {
    /// How near each other they are where it matters, in radians.
    const NEAR: f32 = 0.12;
    let d = a - b;
    (a + b + d * d / (d * d + NEAR * NEAR).sqrt()) * 0.5
}

/// The one of two angles further to the `face` side: forward or back.
fn beyond(face: f32, a: f32, b: f32) -> f32 {
    above(a * face, b * face) * face
}

fn ramp(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far a way down is swung forward, in radians: `0` is straight down.
fn forward(way: Vec3) -> f32 {
    way.z.det_atan2(-way.y)
}

/// How far it is spread to the left.
fn aside(way: Vec3) -> f32 {
    way.normalize_or(Vec3::NEG_Y).x.clamp(-1.0, 1.0).det_asin()
}

/// The turn that swings cloth forward and spreads it to the left.
fn swung([forward, aside]: [f32; 2]) -> Quat {
    Rot::x(-forward) * Rot::z(aside)
}

/// Where the body is, seen from the joint the cloth hangs from, and where it
/// was at rest.
struct Seen<'a> {
    rig: &'a Rig,
    now: Vec<Vec3>,
    /// The way straight down, as swung forward and aside.
    down: [f32; 2],
    /// How hard the wind presses the cloth on the body, `0` to `1`.
    pressed: f32,
    /// How high the joint it hangs from stands over the ground, and which way
    /// is up.
    high: f32,
    up: Vec3,
    /// Where the back of a skirt under it hangs, at the knees and at its hem.
    skirt: Vec<Vec3>,
}

impl Seen<'_> {
    /// A joint's place against the joint the cloth hangs from.
    fn at(&self, joint: usize) -> Vec3 {
        self.now.get(joint).copied().unwrap_or_default()
    }

    fn rest(&self, from: usize, joint: usize) -> Vec3 {
        let at = |joint: usize| {
            self.rig
                .joints
                .get(joint)
                .map_or(Vec3::ZERO, |j| j.position)
        };
        at(joint) - at(from)
    }
}

impl Drape {
    /// How each panel's two joints turn, in the frame of the joint they hang
    /// from.
    fn hang(&self, seen: &Seen) -> Vec<[[f32; 2]; 2]> {
        if self.arms.is_some() {
            return self
                .panels
                .iter()
                .map(|own| self.behind(own, seen))
                .collect();
        }
        /// How much more a panel at the side goes with its own thigh than the
        /// panels before and behind it make it.
        const WITH: f32 = 0.6;
        let mut turns = vec![[[0.0; 2]; 2]; self.panels.len()];
        // The panels at the front and the back first: one at the side stands
        // between them.
        for (turn, panel) in turns.iter_mut().zip(&self.panels) {
            if panel.face != 0.0 {
                *turn = self.pushed(panel, seen);
            }
        }
        for at in 0..self.panels.len() {
            let side = self.panels[at].side;
            if self.panels[at].face != 0.0 {
                continue;
            }
            for link in 0..2 {
                let (mut sum, mut count) = ([0.0; 2], 0.0f32);
                for (turn, panel) in turns.iter().zip(&self.panels) {
                    if panel.face != 0.0 && panel.side == side {
                        sum[0] += turn[link][0];
                        sum[1] += turn[link][1];
                        count += 1.0;
                    }
                }
                turns[at][link] = sum.map(|all| all / count.max(1.0));
            }
            // It lies beside its own thigh, and goes more with that than with
            // the other leg.
            let thigh = Self::lifted(self.legs[usize::from(side < 0.0)], seen);
            let turn = &mut turns[at][0][0];
            *turn += (thigh - *turn) * WITH;
        }
        for (turn, panel) in turns.iter_mut().zip(&self.panels) {
            // On somebody who lies down, the side that looks up lies on the legs.
            let lies = ramp(0.60, 0.95, seen.up.z * panel.face);
            let pressed = seen.pressed.max(lies);
            if pressed > 0.0 {
                let over = LAP * (1.0 - seen.pressed);
                let [upper, lower] = self.clings(panel, seen, over).map(|by| by * pressed);
                // In a lap it lies on the legs already.
                let upper = upper * (1.0 - self.sat(seen));
                let (at, way) = if panel.face == 0.0 {
                    (1, panel.side)
                } else {
                    (0, panel.face)
                };
                turn[0][at] -= way * upper;
                turn[1][at] -= way * lower;
            }
        }
        turns
    }

    /// How far a thigh is lifted forward from how it stands, in radians.
    fn lifted([hip, knee, ..]: [usize; 4], seen: &Seen) -> f32 {
        forward(seen.at(knee) - seen.at(hip)) - forward(seen.rest(hip, knee))
    }

    /// Whether the body sits, `0` to `1`: both thighs are lifted.
    fn sat(&self, seen: &Seen) -> f32 {
        let [left, right] = self.legs.map(|leg| Self::lifted(leg, seen));
        ramp(0.70, 1.20, left.min(right))
    }

    /// How far each link of a skirt's panel swings in until its cloth lies on the leg
    /// in it, `over` off its skin in metres, in radians.
    fn clings(&self, panel: &Panel, seen: &Seen, over: f32) -> [f32; 2] {
        /// How thick a leg is there, off its joints: at the knee and at the hem, in
        /// metres on somebody whose shank is [`SHANK`] long.
        const LEG: [f32; 2] = [0.078, 0.066];
        const SHANK: f32 = 0.42;
        /// How much thicker it is at the hip than at the knee.
        const THIGH: f32 = 0.45;
        /// The most it swings in.
        const MOST: f32 = 0.50;
        let [_, knee, ankle, _] = self.legs[0];
        let size = seen.rest(knee, ankle).length() / SHANK;
        let long = -seen.rest(panel.joints[0], panel.joints[1]).y;
        let [_, at_knee, at_hem] = panel.behind;
        // What ends above the knee was measured there, and lies on the thigh.
        let ends = (long + self.below.min(0.0)).max(long * 0.4);
        let thick = (LEG[0] * (1.0 + THIGH * (1.0 - ends / long.max(0.05))) + over) * size;
        let upper = ((at_knee - thick) / ends.max(0.05)).clamp(0.0, MOST);
        let below = self.below.max(0.12 * size);
        let lower = ((at_hem - LEG[1] * size - upper * long) / below).clamp(0.0, MOST);
        [upper, lower]
    }

    /// A skirt's panel, pushed by whichever leg comes its way.
    fn pushed(&self, panel: &Panel, seen: &Seen) -> [[f32; 2]; 2] {
        /// How much of the way toward the other leg's place a panel in line
        /// with one leg goes, while that leg is on its own side.
        const OTHER: f32 = 0.5;
        /// How stiff the cloth is at the knee: how much of the way the upper
        /// panel goes the lower one keeps to instead of hanging down.
        const STIFF: f32 = 0.5;
        let face = panel.face;
        let rest = |from: usize, to: usize| seen.rest(from, to);
        let top = rest(self.from, panel.joints[0]);
        // Over both legs, the one in line with the panel first.
        let first = usize::from(panel.side < 0.0);
        let legs = [self.legs[first], self.legs[1 - first]];
        // The other leg counts for more as its `joint` comes over to this side.
        let both = |[own, other]: [f32; 2], joint: usize| -> f32 {
            let there = seen.at(legs[1][joint]).x * panel.side;
            let wide = rest(self.from, legs[0][joint]).x.abs();
            let share = if panel.side == 0.0 {
                1.0
            } else {
                OTHER + (1.0 - OTHER) * ramp(-wide, wide * 0.5, there)
            };
            beyond(face, own, own + (other - own) * share)
        };
        // To the sides the cloth hangs down unless a leg pushes it out.
        let spread = |hangs: f32, [own, other]: [f32; 2]| -> f32 {
            if panel.side == 0.0 {
                (own + other) * 0.5
            } else {
                beyond(panel.side, beyond(panel.side, hangs, own), other)
            }
        };
        // How far a leg reaches to this side, seen from the hip there.
        let reaches = |low: usize| -> [f32; 2] {
            let [hip, own] = [legs[0][0], legs[0][low]];
            let still = aside(rest(hip, own));
            legs.map(|leg| aside(seen.at(leg[low]) - seen.at(hip)) - still)
        };
        let mut upper = [
            both(
                legs.map(|leg| {
                    let [hip, _, _, heel] = leg;
                    let thigh = Self::lifted(leg, seen);
                    // A heel kicked up behind holds the cloth off the thigh.
                    let kicked = forward(seen.at(heel) - seen.at(hip)) - forward(rest(hip, heel));
                    beyond(face, thigh, kicked)
                }),
                1,
            ),
            if panel.side == 0.0 {
                spread(
                    0.0,
                    legs.map(|[hip, knee, ..]| {
                        aside(seen.at(knee) - seen.at(hip)) - aside(rest(hip, knee))
                    }),
                )
            } else {
                let out = spread(seen.down[1] * 0.5, reaches(1));
                // A thigh that lifts the cloth has it lying on it, and takes
                // it along to the inside too.
                let [hip, knee, ..] = legs[0];
                let (now, then) = (seen.at(knee) - seen.at(hip), rest(hip, knee));
                let lifted = ramp(0.10, 0.50, (forward(now) - forward(then)) * face);
                out + (aside(now) - aside(then) - out) * lifted
            },
        ];
        let sat = self.sat(seen);
        if sat > 0.0 {
            // In front it comes down on that; behind it is sat on.
            let [inward, _] = self.clings(panel, seen, LAP);
            let thighs = legs.map(|leg| {
                let [hip, knee, ..] = leg;
                let out = aside(seen.at(knee) - seen.at(hip)) - aside(rest(hip, knee));
                [Self::lifted(leg, seen), out]
            });
            let along: [f32; 2] = if panel.side == 0.0 {
                std::array::from_fn(|k| (thighs[0][k] + thighs[1][k]) * 0.5)
            } else {
                thighs[0]
            };
            let lies = [along[0] - face * inward, along[1]];
            for (own, lies) in upper.iter_mut().zip(lies) {
                *own += (lies - *own) * sat;
            }
        }
        let long = rest(panel.joints[0], panel.joints[1]);
        let low = top + swung(upper) * long;
        let shin = |[_, knee, ankle, _]: [usize; 4]| -> [f32; 2] {
            let (now, then) = (seen.at(ankle) - seen.at(knee), rest(knee, ankle));
            [forward(now) - forward(then), aside(now) - aside(then)]
        };
        let shins = legs.map(shin);
        // It hangs down, unless the ground is in its way: there it lies as
        // the shins do.
        let ground = seen.high + low.dot(seen.up);
        let lies = 1.0 - ramp(0.45, 0.95, ground / self.below.max(0.05));
        let stiff = STIFF * ramp(1.5, 0.5, upper[0].abs());
        let mut hangs = seen.down[0] + (upper[0] - seen.down[0]) * stiff;
        hangs += ((shins[0][0] + shins[1][0]) * 0.5 - hangs) * lies;
        let pushes = both(
            legs.map(|[_, knee, ankle, heel]| {
                let to = |joint: usize| {
                    let now = seen.at(joint) - low;
                    forward(now) - forward(rest(knee, joint))
                };
                beyond(face, to(ankle), to(heel))
            }),
            2,
        );
        let across = if panel.side == 0.0 {
            spread(0.0, shins.map(|shin| shin[1]))
        } else {
            let still = aside(rest(legs[0][1], legs[0][2]));
            spread(
                seen.down[1],
                legs.map(|leg| aside(seen.at(leg[2]) - low) - still),
            )
        };
        [upper, [beyond(face, hangs, pushes), across]]
    }

    /// A cloak's panel: behind the arms, the seat and the legs.
    fn behind(&self, panel: &Panel, seen: &Seen) -> [[f32; 2]; 2] {
        /// How thick an arm and a leg are there, in metres, and a skirt with
        /// its folds.
        const ARM: f32 = 0.050;
        const LEG: f32 = 0.070;
        const SKIRT: f32 = 0.030;
        /// How far apart a cloak's first panels hang on a grown person.
        const APART: f32 = 0.14;
        let top = seen.rest(self.from, panel.joints[0]);
        let long = seen.rest(panel.joints[0], panel.joints[1]);
        // A doll's cloak is as much smaller, and so is what pushes it.
        let size = match &self.panels[..] {
            [one, two, ..] => seen.rest(one.joints[0], two.joints[0]).x.abs() / APART,
            _ => 1.0,
        }
        .max(0.01);
        // How far something has to turn the cloth back from a joint, to stay
        // in front of it.
        let turned = |from: Vec3, long: f32, line: [f32; 2], at: Vec3, thick: f32| -> f32 {
            let to = at - from;
            let share = (-to.y / long).clamp(0.0, 1.2);
            let cloth = Vec3::new(0.0, -share * long, line[0] + (line[1] - line[0]) * share);
            // What is not below the joint, or far out to a side, is not in
            // the way.
            let below = ramp(0.05 * size, 0.18 * size, -to.y);
            let near = ramp(0.22 * size, 0.08 * size, (at.x - top.x).abs());
            (forward(to - Vec3::Z * thick * size) - forward(cloth)).min(0.0) * below * near
        };
        let line = panel.behind;
        let (mut upper, mut lower) = (seen.down[0].min(0.0), seen.down[0]);
        for joint in self.arms.iter().flatten().flatten() {
            let push = turned(top, -long.y, [line[0], line[1]], seen.at(*joint), ARM);
            upper = beyond(-1.0, upper, push);
        }
        let low = top + swung([upper, 0.0]) * long;
        // Nothing hangs through the ground: what is too long lies on it.
        let ground = (seen.high + low.dot(seen.up)) / self.below.max(0.05 * size);
        lower -= ground.clamp(0.0, 1.0).det_acos();
        for joint in self.legs.iter().flat_map(|leg| &leg[1..]) {
            let push = turned(low, self.below, [line[1], line[2]], seen.at(*joint), LEG);
            lower = beyond(-1.0, lower, push);
        }
        for arm in self.arms.iter().flatten() {
            let push = turned(low, self.below, [line[1], line[2]], seen.at(arm[2]), ARM);
            lower = beyond(-1.0, lower, push);
        }
        for &cloth in &seen.skirt {
            let push = turned(low, self.below, [line[1], line[2]], cloth, SKIRT);
            lower = beyond(-1.0, lower, push);
        }
        [[upper, seen.down[1] * 0.5], [lower, seen.down[1]]]
    }

    /// Where the back of a skirt hangs in a pose that has it hung already: at the
    /// knees and at its hem, or at the hem alone where that is above them.
    fn back(&self, posed: &Posed) -> Vec<Vec3> {
        let panels = self.panels.iter().filter(|panel| panel.face < 0.0);
        let mut all = Vec::new();
        for panel in panels {
            let [one, two] = panel.joints;
            let (Some(&at), Some(&upper), Some(&lower)) = (
                posed.positions.get(two),
                posed.rotations.get(one),
                posed.rotations.get(two),
            ) else {
                continue;
            };
            let [_, knee, hem] = panel.behind;
            if self.below > 0.0 {
                all.push(at + lower * (Vec3::NEG_Z * knee));
                all.push(at + lower * Vec3::new(0.0, -self.below, -hem));
            } else {
                all.push(at + upper * Vec3::new(0.0, -self.below, -knee));
            }
        }
        all
    }
}

impl Rig {
    /// Hangs the free cloth of what a body wears ([`Self::drapes`]) and its long
    /// hair ([`Self::tresses`]) as its pose has them, after everything else has
    /// been posed.
    ///
    /// Their joints belong to nothing else, so what stood there is
    /// replaced, and doing it twice changes nothing. A
    /// [`Driver`](crate::anim::Driver) and [`Self::stir`] do it: this is for a
    /// body posed by hand that nobody stirs.
    pub fn drape(&self, pose: &mut Pose) {
        self.drape_in(pose, 0.0, 0.0);
    }

    /// The same in the wind of a flight, which goes the way the body's bearer
    /// looks: `streams` from `0`, hanging down, to `1`, straight out behind, and
    /// waving by the clock `seconds`.
    pub(crate) fn drape_in(&self, pose: &mut Pose, streams: f32, seconds: f32) {
        /// How often cloth in the wind waves, a second, and how far, in radians.
        const WAVES: [f32; 2] = [2.3, 0.07];
        if (self.drapes.is_empty() && self.tresses.is_empty()) || !pose.fits(self) {
            return;
        }
        let mut posed = pose.forward(self);
        // What hangs under a cloak has to be hung before it.
        let cloak = self.drapes.iter().any(|drape| drape.arms.is_some());
        let mut skirt = Vec::new();
        for drape in &self.drapes {
            let (Some(&at), Some(&turned)) = (
                posed.positions.get(drape.from),
                posed.rotations.get(drape.from),
            ) else {
                continue;
            };
            let back = turned.conjugate();
            let up = back * Vec3::Y;
            let falls = if streams > 0.0 {
                let round = (seconds * WAVES[0]).rem_euclid(1.0) * std::f32::consts::TAU;
                let wave = Rot::x(WAVES[1] * streams * round.det_sin());
                wave * (back * (Vec3::NEG_Y * (1.0 - streams) + Vec3::NEG_Z * streams))
                    .normalize_or(Vec3::NEG_Y)
            } else {
                -up
            };
            let down = forward(falls);
            let seen = Seen {
                rig: self,
                now: posed.positions.iter().map(|&to| back * (to - at)).collect(),
                // Lying or swimming, down is not where cloth goes.
                down: [down * ramp(2.2, 1.2, down.abs()), aside(falls)],
                pressed: streams,
                high: at.y,
                up,
                skirt: skirt.iter().map(|&to: &Vec3| back * (to - at)).collect(),
            };
            for (turns, panel) in drape.hang(&seen).into_iter().zip(&drape.panels) {
                let [upper, lower] = turns.map(swung);
                let [one, two] = panel.joints;
                if one.max(two) < pose.rotations.len() {
                    pose.rotations[one] = upper;
                    pose.rotations[two] = upper.conjugate() * lower;
                }
            }
            if cloak && drape.arms.is_none() {
                posed = pose.forward(self);
                skirt.extend(drape.back(&posed));
            }
        }
        for tress in &self.tresses {
            tress.hang(self, &posed, pose, [streams, seconds]);
        }
    }

    /// The joints [`Self::drape`] turns, those of free cloth and of long hair.
    pub fn draped(&self) -> impl Iterator<Item = usize> + '_ {
        let cloth = self.drapes.iter().flat_map(|drape| &drape.panels);
        let hair = self.tresses.iter().flat_map(|tress| &tress.strands);
        cloth
            .flat_map(|panel| panel.joints)
            .chain(hair.flat_map(|strand| strand.joints))
    }
}
