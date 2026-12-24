//! The measured figure a person is built from, read out of `assets/human.bin`.
//!
//! One mean figure and a list of **directions**: how far every point and every
//! joint moves for one step of one slider. A person is the mean plus a weighted
//! sum of them, so building a body is one pass over the points per slider that
//! is not at rest, and nothing is searched, carved or bound afterwards.
//!
//! The file holds the left half. The right half is its mirror image, made here,
//! so the two sides of a body cannot disagree and the file is half as long.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};

use super::JAW;
use crate::plan::ramp;
use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// How many joints a person's rig has, the fingers' and the eyes' included.
pub(crate) const JOINTS: usize = 85;

/// The first of the forty finger joints: the plan's own come before it.
pub(crate) const FIRST_DIGIT: usize = 37;

/// The first of the six lid and globe joints.
pub(crate) const FIRST_LID: usize = 77;

/// The first of the two joints that carry the mouth's corners with the jaw.
pub(crate) const FIRST_JAW_CORNER: usize = 83;

/// The pairs of joints that are each other's mirror image, besides the fingers.
const PAIRS: [(usize, usize); 18] = [
    (2, 3),
    (5, 6),
    (8, 9),
    (11, 12),
    (13, 14),
    (16, 17),
    (18, 20),
    (19, 21),
    (24, 25),
    (26, 27),
    (28, 29),
    (30, 31),
    (33, 34),
    (35, 36),
    (77, 79),
    (78, 80),
    (81, 82),
    (83, 84),
];

/// Reflects a point, or a move, across the body's midline.
pub(crate) const MIRROR: Vec3 = Vec3::new(-1.0, 1.0, 1.0);

/// A corner of the drawn surface: a point, and where it lies in the atlas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Corner {
    pub point: u16,
    pub uv: Vec2,
    pub island: u8,
}

/// What one step of one slider does to the figure.
#[derive(Clone, Debug)]
pub(crate) struct Direction {
    pub name: String,
    /// The left half's moves, in units of `step`. A face's direction lists the
    /// head's points alone, which come first.
    pub moves: Vec<[i8; 3]>,
    pub step: f32,
    pub joints: [Vec3; JOINTS],
    /// What it adds to the radius of an eye's globe.
    pub globe: f32,
}

/// Where a point lies for whoever paints it: one place on one resting figure,
/// the same for every person, so a cheek is painted as a cheek on any face.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Place {
    pub at: Vec3,
    /// Of the head, rather than of the body below it.
    pub head: bool,
    pub ear: f32,
    pub lip: f32,
    /// Inside the mouth.
    pub inside: bool,
}

/// One row of teeth, and for its front ones the skin that covers them.
#[derive(Debug, Default)]
pub(crate) struct Teeth {
    pub points: Vec<u16>,
    pub covers: Vec<Cover>,
}

/// The skin straight in front of a tooth's point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cover {
    pub tooth: u16,
    pub skin: [u16; 3],
    pub shares: [f32; 3],
    /// How much room there is between the two on the mean figure.
    pub room: f32,
}

/// Where the lips meet, and all that goes along when they are brought together.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lips {
    /// A point of the upper lip's edge, the one of the lower lip's under it,
    /// and how far the lower one reaches over it, in metres.
    pub met: Vec<(u16, u16, f32)>,
    /// The points round the mouth, each with its share: above zero they come
    /// up, below it down.
    pub round: Vec<(u16, f32)>,
}

impl Lips {
    /// How high the line between them lies, in the head's own frame.
    const LINE: f32 = 0.2306;

    fn of(points: &[Vec3], skin: &[[Influence; MAX_INFLUENCES]], places: &[Place]) -> Self {
        let lower = |point: usize| {
            let jaw = |influence: &&Influence| {
                let joint = usize::from(influence.joint);
                joint == JAW || joint >= FIRST_JAW_CORNER
            };
            skin[point]
                .iter()
                .filter(jaw)
                .map(|own| own.weight)
                .sum::<f32>()
                > 0.5
        };
        let edge = |place: &Place| {
            place.head
                && !place.inside
                && place.lip > 0.5
                && place.at.x.abs() < 0.0225
                && (place.at.y - Self::LINE).abs() < 0.0027
        };
        let edges: Vec<usize> = (0..places.len()).filter(|&at| edge(&places[at])).collect();
        let mut lips = Self::default();
        for &up in edges.iter().filter(|&&point| !lower(point)) {
            let apart = |&low: &usize| (points[low] - points[up]).with_y(0.0).length();
            let under = edges.iter().copied().filter(|&point| lower(point));
            if let Some(low) = under.min_by(|a, b| apart(a).total_cmp(&apart(b))) {
                lips.met
                    .push((up as u16, low as u16, points[low].y - points[up].y));
            }
        }
        for (at, place) in places.iter().enumerate() {
            if !place.head || place.inside || place.at.z < 0.085 {
                continue;
            }
            let share = (1.0 - ramp(0.0025, 0.0120, (place.at.y - Self::LINE).abs()))
                * (1.0 - ramp(0.0225, 0.0340, place.at.x.abs()));
            if share > 0.0 {
                lips.round
                    .push((at as u16, if lower(at) { share } else { -share }));
            }
        }
        lips
    }
}

/// The figure, whole.
#[derive(Debug)]
pub(crate) struct Template {
    /// Points of the left half and the midline; the rest are mirror images.
    pub half: usize,
    /// For every mirrored point, the one it is the image of.
    pub image_of: Vec<u16>,
    pub points: Vec<Vec3>,
    pub skin: Vec<[Influence; MAX_INFLUENCES]>,
    /// What the fine scan's surface turns by against this one's, as an axis
    /// times an angle: shading a thousand triangles cannot carry in shape.
    pub turn: Vec<Vec3>,
    pub places: Vec<Place>,
    pub corners: Vec<Corner>,
    pub triangles: Vec<[u32; 3]>,
    pub joints: [Vec3; JOINTS],
    pub directions: Vec<Direction>,
    pub islands: Vec<String>,
    /// Named places on the surface, by point.
    #[cfg(test)]
    pub marks: Vec<(String, u16)>,
    /// What sits in the mouth and must stay behind the lips and the chin.
    pub teeth: [Teeth; 2],
    pub lips: Lips,
    /// The radius of an eye's globe.
    pub globe: f32,
    /// How far the upper and the lower lid turn to shut, in radians.
    pub swing: [f32; 2],
}

/// The joint on the other side of the body.
#[must_use]
pub(crate) fn mirrored_joint(joint: usize) -> usize {
    if (FIRST_DIGIT..FIRST_LID).contains(&joint) {
        let local = joint - FIRST_DIGIT;
        return FIRST_DIGIT + (local + 20) % 40;
    }
    PAIRS
        .iter()
        .find_map(|&(a, b)| match joint {
            _ if joint == a => Some(b),
            _ if joint == b => Some(a),
            _ => None,
        })
        .unwrap_or(joint)
}

/// A walk along the file's bytes.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }

    fn u8(&mut self) -> Option<u8> {
        self.bytes(1).map(|taken| taken[0])
    }

    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.bytes(2)?.try_into().ok()?))
    }

    fn u32(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?) as usize)
    }

    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.bytes(4)?.try_into().ok()?))
    }

    /// Three shorts, scaled.
    fn vec3(&mut self, scale: f32) -> Option<Vec3> {
        let mut read = || Some(f32::from(self.u16()?.cast_signed()) * scale);
        Some(Vec3::new(read()?, read()?, read()?))
    }

    fn small(&mut self) -> Option<[i8; 3]> {
        let taken = self.bytes(3)?;
        Some([
            taken[0].cast_signed(),
            taken[1].cast_signed(),
            taken[2].cast_signed(),
        ])
    }

    fn name(&mut self) -> Option<String> {
        let length = self.u8()? as usize;
        Some(std::str::from_utf8(self.bytes(length)?).ok()?.to_owned())
    }
}

fn joints(read: impl FnMut(usize) -> Option<Vec3>) -> Option<[Vec3; JOINTS]> {
    let all: Vec<Vec3> = (0..JOINTS).map(read).collect::<Option<_>>()?;
    all.try_into().ok()
}

impl Template {
    /// The point of the left half a point is, or is the image of.
    pub fn left(&self, point: usize) -> usize {
        match point.checked_sub(self.half) {
            Some(image) => usize::from(self.image_of[image]),
            None => point,
        }
    }

    /// The figure this crate ships.
    ///
    /// # Panics
    ///
    /// When the file in `assets/` is not the format this reads, which is a
    /// build of the crate gone wrong rather than anything a caller did; a test
    /// reads it on every run.
    pub fn get() -> &'static Self {
        static SHIPPED: OnceLock<Template> = OnceLock::new();
        SHIPPED.get_or_init(|| {
            Self::parse(include_bytes!("../../assets/human.bin")).expect("the shipped figure reads")
        })
    }

    fn parse(file: &[u8]) -> Option<Self> {
        let mut from = Reader(file);
        if from.bytes(4)? != b"SYMH" || from.u32()? != 2 {
            return None;
        }
        let (head_mid, head_left) = (from.u32()?, from.u32()?);
        let (body_mid, body_left) = (from.u32()?, from.u32()?);
        let (corner_count, triangle_count) = (from.u32()?, from.u32()?);
        if from.u32()? != JOINTS {
            return None;
        }
        let (direction_count, island_count, mark_count) = (from.u32()?, from.u32()?, from.u32()?);
        let globe = from.f32()?;
        from.f32()?;
        let swing = [from.f32()?, from.f32()?];

        let half = head_mid + head_left + body_mid + body_left;
        let head = head_mid + head_left;
        // The mirrored points follow the half in its own order, less the
        // midline's, which are their own images.
        let image_of: Vec<u16> = (head_mid..head)
            .chain(head + body_mid..half)
            .map(|point| point as u16)
            .collect();
        let mut image = (0..half as u16).collect::<Vec<_>>();
        for (at, &source) in image_of.iter().enumerate() {
            image[source as usize] = (half + at) as u16;
        }

        let mut points: Vec<Vec3> = (0..half)
            .map(|_| from.vec3(1.0 / 16_000.0))
            .collect::<Option<_>>()?;
        points.extend_from_within_images(&image_of, |point| point * MIRROR);
        let mut skin = Vec::with_capacity(points.len());
        for _ in 0..half {
            let mut held = [Influence::default(); MAX_INFLUENCES];
            for slot in &mut held {
                slot.joint = u16::from(from.u8()?);
                slot.weight = f32::from(from.u8()?) / 255.0;
            }
            skin.push(held);
        }
        skin.extend_from_within_images(&image_of, |held| {
            held.map(|slot| Influence {
                joint: mirrored_joint(slot.joint as usize) as u16,
                weight: slot.weight,
            })
        });
        let mut turn: Vec<Vec3> = (0..half)
            .map(|_| {
                let [x, y, z] = from.small()?;
                Some(Vec3::new(f32::from(x), f32::from(y), f32::from(z)) * (0.5 / 127.0))
            })
            .collect::<Option<_>>()?;
        // An axis of turning is reflected the other way round from a point.
        turn.extend_from_within_images(&image_of, |axis| axis * -MIRROR);
        let mut places: Vec<Place> = (0..half)
            .map(|_| {
                Some(Place {
                    at: from.vec3(1.0 / 16_000.0)?,
                    ..Place::default()
                })
            })
            .collect::<Option<_>>()?;
        for place in &mut places {
            let mut share = || Some(f32::from(from.u8()?) / 255.0);
            place.head = share()? > 0.5;
            place.ear = share()?;
            place.lip = share()?;
            place.inside = share()? > 0.5;
        }
        places.extend_from_within_images(&image_of, |place| Place {
            at: place.at * MIRROR,
            ..place
        });

        let which: Vec<u16> = (0..corner_count)
            .map(|_| from.u16())
            .collect::<Option<_>>()?;
        let uvs: Vec<Vec2> = (0..corner_count)
            .map(|_| {
                Some(
                    Vec2::new(f32::from(from.u16()?), f32::from(from.u16()?)) / f32::from(u16::MAX),
                )
            })
            .collect::<Option<_>>()?;
        let island = from.bytes(corner_count)?;
        let mut triangles: Vec<[u32; 3]> = (0..triangle_count)
            .map(|_| {
                Some([
                    u32::from(from.u16()?),
                    u32::from(from.u16()?),
                    u32::from(from.u16()?),
                ])
            })
            .collect::<Option<_>>()?;
        let middles: Vec<f32> = (0..island_count)
            .map(|_| from.f32())
            .collect::<Option<_>>()?;
        let read_joints =
            |from: &mut Reader| joints(|_| Some(Vec3::new(from.f32()?, from.f32()?, from.f32()?)));
        let rest = read_joints(&mut from)?;
        let islands: Vec<String> = (0..island_count)
            .map(|_| from.name())
            .collect::<Option<_>>()?;
        // Named places on the surface, which only the tests ask for.
        #[cfg(test)]
        let mut marks = Vec::new();
        for _ in 0..mark_count {
            let _mark = (from.name()?, from.u16()?);
            #[cfg(test)]
            marks.push(_mark);
        }

        let mut corners: Vec<Corner> = which
            .iter()
            .zip(&uvs)
            .zip(island)
            .map(|((&point, &uv), &island)| Corner { point, uv, island })
            .collect();
        // A corner on the midline of an island that is mirrored in itself is
        // its own image, and the two halves are sewn there; a limb's two
        // sides share one place in the atlas and nothing else.
        let mirrored: Vec<u32> = (0..corner_count)
            .map(|at| {
                let corner = corners[at];
                let middle = *middles.get(corner.island as usize)?;
                let uv = if middle > 0.0 {
                    Vec2::new(2.0 * middle - corner.uv.x, corner.uv.y)
                } else {
                    corner.uv
                };
                let point = *image.get(corner.point as usize)?;
                if point == corner.point && (uv.x - corner.uv.x).abs() < 1.0e-4 {
                    return Some(at as u32);
                }
                corners.push(Corner {
                    point,
                    uv,
                    island: corner.island,
                });
                Some(corners.len() as u32 - 1)
            })
            .collect::<Option<_>>()?;
        for at in 0..triangle_count {
            let [a, b, c] = triangles[at];
            let image = |corner: u32| mirrored.get(corner as usize).copied();
            triangles.push([image(a)?, image(c)?, image(b)?]);
        }

        let directions = (0..direction_count)
            .map(|_| {
                let name = from.name()?;
                let face_only = from.u8()? == 1;
                let (step, joint_step, globe) = (from.f32()?, from.f32()?, from.f32()?);
                let joints = joints(|_| from.vec3(joint_step))?;
                let moves = (0..if face_only { head } else { half })
                    .map(|_| from.small())
                    .collect::<Option<_>>()?;
                Some(Direction {
                    name,
                    moves,
                    step,
                    joints,
                    globe,
                })
            })
            .collect::<Option<_>>()?;
        let teeth = ["teeth_up", "teeth_low"].map(|name| {
            let island = islands.iter().position(|own| own == name);
            behind(&points, &corners, &triangles, &places, island)
        });
        let lips = Lips::of(&points, &skin, &places);
        Some(Self {
            half,
            image_of,
            teeth,
            lips,
            points,
            skin,
            turn,
            places,
            corners,
            triangles,
            joints: rest,
            directions,
            islands,
            #[cfg(test)]
            marks,
            globe,
            swing,
        })
    }

    /// The named place on the surface, by point.
    #[cfg(test)]
    pub fn mark(&self, name: &str) -> usize {
        let mark = self.marks.iter().find(|(own, _)| own == name);
        usize::from(mark.expect("a mark of the figure").1)
    }

    /// Which island a name stands for.
    pub fn island(&self, name: &str) -> Option<u8> {
        self.islands
            .iter()
            .position(|own| own == name)
            .map(|at| at as u8)
    }
}

/// The points of one row of teeth, and what covers them.
fn behind(
    points: &[Vec3],
    corners: &[Corner],
    triangles: &[[u32; 3]],
    places: &[Place],
    island: Option<usize>,
) -> Teeth {
    let Some(island) = island else {
        return Teeth::default();
    };
    let mut row: Vec<u16> = corners
        .iter()
        .filter(|corner| usize::from(corner.island) == island)
        .map(|corner| corner.point)
        .collect();
    row.sort_unstable();
    row.dedup();
    let face: Vec<[u16; 3]> = triangles
        .iter()
        .map(|triangle| triangle.map(|corner| corners[corner as usize].point))
        .filter(|triangle| {
            triangle.iter().all(|&point| {
                let place = &places[usize::from(point)];
                place.head && !place.inside && place.at.z > 0.07 && place.at.y < 0.26
            })
        })
        .collect();
    let covers = row
        .iter()
        .filter_map(|&tooth| {
            let at = points[usize::from(tooth)];
            face.iter()
                .filter_map(|&skin| {
                    let [a, b, c] = skin.map(|point| points[usize::from(point)]);
                    let area = (b - a).truncate().perp_dot((c - a).truncate());
                    if area.abs() < 1.0e-10 {
                        return None;
                    }
                    let from = (at - a).truncate();
                    let v = from.perp_dot((c - a).truncate()) / area;
                    let w = (b - a).truncate().perp_dot(from) / area;
                    let shares = [1.0 - v - w, v, w];
                    let room = a.z * shares[0] + b.z * v + c.z * w - at.z;
                    (shares.iter().all(|&share| share >= -0.01) && room > 0.0).then_some(Cover {
                        tooth,
                        skin,
                        shares,
                        room,
                    })
                })
                .min_by(|a, b| a.room.total_cmp(&b.room))
        })
        .collect();
    Teeth {
        points: row,
        covers,
    }
}

/// Growing a list by the mirror images of some of its own entries.
trait Images<T> {
    fn extend_from_within_images(&mut self, of: &[u16], image: impl Fn(T) -> T);
}

impl<T: Copy> Images<T> for Vec<T> {
    fn extend_from_within_images(&mut self, of: &[u16], image: impl Fn(T) -> T) {
        self.reserve(of.len());
        for &source in of {
            self.push(image(self[source as usize]));
        }
    }
}
