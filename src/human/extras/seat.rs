//! Where a piece sits: any place of the body, named once on the resting
//! figure and found again on every person, and on every animal
//! ([`super::beast`]).

use glam::Vec3;

use crate::human::shape::Shaped;
use crate::human::template::{Place, Template};
use crate::mesh::VertexSkin;
use crate::plan::Zone;
use crate::rig::{Influence, MAX_INFLUENCES, Rig, Role};

/// The height of the figure the places are named on, in metres.
const TALL: f32 = 1.75;

/// The chin and the crown on the reference head, in its own frame.
const HEAD: (f32, f32) = (0.1926, 0.4130);

/// A spot on somebody's skin and the way it faces.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seat {
    pub at: Vec3,
    /// Away from the body.
    pub out: Vec3,
    /// How the skin there is carried.
    pub skin: VertexSkin,
    /// How far off the skin the outermost cloth lies there; nought where it is
    /// bare.
    pub cloth: f32,
}

impl Seat {
    /// The same spot on the other side of the body.
    #[must_use]
    pub fn mirrored(&self) -> Self {
        let flip = crate::human::template::MIRROR;
        Self {
            at: self.at * flip,
            out: self.out * flip,
            skin: self.skin.map(|held| Influence {
                joint: crate::human::template::mirrored_joint(usize::from(held.joint)) as u16,
                weight: held.weight,
            }),
            cloth: self.cloth,
        }
    }
}

/// One person, as a maker sees them.
pub(crate) struct Body<'a> {
    pub shaped: &'a Shaped,
    pub template: &'static Template,
    rig: &'a mut Rig,
    /// Their height over the reference figure's.
    pub scale: f32,
    /// Their head's height, chin to crown, over the reference head's.
    pub head: f32,
    /// The colour of their skin as it is painted, in sRGB: for what should
    /// read as the wearer's own flesh.
    pub tone: Vec3,
    /// How far off each point of the skin the outermost cloth lies.
    pub clothes: Option<&'a [f32]>,
    /// Whether this piece sits on the clothes. What grows sits on the skin.
    pub worn: bool,
    /// Whether it is an animal: see [`super::beast`].
    beast: bool,
    /// Whether it is an animal stood upright, its nose up and its belly to the
    /// front, for a piece made for somebody's back.
    pub upright: bool,
}

impl<'a> Body<'a> {
    pub fn new(shaped: &'a Shaped, rig: &'a mut Rig, tone: Vec3) -> Self {
        let mut body = Self {
            shaped,
            template: Template::get(),
            rig,
            scale: 1.0,
            head: 1.0,
            tone,
            clothes: None,
            worn: false,
            beast: false,
            upright: false,
        };
        let tall = shaped.points.iter().fold(0.0f32, |tall, at| tall.max(at.y));
        body.scale = tall / TALL;
        let chin = body.on_head(Vec3::new(0.0, HEAD.0, 0.105)).at;
        body.head = (tall - chin.y).max(0.02) / (HEAD.1 - HEAD.0);
        body
    }

    /// An animal as the makers see a person: `template` has the places of its
    /// skin, `scale` and `head` are what a maker takes for its size and its
    /// head's.
    pub fn beast(
        shaped: &'a Shaped,
        template: &'static Template,
        rig: &'a mut Rig,
        [scale, head]: [f32; 2],
        tone: Vec3,
        upright: bool,
    ) -> Self {
        Self {
            shaped,
            template,
            rig,
            scale,
            head,
            tone,
            clothes: None,
            worn: false,
            beast: true,
            upright,
        }
    }

    /// A joint's place at rest.
    #[must_use]
    pub fn joint(&self, joint: usize) -> Vec3 {
        let at = self.rig.joints[joint].position;
        if self.upright {
            super::beast::raised(at)
        } else {
            at
        }
    }

    /// Hangs a new joint on the rig, and says which it is.
    ///
    /// It is no part of the limb it hangs on, or a leg would be taken to end
    /// in the wing on its ankle and be planted on that.
    pub fn attach(&mut self, parent: usize, at: Vec3, role: Role) -> Option<usize> {
        let at = if self.upright {
            super::beast::laid(at)
        } else {
            at
        };
        let parent = if self.beast {
            super::beast::carrier(parent)
        } else {
            parent
        };
        let joint = self.rig.attach(parent, at, role)?;
        let zone = &mut self.rig.joints[joint].zone;
        if matches!(
            zone,
            Zone::UpperLimb(_) | Zone::LowerLimb(_) | Zone::Extremity(_)
        ) {
            *zone = Zone::Chest;
        }
        Some(joint)
    }

    /// The spot of the head nearest a place on the reference head: the eyes
    /// lie at `y` .303, the chin at .193, the crown at .413, the face toward
    /// `+z`, the nose's tip at `z` .141, the ears at `x` .072.
    #[must_use]
    pub fn on_head(&self, place: Vec3) -> Seat {
        self.seat(place, true)
    }

    /// The spot of the body nearest a place on the reference body, 1.75 m
    /// tall with its soles at zero, its arms held out and down and its left
    /// toward `+x`.
    #[must_use]
    pub fn on_body(&self, place: Vec3) -> Seat {
        self.seat(place, false)
    }

    /// The spot of the back on the midline at a height of the reference body.
    #[must_use]
    pub fn on_spine(&self, up: f32) -> Seat {
        /// How far behind the middle the back lies there, from the neck down:
        /// a place far off a hollow would find the edges of it.
        const BACK: [(f32, f32); 9] = [
            (1.50, -0.050),
            (1.45, -0.068),
            (1.35, -0.083),
            (1.25, -0.077),
            (1.18, -0.062),
            (1.10, -0.046),
            (1.05, -0.060),
            (1.00, -0.078),
            (0.92, -0.106),
        ];
        let at = BACK
            .iter()
            .position(|&(high, _)| high <= up)
            .unwrap_or(BACK.len() - 1)
            .max(1);
        let ((a, behind), (b, below)) = (BACK[at - 1], BACK[at]);
        let share = ((a - up) / (a - b)).clamp(0.0, 1.0);
        self.on_body(Vec3::new(0.0, up, behind + (below - behind) * share))
    }

    /// How far off the skin the cloth lies at one of its points.
    #[must_use]
    pub fn cloth(&self, point: usize) -> f32 {
        self.clothes
            .and_then(|over| over.get(point).copied())
            .unwrap_or(0.0)
    }

    /// How far off the skin this piece sits at one of its points.
    fn lift(&self, point: usize) -> f32 {
        if self.worn { self.cloth(point) } else { 0.0 }
    }

    /// The points of the skin that some joints carry between them, or of the
    /// cloth over it.
    #[must_use]
    pub fn held(&self, joints: &[usize]) -> Vec<Vec3> {
        let share = |skin: &VertexSkin| -> f32 {
            let of = |held: &&Influence| joints.contains(&usize::from(held.joint));
            skin.iter().filter(of).map(|held| held.weight).sum()
        };
        (0..self.shaped.points.len())
            .filter(|&at| share(&self.template.skin[at]) > 0.5)
            .map(|at| self.shaped.points[at] + self.shaped.normals[at] * self.lift(at))
            .collect()
    }

    /// How far off the skin the cloth lies at most on what some joints carry,
    /// but for the odd fold.
    #[must_use]
    pub fn thickest(&self, joints: &[usize]) -> f32 {
        let held = |at: usize| {
            let main = self.template.skin[at]
                .iter()
                .max_by(|a, b| a.weight.total_cmp(&b.weight));
            main.is_some_and(|held| joints.contains(&usize::from(held.joint)))
        };
        let mut all: Vec<f32> = (0..self.shaped.points.len())
            .filter(|&at| held(at))
            .map(|at| self.lift(at))
            .collect();
        all.sort_by(f32::total_cmp);
        all.get(all.len() * 9 / 10).copied().unwrap_or(0.0)
    }

    fn seat(&self, place: Vec3, head: bool) -> Seat {
        let places = &self.template.places;
        let near = |of: &Place| of.head == head && !of.inside;
        let nearest = places
            .iter()
            .enumerate()
            .filter(|(_, of)| near(of))
            .min_by(|(_, a), (_, b)| {
                a.at.distance_squared(place)
                    .total_cmp(&b.at.distance_squared(place))
            })
            .map_or(0, |(at, _)| at);
        let mut best = (f32::MAX, [nearest; 3], [1.0, 0.0, 0.0]);
        for triangle in &self.template.triangles {
            let points =
                triangle.map(|corner| self.template.corners[corner as usize].point as usize);
            if !points.contains(&nearest) || !points.iter().all(|&at| near(&places[at])) {
                continue;
            }
            let shares = closest(place, points.map(|at| places[at].at));
            let at = blend(points.map(|at| places[at].at), shares);
            let apart = at.distance_squared(place);
            if apart < best.0 {
                best = (apart, points, shares);
            }
        }
        let (_, points, shares) = best;
        self.blended(points, shares)
    }

    /// The spot a share of the way between three points of the figure.
    #[must_use]
    pub fn blended(&self, points: [usize; 3], shares: [f32; 3]) -> Seat {
        let out = blend(points.map(|at| self.shaped.normals[at]), shares).normalize_or(Vec3::Y);
        let cloth: f32 = (0..3).map(|at| self.cloth(points[at]) * shares[at]).sum();
        let lift = if self.worn { cloth } else { 0.0 };
        Seat {
            at: blend(points.map(|at| self.shaped.points[at]), shares) + out * lift,
            out,
            skin: mixed(points.map(|at| self.template.skin[at]), shares),
            cloth,
        }
    }
}

fn blend(of: [Vec3; 3], shares: [f32; 3]) -> Vec3 {
    of[0] * shares[0] + of[1] * shares[1] + of[2] * shares[2]
}

/// The shares of a triangle's corners at its nearest point to `at`.
#[must_use]
pub(crate) fn closest(at: Vec3, [a, b, c]: [Vec3; 3]) -> [f32; 3] {
    let (ab, ac, ap) = (b - a, c - a, at - a);
    let (d00, d01, d11) = (ab.dot(ab), ab.dot(ac), ac.dot(ac));
    let (d20, d21) = (ap.dot(ab), ap.dot(ac));
    let across = d00 * d11 - d01 * d01;
    if across.abs() < f32::EPSILON * d00.max(d11) {
        return [1.0, 0.0, 0.0];
    }
    let v = (d11 * d20 - d01 * d21) / across;
    let w = (d00 * d21 - d01 * d20) / across;
    // Outside, the nearest corner's own neighbourhood is near enough: the
    // triangles round one point cover every side of it.
    let shares = [1.0 - v - w, v, w].map(|share| share.max(0.0));
    let sum: f32 = shares.iter().sum();
    shares.map(|share| share / sum)
}

/// The skins of three corners as one, by their shares: the strongest holds,
/// adding up to one.
fn mixed(skins: [VertexSkin; 3], shares: [f32; 3]) -> VertexSkin {
    let mut held: Vec<Influence> = Vec::with_capacity(3 * MAX_INFLUENCES);
    for (skin, share) in skins.iter().zip(shares) {
        for influence in skin {
            let weight = influence.weight * share;
            match held.iter_mut().find(|known| known.joint == influence.joint) {
                Some(known) => known.weight += weight,
                None => held.push(Influence {
                    weight,
                    ..*influence
                }),
            }
        }
    }
    held.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    held.truncate(MAX_INFLUENCES);
    let sum: f32 = held.iter().map(|influence| influence.weight).sum();
    std::array::from_fn(|at| {
        held.get(at).map_or(
            Influence {
                joint: held[0].joint,
                weight: 0.0,
            },
            |influence| Influence {
                joint: influence.joint,
                weight: influence.weight / sum.max(f32::EPSILON),
            },
        )
    })
}

/// A sleeve that fits a limb: how far its skin stands from the bone at any
/// place along it and any angle round it.
pub(crate) struct Sleeve {
    from: Vec3,
    axis: Vec3,
    long: f32,
    /// The way `0` round it faces, and a quarter round from there.
    front: Vec3,
    side: Vec3,
    reach: Vec<[f32; Self::SIDES]>,
}

impl Sleeve {
    /// How many ways round it is measured.
    pub const SIDES: usize = 12;
    const ROWS: usize = 7;

    /// Fits `skin` between two places on a bone. `grain` is how far apart its
    /// points lie at most: a slice thinner than that would miss them.
    pub fn fit(skin: &[Vec3], from: Vec3, to: Vec3, front: Vec3, grain: f32) -> Self {
        let long = from.distance(to);
        let axis = (to - from).normalize_or(Vec3::NEG_Y);
        let front = (front - axis * front.dot(axis)).normalize_or(axis.any_orthonormal_vector());
        let side = axis.cross(front);
        let gap = long / (Self::ROWS - 1) as f32;
        let reach = (0..Self::ROWS)
            .map(|row| {
                let middle = gap * row as f32;
                std::array::from_fn(|step| {
                    let out = Self::way(front, side, step as f32 / Self::SIDES as f32);
                    // Never nothing: a gap in the skin's points must not pull
                    // a sleeve in to the bone.
                    let near = |at: &&Vec3| {
                        ((**at - from).dot(axis) - middle).abs() < (gap * 0.75).max(grain)
                    };
                    skin.iter()
                        .filter(near)
                        .map(|at| (*at - from).dot(out))
                        .fold(0.05 * long, f32::max)
                })
            })
            .collect();
        Self {
            from,
            axis,
            long,
            front,
            side,
            reach,
        }
    }

    fn way(front: Vec3, side: Vec3, round: f32) -> Vec3 {
        use crate::det::DetMath;
        let turn = round * std::f32::consts::TAU;
        front * turn.det_cos() + side * turn.det_sin()
    }

    /// Straight out of the bone at an angle, `0` to `1` round.
    pub fn out(&self, round: f32) -> Vec3 {
        Self::way(self.front, self.side, round)
    }

    /// The place `along` it and `round` it, `lift` off the skin.
    pub fn at(&self, along: f32, round: f32, lift: f32) -> Vec3 {
        let row = along.clamp(0.0, 1.0) * (Self::ROWS - 1) as f32;
        let step = round.rem_euclid(1.0) * Self::SIDES as f32;
        let (r, s) = (
            (row as usize).min(Self::ROWS - 2),
            step as usize % Self::SIDES,
        );
        let next = (s + 1) % Self::SIDES;
        let (dr, ds) = (row - r as f32, step - step.floor());
        let of = |r: usize| self.reach[r][s] + (self.reach[r][next] - self.reach[r][s]) * ds;
        let reach = of(r) + (of(r + 1) - of(r)) * dr;
        self.from + self.axis * along * self.long + self.out(round) * (reach + lift)
    }
}
