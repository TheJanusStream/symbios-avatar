//! The marks of the wild: a tiger's slashes, a zebra's bands, the rosettes of
//! the spotted cats, a fawn's dots and a grey horse's dapples, and the places
//! that go with them.
//!
//! Like every [`Place`] they are laid out on the neutral animal, a wolf in all
//! but name: a stripe that is to stand upright on a horse's neck stands upright
//! on a wolf's. Where a real coat has an edge these have one too, and where hair
//! of two colours grows into each other they are soft.

use std::sync::OnceLock;

use glam::Vec3;

use super::coat::{Place, Seen, Spot, cell, noise, step};
use super::hide::Hide;
use super::parts::Part;
use crate::det::DetMath;

/// Where one animal's marks lie: two of one coat with other numbers carry their
/// patches, spots and stripes elsewhere. Nought is the coat as it is shown.
#[derive(Debug)]
pub(super) struct Own {
    marks: u16,
    /// How far off its lumps are looked up.
    shift: Vec3,
    /// Its marks that are strewn, each kind found when it is first asked for.
    strewn: [OnceLock<Scatter>; 5],
}

impl Own {
    pub(super) fn of(marks: u16) -> Self {
        let far = |of: i32| 64.0 * cell(i32::from(marks), of, 11);
        Self {
            marks,
            shift: if marks == 0 {
                Vec3::ZERO
            } else {
                Vec3::new(far(1), far(2), far(3))
            },
            strewn: [const { OnceLock::new() }; 5],
        }
    }

    /// Soft lumps between nought and one, this animal's.
    pub(super) fn noise(&self, at: Vec3) -> f32 {
        noise(at + self.shift)
    }

    /// A number between nought and one for a cell, this animal's.
    pub(super) fn cell(&self, x: i32, y: i32, z: i32) -> f32 {
        cell(x, y, z + 101 * i32::from(self.marks))
    }

    /// How far along its stripes begin, in shares of the way to the next one.
    pub(super) fn turn(&self) -> f32 {
        self.shift.x.fract()
    }

    fn strewn(&self, kind: Strewn) -> &Scatter {
        if self.marks == 0 {
            Scatter::of(kind)
        } else {
            self.strewn[kind as usize].get_or_init(|| Scatter::strew(kind, self.marks))
        }
    }
}

/// The point the stripes of a haunch turn about, z and y: upright before it,
/// they lie down behind it and run on level down the leg.
const FAN: [f32; 2] = [-0.50, 0.64];

/// How far a place lies up the neck from the withers, along the neck.
fn up_the_neck(at: Vec3) -> f32 {
    (at.y - 0.76) * 0.70 + (at.z - 0.04) * 0.71
}

/// How far along the body a place lies for stripes that go across it: along the
/// trunk, up the neck before the withers and round the haunch behind the flank.
/// Every length is one of the neutral animal's skin.
fn across(at: Vec3) -> f32 {
    let [z, y] = FAN;
    if at.z < z {
        let (back, up) = (z - at.z, at.y - y);
        if up <= 0.0 {
            // Below the point it turned about, down the leg.
            return z - 0.55 + up;
        }
        return z - 0.35 * back.det_atan2(up);
    }
    let neck = step(-0.02, 0.22, at.z) * step(0.66, 0.84, at.y);
    at.z + neck * (up_the_neck(at) - at.z + 0.06)
}

/// How much of a leg a place is, none on the trunk.
fn on_leg(at: Vec3) -> f32 {
    step(0.60, 0.50, at.y)
}

/// How dark a stripe is that is `off` from its middle and `wide` to each side,
/// all in shares of the way to the next one.
fn line(off: f32, wide: f32) -> f32 {
    step(0.055, -0.055, off - wide)
}

/// How wide a slash is `along` it, nought at its root and one at its end.
fn slash(along: f32) -> f32 {
    if along >= 1.0 {
        0.0
    } else {
        (1.0 - along.max(0.0).det_powf(1.8)).max(0.0)
    }
}

/// A tiger's: long ones that run out to a point, from the spine down and from
/// the belly up between them, here and there one that opens into two.
fn slashes(seen: &Seen, own: &Own) -> f32 {
    let Seen {
        spot: Spot { part, on, at, out },
        face,
        head,
        wander,
        ..
    } = *seen;
    match part {
        Part::Tail => {
            let ring = (on.x * 50.0 + wander).det_sin() + 0.25 * on.y;
            return step(0.10, 0.45, ring).max(step(0.90, 0.95, on.x));
        }
        Part::Ear | Part::Foot | Part::Trunk => return 0.0,
        Part::Hide => {}
    }
    let head = step(0.35, 0.65, head);
    let mut much = 0.0f32;
    if head > 0.0 {
        // Arches over the brow that go on round the cheeks.
        let arch = (face.z + 0.35 * face.x + 0.10 * (face.y - 0.1) + wander * 0.03) / 0.105;
        let own = arch - arch.floor() - 0.5;
        let brow = step(0.05, 0.13, face.y);
        let ends = step(0.44, 0.36, face.z - 0.10 * brow) * step(-0.22, -0.14, face.y);
        // Broken where the brow meets the cheek and over the middle.
        let gap = step(0.03, 0.07, (face.y - 0.03).abs()) * step(0.004, 0.030, face.x);
        much = head * line(own.abs(), 0.17 + 0.05 * brow) * ends * gap;
        if head >= 1.0 {
            return much;
        }
    }
    let side = if at.x < 0.0 { 1 } else { 2 };
    let leg = on_leg(at);
    let drift = (own.noise(at * 5.0) - 0.5) * 0.085 + wander * 0.022;
    let along = (across(at) + drift) / 0.092 + own.turn();
    let from = along - along.floor();
    let stripe = along.floor() as i32;
    let chance = |of: i32| own.cell(stripe, side, of);
    // How far down the side: nought on the spine and one at the belly.
    let down = if at.z < FAN[0] && at.y < 0.72 {
        // On the haunch and the hind leg from behind forward.
        0.55 - 0.55 * out.z
    } else {
        (0.95 - at.y) / 0.44
    };
    let end = 0.52 + 0.55 * chance(1);
    let share = down / end;
    let off = (from - 0.5).abs();
    let wide = (0.15 + 0.09 * chance(2)) * slash(share);
    let first = if chance(3) > 0.55 && leg < 0.5 {
        // Open like the eye of a needle.
        let eye = 0.20 * step(0.10, 0.45, share) * step(1.05, 0.70, share);
        line((off - eye).abs(), wide * (1.0 - 2.0 * eye))
    } else {
        line(off, wide)
    };
    let rise = (1.15 - down) / (0.30 + 0.45 * chance(4));
    let second = line(from.min(1.0 - from), 0.13 * slash(rise));
    let trunk = first.max(second) * (1.0 - leg);
    let mut limb = 0.0;
    if leg > 0.0 {
        let along = (at.y + wander * 0.02) / 0.062;
        let off = along - along.floor() - 0.5;
        let chance = own.cell(along.floor() as i32, side, if at.z < -0.4 { 7 } else { 8 });
        // From behind and from within; the front of a foreleg stays clear.
        let round = 0.5 + 0.5 * out.z;
        let reach = if at.z < -0.4 { 1.15 } else { 0.55 };
        limb =
            leg * line(
                off.abs(),
                0.24 * slash(round / (reach * (0.6 + 0.5 * chance))),
            ) * step(0.10, 0.16, at.y);
    }
    much.max((1.0 - head) * trunk.max(limb))
}

/// A zebra's: broad ones that go all the way round, upright on neck and trunk,
/// leaning back over the haunch and level down the legs, and fine ones that run
/// together toward the nose.
fn bands(seen: &Seen, own: &Own) -> f32 {
    const TURN: f32 = std::f32::consts::TAU;
    let Seen {
        spot: Spot { part, on, at, out },
        face,
        head,
        wander,
        ..
    } = *seen;
    let dark = |wave: f32| step(-0.10, 0.28, wave);
    match part {
        Part::Tail => return dark((on.x * TURN * 7.0).det_sin()),
        Part::Ear => return (1.0 - on.z) * step(0.60, 0.66, on.x) * step(0.95, 0.89, on.x),
        Part::Foot | Part::Trunk => return 0.0,
        Part::Hide => {}
    }
    // Two patterns half and half would be grey.
    let head = step(0.42, 0.58, head);
    let mut much = 0.0f32;
    if head > 0.0 {
        let narrow = (0.225 - 0.115 * step(0.30, 0.80, face.z)).max(0.05);
        let front = (face.x / narrow * TURN * 2.1).det_cos();
        let side = ((face.z * 0.75 + face.y * 1.0 + wander * 0.02) * TURN * 8.5).det_sin();
        let up = step(0.10, 0.55, out.y);
        much = head * (dark(front) * up).max(dark(side) * (1.0 - up));
        if head >= 1.0 {
            return much;
        }
    }
    let [z, y] = FAN;
    let drift = (own.noise(at * 4.0) - 0.5) * 0.7 + wander * 0.25 + own.turn();
    let behind = at.z < z;
    let mut along = across(at);
    // Broad over the haunch and closer down the leg.
    along = if behind && at.y < y {
        (z - 0.55) / 0.098 + (at.y - y) / 0.056
    } else {
        along / 0.098
    };
    if !behind {
        let leg = step(0.64, 0.50, at.y) * step(-0.28, -0.12, at.z);
        along += ((at.y - 0.58) / 0.052 - along) * leg;
    }
    let under = step(-0.55, -0.85, out.y) * step(0.40, 0.48, at.y);
    let body = dark(((along + drift) * TURN).det_sin()) * (1.0 - 0.8 * under);
    much.max((1.0 - head) * body)
}

/// One mark of a [`Scatter`].
#[derive(Clone, Copy, Debug)]
struct Mark {
    at: Vec3,
    /// How far it reaches, in shares of the withers' height.
    size: f32,
    /// Whether it is on the trunk and large enough to be open.
    open: bool,
}

/// How marks are strewn over the hide.
#[derive(Clone, Copy, Debug)]
enum Strewn {
    /// A leopard's: close, small on the legs and the face.
    Rosettes,
    /// A snow leopard's: large and far apart.
    Clouds,
    /// A fawn's: small, over the back and the flanks.
    Dots,
    /// A grey horse's: round and close.
    Dapples,
    /// A giraffe's: large ones that fill the skin.
    Tiles,
}

/// Marks strewn evenly over the neutral hide, no two too near each other, and
/// no two sides alike.
#[derive(Debug)]
struct Scatter {
    marks: Vec<Mark>,
    /// The marks that may reach into each cell of a grid.
    near: Vec<Vec<u16>>,
}

/// The grid's cells: how wide, where the first begins, how many a way.
const CELL: f32 = 0.08;
const FROM: Vec3 = Vec3::new(-0.40, -0.08, -1.12);
const CELLS: [usize; 3] = [10, 20, 26];

fn grid(at: Vec3) -> [i32; 3] {
    let own = (at - FROM) / CELL;
    [own.x as i32, own.y as i32, own.z as i32]
}

impl Scatter {
    fn of(kind: Strewn) -> &'static Self {
        static ALL: [OnceLock<Scatter>; 5] = [const { OnceLock::new() }; 5];
        ALL[kind as usize].get_or_init(|| Self::strew(kind, 0))
    }

    fn strew(kind: Strewn, marks: u16) -> Self {
        let hide = Hide::get();
        let salt = kind as i32 + 1 + 8 * i32::from(marks);
        let mut order: Vec<usize> = (0..hide.points.len())
            .filter(|&point| hide.level[point] == 0.0)
            .collect();
        // The same order everywhere: by a number of each point's own.
        let own = |point: usize| (cell(point as i32, salt, 5) * 65535.0) as u32;
        order.sort_by_key(|&point| (own(point), point));
        let mut marks: Vec<Mark> = Vec::new();
        // How far apart they stand there, how large one is, and whether open.
        let apart = |at: Vec3| -> Option<(f32, f32, bool)> {
            let neck = up_the_neck(at);
            let face = neck > 0.40;
            let limb = on_leg(at);
            let trunk = at.y > 0.62 && neck < 0.16;
            let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
            match kind {
                Strewn::Rosettes if face => Some((0.036, 0.0095, false)),
                Strewn::Rosettes if trunk => Some((0.067, 0.0315, true)),
                Strewn::Rosettes => {
                    Some((mix(0.056, 0.042, limb), mix(0.019, 0.0145, limb), false))
                }
                Strewn::Clouds if face => Some((0.042, 0.0125, false)),
                Strewn::Clouds if trunk => Some((0.116, 0.053, true)),
                Strewn::Clouds => Some((mix(0.080, 0.062, limb), mix(0.028, 0.021, limb), false)),
                Strewn::Dots => {
                    let there = at.y > 0.66 && neck < 0.12 && at.z > -0.93;
                    there.then_some((0.074, 0.0165, false))
                }
                // As wide as they stand apart: the net between them is what is seen.
                Strewn::Dapples => (at.y > 0.38).then_some((0.054, 0.054, false)),
                Strewn::Tiles => {
                    let gap = if face { 0.042 } else { mix(0.086, 0.052, limb) };
                    Some((gap, 0.110, false))
                }
            }
        };
        for point in order {
            let at = hide.points[point];
            let Some((gap, size, open)) = apart(at) else {
                continue;
            };
            if marks.iter().all(|other| other.at.distance(at) > gap) {
                let size = size * (0.86 + 0.28 * cell(point as i32, salt, 6));
                marks.push(Mark { at, size, open });
            }
        }
        let mut near = vec![Vec::new(); CELLS.iter().product()];
        for (i, mark) in marks.iter().enumerate() {
            // A border is uneven by up to a third.
            let reach = Vec3::splat(mark.size * 1.4);
            let [low, high] = [grid(mark.at - reach), grid(mark.at + reach)];
            for x in low[0]..=high[0] {
                for y in low[1]..=high[1] {
                    for z in low[2]..=high[2] {
                        if let Some(own) = Self::place([x, y, z]) {
                            near[own].push(i as u16);
                        }
                    }
                }
            }
        }
        Self { marks, near }
    }

    fn place(at: [i32; 3]) -> Option<usize> {
        let inside = (0..3).all(|k| at[k] >= 0 && at[k] < CELLS[k] as i32);
        inside.then(|| (at[0] as usize * CELLS[1] + at[1] as usize) * CELLS[2] + at[2] as usize)
    }

    /// How far the nearest two marks' middles are, in shares of their reach.
    fn two(&self, at: Vec3) -> [f32; 2] {
        let near = Self::place(grid(at)).map_or(&[][..], |own| &self.near[own]);
        near.iter()
            .map(|&i| &self.marks[usize::from(i)])
            .map(|mark| mark.at.distance(at) / mark.size)
            .fold(
                [2.0; 2],
                |[a, b], own| {
                    if own < a { [own, a] } else { [a, b.min(own)] }
                },
            )
    }

    /// The nearest mark's middle from a place, in shares of how far it reaches,
    /// and whether it is an open one.
    fn nearest(&self, at: Vec3) -> (f32, bool) {
        let near = Self::place(grid(at)).map_or(&[][..], |own| &self.near[own]);
        near.iter()
            .map(|&i| {
                let mark = &self.marks[usize::from(i)];
                (mark.at.distance(at) / mark.size, mark.open)
            })
            .fold((f32::MAX, false), |a, b| if b.0 < a.0 { b } else { a })
    }
}

/// How dark a spot is by `strewn`'s marks: a ring where they are open, broken in
/// a place or two, a full round where not. `heart` asks for what is within the
/// ring instead.
fn ringed(seen: &Seen, own: &Own, kind: Strewn, heart: bool) -> f32 {
    let Spot { part, on, at, .. } = seen.spot;
    let soft = if matches!(kind, Strewn::Clouds) {
        0.13
    } else {
        0.07
    };
    match part {
        // Marks across the top of it that close to rings at its end.
        Part::Tail => {
            if heart {
                return 0.0;
            }
            let rings = if matches!(kind, Strewn::Clouds) {
                8.0
            } else {
                11.0
            };
            let wave = (on.x * rings * std::f32::consts::TAU).det_sin() + 0.35 * on.y;
            let gaps = own.noise(at * 26.0) * step(0.75, 0.45, on.x);
            return step(0.15, 0.55, wave - gaps * 0.7).max(step(0.92, 0.97, on.x));
        }
        Part::Ear | Part::Trunk => return 0.0,
        // The toes have a few small ones of their own.
        Part::Foot => {
            let spot = own.noise(at * 46.0) * (1.0 - on.x);
            return if heart { 0.0 } else { step(0.66, 0.74, spot) };
        }
        Part::Hide => {}
    }
    let (off, open) = own.strewn(kind).nearest(at);
    if off > 1.6 {
        return 0.0;
    }
    let off = off + (own.noise(at * 24.0) - 0.5) * 0.42;
    if !open {
        return if heart {
            0.0
        } else {
            step(1.0 + soft, 1.0 - soft, off)
        };
    }
    let within = step(0.60 + soft, 0.60 - soft, off);
    if heart {
        return within;
    }
    let broken = step(0.58, 0.66, own.noise(at * 23.0 + Vec3::splat(9.0)));
    step(1.0 + soft, 1.0 - soft, off) * (1.0 - within) * (1.0 - broken)
}

/// Lumps of a slow noise over a share of the skin, as large as a head. Another
/// share is another animal: its patches lie elsewhere.
fn pied(at: Vec3, own: &Own, share: f32) -> f32 {
    let shift = share * 31.0;
    // Turned out of the axes the noise is made on, and each side its own.
    let turned = Vec3::new(
        at.x * 2.6 + at.z * 0.45 + 7.3 + shift,
        at.y * 1.05 - at.z * 0.35 + 2.1,
        at.z + at.y * 0.30 + 4.4 - shift * 0.7,
    );
    let lump = own.noise(turned * 3.1) * 0.86 + own.noise(turned * 8.3) * 0.14;
    let line = 0.78 - share * 0.56;
    step(line - 0.013, line + 0.013, lump)
}

/// How much of one of this file's places a spot is.
pub(super) fn much(place: Place, seen: &Seen, own: &Own) -> f32 {
    let Seen {
        spot,
        face,
        head,
        wander,
        ..
    } = *seen;
    let Spot { part, on, at, out } = spot;
    let hide = part == Part::Hide;
    let body = if hide { 1.0 - head } else { 0.0 };
    let foot = part == Part::Foot;
    match place {
        Place::Below => {
            let inward = -out.x * at.x.signum() + wander * 0.10;
            // Down a leg's inside it runs out before the foot, which has none.
            let legs = step(0.30, 0.70, inward) * step(0.66, 0.54, at.y) * step(0.14, 0.32, at.y);
            let belly = step(-0.05, -0.50, out.y + wander * 0.15)
                * step(0.70, 0.62, at.y + at.z * 0.1)
                * step(0.40, 0.48, at.y);
            // The front of a knee looks down as a belly does, and is a leg's.
            let knee = step(0.075, 0.105, at.x.abs()) * step(-0.40, -0.47, at.z);
            let belly = belly * (1.0 - knee);
            let throat = step(-0.15, -0.65, out.y + wander * 0.15) * step(0.04, 0.16, at.z);
            body * legs.max(belly).max(throat)
        }
        Place::Slashes => slashes(seen, own),
        Place::Bands => bands(seen, own),
        Place::Rosettes => ringed(seen, own, Strewn::Rosettes, false),
        Place::RosetteHearts => ringed(seen, own, Strewn::Rosettes, true),
        Place::Clouds => ringed(seen, own, Strewn::Clouds, false),
        Place::CloudHearts => ringed(seen, own, Strewn::Clouds, true),
        Place::Dots => {
            if !hide {
                return 0.0;
            }
            let (off, _) = own.strewn(Strewn::Dots).nearest(at);
            body * step(1.12, 0.80, off)
        }
        Place::Dapples => {
            if !hide {
                return 0.0;
            }
            // Light but for a net of dark lines, here clear and there faint.
            let [first, second] = own.strewn(Strewn::Dapples).two(at);
            let round = step(-0.15, 0.95, second - first + wander * 0.5);
            let faint = 0.75 * step(0.35, 0.65, own.noise(at * 3.4));
            body * (round + (1.0 - round) * faint) * step(0.40, 0.62, at.y)
        }
        Place::Plume(..) => 0.0,
        Place::Tiles => {
            if !hide {
                return 0.0;
            }
            // Edges a little uneven, and none on the shanks and the muzzle.
            let off = (own.noise(at * 30.0) - 0.5) * 0.030;
            let [first, second] = own.strewn(Strewn::Tiles).two(at + Vec3::splat(off));
            let line = 0.10 + 0.07 * step(0.40, 0.70, own.noise(at * 6.0));
            step(line - 0.035, line + 0.035, second - first)
                * step(0.16, 0.26, at.y)
                * (1.0 - head * step(0.42, 0.62, face.z))
        }
        Place::Pied(share) => pied(at, own, share),
        Place::Blotches(share) => {
            let at = Vec3::new(at.x * 1.4 - 5.7, at.y * 1.1 + at.z * 0.3, at.z + 8.2);
            let lump = own.noise(at * 4.6) * 0.70 + own.noise(at * 11.0) * 0.30;
            step(0.675 - share * 0.5, 0.725 - share * 0.5, lump)
        }
        Place::Goggles => {
            if head == 0.0 {
                return 0.0;
            }
            // From the inner end of the brow out and down over the cheekbone.
            let off = face - Vec3::new(0.185, 0.052, 0.475);
            let run = off.dot(Vec3::new(0.30, -0.78, -0.55));
            let rest = (off.length_squared() - run * run).max(0.0).sqrt();
            let near = Vec3::new(run / 0.150, rest / 0.092, 0.0).length();
            head * step(1.08, 0.94, near + wander * 0.10)
        }
        Place::Yoke => {
            if foot {
                return if at.z > -0.4 { 1.0 } else { 0.0 };
            }
            let off = (at.z - 0.035).abs() + wander * 0.04;
            let band = step(0.0, -0.035, off - 0.085 - (0.95 - at.y).max(0.0) * 0.30);
            let leg = step(0.60, 0.54, at.y) * step(-0.36, -0.30, at.z);
            body * band.max(leg)
        }
        Place::Hindlegs(high) => {
            if at.z >= -0.40 {
                return 0.0;
            }
            if foot {
                return 1.0;
            }
            body * step(high + 0.045, high - 0.045, at.y + wander * 0.05)
        }
        Place::Rump(size) => {
            if part == Part::Tail {
                return step(0.15, -0.35, on.y + wander * 0.3);
            }
            let off = Vec3::new(at.x * 1.1, (at.y - 0.80) * 0.72, at.z + 0.90).length();
            body * step(1.10, 0.92, off / size + wander * 0.12) * step(0.45, 0.10, out.z)
        }
        Place::Cross(wide) => {
            let off = (at.z - 0.03 + wander * 0.03).abs();
            body * step(wide * 1.35, wide * 0.75, off) * step(0.60, 0.72, at.y)
        }
        Place::Crest(wide) => {
            let narrow = step(wide * 1.3, wide * 0.8, at.x.abs() + wander * 0.02);
            let ahead = step(-0.06, 0.02, at.z) * step(0.20, 0.08, face.z);
            if !hide {
                return 0.0;
            }
            narrow * ahead * step(-0.05, 0.30, out.y)
        }
        Place::Neck => {
            let along = up_the_neck(at) + wander * 0.07;
            body * step(0.04, 0.15, along)
        }
        Place::Snout(from) => head * step(from - 0.055, from + 0.055, face.z + wander * 0.07),
        Place::Flank => {
            let high = at.y + at.z * 0.06 + wander * 0.04;
            body * step(0.555, 0.585, high)
                * step(0.665, 0.635, high)
                * step(-0.66, -0.56, at.z)
                * step(0.02, -0.08, at.z)
        }
        Place::Belt(middle) => {
            let off = (at.z - middle).abs() + wander * 0.05;
            let leg = if middle > -0.15 {
                step(0.60, 0.54, at.y) * step(-0.36, -0.30, at.z)
            } else {
                0.0
            };
            if foot {
                return if middle > -0.15 && at.z > -0.4 {
                    1.0
                } else {
                    0.0
                };
            }
            body * step(0.150, 0.125, off).max(leg)
        }
        Place::EarSpots => {
            if part != Part::Ear {
                return 0.0;
            }
            let off = Vec3::new((on.x - 0.50) / 0.24, on.y / 0.62, 0.0).length();
            (1.0 - on.z) * step(1.15, 0.80, off)
        }
        Place::Lines => {
            // Five a side, that run out before the haunch and on the neck.
            let round = (at.y + 0.45 * out.y * at.x.abs()) / 0.082 + wander * 0.8;
            let ends = step(-0.92, -0.78, at.z) * step(0.24, 0.10, at.z);
            body * step(-0.15, 0.40, (round * std::f32::consts::TAU).det_cos())
                * ends
                * step(0.52, 0.60, at.y)
        }
        _ => super::wilds::much(place, seen),
    }
}

#[cfg(test)]
mod tests {
    use super::super::coat::Chart;
    use super::super::parts::Foot;
    use super::super::species::ALL;
    use super::super::{build::neutral, coats};
    use super::*;

    #[test]
    fn marks_of_one_kind_keep_their_distance() {
        for (kind, least) in [
            (Strewn::Rosettes, 0.036),
            (Strewn::Clouds, 0.042),
            (Strewn::Dots, 0.074),
            (Strewn::Dapples, 0.054),
        ] {
            let marks = &Scatter::of(kind).marks;
            assert!(marks.len() > 40, "{kind:?} has {} marks", marks.len());
            for (i, one) in marks.iter().enumerate() {
                for other in &marks[..i] {
                    let apart = one.at.distance(other.at);
                    assert!(apart > least, "{kind:?}: two marks {apart} apart");
                }
            }
        }
    }

    #[test]
    fn every_coat_a_species_wears_is_listed_once() {
        let names: Vec<&str> = coats::ALL.iter().map(|coat| coat.name).collect();
        for (i, name) in names.iter().enumerate() {
            assert!(!names[..i].contains(name), "two coats are called {name}");
        }
        for species in &ALL {
            for coat in species.coats {
                assert!(names.contains(&coat.name), "{} is not listed", coat.name);
            }
        }
    }

    #[test]
    fn every_stroke_of_every_coat_lies_somewhere_and_not_everywhere() {
        let model = neutral([Foot::Paw; 2], false);
        // A bird's are laid on feathers there are none of here.
        let of = |name| coats::fitting(crate::animal::species::named(name).expect("known"));
        for coat in of("wolf").into_iter().chain(of("elephant")) {
            // Some places are there only on who has the hair for them.
            let wearer = ALL
                .iter()
                .filter(|own| own.coats.iter().any(|worn| worn.name == coat.name))
                .max_by(|a, b| {
                    (a.hair.mane + a.hair.plumes).total_cmp(&(b.hair.mane + b.hair.plumes))
                })
                .expect("somebody wears it");
            for marks in [0, 7, 4711, 60_000] {
                let chart = Chart::new(&wearer.hair, wearer.nose, marks);
                let seen: Vec<Seen> = (0..model.points.len())
                    .map(|point| {
                        let (part, on) = model.at[point];
                        chart.see(Spot {
                            part,
                            on,
                            at: model.points[point],
                            out: model.normals[point],
                        })
                    })
                    .collect();
                for stroke in coat.strokes {
                    // One is of single hairs, one no more than the rims of scales.
                    if matches!(stroke.place, Place::Ticks | Place::Mail) {
                        continue;
                    }
                    let much: Vec<f32> = seen
                        .iter()
                        .map(|own| chart.much(stroke.place, own))
                        .collect();
                    let what = format!("{:?} of {} at {marks}", stroke.place, coat.name);
                    assert!(
                        much.iter().all(|much| (0.0..=1.0001).contains(much)),
                        "{what} is no share"
                    );
                    assert!(much.iter().any(|&much| much > 0.5), "{what} is nowhere");
                    assert!(much.iter().any(|&much| much < 0.5), "{what} is everywhere");
                }
            }
        }
    }

    /// Two cows of one coat are not the same cow, and one is itself every time.
    #[test]
    fn marks_lie_elsewhere_on_another_animal() {
        let model = neutral([Foot::Paw; 2], false);
        let hair = &super::super::species::COW.hair;
        let laid = |place: Place, marks: u16| -> Vec<f32> {
            let chart = Chart::new(hair, super::super::species::COW.nose, marks);
            (0..model.points.len())
                .map(|point| {
                    let (part, on) = model.at[point];
                    let (at, out) = (model.points[point], model.normals[point]);
                    chart.much(place, &chart.see(Spot { part, on, at, out }))
                })
                .collect()
        };
        for place in [
            Place::Pied(0.5),
            Place::Patches(0.4),
            Place::Blotches(0.4),
            Place::Spots,
            Place::Stripes,
            Place::Slashes,
            Place::Bands,
            Place::Rosettes,
            Place::Clouds,
            Place::Dots,
            Place::Dapples,
        ] {
            let [one, same, other] = [7, 7, 8].map(|marks| laid(place, marks));
            assert!(one == same, "{place:?} is not itself again");
            let moved = one
                .iter()
                .zip(&other)
                .filter(|(a, b)| (*a - *b).abs() > 0.3);
            let share = moved.count() as f32 / one.len() as f32;
            assert!(share > 0.02, "{place:?} moved on {share} of the skin");
        }
    }
}
