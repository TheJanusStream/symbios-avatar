//! Places strewn evenly over the skin, and the one nearest to any texel: what
//! scales, spots and cracks are made of.

use glam::Vec3;

use super::{Facet, Ground, Lie, roll};

/// One strewn place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seed {
    pub at: Vec3,
    pub out: Vec3,
    /// The way down the body here, along the skin.
    pub down: Vec3,
    /// How far apart it is from its neighbours.
    pub size: f32,
    /// Its own number between 0 and 1.
    pub roll: f32,
}

/// The two places nearest to a spot.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Nearest {
    pub seed: Seed,
    pub far: f32,
    /// How far the spot is from the line halfway to the next place.
    pub edge: f32,
    /// A number for that line, the same from both its sides.
    pub line: f32,
}

/// The most places one marking is made of.
const MOST: f32 = 26_000.0;

/// How much of a figure `spacing` covers with one place: what darts thrown at
/// a surface settle to.
const SETTLED: f32 = 0.68;

/// Places strewn over the skin, with those near each facet listed.
pub(crate) struct Strewn {
    seeds: Vec<Seed>,
    near: Near,
}

impl Strewn {
    /// Strews places about `spacing` apart, which may differ from limb to limb.
    #[must_use]
    pub fn over(ground: &Ground, spacing: impl Fn(Vec3, &Lie) -> f32, first: u32) -> Self {
        let left: Vec<(&Facet, f32)> = ground
            .facets
            .iter()
            .filter(|facet| facet.at.iter().map(|at| at.x).sum::<f32>() >= -1.0e-5)
            .map(|facet| {
                let [a, b, c] = facet.at;
                (facet, (b - a).cross(c - a).length() * 0.5)
            })
            .collect();
        let apart = |facet: &Facet| {
            let at = (facet.at[0] + facet.at[1] + facet.at[2]) / 3.0;
            spacing(at, &Lie::of(at))
        };
        let wanted: f32 = left
            .iter()
            .map(|(facet, area)| area / (SETTLED * apart(facet).powi(2)))
            .sum();
        let wider = (wanted / MOST).max(1.0).sqrt();

        // Darts, many more than will hold, in no order.
        let mut darts: Vec<(f32, Seed)> = Vec::new();
        let mut number = first.wrapping_mul(7919);
        let mut owed = 0.0;
        for (facet, area) in left {
            let size = apart(facet) * wider;
            owed += 6.0 * area / (SETTLED * size * size);
            while owed >= 1.0 {
                owed -= 1.0;
                number = number.wrapping_add(4);
                let (mut b, mut c) = (roll(number), roll(number + 1));
                if b + c > 1.0 {
                    (b, c) = (1.0 - b, 1.0 - c);
                }
                let blend = |of: [Vec3; 3]| of[0] * (1.0 - b - c) + of[1] * b + of[2] * c;
                let mut at = blend(facet.at);
                if at.x < size * 0.5 {
                    at.x = 0.0;
                }
                darts.push((
                    roll(number + 2),
                    Seed {
                        at,
                        out: facet.out,
                        down: Vec3::NEG_Y,
                        size,
                        roll: roll(number + 3),
                    },
                ));
            }
        }
        darts.sort_by(|(a, _), (b, _)| a.total_cmp(b));

        let widest = darts
            .iter()
            .fold(0.001f32, |most, (_, dart)| most.max(dart.size));
        let mut cells = Cells::new(widest);
        let mut seeds: Vec<Seed> = Vec::new();
        for (_, dart) in darts {
            let free = cells.around(dart.at).all(|other| {
                let other: &Seed = &seeds[other as usize];
                let apart = (dart.size + other.size) * 0.5;
                // The two sides of a hand are not each other's neighbours.
                dart.at.distance_squared(other.at) >= apart * apart || dart.out.dot(other.out) < 0.0
            });
            if free {
                cells.put(dart.at, seeds.len() as u32);
                let down = Lie::of(dart.at).down(dart.at);
                seeds.push(Seed {
                    down: (down - dart.out * down.dot(dart.out)).normalize_or(down),
                    ..dart
                });
            }
        }
        // The images of those beside the midline, so that a line runs along it
        // where two mirrored places meet.
        for at in 0..seeds.len() {
            let mut image = seeds[at];
            if image.at.x > 0.0 && image.at.x < image.size * 1.6 {
                image.at.x = -image.at.x;
                image.out.x = -image.out.x;
                image.down.x = -image.down.x;
                seeds.push(image);
            }
        }
        let near = Near::list(ground, seeds.iter().map(|seed| (seed.at, seed.size * 1.7)));
        Self { seeds, near }
    }

    /// Every one of them.
    #[must_use]
    pub fn all(&self) -> &[Seed] {
        &self.seeds
    }

    /// The places nearest to a spot of a facet.
    #[must_use]
    pub fn nearest(&self, at: Vec3, facet: usize) -> Option<Nearest> {
        let mut best = [(f32::MAX, 0u32); 2];
        for &index in self.near.of(facet) {
            let far = self.seeds[index as usize].at.distance_squared(at);
            if far < best[0].0 {
                best = [(far, index), best[0]];
            } else if far < best[1].0 {
                best[1] = (far, index);
            }
        }
        let [(first, index), (second, next)] = best;
        if first == f32::MAX {
            return None;
        }
        let seed = self.seeds[index as usize];
        let far = first.sqrt();
        let edge = if second == f32::MAX {
            seed.size
        } else {
            let apart = self.seeds[next as usize].at.distance(seed.at).max(1.0e-5);
            (second - first) / (2.0 * apart)
        };
        Some(Nearest {
            seed,
            far,
            edge,
            line: roll(
                index
                    .min(next)
                    .wrapping_mul(31)
                    .wrapping_add(index.max(next).wrapping_mul(1009)),
            ),
        })
    }
}

/// A spot on a skin where every place carries a round scale, each lying over
/// the ones further down.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lapped {
    pub seed: Seed,
    /// Where on its scale the spot is, in units of its size: down along it and
    /// across.
    pub along: f32,
    pub across: f32,
    /// How far inside the scale's rim it is, and how far outside the nearest
    /// one that lies over it.
    pub inside: f32,
    pub clear: f32,
}

impl Strewn {
    /// The scale that shows at a spot, each reaching `reach` of its size.
    #[must_use]
    pub fn lapped(&self, at: Vec3, facet: usize, reach: f32) -> Option<Lapped> {
        let mut top: Option<(f32, Lapped)> = None;
        let mut rims = [(f32::MAX, f32::MAX); 16];
        let mut count = 0;
        for &index in self.near.of(facet) {
            let seed = self.seeds[index as usize];
            let from = (at - seed.at) / seed.size;
            let along = from.dot(seed.down);
            let off = from.length() - reach;
            if off > 0.45 {
                continue;
            }
            // The least far down lies on top.
            let order = -along * seed.size;
            if let Some(slot) = rims.get_mut(count) {
                *slot = (order, off);
                count += 1;
            }
            if off < 0.0 && top.as_ref().is_none_or(|(least, _)| order < *least) {
                let across = from.dot(seed.out.cross(seed.down));
                let lapped = Lapped {
                    seed,
                    along,
                    across,
                    inside: -off,
                    clear: 1.0,
                };
                top = Some((order, lapped));
            }
        }
        let (order, mut lapped) = top?;
        lapped.clear = rims[..count]
            .iter()
            .filter(|(other, _)| *other < order)
            .fold(1.0, |least, (_, off)| off.min(least));
        Some(lapped)
    }
}

/// Which of many things lie near each facet.
pub(crate) struct Near {
    starts: Vec<u32>,
    list: Vec<u32>,
}

impl Near {
    /// Lists, for every facet, the things whose ball reaches it.
    #[must_use]
    pub fn list(ground: &Ground, things: impl Iterator<Item = (Vec3, f32)> + Clone) -> Self {
        let widest = things
            .clone()
            .fold(0.004f32, |most, (_, reach)| most.max(reach));
        let mut cells = Cells::new(widest + 0.012);
        let balls: Vec<(Vec3, f32)> = things.collect();
        for (index, (at, _)) in balls.iter().enumerate() {
            cells.put(*at, index as u32);
        }
        let mut near = Self {
            starts: vec![0],
            list: Vec::new(),
        };
        for facet in &ground.facets {
            let flip = facet.at.iter().map(|at| at.x).sum::<f32>() < 0.0;
            let corners = facet.at.map(|at| {
                if flip {
                    at * crate::human::template::MIRROR
                } else {
                    at
                }
            });
            let middle = (corners[0] + corners[1] + corners[2]) / 3.0;
            let round = corners
                .iter()
                .fold(0.0f32, |most, at| most.max(at.distance(middle)));
            near.list
                .extend(cells.within(middle, widest + round).filter(|&index| {
                    let (at, reach) = balls[index as usize];
                    at.distance_squared(middle) < (reach + round).powi(2)
                }));
            near.starts.push(near.list.len() as u32);
        }
        near
    }

    #[must_use]
    pub fn of(&self, facet: usize) -> &[u32] {
        match (self.starts.get(facet), self.starts.get(facet + 1)) {
            (Some(&from), Some(&to)) => &self.list[from as usize..to as usize],
            _ => &[],
        }
    }
}

/// Things kept by where they are, in cubes of one side.
pub(crate) struct Cells {
    side: f32,
    span: [usize; 3],
    held: Vec<Vec<u32>>,
}

/// The least corner of the figure's left half, with room round it, and its
/// extent.
const LOW: Vec3 = Vec3::new(-0.10, -0.05, -0.25);
const SPAN: Vec3 = Vec3::new(0.95, 1.95, 0.60);

impl Cells {
    #[must_use]
    pub fn new(side: f32) -> Self {
        let side = side.max(0.006);
        let span = (SPAN / side).ceil().to_array().map(|count| count as usize);
        Self {
            side,
            span,
            held: vec![Vec::new(); span[0] * span[1] * span[2]],
        }
    }

    fn cell(&self, at: Vec3) -> [usize; 3] {
        let at = ((at - LOW) / self.side).to_array();
        std::array::from_fn(|axis| (at[axis].max(0.0) as usize).min(self.span[axis] - 1))
    }

    fn index(&self, [x, y, z]: [usize; 3]) -> usize {
        x + self.span[0] * (y + self.span[1] * z)
    }

    pub fn put(&mut self, at: Vec3, thing: u32) {
        let index = self.index(self.cell(at));
        self.held[index].push(thing);
    }

    /// Everything within one cube's side of a place, and some more.
    pub fn around(&self, at: Vec3) -> impl Iterator<Item = u32> + '_ {
        self.within(at, self.side)
    }

    /// Everything within `reach` of a place, and some more.
    pub fn within(&self, at: Vec3, reach: f32) -> impl Iterator<Item = u32> + '_ {
        let low = self.cell(at - reach);
        let high = self.cell(at + reach);
        (low[2]..=high[2]).flat_map(move |z| {
            (low[1]..=high[1]).flat_map(move |y| {
                (low[0]..=high[0])
                    .flat_map(move |x| self.held[self.index([x, y, z])].iter().copied())
            })
        })
    }
}
