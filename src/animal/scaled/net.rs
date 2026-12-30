//! The net a scaled animal's skin is: points, what holds them, and the triangles
//! between them with their places on the painted sheet.
//!
//! Everything is woven on the left side, `x` above nought, and mirrored at the
//! end. Both sides wear the same paint, which so has twice the texels.

use glam::{Vec2, Vec3};

use super::super::hide::Corner;
use super::super::parts::Part as Place;
use super::super::skin::Skin;
use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// What holds a point.
pub(super) type Held = [Influence; MAX_INFLUENCES];

/// What a point is a place of; what its three numbers say is said beside each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Part {
    /// The skin from the tail's tip to the nose: how far along (nought the tip,
    /// one the root of the tail, two the end of the trunk, three the back of the
    /// skull, four the nose), how far round from the back in half girths, and how
    /// far in from the skin a lid lies.
    Body,
    /// A leg: how far down (nought where it leaves the body, one the wrist or the
    /// hock, two the foot), how far round it in turns, and one for a fore leg.
    Leg,
    /// A toe: how far along it, how far round it from its top in half turns, and
    /// one for a fore one.
    Toe,
    /// A claw: how far along it.
    Claw,
    /// The inside of the mouth: how deep in.
    Mouth,
    /// A plate, a spine or a crest's sail: how far up it, across it from minus one
    /// to one, and a number of its own from nought to one.
    Shield,
    /// A tooth: how far along it.
    Tooth,
    /// A dinosaur's horn, spike or knob: how far along it, how far round it in
    /// turns, and a number of its own from nought to one.
    Horn,
    /// Its beak: how far along it, how far round from its ridge to its edge, and
    /// one for the lower half.
    Beak,
    /// Its bony frill: how far from the skull to the rim, how far round from the top
    /// to the foot behind the cheek, and one on the side that looks at the neck.
    Frill,
    /// A feather: how far along it, across it from minus one to one, and a number of
    /// its own from nought to one.
    Plume,
}

/// One point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Point {
    pub at: Vec3,
    pub hold: Held,
    pub part: Part,
    pub on: Vec3,
    /// How far along the animal and how far round it from the middle of its back,
    /// in withers' heights along the skin: what scales are laid out by.
    pub lay: Vec2,
    /// Where on the neutral animal the same place is: what a coat made for any
    /// animal is painted by, and what horns and wings find their seat by.
    pub kin: Vec3,
}

/// The net so far.
#[derive(Clone, Debug)]
pub(super) struct Net {
    pub points: Vec<Point>,
    pub corners: Vec<(u16, Vec2)>,
    pub triangles: Vec<[u32; 3]>,
    pub normals: Vec<Vec3>,
    /// What a corner on a leg's chart is a place of, where its point says another:
    /// the hole's points are the body's too, and a ring's first is its last.
    pub seen: Vec<(u32, Vec3, Vec2)>,
    /// Points whose twin on the right does not stand across from them: where it
    /// stands instead, and what holds it there.
    pub twins: Vec<(u16, Vec3, Held)>,
    /// Where on the sheet lies what stands on the skin, and a dinosaur's horns and
    /// its beak, which share that place.
    pub shields: Chart,
    pub horns: Chart,
    pub beaks: Chart,
}

impl Default for Net {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            corners: Vec::new(),
            triangles: Vec::new(),
            normals: Vec::new(),
            seen: Vec::new(),
            twins: Vec::new(),
            shields: SHIELDS,
            horns: HORNS,
            beaks: BEAKS,
        }
    }
}

/// Held by one joint.
pub(super) fn by_one(joint: usize) -> Held {
    shared(&[(joint, 1.0)])
}

/// Held by up to four joints in shares, which are made to sum to one.
pub(super) fn shared(by: &[(usize, f32)]) -> Held {
    let mut hold = Held::default();
    let mut all: Vec<(usize, f32)> = Vec::with_capacity(by.len());
    for &(joint, share) in by.iter().filter(|own| own.1 > 1e-4) {
        match all.iter_mut().find(|own| own.0 == joint) {
            Some(own) => own.1 += share,
            None => all.push((joint, share)),
        }
    }
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    all.truncate(MAX_INFLUENCES);
    let sum: f32 = all.iter().map(|own| own.1).sum();
    for (slot, (joint, share)) in hold.iter_mut().zip(all) {
        *slot = Influence {
            joint: joint as u16,
            weight: share / sum,
        };
    }
    hold
}

/// `a` and `b` mixed.
pub(super) fn mixed(a: &Held, b: &Held, share: f32) -> Held {
    let of = |hold: &Held, by: f32| hold.map(|own| (usize::from(own.joint), own.weight * by));
    shared(&[of(a, 1.0 - share), of(b, share)].concat())
}

impl Net {
    pub fn point(&mut self, point: Point) -> u16 {
        self.points.push(point);
        self.points.len() as u16 - 1
    }

    pub fn corner(&mut self, point: u16, uv: Vec2) -> u32 {
        self.corners.push((point, uv));
        self.corners.len() as u32 - 1
    }

    pub fn of(&self, corner: u32) -> u16 {
        self.corners[corner as usize].0
    }

    pub fn place(&self, corner: u32) -> Vec3 {
        self.points[usize::from(self.of(corner))].at
    }

    /// A triangle, unless two of its corners are one point.
    pub fn triangle(&mut self, t: [u32; 3]) {
        let of = t.map(|corner| self.of(corner));
        if of[0] != of[1] && of[1] != of[2] && of[2] != of[0] {
            self.triangles.push(t);
        }
    }

    /// A triangle that faces the way `out` goes.
    pub fn facing(&mut self, [a, b, c]: [u32; 3], out: Vec3) {
        let [pa, pb, pc] = [a, b, c].map(|corner| self.place(corner));
        if (pb - pa).cross(pc - pa).dot(out) < 0.0 {
            self.triangle([a, c, b]);
        } else {
            self.triangle([a, b, c]);
        }
    }

    /// Four corners the way the clock does not go, cut along the shorter way.
    pub fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        let [pa, pb, pc, pd] = [a, b, c, d].map(|corner| self.place(corner));
        if pa.distance_squared(pc) <= pb.distance_squared(pd) {
            self.triangle([a, b, c]);
            self.triangle([a, c, d]);
        } else {
            self.triangle([b, c, d]);
            self.triangle([b, d, a]);
        }
    }

    /// The quads between two rows of as many corners.
    pub fn strip(&mut self, a: &[u32], b: &[u32]) {
        for i in 1..a.len() {
            self.quad([a[i - 1], a[i], b[i], b[i - 1]]);
        }
    }

    /// Finds which way the skin faces at each point.
    pub fn shade(&mut self) {
        let mut normals = vec![Vec3::ZERO; self.points.len()];
        for t in &self.triangles {
            let t = t.map(|corner| usize::from(self.corners[corner as usize].0));
            let own = t.map(|point| self.points[point].at);
            let facing = (own[1] - own[0]).cross(own[2] - own[0]).normalize_or_zero();
            // By the angle a triangle has at a point and not by its size: rows lie
            // close at a lid and wide beside it.
            for (k, point) in t.into_iter().enumerate() {
                let (p, q, r) = (own[k], own[(k + 1) % 3], own[(k + 2) % 3]);
                let width = (q - p)
                    .normalize_or_zero()
                    .cross((r - p).normalize_or_zero())
                    .length();
                normals[point] += facing * width;
            }
        }
        self.normals = normals
            .into_iter()
            .map(|facing| facing.normalize_or(Vec3::Y))
            .collect();
    }

    /// Adds the other side, `pairs` the joint across from each.
    pub fn mirror(&mut self, pairs: &[u16]) {
        let across = |at: Vec3| Vec3::new(-at.x, at.y, at.z);
        let twins: Vec<u16> = (0..self.points.len())
            .map(|k| {
                let own = self.points[k];
                if own.at.x == 0.0 {
                    return k as u16;
                }
                self.points.push(Point {
                    at: across(own.at),
                    kin: across(own.kin),
                    hold: own.hold.map(|by| Influence {
                        joint: pairs[usize::from(by.joint)],
                        ..by
                    }),
                    ..own
                });
                self.points.len() as u16 - 1
            })
            .collect();
        for (point, at, hold) in std::mem::take(&mut self.twins) {
            let own = &mut self.points[usize::from(twins[usize::from(point)])];
            (own.at, own.hold) = (at, hold);
        }
        let count = self.corners.len();
        let same: Vec<u32> = (0..count)
            .map(|k| {
                let (point, uv) = self.corners[k];
                let twin = twins[usize::from(point)];
                if twin == point {
                    k as u32
                } else {
                    self.corner(twin, uv)
                }
            })
            .collect();
        for k in 0..self.triangles.len() {
            let [a, b, c] = self.triangles[k].map(|corner| same[corner as usize]);
            self.triangles.push([a, c, b]);
        }
    }

    /// As any animal's skin, `tall` metres to one.
    pub fn skin(&self, tall: f32) -> Skin {
        Skin {
            points: self.points.iter().map(|own| own.at * tall).collect(),
            normals: self.normals.clone(),
            at: self
                .points
                .iter()
                .map(|own| match own.part {
                    Part::Body if own.on.x < 1.0 => {
                        (Place::Tail, Vec3::new(1.0 - own.on.x, 0.0, 0.0))
                    }
                    _ => (Place::Hide, Vec3::ZERO),
                })
                .collect(),
            holds: self.points.iter().map(|own| own.hold).collect(),
            corners: self
                .corners
                .iter()
                .map(|&(point, uv)| Corner { point, uv })
                .collect(),
            triangles: self.triangles.clone(),
            coarse: self.triangles.clone(),
        }
    }
}

/// A rectangle of the sheet: its first corner and its size.
#[derive(Clone, Copy, Debug)]
pub(super) struct Chart(pub [f32; 4]);

impl Chart {
    /// The place `u` across it and `v` down it, a little in from its edge.
    pub fn at(&self, u: f32, v: f32) -> Vec2 {
        const EDGE: f32 = 0.0025;
        let [x, y, wide, high] = self.0;
        Vec2::new(
            x + EDGE + (wide - 2.0 * EDGE) * u,
            y + EDGE + (high - 2.0 * EDGE) * v,
        )
    }

    /// One of `of` parts across it.
    pub fn part(&self, k: usize, of: usize) -> Self {
        let [x, y, wide, high] = self.0;
        let own = wide / of as f32;
        Self([x + own * k as f32, y, own, high])
    }
}

/// Where on a leg's chart the foot begins, whose back would else be drawn out of
/// a line of texels.
pub(super) const ANKLE: f32 = 0.82;

/// Where the parts lie on the sheet: trunk and neck, the tail, the head, both
/// legs, the toes, the inside of the mouth, and what stands on the skin.
pub(super) const TRUNK: Chart = Chart([0.0, 0.0, 1.0, 0.36]);
pub(super) const TAIL: Chart = Chart([0.0, 0.36, 1.0, 0.20]);
pub(super) const HEAD: Chart = Chart([0.0, 0.56, 0.46, 0.44]);
pub(super) const LEGS: [Chart; 2] = [
    Chart([0.46, 0.56, 0.36, 0.155]),
    Chart([0.46, 0.715, 0.36, 0.155]),
];
pub(super) const TOES: Chart = Chart([0.46, 0.87, 0.36, 0.13]);
pub(super) const MOUTH: Chart = Chart([0.82, 0.56, 0.18, 0.10]);
pub(super) const SHIELDS: Chart = Chart([0.82, 0.66, 0.18, 0.26]);
/// What a dinosaur's plates and frill leave of it, and its horns and its beak.
pub(super) const PLATES: Chart = Chart([0.82, 0.66, 0.18, 0.19]);
pub(super) const HORNS: Chart = Chart([0.82, 0.85, 0.09, 0.07]);
pub(super) const BEAKS: Chart = Chart([0.91, 0.85, 0.09, 0.07]);
pub(super) const CLAWS: Chart = Chart([0.82, 0.92, 0.09, 0.08]);
pub(super) const TEETH: Chart = Chart([0.91, 0.92, 0.09, 0.08]);
