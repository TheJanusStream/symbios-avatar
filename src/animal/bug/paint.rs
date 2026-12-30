//! The sheet of an animal with its bones outside: hard plates that shine, their
//! seams and pits, the hair on them, and the dust on a butterfly's wings.

use glam::{Vec2, Vec3};
use symbios_texture::generator::TextureMap;
use symbios_texture::normal::{BoundaryMode, height_to_normal};

use super::super::Animal;
use super::super::coat::{Ink, Place, step};
use super::super::marks::Own;
use super::super::paint::strands;
use super::super::sizes::with_sizes;
use super::body::chart;
use super::coat::{Patch, Spot};
use super::net::{Net, Piece};
use super::{Bug, Shell};
use crate::texture::shade::srgb;

/// What a texel is painted.
#[derive(Clone, Copy)]
struct Painted {
    colour: Vec3,
    height: f32,
    rough: f32,
    metal: f32,
    /// How far up the hair reaches here.
    lock: f32,
}

struct Painter<'a> {
    animal: &'a Animal,
    shell: &'a Shell,
    own: Own,
    inks: [Vec3; 5],
    /// How many texels one length of the page is.
    side: f32,
}

/// How wide a groove between two plates is, of nought to one across it.
fn groove(turn: f32, wide: f32) -> f32 {
    let far = (turn - turn.round()).abs();
    step(wide, wide * 0.2, far)
}

impl Painter<'_> {
    fn at(&self, spot: &Spot, texel: Vec2, along: Vec2) -> Painted {
        let Spot {
            piece, on, size, ..
        } = *spot;
        let mut colour = self.inks[0];
        let mut metal: f32 = 0.0;
        for stroke in self.animal.coat.strokes {
            let Place::Shell(patch) = stroke.place else {
                continue;
            };
            let much = stroke.much * patch.on(spot, &self.own);
            if matches!(patch, Patch::Metal(_)) {
                metal = metal.max(much);
            } else {
                colour = colour.lerp(self.inks[stroke.ink as usize], much);
            }
        }
        let at = Vec3::new(on.x * size.x, on.y * size.y, spot.side);
        let shell = self.shell;
        let fine = self.own.noise(at * 60.0);
        let broad = self.own.noise(at * 9.0);
        let mut light = 0.92 + 0.10 * broad + 0.06 * (fine - 0.5);
        let mut height = 0.5 + 0.05 * (fine - 0.5);
        let mut rough = shell.rough + 0.10 * (broad - 0.5);
        match piece {
            Piece::Hind => {
                let ring = groove(on.x * shell.rings, 0.10);
                let over = (on.x * shell.rings).fract();
                height += 0.20 * over - 0.45 * ring;
                light *= 1.0 - 0.42 * ring;
                rough += 0.2 * ring;
            }
            Piece::Cases => {
                let rib = if shell.ribs > 0.0 {
                    let turn = on.y * shell.ribs;
                    groove(turn, 0.22) * step(0.02, 0.14, on.x) * step(0.99, 0.86, on.x)
                } else {
                    0.0
                };
                height -= 0.40 * rib;
                light *= 1.0 - 0.30 * rib;
                // The seam, and the rim turned up along the edge.
                let rim = step(0.955, 0.985, on.y);
                height += 0.30 * rim - 0.5 * step(0.03, 0.0, on.y);
                light *= 1.0 - 0.25 * step(0.02, 0.0, on.y);
            }
            Piece::Leg(_) | Piece::Arm => {
                let share = (on.x * 4.0).fract();
                let end = share.min(1.0 - share);
                light *= 0.70 + 0.30 * step(0.0, 0.14, end);
                if on.x > 0.75 {
                    // The foot is a string of small joints.
                    let ring = groove(share * 5.0, 0.16);
                    height -= 0.4 * ring;
                    light *= 1.0 - 0.25 * ring;
                }
            }
            Piece::Feeler => {
                let ring = groove(on.x * 27.0, 0.22);
                height -= 0.4 * ring;
                light *= 1.0 - 0.30 * ring;
            }
            Piece::Tail => {
                let share = (on.x * 6.0).fract();
                light *= 0.70 + 0.30 * step(0.0, 0.12, share.min(1.0 - share));
                // Its keels.
                let keel = groove(on.y * 3.0, 0.10);
                height += 0.3 * keel;
            }
            Piece::Chest | Piece::Head | Piece::Jaw | Piece::Horn => {}
            Piece::Upper(_) | Piece::Lower(_) => {
                let vein = Patch::Veins(0.006 * size.x).on(spot, &self.own);
                height += 0.35 * vein;
                rough = 0.72;
                // Scales in rows, too small to be told apart.
                light *= 0.94
                    + 0.12
                        * self
                            .own
                            .noise(Vec3::new(on.y * size.x * 90.0, on.x * 160.0, 3.0));
            }
        }
        if shell.pits > 0.0 && matches!(piece, Piece::Cases | Piece::Chest | Piece::Head) {
            let [near, _, chance] = super::super::scaled::coat::seeds(
                &self.own,
                Vec3::new(at.x, at.y, 0.0) / shell.pits,
                0.8,
            );
            let pit = step(0.30, 0.12, near) * f32::from(chance > 0.25);
            height -= 0.45 * pit;
            light *= 1.0 - 0.20 * pit;
        }
        let hair = shell.hair_of(piece);
        let mut lock = 0.0;
        if hair > 0.0 {
            let [fine, thick] = strands(texel, along, 9.0, 2.6);
            lock = (0.52 + 0.34 * thick + 0.16 * fine).clamp(0.0, 1.0);
            light *= 0.78 + 0.34 * lock + 0.10 * fine;
            height = 0.35 + 0.5 * lock;
            rough = 0.82;
            metal = 0.0;
        }
        Painted {
            colour: colour * light,
            height,
            rough: rough.clamp(0.04, 1.0),
            metal,
            lock,
        }
    }
}

/// Which texel is whose, and how far off a chart it lies.
fn pieces(bug: &Bug, net: &Net) -> Vec<Piece> {
    let mut all: Vec<Piece> = Vec::new();
    for point in &net.points {
        if !all.contains(&point.piece) {
            all.push(point.piece);
        }
    }
    debug_assert!(
        all.len() <= 24,
        "{} pieces on {:?}",
        all.len(),
        bug.page.pairs
    );
    all
}

/// Paints the sheet, `side` texels square, with its smaller sizes.
pub(super) fn paint(animal: &Animal, bug: &Bug, net: &Net, side: u32) -> TextureMap {
    let painter = Painter {
        animal,
        shell: &bug.shell,
        own: Own::of(animal.marks),
        inks: animal.coat.inks.map(Vec3::from),
        side: side as f32,
    };
    let count = (side * side) as usize;
    let mut texels = vec![
        Painted {
            colour: painter.inks[Ink::Ground as usize],
            height: 0.5,
            rough: 0.6,
            metal: 0.0,
            lock: 0.0,
        };
        count
    ];
    let winged = bug.is_dusted();
    for piece in pieces(bug, net) {
        let chart = chart(piece, winged);
        let size = bug.measure(piece);
        let [x, y, wide, high] = chart.0.map(|own| own * painter.side);
        let whole = !matches!(
            piece,
            Piece::Hind
                | Piece::Chest
                | Piece::Head
                | Piece::Cases
                | Piece::Tail
                | Piece::Horn
                | Piece::Upper(_)
                | Piece::Lower(_)
        );
        let veins = bug.veins(piece);
        for row in y.round() as usize..((y + high).round() as usize).min(side as usize) {
            for column in x.round() as usize..((x + wide).round() as usize).min(side as usize) {
                let texel = Vec2::new(column as f32 + 0.5, row as f32 + 0.5);
                let on = chart.on(texel / painter.side).clamp(Vec2::ZERO, Vec2::ONE);
                let on = match piece {
                    // Told from the leading edge to the trailing one, and out.
                    Piece::Upper(_) | Piece::Lower(_) => Vec2::new(on.y, on.x),
                    _ if whole => Vec2::new(on.x, 1.0 - (1.0 - 2.0 * on.y).abs()),
                    _ => on,
                };
                let spot = Spot {
                    piece,
                    on,
                    size,
                    side: 0.0,
                    veins,
                };
                texels[row * side as usize + column] = painter.at(&spot, texel, Vec2::X);
            }
        }
    }
    const TONES: f32 = 1023.0;
    let shown: Vec<u8> = (0..=TONES as usize)
        .map(|k| (srgb(Vec3::splat((k as f32 / TONES).powi(2))).x * 255.0) as u8)
        .collect();
    let mut albedo = Vec::with_capacity(count * 4);
    let mut orm = Vec::with_capacity(count * 4);
    let mut heights = Vec::with_capacity(count);
    let furred = bug.shell.is_furred();
    for own in &texels {
        let rgb = own.colour.clamp(Vec3::ZERO, Vec3::ONE).to_array();
        let [r, g, b] = rgb.map(|own| shown[(own.sqrt() * TONES) as usize]);
        let lock = if furred {
            (own.lock * 255.0) as u8
        } else {
            255
        };
        albedo.extend([r, g, b, lock]);
        orm.extend([
            255,
            (own.rough * 255.0) as u8,
            (own.metal * 255.0) as u8,
            255,
        ]);
        heights.push(f64::from(own.height));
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
