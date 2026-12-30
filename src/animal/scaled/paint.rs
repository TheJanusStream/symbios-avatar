//! The sheet of an animal with scales: colour, relief and gloss, scale by scale.
//!
//! A scale is not a mesh of lines over the skin. Each lies with its root under
//! the one before it and its rear edge free over the next, rises along its length
//! and is of one colour, with shade where the next one covers it. They are laid
//! out along the skin itself, in rows across the body, closer where it is thin.

use std::cell::RefCell;

use glam::{Vec2, Vec3};
use symbios_texture::generator::TextureMap;
use symbios_texture::normal::{BoundaryMode, height_to_normal};

use super::super::Animal;
use super::super::coat::{self, Chart, Ink, Place, noise, step};
use super::super::marks::Own;
use super::super::page::{Page, SKULL};
use super::super::paint::{Facet, lay};
use super::super::parts::Part as Kind;
use super::super::sculpt::{HeadFrame, mouth_at, mouth_corner};
use super::super::sizes::with_sizes;
use super::Scaly;
use super::body::way;
use super::coat::{Patch, Spot, leaf, seeds};
use super::dino::{plumes, skin};
use super::net::{Net, Part};
use super::shape::Shape;
use crate::texture::shade::srgb;

/// How the scales of the flank are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cells {
    /// Round grains side by side: a gecko's.
    Beads,
    /// Each over the next, pointed, with a keel: a dragon's.
    Keeled,
    /// Square plates in straight rows: a crocodile's.
    Plates,
    /// A tortoise's: large shields on the shell and grains elsewhere.
    Shell,
    /// None: a salamander's wet skin.
    Smooth,
    /// Small ones of any form that fit into each other, with large round ones
    /// strewn among them: a dinosaur's.
    Mosaic,
    /// No scales but down, on all but feet and face: a raptor's in feathers.
    Down,
}

/// How the scales are, in withers' heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scales {
    /// What they are on the flank.
    pub cells: Cells,
    /// How long one is.
    pub size: f32,
    /// How much larger they are along the back.
    pub back: f32,
    /// How long a shield across the belly is, or nought for none.
    pub belly: f32,
    /// How far they stand out.
    pub relief: f32,
    /// How much they shine.
    pub gloss: f32,
}

/// What a texel is painted.
struct Painted {
    colour: Vec3,
    height: f32,
    rough: f32,
}

/// A place on one of its scales.
#[derive(Clone, Copy, Debug)]
struct Scale {
    /// How far along it from its root to its free edge, and how far across.
    on: [f32; 2],
    /// How high the skin stands, and how light it is.
    high: f32,
    light: f32,
    /// A number of its own.
    own: f32,
    /// How far off its middle lies, along and round, in scales.
    off: Vec2,
    /// Whether all of it is one scale with one colour.
    whole: bool,
}

/// From how far round the belly's shields lie on the trunk.
const BELLY: f32 = 0.79;

/// How thick the body is along its line: what scales shrink with.
struct Along {
    /// How far along in withers' heights, in the line's own numbers, how much of
    /// a flank's scale one is there, and how many of those lie before.
    rows: Vec<[f32; 4]>,
}

impl Along {
    fn of(shape: &Shape) -> Self {
        const FINE: usize = 96;
        let marks = shape.marks();
        let girth = |s: f32| {
            let own = shape.section(s);
            own.reach[0] + own.reach[1] + 2.0 * own.wide
        };
        let at = |k: usize| marks[3] * k as f32 / FINE as f32;
        let most = (0..=FINE).map(|k| girth(at(k))).fold(0.01, f32::max);
        let mut rows: Vec<[f32; 4]> = Vec::with_capacity(FINE + 1);
        for k in 0..=FINE {
            let s = at(k);
            let small = (girth(s) / most).clamp(0.0, 1.0).sqrt().max(0.30);
            let before = rows
                .last()
                .map_or(0.0, |own| own[3] + (s - own[0]) * 2.0 / (small + own[2]));
            rows.push([s, way(marks, s), small, before]);
        }
        Self { rows }
    }

    /// How much of a flank's scale one is there, how many of them lie before, and
    /// how fast the line's own numbers run.
    fn at(&self, s: f32) -> [f32; 3] {
        let whole = self.rows[1][0];
        let k = ((s / whole).max(0.0) as usize).min(self.rows.len() - 2);
        let (a, b) = (self.rows[k], self.rows[k + 1]);
        let share = (s - a[0]) / whole;
        [
            a[2] + (b[2] - a[2]) * share.min(1.0),
            a[3] + (b[3] - a[3]) * share,
            (b[1] - a[1]) / whole,
        ]
    }
}

/// Scales that lie over each other, `u` rows toward the head and `v` across.
fn keeled(own: &Own, u: f32, v: f32) -> Scale {
    let row = u.floor() as i32;
    // The one whose root lies furthest to the front covers those behind it.
    for root in (row..=row + 2).rev() {
        let shift = 0.5 * root.rem_euclid(2) as f32;
        let column = (v - shift).round();
        let x = (v - shift - column) * 2.0;
        let t = (root as f32 - u) / 1.72;
        if !(0.0..leaf(x)).contains(&t) {
            continue;
        }
        let on = t / leaf(x);
        let keel = step(0.26, 0.0, x.abs());
        let chance = own.cell(root, column as i32, 3);
        return Scale {
            on: [on, x],
            high: 0.16 + 0.74 * on * (1.0 - 0.42 * x * x) + 0.22 * keel * step(0.1, 0.5, on),
            light: (0.56 + 0.46 * step(0.22, 0.72, on)) * (0.90 + 0.20 * chance) + 0.09 * keel
                - 0.20 * step(0.90, 1.0, on),
            own: chance,
            off: Vec2::new(root as f32 - 0.95 - u, column + shift - v),
            whole: true,
        };
    }
    Scale {
        on: [0.0, 1.0],
        high: 0.0,
        light: 0.55,
        own: 0.5,
        off: Vec2::ZERO,
        whole: false,
    }
}

/// Grains side by side.
fn beads(own: &Own, u: f32, v: f32, loose: f32) -> Scale {
    let [near, second, chance] = seeds(own, Vec3::new(u, v, 0.0), loose);
    let edge = step(0.0, 0.26, second - near);
    let round = (1.0 - (near / 0.62).powi(2)).max(0.0).sqrt();
    Scale {
        on: [0.5, near],
        high: 0.25 * edge + 0.75 * round * edge,
        light: (0.60 + 0.42 * edge) * (0.90 + 0.20 * chance),
        own: chance,
        off: Vec2::ZERO,
        whole: false,
    }
}

/// Down that lies over itself toward the tail, `u` tufts toward the head.
fn down(own: &Own, u: f32, v: f32) -> Scale {
    let tuft = keeled(own, u, v);
    let [on, x] = tuft.on;
    // Barbs that run out from the shaft and back.
    let barbs = noise(Vec3::new(
        (u + 0.55 * x.abs()) * 9.0,
        v * 2.6,
        5.0 + tuft.own * 7.0,
    ));
    Scale {
        high: 0.10 + 0.34 * on * (1.0 - 0.5 * x * x) + 0.30 * barbs,
        light: (0.66 + 0.34 * step(0.10, 0.75, on))
            * (0.92 + 0.14 * tuft.own)
            * (0.84 + 0.32 * barbs),
        ..tuft
    }
}

/// A dinosaur's.
fn mosaic(own: &Own, u: f32, v: f32) -> Scale {
    let [high, light, chance, off] = skin::mosaic(own, u, v);
    Scale {
        on: [0.5, off],
        high,
        light,
        own: chance,
        off: Vec2::ZERO,
        whole: false,
    }
}

/// Plates in straight rows, each with as much of a keel.
fn plates(own: &Own, u: f32, v: f32, keel: f32) -> Scale {
    let row = u.floor();
    let (x, y) = (u - row - 0.5, v - v.round());
    let chance = own.cell(row as i32, v.round() as i32, 3);
    let (x2, y2) = (x.abs() * 2.0, y.abs() * 2.0);
    let edge = step(0.98, 0.76, x2.max(y2) + 0.10 * x2 * y2);
    let ridge = keel * step(0.42, 0.0, y2) * step(1.0, 0.5, x2);
    Scale {
        on: [0.5 - x, y * 2.0],
        high: edge * (0.62 + 0.10 * chance) + 0.36 * ridge,
        light: (0.52 + 0.48 * edge) * (0.90 + 0.20 * chance) + 0.10 * ridge,
        own: chance,
        off: Vec2::new(-x, -y),
        whole: true,
    }
}

/// How far round a shell its rim begins, and where its belly does.
const RIM: [f32; 2] = [0.44, 0.60];

/// The shields of a shell: five down the middle, four on either side of them set
/// off by half of one, and eleven small ones along the rim. Each is a low hill
/// with the rings of its years round it.
fn shell(own: &Own, along: f32, round: f32) -> Scale {
    let ends = along.min(1.0 - along);
    if ends < 0.075 && round < RIM[0] {
        // The rim runs round before and behind as well.
        let v = round * 9.0;
        let b = 1.0 - 2.0 * ends / 0.075;
        return hill(own, [v.floor(), 4.0], 2.0 * (v - v.floor()) - 1.0, b, 3.0);
    }
    let u = (along - 0.075) / 0.85 * 5.0;
    let saw = |u: f32| ((u - u.floor()) * 2.0 - 1.0).abs();
    // Where the middle ones end runs in points toward the seams of the others.
    let inner = 0.185 - 0.045 * saw(u);
    let (cell, row, a, b, rings) = if round < inner {
        (
            u.floor(),
            0,
            2.0 * (u - u.floor()) - 1.0,
            round / inner,
            5.0,
        )
    } else if round < RIM[0] {
        let v = (u - 0.5).floor().clamp(0.0, 3.0);
        let a = match v as i32 {
            // The first and the last reach the rim.
            0 => 1.0 - (1.5 - u) / 0.75,
            3 => (u - 3.5) / 0.75 - 1.0,
            _ => 2.0 * (u - 0.5 - v) - 1.0,
        };
        let b = 2.0 * (round - inner) / (RIM[0] - inner) - 1.0;
        (v, 1, a, b, 5.0)
    } else if round < RIM[1] {
        let v = along * 11.0;
        let b = 2.0 * (round - RIM[0]) / (RIM[1] - RIM[0]) - 1.0;
        (v.floor(), 2, 2.0 * (v - v.floor()) - 1.0, b, 3.0)
    } else {
        let v = along * 4.0;
        let b = 2.0 * (round - RIM[1]) / (1.0 - RIM[1]) - 1.0;
        (v.floor(), 3, 2.0 * (v - v.floor()) - 1.0, b, 3.0)
    };
    hill(own, [cell, row as f32], a, b, rings)
}

/// One of them, `a` along it and `b` across from its middle.
fn hill(own: &Own, [cell, row]: [f32; 2], a: f32, b: f32, rings: f32) -> Scale {
    let far = a.abs().max(b.abs());
    let chance = own.cell(cell as i32, row as i32, 33);
    let edge = step(0.985, 0.90, far);
    let wave = (far * rings - (far * rings).floor() - 0.5).abs() * 2.0;
    let ring = step(0.30, 0.0, wave) * step(0.25, 0.45, far);
    Scale {
        on: [far, 0.6],
        high: edge * (0.55 + 0.45 * (1.0 - far * far)) - 0.16 * ring,
        light: (0.42 + 0.58 * edge) * (0.90 + 0.16 * chance) * (1.0 - 0.20 * ring)
            + 0.10 * (1.0 - far),
        own: chance,
        off: Vec2::ZERO,
        whole: false,
    }
}

/// Shields right across a belly, one behind another.
fn across(own: &Own, u: f32) -> Scale {
    let row = u.floor();
    let t = 1.0 - (u - row);
    let edge = step(0.0, 0.10, t) * step(1.0, 0.94, t);
    let chance = own.cell(row as i32, 0, 21);
    Scale {
        on: [t, 0.6],
        high: (0.30 + 0.50 * t) * edge,
        light: (0.70 + 0.30 * step(0.0, 0.35, t)) * (0.95 + 0.10 * chance) * (0.82 + 0.18 * edge),
        own: chance,
        off: Vec2::new(row + 0.5 - u, 0.0),
        whole: false,
    }
}

/// A place of the skin as the net has it between its points.
#[derive(Clone, Copy, Debug)]
struct Texel {
    part: Part,
    on: Vec3,
    lay: Vec2,
    at: Vec3,
    /// The same place on the neutral animal, and which way it faces.
    kin: Vec3,
    out: Vec3,
}

/// Which scale was painted last, and how much of each stroke it has.
type Last = (Option<(Part, f32)>, Vec<f32>);

struct Painter<'a> {
    animal: &'a Animal,
    scales: Scales,
    chart: Chart,
    own: Own,
    inks: [Vec3; 5],
    head: HeadFrame,
    /// How large the shield on its cheek is.
    cheek: f32,
    /// Whether what stands on it is a dinosaur's bone.
    weathered: bool,
    /// Where the left nostril is on the skin, in the head's shares.
    nostril: Vec3,
    along: Along,
    /// The scale painted last, and how much of each stroke it has.
    last: RefCell<Last>,
}

impl Painter<'_> {
    fn ink(&self, ink: Ink) -> Vec3 {
        self.inks[ink as usize]
    }

    fn page(&self) -> &Page {
        &self.animal.page
    }

    /// The scale at a place, and how long and how wide it is.
    fn scale(&self, texel: &Texel) -> (Scale, Vec2) {
        let Texel { part, on, lay, .. } = *texel;
        let Scales {
            cells,
            size,
            back,
            belly,
            ..
        } = self.scales;
        let none = Scale {
            on: [0.5, 0.5],
            high: 0.4,
            light: 1.0,
            own: 0.5,
            off: Vec2::ZERO,
            whole: false,
        };
        if cells == Cells::Smooth {
            return (none, Vec2::splat(size));
        }
        let of = |u: f32, v: f32, keel: f32| match cells {
            Cells::Beads | Cells::Shell => beads(&self.own, u, v, 0.55),
            Cells::Plates => plates(&self.own, u, v, keel),
            Cells::Mosaic => mosaic(&self.own, u, v),
            Cells::Down => down(&self.own, u, v),
            _ => keeled(&self.own, u, v),
        };
        match part {
            Part::Body if on.x > 2.92 => (self.of_head(texel), Vec2::splat(size)),
            Part::Body if cells == Cells::Shell && (1.0..2.0).contains(&on.x) => {
                (shell(&self.own, on.x - 1.0, on.y), Vec2::splat(0.2))
            }
            Part::Body => {
                let [small, before, _] = self.along.at(lay.x);
                let from = BELLY + 0.10 * step(1.0, 0.6, on.x);
                if belly > 0.0 && on.y > from {
                    let mut own = across(&self.own, before / belly);
                    // The flank's scales lie over their ends.
                    let end = step(from, from + 0.025, on.y);
                    own.high *= 0.6 + 0.4 * end;
                    own.light *= 0.72 + 0.28 * end;
                    return (own, Vec2::splat(belly * small));
                }
                // Along the back they are wider, and run into the others.
                let wide = lay.y / (size * small);
                let few = (back - 1.0) * 2.0;
                let v = if few > 0.0 {
                    // One over `back` of the rate at the spine, one from there on.
                    let run = few * 2.0;
                    let t = (wide / run).min(1.0);
                    let less = 1.0 - 1.0 / back;
                    wide - less * run * (t - 0.5 * t * t)
                } else {
                    wide
                };
                let own = of(before / size, v, step(0.62, 0.40, on.y));
                (own, Vec2::splat(size * small))
            }
            // The shanks are as bare as a bird's.
            Part::Leg if cells == Cells::Down => {
                let own = size * 0.80;
                let bare = size * 0.40;
                // And an arm is feathered to the wrist.
                if on.x > if on.z > 0.5 { 1.25 } else { 0.92 } {
                    let scale = mosaic(&self.own, -lay.x / bare, lay.y / bare);
                    return (scale, Vec2::splat(bare));
                }
                (
                    down(&self.own, -lay.x / own, lay.y / own),
                    Vec2::new(-own, own),
                )
            }
            Part::Leg => {
                let own = size * 0.80 * (1.0 - 0.30 * step(0.6, 1.8, on.x));
                (of(-lay.x / own, lay.y / own, 0.4), Vec2::new(-own, own))
            }
            Part::Frill => {
                let own = size * 0.75;
                (of(lay.x / own, lay.y / own, 0.0), Vec2::splat(own))
            }
            Part::Toe => {
                // Half rings over the top, one behind another.
                let own = size * 0.62;
                (across(&self.own, -lay.x / own), Vec2::new(-own, own))
            }
            _ => (none, Vec2::splat(size)),
        }
    }

    /// Of a head: shields that fit into each other, a row of them along each lip,
    /// and the flank's again on the throat.
    fn of_head(&self, texel: &Texel) -> Scale {
        let local = self.head.local(texel.at);
        let page = self.page();
        let long = self.head.long();
        let size = self.scales.size / long;
        if self.scales.cells == Cells::Down {
            // Down as far as the eye, and small scales on the muzzle.
            let eye = page.eye[0];
            let bare = step(
                eye - 0.06,
                eye + 0.10,
                local.z + 0.25 * (texel.on.y - 0.5).max(0.0),
            );
            let mesh = size * 0.62;
            let (u, v) = (local.z / mesh, texel.lay.y / (mesh * long));
            let [fluff, skin] = [down(&self.own, u, v), mosaic(&self.own, u * 1.5, v * 1.5)];
            return Scale {
                on: fluff.on,
                high: fluff.high + (0.6 * skin.high - fluff.high) * bare,
                light: fluff.light + (skin.light - fluff.light) * bare,
                ..skin
            };
        }
        if self.scales.cells == Cells::Mosaic {
            // A small head has scales as small.
            let mesh = size * 0.80 * (long / 0.55).clamp(0.45, 1.0);
            return mosaic(&self.own, local.z / mesh, texel.lay.y / (mesh * long));
        }
        let grains = matches!(self.scales.cells, Cells::Beads | Cells::Shell);
        let corner = mouth_corner(page);
        let off = local.y - mouth_at(page, local.z.max(corner));
        let deep = (size * 1.25).clamp(0.030, 0.055);
        if local.z > corner - 0.02 && off.abs() < deep && !grains {
            let row = local.z / (deep * 1.15);
            let x = (row - row.floor() - 0.5).abs() * 2.0;
            let y = off.abs() / deep;
            let edge = step(1.0, 0.78, x) * step(1.0, 0.80, y);
            let chance = self.own.cell(row.floor() as i32, i32::from(off > 0.0), 41);
            return Scale {
                on: [0.5, x],
                high: 0.70 * edge,
                light: (0.62 + 0.40 * edge) * (0.92 + 0.16 * chance),
                own: chance,
                off: Vec2::ZERO,
                whole: false,
            };
        }
        if texel.on.y > 0.66 && !grains {
            return Scale {
                off: Vec2::ZERO,
                whole: false,
                ..keeled(&self.own, local.z / size, texel.lay.y / (size * long))
            };
        }
        let mesh = size * 1.55;
        let loose = if grains { 0.55 } else { 0.85 };
        let mut own = beads(
            &self.own,
            local.z / mesh,
            texel.lay.y / (mesh * long),
            loose,
        );
        if !grains {
            // Flat shields.
            own.high = own.high.min(0.55) + 0.1 * own.own;
        }
        own
    }

    fn at(&self, texel: &Texel) -> Painted {
        let Texel {
            part, on, lay, at, ..
        } = *texel;
        match part {
            Part::Claw => {
                let ridge = noise(Vec3::new(on.y * 9.0, on.x * 2.0, 3.0));
                let (tip, root) = (Vec3::new(0.030, 0.026, 0.022), Vec3::new(0.16, 0.13, 0.095));
                return Painted {
                    colour: tip.lerp(root, 0.7 * step(0.5, 0.0, on.x)) * (0.85 + 0.3 * ridge),
                    height: 0.2 * ridge,
                    rough: 0.30,
                };
            }
            Part::Tooth => {
                let (root, tip) = (Vec3::new(0.52, 0.43, 0.26), Vec3::new(0.80, 0.75, 0.62));
                return Painted {
                    colour: root.lerp(tip, step(0.0, 0.5, on.x)),
                    height: 0.0,
                    rough: 0.32,
                };
            }
            Part::Mouth => {
                let (gum, deep) = (Vec3::new(0.36, 0.115, 0.11), Vec3::new(0.20, 0.035, 0.04));
                let wet = noise(at * 60.0);
                return Painted {
                    colour: gum.lerp(deep, step(0.2, 0.9, on.x)) * (0.88 + 0.24 * wet),
                    height: 0.3 * wet,
                    rough: 0.28,
                };
            }
            Part::Plume => {
                let (light, height) = skin::plume(on);
                let spot = Spot {
                    part,
                    on,
                    lay: Vec3::ZERO,
                    at,
                    scale: [0.5, 0.5],
                    own: 0.5,
                    inward: 0.0,
                };
                let mut colour = self.ink(Ink::Ground);
                for stroke in self.animal.coat.strokes {
                    if let Place::Scaly(patch @ (Patch::Plumes(_) | Patch::Barred(_))) =
                        stroke.place
                    {
                        let much = patch.much(&spot, &self.own) * stroke.much;
                        colour = colour.lerp(self.ink(stroke.ink), much);
                    }
                }
                return Painted {
                    colour: colour * light,
                    height,
                    rough: 0.78,
                };
            }
            Part::Horn | Part::Beak => {
                let (mut colour, height, rough) = skin::horny(part, on);
                let spot = Spot {
                    part,
                    on,
                    lay: Vec3::ZERO,
                    at,
                    scale: [0.5, 0.5],
                    own: 0.5,
                    inward: 0.0,
                };
                for stroke in self.animal.coat.strokes {
                    if let Place::Scaly(patch @ (Patch::Horns(_) | Patch::Beaks)) = stroke.place {
                        let much = patch.much(&spot, &self.own) * stroke.much;
                        // It keeps the light and the shade of its fibres.
                        let light = 0.80 + 0.8 * height;
                        colour = colour.lerp(self.ink(stroke.ink) * light, much);
                    }
                }
                return Painted {
                    colour,
                    height,
                    rough,
                };
            }
            _ => {}
        }
        let (scale, size) = self.scale(texel);
        let colour = self.coloured(texel, &scale, size);
        let gloss = self.scales.gloss;
        let grain = noise(Vec3::new(lay.x, lay.y, 0.3) * 9.0) - 0.5;
        let fine = noise(Vec3::new(lay.x, lay.y, 0.02) * 90.0) - 0.5;
        let mut light = scale.light * (1.0 + 0.16 * grain + 0.10 * fine);
        let mut height = scale.high * self.scales.relief + 0.05 * fine;
        // The shields of belly and head shine, the flank's scales hardly.
        let polish = if scale.on[1] == 0.6 || (part == Part::Body && on.x > 2.92) {
            1.0
        } else {
            0.62
        };
        let mut rough =
            1.0 - gloss * polish * (0.55 + 0.45 * step(0.2, 0.6, scale.high)) - 0.08 * fine;
        if part == Part::Shield {
            // Rays from its root to its tip.
            let rays = noise(Vec3::new(on.y * 7.0 + on.z * 40.0, on.x * 1.6, 8.0)) - 0.5;
            light = (0.72 + 0.34 * step(0.0, 0.7, on.x)) * (1.0 + 0.30 * rays);
            height = 0.4 * rays;
            rough = 0.55 - 0.2 * gloss;
            if self.weathered {
                // Bone under worn skin, and not horn.
                let fine = noise(Vec3::new(on.y * 23.0 + on.z * 31.0, on.x * 11.0, 4.0)) - 0.5;
                light *= 1.0 + 0.30 * fine;
                height += 0.35 * fine;
                rough = 0.74 + 0.12 * fine;
            }
        }
        let mut painted = Painted {
            colour: colour * light.max(0.12),
            height,
            rough,
        };
        if part == Part::Body && on.x > 2.9 {
            self.face(texel, &mut painted);
        }
        painted.rough = painted.rough.clamp(0.12, 0.95);
        painted
    }

    /// What the coat has there: a scale is of the colour its middle is.
    fn coloured(&self, texel: &Texel, scale: &Scale, size: Vec2) -> Vec3 {
        let Texel { part, on, lay, .. } = *texel;
        let strokes = self.animal.coat.strokes;
        // Neighbours on the sheet are mostly of one scale, and that has one colour.
        let mut last = self.last.borrow_mut();
        let known = scale.whole && last.0 == Some((part, scale.own));
        let off = scale.off * size;
        let body = part == Part::Body;
        let mut middle = on;
        if body {
            let [.., run] = self.along.at(lay.x);
            middle.x += off.x * run;
            middle.y += off.y * on.y / lay.y.max(size.y);
        }
        // Which of its parts: one leg's lumps are not the other's.
        let which = if body { 0.0 } else { 7.3 + 3.1 * on.z };
        let spot = Spot {
            part,
            on: middle,
            lay: Vec3::new(lay.x + off.x, (lay.y + off.y).abs(), which),
            at: texel.at,
            scale: scale.on,
            own: scale.own,
            inward: -texel.out.x,
        };
        let mut seen = None;
        let mut colour = self.ink(Ink::Ground);
        if !known {
            last.0 = scale.whole.then_some((part, scale.own));
            last.1.resize(strokes.len(), 0.0);
        }
        for (stroke, last) in strokes.iter().zip(&mut last.1) {
            let much = match stroke.place {
                Place::Scaly(patch) if known && !patch.within() => *last,
                Place::Scaly(patch) => patch.much(&spot, &self.own),
                // One made for any animal finds its place on the neutral one.
                place => self
                    .chart
                    .much(place, seen.get_or_insert_with(|| self.seen(texel))),
            };
            *last = much;
            colour = colour.lerp(self.ink(stroke.ink), much * stroke.much);
        }
        colour
    }

    fn seen(&self, texel: &Texel) -> coat::Seen {
        let on = texel.on;
        let tail = texel.part == Part::Body && on.x < 1.0;
        self.chart.see(coat::Spot {
            part: if tail { Kind::Tail } else { Kind::Hide },
            on: if tail {
                Vec3::new(1.0 - on.x, 1.0 - 2.0 * on.y, 0.0)
            } else {
                Vec3::ZERO
            },
            at: texel.kin,
            out: texel.out,
        })
    }

    /// The line between the lips, the rim of the eye and the nostrils.
    fn face(&self, texel: &Texel, painted: &mut Painted) {
        let page = self.page();
        let local = self.head.local(texel.at);
        let corner = mouth_corner(page);
        let off = (local.y - mouth_at(page, local.z.max(corner))).abs();
        let lips = step(0.010, 0.003, off) * step(corner - 0.02, corner + 0.03, local.z);
        let rim = step(0.35, 0.80, texel.on.z);
        let leather = self.ink(Ink::Leather);
        painted.colour = painted.colour.lerp(leather, (0.85 * lips).max(0.92 * rim));
        painted.height *= 1.0 - lips.max(rim);
        if self.cheek > 0.0 {
            // Under the ear, behind the corner of the mouth.
            let at = Vec2::new(corner - 0.13, mouth_at(page, corner) - 0.015);
            let far = Vec2::new(local.z, local.y).distance(at) / self.cheek;
            let on = step(1.0, 0.94, far);
            let light = 0.70 + 0.35 * step(1.0, 0.75, far);
            let pale = self.ink(Ink::Light).lerp(Vec3::ONE, 0.12) * light;
            painted.colour = painted.colour.lerp(pale, 0.9 * on);
            painted.height += (0.5 + 0.7 * (1.0 - far * far).max(0.0) - painted.height) * on;
        }
        let off = Vec3::new(local.x.abs(), local.y, local.z) - self.nostril;
        let wide = page.skull[SKULL - 1][4];
        // A slit that runs back and up.
        let along = off.z * 0.80 - off.y * 0.60;
        let across = off.length_squared() - along * along;
        let nostril = step(
            1.2,
            0.7,
            (across.max(0.0) / (0.15 * wide).powi(2) + along * along / (0.30 * wide).powi(2))
                .sqrt(),
        );
        painted.colour *= 1.0 - 0.94 * nostril;
        painted.height -= 1.2 * nostril;
        painted.rough += 0.3 * nostril;
    }
}

/// Out of the end of the snout, up and aside, until the skin is met.
fn nostril(page: &Page, shape: &Shape) -> Vec3 {
    let [tip, middle, up, _, wide, _] = page.skull[SKULL - 1];
    let from = Vec3::new(wide * 0.45, middle + up * 0.45, tip);
    let way = Vec3::new(0.62, 0.42, 0.66);
    let head = &shape.head;
    let mut far = 0.0;
    for _ in 0..12 {
        let at = from + way * far;
        far -= shape.off(head.at(at.x, at.y, at.z)) / head.long();
    }
    from + way * far.clamp(0.0, 0.3)
}

/// Paints the sheet, `side` texels square, with its smaller sizes.
pub(super) fn paint(
    animal: &Animal,
    scaly: &Scaly,
    net: &Net,
    shape: &Shape,
    side: u32,
) -> TextureMap {
    let size = side as usize;
    // The left half is painted, and both halves wear it.
    let half = &net.triangles[..net.triangles.len() / 2];
    let facets: Vec<Option<Facet>> = half
        .iter()
        .map(|t| {
            let corners = t.map(|corner| net.corners[corner as usize]);
            let points = corners.map(|(point, _)| usize::from(point));
            Facet::of(
                corners.map(|(_, uv)| uv * side as f32),
                points,
                points.map(|point| net.points[point].at),
            )
        })
        .collect();
    let owner = lay(&facets, size);
    let mut others = vec![None; net.corners.len()];
    for &(corner, on, lay) in &net.seen {
        others[corner as usize] = Some((on, lay));
    }
    let seen: Vec<Seen> = half
        .iter()
        .map(|t| t.map(|corner| others[corner as usize]))
        .collect();
    let mut scales = scaly.scales;
    if scaly.dino.is_some_and(|own| own.plumes.is_some()) && plumes::worn(&animal.coat) {
        (scales.cells, scales.size) = (Cells::Down, scales.size * 2.1);
        (scales.gloss, scales.relief) = (0.10, 0.75);
    }
    let painter = Painter {
        animal,
        scales,
        chart: Chart::new(&animal.hair, animal.nose, animal.marks),
        own: Own::of(animal.marks),
        inks: animal.coat.inks.map(Vec3::from),
        head: HeadFrame::of(&animal.page),
        cheek: scaly.cheek,
        weathered: scaly.dino.is_some(),
        nostril: nostril(&animal.page, shape),
        along: Along::of(shape),
        last: RefCell::default(),
    };
    // By the root of the light, which lies near the scale it is shown on.
    const TONES: f32 = 1023.0;
    let shown: Vec<u8> = (0..=TONES as usize)
        .map(|k| (srgb(Vec3::splat((k as f32 / TONES).powi(2))).x * 255.0) as u8)
        .collect();
    let count = size * size;
    let mut albedo = Vec::with_capacity(count * 4);
    let mut orm = Vec::with_capacity(count * 4);
    let mut heights = Vec::with_capacity(count);
    for (texel, &own) in owner.iter().enumerate() {
        let facet = facets.get(usize::from(own)).and_then(Option::as_ref);
        let on = Vec2::new((texel % size) as f32 + 0.5, (texel / size) as f32 + 0.5);
        let painted = facet.map_or(
            Painted {
                colour: painter.ink(Ink::Ground),
                height: 0.0,
                rough: 0.6,
            },
            |facet| painter.at(&between(net, facet, &seen[usize::from(own)], on)),
        );
        let rgb = painted.colour.clamp(Vec3::ZERO, Vec3::ONE).to_array();
        let [r, g, b] = rgb.map(|own| shown[(own.sqrt() * TONES) as usize]);
        albedo.extend([r, g, b, 255]);
        orm.extend([255, (painted.rough * 255.0) as u8, 0, 255]);
        heights.push(f64::from(painted.height));
    }
    with_sizes(TextureMap {
        albedo,
        normal: height_to_normal(&heights, side, side, 0.11, BoundaryMode::Clamp),
        roughness: orm,
        emissive: None,
        width: side,
        height: side,
        mip_level_count: 1,
    })
}

/// What each corner of a triangle is a place of, where its point says another.
type Seen = [Option<(Vec3, Vec2)>; 3];

/// The place of the skin a texel is.
fn between(net: &Net, facet: &Facet, seen: &Seen, on: Vec2) -> Texel {
    let shares = facet.shares(on).map(|share| share.clamp(0.0, 1.0));
    let whole = shares.iter().sum::<f32>().recip();
    let shares = shares.map(|share| share * whole);
    let of = facet.points.map(|point| &net.points[point]);
    let mixed = |own: [Vec3; 3]| own[0] * shares[0] + own[1] * shares[1] + own[2] * shares[2];
    // Whose own numbers it goes by where two parts meet: a leg's first row is the
    // body's too.
    let part = of
        .iter()
        .map(|own| own.part)
        .max_by_key(|&part| part as u8)
        .unwrap_or(Part::Body);
    let first = (0..3).find(|&k| of[k].part == part).unwrap_or(0);
    let kept = [0, 1, 2].map(|k| match seen[k] {
        Some(own) if part == Part::Leg => own,
        _ => {
            let own = of[if of[k].part == part { k } else { first }];
            (own.on, own.lay)
        }
    });
    Texel {
        part,
        on: mixed(kept.map(|own| own.0)),
        lay: mixed(kept.map(|own| own.1.extend(0.0))).truncate(),
        at: mixed(of.map(|own| own.at)),
        kin: mixed(of.map(|own| own.kin)),
        out: mixed(facet.points.map(|point| net.normals[point])).normalize_or(Vec3::Y),
    }
}
