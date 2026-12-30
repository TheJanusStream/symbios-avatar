//! The cloth atlas of a dressed person: each garment's sheet in the record's
//! colours, side by side on one image.
//!
//! A sheet knows what the sculpt knew - which way the cloth faces, how deep a
//! fold is, which part is the lining - and nothing of colour. The colour, the
//! finish and the weave are put in here, so that one jacket of the file is
//! every jacket.

use glam::{Vec2, Vec2Swizzles, Vec3};
use symbios_texture::generator::TextureMap;

use super::{Slot, kind};
use crate::det::DetMath;
use crate::dress::GarmentParams;
use crate::dress::cloth::Tile;
use crate::dress::surface::SurfaceConfig;
use crate::human::wardrobe::{Garment, STEPS};

/// The atlas the garments share, in texels, when the skin's is 1024. It is as
/// much higher as it takes for whoever wears something on the hands, the neck or
/// the head.
const FULL: [usize; 2] = [1024, 512];

/// How high the atlas of what is worn is, by the rooms its sheets take.
fn high(rooms: impl IntoIterator<Item = [usize; 4]>) -> usize {
    let low = |[_, y, _, h]: [usize; 4]| y + h;
    rooms.into_iter().map(low).fold(FULL[1], usize::max)
}

/// Where a slot's sheet goes on it, beside those of `worn`: a corner and a size.
pub(super) fn room(slot: Slot, worn: &[Slot]) -> [usize; 4] {
    match slot {
        Slot::Over => [0, 0, 512, 384],
        Slot::Shoes => [0, 384, 512, 128],
        Slot::Top => [512, 0, 512, 256],
        Slot::Trousers => [512, 256, 512, 256],
        Slot::Hands => [0, 512, 512, 128],
        Slot::Neck => [512, 512, 512, 128],
        // A hat takes the place of what is not worn, and a row of its own only
        // when both are.
        Slot::Head if !worn.contains(&Slot::Neck) => [512, 512, 512, 128],
        Slot::Head if !worn.contains(&Slot::Hands) => [0, 512, 512, 128],
        Slot::Head => [0, 640, 512, 128],
    }
}

/// What gives one part of a garment its colour.
#[derive(Clone, Copy)]
pub(super) enum Dye {
    /// The garment's own colour, times this.
    Main(f32),
    /// Its second colour; without one, the first times this.
    Accent(f32),
    /// The same for a lining, which is a shade darker than a trim.
    Lining(f32),
    /// Its second colour; without one, this, in linear light.
    AccentOr([f32; 3]),
    /// Always this, in linear light: a button is horn on every shirt.
    Always([f32; 3]),
}

/// One part of a garment.
#[derive(Clone, Copy)]
pub(super) struct Part {
    pub dye: Dye,
    pub roughness: f32,
    pub metallic: f32,
    /// Whether a record's texture is laid on it.
    pub cloth: bool,
}

/// What a garment is made of when its record names no texture.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stuff {
    Denim,
    Wool,
    Cotton,
    Knit,
    Leather,
    Plate,
    Shell,
    Mail,
}

/// One garment about to be painted.
pub(super) struct Paint {
    garment: &'static Garment,
    room: [usize; 4],
    stuff: Stuff,
    parts: Vec<(Vec3, Part)>,
    /// Whether the record names the second colour itself: no texture is laid
    /// over that, or blue cloth would turn a copper trim black.
    accented: bool,
    tile: Option<Tile>,
    /// Whether that is a weave, which no light makes shine.
    woven: bool,
}

impl Paint {
    pub fn of(garment: &'static Garment, room: [usize; 4], worn: &GarmentParams) -> Self {
        let linear = |srgb: [f32; 3]| Vec3::from_array(srgb.map(to_linear));
        // No dye is darker than this: black cloth still shows its folds.
        let main = linear(worn.colour).max(Vec3::splat(0.006));
        let accent = worn.accent.map(linear);
        let kind = kind::of(garment.name);
        Self {
            garment,
            room,
            stuff: kind.stuff,
            parts: kind
                .parts
                .iter()
                .map(|&part| {
                    let dyed = match part.dye {
                        Dye::Main(times) => main * times,
                        Dye::Accent(times) => accent.unwrap_or(main * times),
                        Dye::Lining(times) => accent.map_or(main * times, |own| own * 0.72),
                        Dye::AccentOr(own) => accent.unwrap_or(Vec3::from_array(own)),
                        Dye::Always(own) => Vec3::from_array(own),
                    };
                    (dyed, part)
                })
                .collect(),
            accented: accent.is_some(),
            woven: matches!(&worn.texture, Some(own) if matches!(own.surface, SurfaceConfig::Fabric(_))),
            tile: worn.texture.as_ref().and_then(Tile::of),
        }
    }

    /// Where a place on the garment's sheet lies on the shared atlas, which is
    /// so many texels high.
    pub fn place(&self, at: Vec2, high: usize) -> Vec2 {
        let [x, y, ..] = self.room.map(|n| n as f32);
        let [w, h] = self.garment.size.map(|n| n as f32);
        Vec2::new(
            (x + at.x * w) / FULL[0] as f32,
            (y + at.y * h) / high as f32,
        )
    }

    /// One texel of the garment's own sheet: its colour in linear light, its
    /// lean, and its shade, roughness and metal.
    fn texel(&self, x: usize, y: usize) -> (Vec3, Vec2, Vec3) {
        let sheet = self.garment.sheet();
        let at = y * self.garment.size[0] + x;
        let step = |c: usize| f32::from(sheet.channels[c][at]) / (STEPS[c] - 1) as f32;
        let mut lean = Vec2::new(step(0), step(1)) * 2.0 - 1.0;
        // No fold is quite black: some light always finds its way in.
        let shade = 0.15 + 0.85 * step(2);
        // The record's own cloth at this place, for the parts that are cut of it.
        let tile = self.tile.as_ref().map(|tile| {
            let on = Vec2::new(x as f32, y as f32) / self.garment.density;
            let on = if self.garment.turned { on.perp() } else { on };
            let (tint, bump, finish) = tile.at(on, self.garment.density);
            (tint, tile.relief(tint), bump, finish)
        });
        let part = |at: usize| {
            let (dyed, part) = *self
                .parts
                .get(usize::from(sheet.region[at]))
                .unwrap_or(&self.parts[0]);
            let dyed = match &tile {
                Some((_, relief, ..))
                    if part.cloth && self.accented && !matches!(part.dye, Dye::Main(_)) =>
                {
                    dyed * *relief
                }
                Some((tint, ..)) if part.cloth => dyed * *tint,
                _ => dyed,
            };
            (dyed, part)
        };
        let (mut colour, own) = part(at);
        let part = {
            // Where two parts meet, their colours blend over a texel: the
            // sheet says only which is which.
            let [w, h] = self.garment.size;
            let sides = [
                y * w + x.saturating_sub(1),
                y * w + (x + 1).min(w - 1),
                y.saturating_sub(1) * w + x,
                (y + 1).min(h - 1) * w + x,
            ];
            if sides
                .iter()
                .any(|&side| sheet.region[side] != sheet.region[at])
            {
                colour =
                    (colour * 2.0 + sides.iter().map(|&side| part(side).0).sum::<Vec3>()) / 6.0;
            }
            own
        };
        let (mut roughness, mut metallic) = (part.roughness, part.metallic);
        match tile {
            Some((.., bump, finish)) if part.cloth => {
                // A thread is hardly wider than a texel here: at its full relief
                // the weave glitters like plaited leather.
                let bump = if self.woven { bump * 0.35 } else { bump };
                lean += if self.garment.turned {
                    -bump.perp()
                } else {
                    bump
                };
                (roughness, metallic) = (
                    if self.woven {
                        finish.x.max(0.94)
                    } else if matches!(part.dye, Dye::Lining(_)) {
                        // The inside of a shiny cloth is not.
                        finish.x.max(0.90)
                    } else {
                        finish.x
                    },
                    finish.y,
                );
            }
            _ if part.metallic > 0.5 && !matches!(self.stuff, Stuff::Plate | Stuff::Mail) => {}
            // The rings are of steel; the tabard over them is cloth.
            _ if part.metallic < 0.5 && self.stuff == Stuff::Mail => {
                let (fleck, bump) = weave(Stuff::Wool, x as i32, y as i32);
                colour *= 1.0 + fleck;
                lean += bump;
            }
            _ => {
                let on = [x as i32, y as i32];
                let [x, y] = if self.garment.turned {
                    [on[1], on[0]]
                } else {
                    on
                };
                let (fleck, bump) = weave(self.stuff, x, y);
                colour *= 1.0 + fleck;
                lean += if self.garment.turned { bump.yx() } else { bump };
            }
        }
        // Light that bounces about in a fold leaves some of the shade to the
        // colour itself: the renderer dims only what the sky sends there.
        (
            colour * (0.50 + 0.50 * shade),
            lean.clamp_length_max(0.985),
            Vec3::new(shade, roughness, metallic),
        )
    }
}

/// The grain of a cloth, at the pitch of a texel, about two millimetres: how
/// much lighter it is there, and which way it leans.
fn weave(stuff: Stuff, x: i32, y: i32) -> (f32, Vec2) {
    match stuff {
        // Twill runs over the cloth aslant, and its white weft shows through
        // in short strokes along the warp.
        Stuff::Denim => {
            let stroke = grain(x, y.div_euclid(2), 1) * 0.6 + grain(x, y, 2) * 0.4;
            let twill = if (x + y).rem_euclid(3) == 0 {
                -0.05
            } else {
                0.025
            };
            let worn = cloud(x, y, 24, 3) * 0.16;
            (
                stroke * 0.20 + twill + worn,
                Vec2::new(grain(x, y, 4), 0.0) * 0.05,
            )
        }
        Stuff::Wool => {
            let felt = grain(x, y, 5) * 0.5 + cloud(x, y, 3, 6) * 0.5;
            (
                felt * 0.17 + cloud(x, y, 20, 7) * 0.05,
                Vec2::new(grain(x, y, 8), grain(x, y, 9)) * 0.10,
            )
        }
        Stuff::Cotton => {
            let thread = grain(x, y.div_euclid(5), 10) + grain(x.div_euclid(5), y, 11);
            (
                thread * 0.05 + cloud(x, y, 18, 12) * 0.02,
                Vec2::new(grain(x, y, 13), grain(x, y, 14)) * 0.045,
            )
        }
        // Columns of stitches, each leaning the other way than its neighbour.
        Stuff::Knit => {
            let side = if x.rem_euclid(4) < 2 { 1.0 } else { -1.0 };
            let furrow = if x.rem_euclid(4) == 0 { -0.10 } else { 0.03 };
            let stitch = grain(x.div_euclid(2), y.div_euclid(2), 20) * 0.05;
            (
                furrow + stitch + cloud(x, y, 14, 21) * 0.04,
                Vec2::new(side * 0.16, grain(x, y, 22) * 0.08),
            )
        }
        // Beaten metal, scratched a little.
        Stuff::Plate => {
            let blow = Vec2::new(cloud(x, y, 9, 23), cloud(x, y, 9, 24));
            (
                cloud(x, y, 26, 25) * 0.10 + grain(x, y.div_euclid(6), 26) * 0.03,
                blow * 0.07,
            )
        }
        // Rows of rings, each hung in two of the row above it.
        Stuff::Mail => {
            let row = y.div_euclid(3);
            let across = (x + 2 * row.rem_euclid(2)).rem_euclid(4);
            let down = y.rem_euclid(3);
            let hole = across == 2 && down == 1;
            let edge = if down == 2 { -0.30 } else { 0.10 };
            let worn = cloud(x, y, 20, 30) * 0.14;
            (
                if hole { -0.62 } else { edge } + worn,
                Vec2::new(
                    [-0.34, -0.10, 0.10, 0.34][across as usize],
                    [-0.30, 0.0, 0.30][down as usize],
                ),
            )
        }
        Stuff::Shell => (
            cloud(x, y, 30, 27) * 0.03,
            Vec2::new(grain(x, y, 28), grain(x, y, 29)) * 0.02,
        ),
        Stuff::Leather => {
            let patch = cloud(x, y, 16, 15) * 0.18 + cloud(x, y, 4, 16) * 0.10;
            let pores = Vec2::new(cloud(x, y, 2, 17), cloud(x, y, 2, 18));
            (patch, pores * 0.07)
        }
    }
}

/// A number from -1 to 1 that a texel always draws again.
fn grain(x: i32, y: i32, salt: i32) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393)
        ^ y.wrapping_mul(668_265_263)
        ^ salt.wrapping_mul(1_274_126_177))
    .cast_unsigned();
    h = (h ^ (h >> 13)).wrapping_mul(1_103_515_245);
    h = (h ^ (h >> 16)).wrapping_mul(2_246_822_519);
    f32::from(((h ^ (h >> 15)) & 0xffff) as u16) / 32_767.5 - 1.0
}

/// The same, drawn every `step` texels and smooth between.
fn cloud(x: i32, y: i32, step: i32, salt: i32) -> f32 {
    let (cx, cy) = (x.div_euclid(step), y.div_euclid(step));
    let ease = |t: i32| {
        let t = t as f32 / step as f32;
        t * t * (3.0 - 2.0 * t)
    };
    let (fx, fy) = (ease(x.rem_euclid(step)), ease(y.rem_euclid(step)));
    let row = |cy: i32| {
        let (a, b) = (grain(cx, cy, salt), grain(cx + 1, cy, salt));
        a + (b - a) * fx
    };
    let (a, b) = (row(cy), row(cy + 1));
    a + (b - a) * fy
}

/// How high the atlas of all of these is, in texels.
pub(super) fn height(worn: &[Paint]) -> usize {
    high(worn.iter().map(|paint| paint.room))
}

/// The atlas of everything worn, `side` being that of the skin's.
pub(super) fn atlas(worn: &[Paint], side: u32) -> TextureMap {
    // A sheet has no more to give past its own size.
    let shrink = (FULL[0] / (side as usize).clamp(16, FULL[0])).max(1);
    let [w, h] = [FULL[0], height(worn)].map(|n| n / shrink);
    let mut albedo = [96u8, 96, 96, 255].repeat(w * h);
    let mut normal = [128u8, 128, 255, 255].repeat(w * h);
    let mut orm = [255u8, 235, 0, 255].repeat(w * h);
    let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let encoded = encoded();
    let share = 1.0 / (shrink * shrink) as f32;
    for paint in worn {
        let [left, top, ..] = paint.room.map(|n| n / shrink);
        let size = paint.garment.size.map(|n| n / shrink);
        for y in 0..size[1] {
            for x in 0..size[0] {
                let (mut colour, mut lean, mut finish) = (Vec3::ZERO, Vec2::ZERO, Vec3::ZERO);
                for dy in 0..shrink {
                    for dx in 0..shrink {
                        let (c, l, f) = paint.texel(x * shrink + dx, y * shrink + dy);
                        colour += c;
                        lean += l;
                        finish += f;
                    }
                }
                let (colour, lean, finish) = (colour * share, lean * share, finish * share);
                let at = ((top + y) * w + left + x) * 4;
                let up = (1.0 - lean.length_squared()).max(0.0).sqrt();
                for k in 0..3 {
                    albedo[at + k] = encoded[(colour[k].clamp(0.0, 1.0) * 4095.0 + 0.5) as usize];
                    normal[at + k] = byte([lean.x, lean.y, up][k] * 0.5 + 0.5);
                    orm[at + k] = byte(finish[k]);
                }
            }
        }
    }
    TextureMap {
        albedo,
        normal,
        roughness: orm,
        emissive: None,
        width: w as u32,
        height: h as u32,
        mip_level_count: 1,
    }
    .with_mips()
}

fn to_linear(channel: f32) -> f32 {
    let channel = channel.clamp(0.0, 1.0);
    if channel <= 0.040_45 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).det_powf(2.4)
    }
}

/// sRGB's bytes for 4096 steps of linear light, close enough together that
/// neighbours differ by one.
fn encoded() -> &'static [u8] {
    static TABLE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        (0..4096)
            .map(|k| {
                let x = k as f32 / 4095.0;
                let y = if x <= 0.003_130_8 {
                    x * 12.92
                } else {
                    1.055 * x.det_powf(1.0 / 2.4) - 0.055
                };
                (y * 255.0 + 0.5) as u8
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dress::GarmentTexture;
    use crate::human::wardrobe::Wardrobe;

    /// The mean colour of a blue woollen tunic's trim, in linear light, and
    /// the most of each channel anywhere on it.
    fn trim(accent: Option<[f32; 3]>) -> (Vec3, Vec3) {
        let wool: GarmentTexture = serde_json::from_value(serde_json::json!({
            "scale": 5000,
            "rotation": 0,
            "surface": {
                "$type": "Fabric",
                "color_warp": [700, 1500, 3600],
                "color_weft": [500, 1100, 2700],
            },
        }))
        .unwrap();
        let worn = GarmentParams {
            style: "tunic".into(),
            colour: [1.0; 3],
            accent,
            length: 1.0,
            fit: 0.0,
            texture: Some(wool),
        };
        let garment = Wardrobe::get().garment("tunic").unwrap();
        let paint = Paint::of(garment, room(Slot::Top, &[]), &worn);
        assert!(paint.tile.is_some(), "the wool was not woven");
        let (sum, most, count) = garment
            .sheet()
            .region
            .iter()
            .enumerate()
            .filter(|&(_, &part)| {
                paint
                    .parts
                    .get(usize::from(part))
                    .is_some_and(|(_, part)| matches!(part.dye, Dye::Accent(_)) && part.cloth)
            })
            .map(|(at, _)| paint.texel(at % garment.size[0], at / garment.size[0]).0)
            .fold((Vec3::ZERO, Vec3::ZERO, 0), |(sum, most, n), own| {
                (sum + own, most.max(own), n + 1)
            });
        assert!(count > 200, "{count} texels of trim");
        (sum / count as f32, most)
    }

    #[test]
    fn a_second_colour_is_not_dyed_by_the_cloths_own() {
        let (copper, most) = trim(Some([0.72, 0.36, 0.20]));
        assert!(
            copper.x > 2.0 * copper.y && copper.y > 1.5 * copper.z,
            "a copper trim on blue wool is {copper}"
        );
        // Undyed cloth is white: none of it shows where trim and wool meet.
        assert!(most.y < 0.25, "the trim is as light as {most}");
        let (own, _) = trim(None);
        assert!(own.z > 2.0 * own.x, "a trim of the wool's own is {own}");
    }
}
