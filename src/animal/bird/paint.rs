//! A bird's coat on its sheet, feather by feather.
//!
//! The small feathers of the body are not drawn out: they are painted, in rows
//! round the line the body is woven along, each row covering the roots of the
//! next one back. Which feather a texel is on is reckoned, not searched, because
//! every place of the skin says how far along and how far round it lies. A
//! feather is one of a kind: what the coat says of its seat holds for all of it,
//! and so colours meet feather by feather.

use glam::{Vec2, Vec3};
use symbios_texture::generator::TextureMap;
use symbios_texture::normal::{BoundaryMode, height_to_normal};

use super::super::Animal;
use super::super::coat::{Ink, Place, cell, noise};
use super::super::paint::{Facet, lay, strands};
use super::super::pinion::Kind;
use super::super::sizes::with_sizes;
use super::Bird;
use super::coat::{How, Seat, Vane, Where, step};
use super::net::{Net, Part};
use super::shape::Shape;
use super::{body, wing};
use crate::det::DetMath;
use crate::texture::shade::srgb;

/// How far apart two rows lie, in shares of a feather's length.
const APART: f32 = 0.40;
/// How long a leg is in the measure its feathers are laid out in, and how many
/// go round it.
const LEG_ROW: f32 = 0.13;
const LEG_ROUND: f32 = 7.0;

/// One of the coat's strokes, made ready.
struct Dab {
    at: Where,
    how: How,
    colour: Vec3,
    much: f32,
}

/// A row of small feathers round the body.
struct Row {
    s: f32,
    /// How long they are, in trunk lengths, and how much of the line that is.
    long: f32,
    covers: f32,
    /// How many there are from the back to the belly, and how far round the
    /// first of them sits, in shares of one.
    many: f32,
    from: f32,
    /// How wide one is, in half turns.
    wide: f32,
    first: usize,
}

/// The chance a coat is painted by, an animal's own by the number of its marks:
/// see [`Animal::marks`].
struct Chance {
    marks: i32,
    shift: Vec3,
}

impl Chance {
    fn of(marks: u16) -> Self {
        let marks = i32::from(marks);
        let far = |of: i32| 64.0 * cell(marks, of, 11);
        Self {
            marks,
            shift: if marks == 0 {
                Vec3::ZERO
            } else {
                Vec3::new(far(1), far(2), far(3))
            },
        }
    }

    fn noise(&self, at: Vec3) -> f32 {
        noise(at + self.shift)
    }

    fn cell(&self, x: i32, y: i32, z: i32) -> f32 {
        cell(x, y, z + 101 * self.marks)
    }
}

struct Painter<'a> {
    chance: Chance,
    shape: &'a Shape,
    dabs: Vec<Dab>,
    ground: Vec3,
    leather: Vec3,
    /// The bare rim of the lids.
    lids: Vec3,
    rows: Vec<Row>,
    seats: Vec<Seat>,
    /// How much of each stroke each seat takes, seat by seat.
    held: Vec<f32>,
    /// The same of the wing's feathers, by their place on the sheet, and of the
    /// legs' rows.
    quills: Vec<Option<(Seat, Vec<f32>)>>,
    marks: [f32; 3],
    eye: (Vec3, f32),
    trousers: f32,
}

/// What a texel is painted.
struct Painted {
    colour: Vec3,
    height: f32,
    rough: f32,
    glow: Vec3,
}

fn whole(part: Part, way: f32, round: f32) -> Seat {
    Seat {
        part,
        way,
        round,
        quill: None,
        eye: [-99.0; 3],
        wander: 0.0,
        own: 0.5,
    }
}

impl<'a> Painter<'a> {
    fn new(animal: &Animal, bird: &Bird, shape: &'a Shape, sides: &[[f32; 2]; 4]) -> Self {
        let inks = animal.coat.inks.map(Vec3::from);
        let dabs: Vec<Dab> = animal
            .coat
            .strokes
            .iter()
            .filter_map(|stroke| match stroke.place {
                Place::Plume(at, how, own) => Some(Dab {
                    at,
                    how,
                    colour: own.map_or(inks[stroke.ink as usize], Vec3::from),
                    much: stroke.much,
                }),
                _ => None,
            })
            .collect();
        let eye = body::Eye::of(&bird.page, shape);
        let rim = dabs.iter().rev().find(|dab| dab.at == Where::Lids);
        let rim = rim.map_or(inks[Ink::Dark as usize] * 0.35, |dab| dab.colour);
        let mut own = Self {
            chance: Chance::of(animal.marks),
            shape,
            dabs,
            ground: inks[Ink::Ground as usize],
            leather: inks[Ink::Leather as usize],
            lids: rim,
            rows: Vec::new(),
            seats: Vec::new(),
            held: Vec::new(),
            quills: Vec::new(),
            marks: shape.marks(),
            eye: (eye.at, eye.radius),
            trousers: bird.trousers,
        };
        own.sow();
        own.quills = (0..wing::SLOTS)
            .map(|slot| {
                let quill = wing::of_slot(slot)?;
                if quill.0 == Kind::Side {
                    // One of the breast's, though it is no paint but a feather.
                    let [way, round] = sides[quill.1];
                    let at = shape.at(body::along_of(own.marks, way), round * std::f32::consts::PI);
                    let seat = Seat {
                        eye: own.seen(at),
                        own: own.chance.cell(slot as i32, 11, 5),
                        ..whole(Part::Body, way, round)
                    };
                    let held = own.holds(&seat);
                    let seat = Seat {
                        quill: Some(quill),
                        ..seat
                    };
                    return Some((seat, held));
                }
                let seat = Seat {
                    quill: Some(quill),
                    wander: own.chance.noise(Vec3::new(slot as f32 * 1.7, 3.0, 0.0)) - 0.5,
                    own: own.chance.cell(slot as i32, 11, 5),
                    ..whole(Part::Quill, 0.0, 0.0)
                };
                let held = own.holds(&seat);
                Some((seat, held))
            })
            .collect();
        own
    }

    fn holds(&self, seat: &Seat) -> Vec<f32> {
        self.dabs
            .iter()
            .map(|dab| dab.at.holds(seat) * dab.much)
            .collect()
    }

    /// The place `s` in the measure a coat is painted by.
    fn way(&self, s: f32) -> f32 {
        body::way(self.marks, s)
    }

    /// And back.
    fn along(&self, way: f32) -> f32 {
        body::along_of(self.marks, way)
    }

    /// Where a place lies from the eye, in its radii.
    fn seen(&self, at: Vec3) -> [f32; 3] {
        let head = &self.shape.head;
        let off = (Vec3::new(at.x.abs(), at.y, at.z) - self.eye.0) / self.eye.1;
        [off.dot(head.along), off.dot(head.up), off.x]
    }

    /// Lays out the rows of small feathers, from the beak back.
    fn sow(&mut self) {
        let end = self.marks[2];
        let mut s = end * 0.999;
        let mut index = 0;
        while s > 0.0 && index < 400 {
            let own = self.shape.section(s);
            let thick = (own.reach[0] + own.reach[1] + 2.0 * own.wide) * 0.25;
            let way = self.way(s);
            let face = step(2.0, 2.6, way);
            // Long on the breast and the back, small on the head, smallest round
            // the beak.
            let long = (thick * (0.52 - 0.22 * face)).clamp(0.014, 0.105);
            let ds = end * 0.003;
            let far: f32 = [0.2f32, 0.5, 0.8]
                .iter()
                .map(|half| {
                    let round = half * std::f32::consts::PI;
                    self.shape
                        .at((s + ds).min(end), round)
                        .distance(self.shape.at((s - ds).max(0.0), round))
                })
                .sum::<f32>()
                / 3.0;
            let run = (far / (2.0 * ds)).max(0.2);
            let girth = std::f32::consts::PI * thick;
            let many = (girth / (long * 0.50)).round().max(4.0);
            let row = Row {
                s,
                long,
                covers: long / run,
                many,
                from: 0.5 * (index % 2) as f32,
                wide: 0.72 / many,
                first: self.seats.len(),
            };
            for k in 0..=many as usize {
                let round = (k as f32 + row.from) / many;
                let at = self.shape.at(s, round.min(1.0) * std::f32::consts::PI);
                let seat = Seat {
                    part: Part::Body,
                    way,
                    round,
                    quill: None,
                    eye: self.seen(at),
                    wander: self.chance.noise(at * 11.0) + 0.5 * self.chance.noise(at * 23.0)
                        - 0.75,
                    own: self.chance.cell(index, k as i32, 3),
                };
                let held = self.holds(&seat);
                self.held.extend(held);
                self.seats.push(seat);
            }
            s -= row.covers * APART;
            self.rows.push(row);
            index += 1;
        }
    }

    /// The small feather uppermost at a place: its seat, and where on it.
    fn small(&self, s: f32, round: f32, at: Vec3) -> Option<(usize, Vane, f32)> {
        let start = self
            .rows
            .partition_point(|row| row.s > s + row.covers * 1.12);
        let bend = self.chance.noise(at * 34.0) - 0.5;
        for row in &self.rows[start..] {
            let along = (row.s - s) / row.covers;
            if along < 0.0 {
                break;
            }
            let place = round * row.many - row.from + bend * 0.16;
            let near = place.round();
            for k in [near, if place > near { near + 1.0 } else { near - 1.0 }] {
                // Over the middle of the back the other side's feathers come.
                let other = if k < 0.0 { -k - 2.0 * row.from } else { k };
                let index = row.first + (other.max(0.0) as usize).min(row.many as usize);
                let own = self.seats[index].own;
                let along = along / (0.88 + 0.24 * own);
                if along >= 1.0 {
                    continue;
                }
                let left = ((1.0 - along) / 0.62).min(1.0);
                let half = row.wide * row.many * (left * (2.0 - left)).max(0.0).sqrt();
                let aside = (place - k) / half.max(1e-3);
                if aside.abs() < 1.0 {
                    let vane = Vane {
                        along,
                        aside,
                        own,
                        wander: bend * 2.0,
                        slim: 1.5,
                    };
                    return Some((index, vane, row.long));
                }
            }
        }
        None
    }

    fn wear(&self, painted: &mut Painted, held: &[f32], vane: &Vane) {
        for (dab, &much) in self.dabs.iter().zip(held) {
            if much <= 0.002 {
                continue;
            }
            let much = (much * dab.how.takes(vane)).clamp(0.0, 1.0);
            match dab.how {
                How::Sheen => painted.rough += (0.46 - painted.rough) * much,
                How::Glow | How::Ember => painted.glow = painted.glow.lerp(dab.colour, much),
                _ => painted.colour = painted.colour.lerp(dab.colour, much),
            }
        }
    }

    fn plain(&self, colour: Vec3) -> Painted {
        Painted {
            colour,
            height: 0.0,
            rough: 0.78,
            glow: Vec3::ZERO,
        }
    }

    /// A small feather's own light and shade; `large` how long it is.
    fn shaded(painted: &mut Painted, vane: &Vane, large: f32, fine: f32) {
        let edge = vane.aside.abs();
        let much = step(0.012, 0.075, large);
        let rim = step(0.72, 0.98, edge.max(vane.along));
        let deep = 0.70 + 0.34 * step(0.30, 0.78, vane.along);
        let light = deep * (0.94 + 0.12 * vane.own) + 0.05 * rim + 0.05 * fine;
        painted.colour *= 1.0 + (light - 1.0) * (0.30 + 0.70 * much);
        painted.height =
            (1.3 * vane.along * (1.0 - 0.35 * edge * edge) + 0.16 * fine) * (0.25 + 0.75 * much);
    }

    fn body(&self, on: Vec3, at: Vec3, fine: f32) -> Painted {
        let mut painted = self.plain(self.ground);
        let s = self.along(on.x);
        if let Some((index, vane, large)) = self.small(s, on.y, at) {
            let many = self.dabs.len();
            self.wear(
                &mut painted,
                &self.held[index * many..(index + 1) * many],
                &vane,
            );
            Self::shaded(&mut painted, &vane, large, fine);
        } else {
            let seat = Seat {
                way: on.x,
                round: on.y,
                eye: self.seen(at),
                ..whole(Part::Body, on.x, on.y)
            };
            let vane = Vane {
                along: 0.5,
                aside: 0.0,
                own: 0.5,
                wander: 0.0,
                slim: 1.5,
            };
            self.wear(&mut painted, &self.holds(&seat), &vane);
        }
        // The rim of the lids is bare.
        let bare = step(0.70, 0.98, on.z);
        if bare > 0.0 {
            painted.colour = painted.colour.lerp(self.lids, bare);
            painted.rough += (0.45 - painted.rough) * bare;
            painted.height *= 1.0 - bare;
        }
        painted
    }

    /// The leg above and below where its feathers end.
    fn leg(&self, on: Vec3, at: Vec3, fine: f32) -> Painted {
        let ends = self.trousers + 0.10 * (self.chance.noise(at * 30.0) - 0.5);
        let row = on.x / LEG_ROW;
        let feathered = |k: f32| k * LEG_ROW < ends - LEG_ROW * 0.5;
        // The row uppermost here lies one or two before it.
        let first = row.floor();
        for back in [2.0f32, 1.0, 0.0] {
            let k = first - back;
            if !feathered(k) {
                continue;
            }
            let along = (row - k) / 2.6;
            let place = on.y * LEG_ROUND + 0.5 * k.rem_euclid(2.0);
            let near = place.round();
            let left = ((1.0 - along) / 0.62).clamp(0.0, 1.0);
            let half = 0.72 * (left * (2.0 - left)).sqrt();
            let aside = (place - near) / half.max(1e-3);
            if along >= 1.0 || aside.abs() >= 1.0 {
                continue;
            }
            let column = near.rem_euclid(LEG_ROUND) as i32;
            let own = self.chance.cell(k as i32, column, 9);
            let seat = Seat {
                wander: self.chance.noise(at * 11.0) - 0.5,
                own,
                ..whole(Part::Leg, k * LEG_ROW, on.y)
            };
            // Down here only what is said of the feathered leg holds, and what
            // is said of every feather.
            let held: Vec<f32> = self
                .dabs
                .iter()
                .map(|dab| {
                    if dab.at == Where::Shank {
                        0.0
                    } else {
                        dab.at.holds(&seat) * dab.much
                    }
                })
                .collect();
            let vane = Vane {
                along,
                aside,
                own,
                wander: seat.wander,
                slim: 1.6,
            };
            let mut painted = self.plain(self.ground);
            self.wear(&mut painted, &held, &vane);
            Self::shaded(&mut painted, &vane, 0.05, fine);
            return painted;
        }
        // Scutes before and behind, small scales between them.
        let front = step(0.13, 0.08, (on.y.rem_euclid(1.0) - 0.25).abs());
        let ring = |many: f32, shift: f32| {
            let at = on.x * many + shift;
            let near = (at - at.floor() - 0.5).abs() * 2.0;
            step(1.0, 0.72, near)
        };
        let side = on.y * 9.0;
        let small = ring(34.0, 0.5 * side.floor().rem_euclid(2.0))
            * step(1.0, 0.7, ((side - side.floor()) - 0.5).abs() * 2.0);
        let scale = small + (ring(17.0, 0.0) - small) * front;
        self.skin(Part::Leg, on, scale, fine)
    }

    /// Bare skin and horn.
    fn skin(&self, part: Part, on: Vec3, scale: f32, fine: f32) -> Painted {
        let mut painted = self.plain(self.leather);
        let seat = whole(part, on.x, on.y);
        let held: Vec<f32> = self
            .dabs
            .iter()
            .map(|dab| {
                if matches!(dab.at, Where::All | Where::Thigh) {
                    0.0
                } else {
                    dab.at.holds(&seat) * dab.much
                }
            })
            .collect();
        let vane = Vane {
            along: on.x,
            aside: 0.0,
            own: 0.5,
            wander: 0.0,
            slim: 3.0,
        };
        if part == Part::Toe && on.x > 1.04 {
            painted.colour = Vec3::new(0.030, 0.026, 0.024);
        }
        self.wear(&mut painted, &held, &vane);
        painted.colour *= 0.74 + 0.28 * scale + 0.05 * fine;
        painted.height = 0.7 * scale;
        painted.rough = 0.56;
        painted
    }

    /// A penguin's wing: feathers as small as scales, in rows.
    fn paddle(&self, on: Vec3, fine: f32) -> Painted {
        let row = on.x * 26.0;
        let near = row.floor();
        let across = on.y * 5.0 + 0.5 * near.rem_euclid(2.0);
        let own = self.chance.cell(near as i32, across.round() as i32, 7);
        let vane = Vane {
            along: row - near,
            aside: (2.0 * (across - across.round())).clamp(-1.0, 1.0),
            own,
            wander: self.chance.noise(on * 9.0) - 0.5,
            slim: 1.5,
        };
        // The end of the board and its edges are the hand's.
        let edge = on.y.abs() > 0.86 || on.x > 0.93;
        let kind = if edge { Kind::Hand } else { Kind::Lesser };
        let seat = Seat {
            quill: Some((kind, 0, on.z > 0.5)),
            own,
            ..whole(Part::Paddle, 0.0, 0.0)
        };
        let mut painted = self.plain(self.ground);
        self.wear(&mut painted, &self.holds(&seat), &vane);
        Self::shaded(&mut painted, &vane, 0.025, fine);
        painted
    }

    /// Comb and wattles: grained, and thin toward the edge.
    fn flesh(&self, on: Vec3, fine: f32) -> Painted {
        let grain = self
            .chance
            .noise(Vec3::new(on.x * 60.0, on.y * 14.0, on.z * 9.0));
        let mut painted = self.skin(Part::Flesh, on, 0.55 + 0.45 * grain, fine);
        painted.rough = 0.50;
        painted
    }

    fn beak(&self, part: Part, on: Vec3, fine: f32) -> Painted {
        let mut painted = self.skin(part, on, 1.0, fine * 0.5);
        painted.rough = 0.36;
        painted.height = 0.05 * fine;
        if part == Part::Beak && on.z < 0.5 {
            // The nostril, a slit a little over the edge.
            let off = ((on.x - 0.17) / 0.055).hypot((on.y - 0.52) / 0.10);
            let hole = step(1.15, 0.75, off);
            painted.colour *= 1.0 - 0.86 * hole;
            painted.height -= 0.8 * hole;
        }
        if on.z > 0.5 {
            painted.colour = painted.colour.lerp(Vec3::new(0.16, 0.05, 0.045), 0.7);
        }
        // Dark where the halves meet.
        painted.colour *= 1.0 - 0.35 * step(0.90, 1.0, on.y) * f32::from(u8::from(on.z < 0.5));
        painted
    }

    fn quill(&self, on: Vec3, fine: f32) -> Painted {
        let slot = (on.z + 0.5) as usize;
        let Some(Some((seat, held))) = self.quills.get(slot) else {
            return self.plain(self.ground);
        };
        let Some((kind, _, under)) = seat.quill else {
            return self.plain(self.ground);
        };
        let slim = match kind {
            Kind::Hand => 6.0,
            Kind::Fore | Kind::Inner | Kind::Tail | Kind::Plume => 5.0,
            Kind::Thumb | Kind::HandCovert => 3.0,
            _ => 2.4,
        };
        let vane = Vane {
            along: on.x,
            aside: on.y.clamp(-1.0, 1.0),
            own: seat.own,
            wander: self
                .chance
                .noise(Vec3::new(on.x * slim * 2.0, on.y * 1.5, slot as f32 * 3.1))
                - 0.5,
            slim,
        };
        let mut painted = self.plain(self.ground);
        self.wear(&mut painted, held, &vane);
        let edge = vane.aside.abs();
        let barbs = ((vane.along * slim * 9.0 - edge * 3.0) * 6.0).det_sin();
        let shaft = step(0.10, 0.03, edge) * step(0.99, 0.90, vane.along);
        let rim = step(0.78, 0.97, edge.max(1.0 - (1.0 - vane.along) * slim * 0.7));
        // Its root lies in the shade of the feather over it.
        let deep = 0.72 + 0.30 * step(0.10, 0.60, vane.along);
        let light = deep * (0.95 + 0.10 * seat.own) + 0.035 * barbs + 0.05 * rim + 0.04 * fine;
        painted.colour *= light;
        let pale = painted.colour.lerp(Vec3::splat(0.30), 0.35);
        painted.colour = painted.colour.lerp(
            if under { pale } else { painted.colour * 0.62 },
            0.55 * shaft,
        );
        painted.height = 0.55 * shaft + 0.10 * barbs + 0.35 * (1.0 - edge * edge);
        painted
    }
}

pub(super) fn paint(
    animal: &Animal,
    bird: &Bird,
    shape: &Shape,
    sides: &[[f32; 2]; 4],
    net: &Net,
    side: u32,
) -> TextureMap {
    let size = side as usize;
    let facets: Vec<Option<Facet>> = net
        .triangles
        .iter()
        .map(|t| {
            let own = t.map(|corner| net.corners[corner as usize]);
            let points = own.map(|corner| usize::from(corner.0));
            Facet::of(
                own.map(|corner| corner.1 * side as f32),
                points,
                points.map(|point| net.points[point].at),
            )
        })
        .collect();
    let owner = lay(&facets, size);
    let painter = Painter::new(animal, bird, shape, sides);
    let glows = painter
        .dabs
        .iter()
        .any(|dab| matches!(dab.how, How::Glow | How::Ember));
    let count = size * size;
    let mut albedo = Vec::with_capacity(count * 4);
    let mut orm = Vec::with_capacity(count * 4);
    let mut heights = Vec::with_capacity(count);
    let mut glow = Vec::with_capacity(if glows { count * 4 } else { 0 });
    let wide = (2.0 * side as f32 / 1024.0).max(1.0);
    for (texel, &own) in owner.iter().enumerate() {
        let painted = facets
            .get(usize::from(own))
            .and_then(Option::as_ref)
            .map(|facet| {
                let on = Vec2::new((texel % size) as f32 + 0.5, (texel / size) as f32 + 0.5);
                let shares = facet.shares(on).map(|share| share.clamp(0.0, 1.0));
                let whole = shares.iter().sum::<f32>().recip();
                let points = facet.points.map(|point| &net.points[point]);
                let mixed = |of: &dyn Fn(usize) -> Vec3| {
                    (0..3).map(|k| of(k) * (shares[k] * whole)).sum::<Vec3>()
                };
                let place = mixed(&|k| points[k].on);
                let at = mixed(&|k| points[k].at);
                let way = facet.along(mixed(&|k| points[k].lie));
                let [fine, _] = strands(on, way, 6.0, wide);
                match points[0].part {
                    Part::Body => painter.body(place, at, fine),
                    Part::Leg => painter.leg(place, at, fine),
                    Part::Toe => {
                        let ring = place.x * 13.0;
                        let near = (ring - ring.floor() - 0.5).abs() * 2.0;
                        let claw = place.x > 1.04;
                        painter.skin(
                            Part::Toe,
                            place,
                            if claw { 1.0 } else { step(1.0, 0.7, near) },
                            fine,
                        )
                    }
                    Part::Web => painter.skin(Part::Web, place, 0.85, fine),
                    Part::Paddle => painter.paddle(place, fine),
                    Part::Flesh => painter.flesh(place, fine),
                    own @ (Part::Beak | Part::Chin) => painter.beak(own, place, fine),
                    Part::Quill => painter.quill(place, fine),
                }
            });
        let painted = painted.unwrap_or_else(|| painter.plain(painter.ground));
        let rgb = srgb(painted.colour.clamp(Vec3::ZERO, Vec3::ONE)) * 255.0;
        albedo.extend([rgb.x as u8, rgb.y as u8, rgb.z as u8, 255]);
        orm.extend([255, (painted.rough * 255.0) as u8, 0, 255]);
        heights.push(f64::from(painted.height));
        if glows {
            let rgb = srgb(painted.glow.clamp(Vec3::ZERO, Vec3::ONE)) * 255.0;
            glow.extend([rgb.x as u8, rgb.y as u8, rgb.z as u8, 255]);
        }
    }
    with_sizes(TextureMap {
        albedo,
        normal: height_to_normal(&heights, side, side, 0.11, BoundaryMode::Clamp),
        roughness: orm,
        emissive: glows.then_some(glow),
        width: side,
        height: side,
        mip_level_count: 1,
    })
}
