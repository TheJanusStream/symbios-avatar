//! What stands off a bird beside its wings and its tail: crests, sickles, trains
//! and streamers of feathers, a comb and wattles of flesh.
//!
//! A group of feathers ([`Spray`]) is said by its first feather and its last, and
//! those between them are mixed. So a cockatoo's crest, the two plumes of a heron
//! and a peacock's train are three lines of numbers and no code of their own.

use glam::{Quat, Vec3};

use super::super::pinion::{Card, Kind, mix, vane};
use super::body::{Holds, along_of};
use super::net::{self, Net, Part, Point, by_one, shared};
use super::page::Page;
use super::shape::{Shape, tilted};
use crate::det::{self, DetMath, Rot};
use crate::plan::Zone;
use crate::rig::{Moving, Rig, Role};
use crate::wing::Drive;

/// How one feather of a group stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    /// Where it is rooted on the skin: how far along, nought the rump, one the end
    /// of the trunk, two the back of the skull, three the beak; and how far round
    /// from the back, in degrees.
    pub at: [f32; 2],
    /// How far up from straight back it stands, in degrees, a quarter turn being
    /// straight out of the crown; and how far it leans out to the side.
    pub way: [f32; 2],
    /// How long it is, in trunk lengths.
    pub long: f32,
    /// How far it bends up over its length, in degrees; below nought it droops.
    pub bows: f32,
}

/// A group of feathers, as many on either side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spray {
    /// How many a side has.
    pub many: usize,
    /// The first of them.
    pub first: Stand,
    /// The last of them.
    pub last: Stand,
    /// Half its width, in trunk lengths.
    pub wide: f32,
    /// How much of it from the root on is a bare shaft.
    pub bare: f32,
    /// How pointed it ends.
    pub sharp: f32,
    /// How far it is turned on its edge, in degrees: nought lies flat.
    pub edge: f32,
    /// How many joints run down the whole group; with none each feather has its
    /// own at its root.
    pub chain: usize,
    /// How the first and the last stand when the bird shows them.
    pub shown: Option<[[f32; 2]; 2]>,
    /// How far it sways of itself, in radians.
    pub sways: f32,
    /// Which of the `wing::PLUMES` painted feathers the even ones and the
    /// odd ones wear.
    pub paint: [usize; 2],
}

/// A comb over the head, and wattles under the beak.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Comb {
    /// Where it begins, as [`Stand::at`] counts.
    pub from: f32,
    /// Where it leaves the skin before.
    pub to: f32,
    /// How far it runs on over the beak, in shares of the head.
    pub over: f32,
    /// How high it is, in shares of the head.
    pub high: f32,
    /// How many points it has.
    pub points: f32,
    /// How long the wattles hang, and how wide they are, in shares of the head.
    pub wattles: [f32; 2],
}

/// A feather's line: where it is rooted, its way there, and how it runs.
struct Line {
    root: Vec3,
    /// Back, up and out at its root.
    frame: [Vec3; 3],
    way: [f32; 2],
    long: f32,
    bows: f32,
}

/// How far off the ground a long feather lies on it.
const LIES: f32 = 0.012;

impl Line {
    fn of(shape: &Shape, stand: &Stand) -> Self {
        let [way, round] = stand.at;
        let s = along_of(shape.marks(), way);
        let round = round.to_radians();
        let own = shape.section(s);
        let (along, up) = if way >= 2.0 {
            (shape.head.along, shape.head.up)
        } else {
            (own.along, own.up)
        };
        let mut root = shape.at(s, round);
        root = root.lerp(own.middle, 0.10);
        root.x = root.x.max(0.0);
        Self {
            root,
            frame: [-along, up, Vec3::X],
            way: stand.way,
            long: stand.long,
            bows: stand.bows,
        }
    }

    fn heads(&self, rises: f32) -> Vec3 {
        let [back, up, out] = self.frame;
        let (sin, cos) = det::sin_cos(rises.to_radians());
        let (aside, level) = det::sin_cos(self.way[1].to_radians());
        (back * cos + up * sin) * level + out * aside
    }

    /// Its places and its way at each, at the shares `at` of its length.
    fn run(&self, at: &[f32], over: f32) -> Vec<(Vec3, Vec3)> {
        const FINE: usize = 24;
        let mut places = Vec::with_capacity(FINE + 1);
        let mut on = self.root;
        for k in 0..=FINE {
            let t = k as f32 / FINE as f32;
            let mut way = self.heads(self.way[0] + self.bows * t);
            // What would run into the ground lies on it.
            let least = LIES + over;
            if on.y < least + 0.10 && way.y < 0.0 {
                way.y *= ((on.y - least) / 0.10).clamp(0.0, 1.0);
                way = way.normalize_or(-Vec3::Z);
            }
            places.push((on, way));
            on += way * (self.long / FINE as f32);
        }
        at.iter()
            .map(|&t| {
                let on = t.clamp(0.0, 1.0) * FINE as f32;
                let k = (on as usize).min(FINE - 1);
                let share = on - k as f32;
                let ((a, way), (b, next)) = (places[k], places[k + 1]);
                (a.lerp(b, share), way.lerp(next, share).normalize_or(way))
            })
            .collect()
    }
}

/// One group laid out: its feathers and what holds them.
pub(super) struct Laid {
    cards: Vec<Card>,
    lines: Vec<Line>,
    shown: Vec<Option<[f32; 2]>>,
    spray: Spray,
}

/// Lays out what stands off a bird, a crest so many times as long and what grows on
/// the body so many.
pub(super) fn laid(shape: &Shape, sprays: &[Spray], [crest, train]: [f32; 2]) -> Vec<Laid> {
    sprays
        .iter()
        .map(|spray| {
            let mut own = *spray;
            // From half way up the neck on it is the head's.
            let by = if own.first.at[0] > 1.5 { crest } else { train };
            for stand in [&mut own.first, &mut own.last] {
                stand.long *= by;
            }
            own.wide *= by.sqrt();
            lay(shape, &own)
        })
        .collect()
}

fn lay(shape: &Shape, spray: &Spray) -> Laid {
    let mut own = Laid {
        cards: Vec::with_capacity(spray.many),
        lines: Vec::with_capacity(spray.many),
        shown: Vec::with_capacity(spray.many),
        spray: *spray,
    };
    let longest = spray.first.long.max(spray.last.long);
    let steps: &[f32] = if longest > 0.7 {
        &[0.0, 0.1, 0.22, 0.36, 0.5, 0.64, 0.76, 0.86, 0.94, 0.98, 1.0]
    } else {
        &[0.0, 0.2, 0.42, 0.64, 0.82, 0.94, 1.0]
    };
    for k in 0..spray.many {
        let share = k as f32 / (spray.many.max(2) - 1) as f32;
        let two = |of: fn(&Stand) -> f32| mix(of(&spray.first), of(&spray.last), share);
        let stand = Stand {
            at: [two(|own| own.at[0]), two(|own| own.at[1])],
            way: [two(|own| own.way[0]), two(|own| own.way[1])],
            long: two(|own| own.long),
            bows: two(|own| own.bows),
        };
        let line = Line::of(shape, &stand);
        let over = 0.003 * k as f32;
        let turn = spray.edge.to_radians();
        let (sin, cos) = det::sin_cos(turn);
        let run = line.run(steps, over);
        let mut out = Vec3::Y;
        let rows = steps
            .iter()
            .zip(&run)
            .map(|(&t, &(at, way))| {
                let side = Vec3::X - way * way.x;
                let side = side.normalize_or(Vec3::X);
                let up = way.cross(side);
                let up = if up.dot(line.frame[1]) < 0.0 { -up } else { up };
                let across = side * cos + up * sin;
                let left = ((t - spray.bare) / (1.0 - spray.bare)).max(0.0);
                let full = spray.wide * vane(left, spray.sharp, 0.0);
                let grown = (left / 0.12).min(1.0);
                let wide = mix(0.10 * spray.wide, full, grown);
                out = up * cos - side * sin;
                let place = |by: f32| {
                    let mut own = at + across * by + Vec3::Y * over;
                    // Neither half passes through the other side's.
                    own.x = own.x.max(0.0006);
                    own.y = own.y.max(LIES * 0.6 + over);
                    own
                };
                (t, [place(wide), place(0.0), place(-wide)])
            })
            .collect();
        own.cards.push(Card {
            kind: Kind::Plume,
            index: spray.paint[k % 2].min(super::wing::PLUMES - 1),
            rows,
            out,
            quill: None,
            both: true,
        });
        own.lines.push(line);
        own.shown.push(
            spray.shown.map(|[first, last]| {
                [mix(first[0], last[0], share), mix(first[1], last[1], share)]
            }),
        );
    }
    own
}

impl Laid {
    /// Hangs its joints on the rig, and tells it how they sway and what they do
    /// when they are shown. Gives the left side's.
    pub fn hang(
        &self,
        rig: &mut Rig,
        holds: &Holds,
        shape: &Shape,
        long: f32,
        pairs: &mut Vec<u16>,
        shown: &mut Vec<Drive>,
    ) -> Option<Vec<usize>> {
        let s = along_of(shape.marks(), self.spray.first.at[0]);
        // What grows over the rump goes with the tail.
        let above = if self.spray.first.at[0] < 0.4 {
            *rig.in_zone(Zone::Tail).first()?
        } else {
            usize::from(holds.at(s)[0].joint)
        };
        let mut left = Vec::new();
        let two = |rig: &mut Rig, above: [usize; 2], at: Vec3, pairs: &mut Vec<u16>| {
            let own = rig.attach(above[0], at, Role::Digit)?;
            let twin = rig.attach(above[1], Vec3::new(-at.x, at.y, at.z), Role::Digit)?;
            pairs.extend([twin as u16, own as u16]);
            // What grows on the neck is none of it: the motions bend a neck by its
            // joints, and count them.
            for joint in [own, twin] {
                if rig.joints[joint].zone == Zone::Neck {
                    rig.joints[joint].zone = Zone::Chest;
                }
            }
            Some([own, twin])
        };
        if self.spray.chain > 0 {
            let line = &self.lines[self.lines.len() / 2];
            let at: Vec<f32> = (0..self.spray.chain)
                .map(|k| k as f32 / self.spray.chain as f32)
                .collect();
            let mut last = [above; 2];
            for (k, (at, _)) in line.run(&at, 0.0).into_iter().enumerate() {
                last = two(rig, last, at * long, pairs)?;
                left.push(last[0]);
                self.sways(rig, last, line, k as f32 * 0.11, 0.6 + 0.4 * k as f32);
            }
        } else {
            for ((k, line), show) in self.lines.iter().enumerate().zip(&self.shown) {
                let own = two(rig, [above; 2], line.root * long, pairs)?;
                left.push(own[0]);
                self.sways(rig, own, line, k as f32 * 0.07, 1.0);
                let Some(show) = show else { continue };
                let other = Line {
                    way: *show,
                    root: line.root,
                    ..*line
                };
                // As a whole: from where it points to where it is to point, its
                // flat side turned to the front.
                let turn = arc(line, &other);
                for (side, joint) in own.into_iter().enumerate() {
                    let spread = if side == 0 {
                        turn
                    } else {
                        Quat::from_xyzw(turn.x, -turn.y, -turn.z, turn.w)
                    };
                    shown.push(Drive {
                        joint,
                        spread,
                        anchor: None,
                        from: 0.0,
                        to: 1.0,
                    });
                }
            }
        }
        Some(left)
    }

    fn sways(&self, rig: &mut Rig, own: [usize; 2], line: &Line, late: f32, much: f32) {
        if self.spray.sways <= 0.0 {
            return;
        }
        for (side, joint) in own.into_iter().enumerate() {
            let phase = 0.13 * side as f32 - late;
            let swing = self.spray.sways * much;
            rig.moving.push(Moving::swinging(
                joint,
                line.frame[1],
                0.23,
                swing,
                phase.rem_euclid(1.0),
            ));
            rig.moving.push(Moving::swinging(
                joint,
                Vec3::X,
                0.31,
                swing * 0.6,
                (phase + 0.3).rem_euclid(1.0),
            ));
        }
    }

    pub fn weave(&self, net: &mut Net, joints: &[usize]) {
        for (k, card) in self.cards.iter().enumerate() {
            let chain = self.spray.chain;
            super::wing::put(net, card, |t| {
                if chain == 0 {
                    return by_one(joints[k]);
                }
                let on = (t * chain as f32 - 0.5).clamp(0.0, chain as f32 - 1.0);
                let first = on as usize;
                let share = on - first as f32;
                let next = (first + 1).min(chain - 1);
                shared(&[(joints[first], 1.0 - share), (joints[next], share)])
            });
        }
    }
}

/// The turn that takes a feather from one stand to another. First it is laid
/// aside in its own plane, then the plane is raised: so a train opens to a wheel
/// whose feathers all show the same side.
fn arc(from: &Line, to: &Line) -> Quat {
    let [back, up, out] = from.frame;
    let raise = |by: f32| Rot::axis_angle(out, by.to_radians());
    let aside = |by: f32| Rot::axis_angle(up, by.to_radians());
    // Turned about the way out, back goes up or down by the hand of the frame.
    let hand = if back.cross(up).dot(out) > 0.0 {
        1.0
    } else {
        -1.0
    };
    let turn = |[rises, leans]: [f32; 2]| raise(hand * rises) * aside(-hand * leans);
    (turn(to.way) * turn(from.way).inverse()).normalize()
}

/// Puts a comb and wattles on.
pub(super) fn weave_comb(net: &mut Net, comb: &Comb, page: &Page, shape: &Shape, head: usize) {
    if comb.high > 0.0 {
        crown(net, comb, shape, head);
    }
    if comb.wattles[0] > 0.0 {
        wattle(net, comb, page, shape, head);
    }
}

fn crown(net: &mut Net, comb: &Comb, shape: &Shape, head: usize) {
    const UP: usize = 4;
    let along = (comb.points * 5.0) as usize;
    let marks = shape.marks();
    let long = shape.head.long;
    let mut before: Vec<u32> = Vec::new();
    for i in 0..=along {
        let t = i as f32 / along as f32;
        // Its last piece runs on over the beak.
        let reach = comb.to - comb.from + comb.over;
        let on = t * reach;
        let way = (comb.from + on).min(comb.to);
        let own = shape.at(along_of(marks, way), 0.0);
        let base = own + shape.head.along * (on + comb.from - way) * long;
        let whole = (std::f32::consts::PI * (0.06 + 0.94 * t).min(1.0)).det_sin();
        let point = (std::f32::consts::PI * t * comb.points).det_sin().abs();
        let high = comb.high * long * whole.max(0.0).det_powf(0.6) * (0.50 + 0.50 * point);
        // It stands up behind and leans on forward before.
        let lean = shape.head.up - shape.head.along * (0.75 - 0.9 * t);
        let lean = lean.normalize_or(Vec3::Y);
        let next: Vec<u32> = (0..=UP)
            .map(|k| {
                let v = k as f32 / UP as f32;
                let thick = long * 0.055 * (1.0 - v * v).max(0.0).sqrt() * whole.max(0.2);
                let mut at = base + lean * (high * v - 0.05 * long);
                at.x = if k == UP { 0.0 } else { thick };
                let point = net.point(Point {
                    at,
                    hold: by_one(head),
                    part: Part::Flesh,
                    on: Vec3::new(t, v, 0.0),
                    lie: lean,
                });
                net.corner(point, net::FLESH.at(t * 0.7, v))
            })
            .collect();
        if !before.is_empty() {
            net.strip(&before, &next);
        }
        before = next;
    }
}

fn wattle(net: &mut Net, comb: &Comb, page: &Page, shape: &Shape, head: usize) {
    const ROWS: usize = 6;
    const ROUND: usize = 8;
    let [hangs, wide] = comb.wattles.map(|own| own * shape.head.long);
    let marks = shape.marks();
    let root = shape.at(along_of(marks, 2.86), 2.55);
    let [along, up] = tilted(-page.head[2] * 0.3);
    let mut before: Vec<u32> = Vec::new();
    for i in 0..=ROWS {
        let v = i as f32 / ROWS as f32;
        let full = (std::f32::consts::PI * (0.12 + 0.88 * v.det_powf(1.35)))
            .det_sin()
            .max(0.0);
        let half = wide * full.det_powf(0.6);
        let middle = root - up * (hangs * v - 0.06 * shape.head.long) + along * hangs * 0.10 * v;
        let next: Vec<u32> = (0..=ROUND)
            .map(|k| {
                let share = k as f32 / ROUND as f32;
                let (sin, cos) = det::sin_cos(std::f32::consts::TAU * share);
                let mut at = middle + along * half * cos + Vec3::X * half * 0.26 * sin;
                at.x = at.x.max(0.001);
                let point = net.point(Point {
                    at,
                    hold: by_one(head),
                    part: Part::Flesh,
                    on: Vec3::new(share, v, 1.0),
                    lie: -up,
                });
                net.corner(point, net::FLESH.at(0.75 + 0.25 * share, v))
            })
            .collect();
        if !before.is_empty() {
            net.strip(&next, &before);
        }
        before = next;
    }
}
