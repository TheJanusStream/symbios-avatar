//! A person's skin, painted by the place on the resting figure.
//!
//! Every person's points lie at the same [`Place`]s, so a brow, a cheek and a
//! hairline are painted in one frame - the scan's mean head, in metres, the
//! face toward +Z - and land where that person's own face carries them.

use glam::{Vec2, Vec3};
use noise::{NoiseFn, Simplex};
use symbios_texture::generator::TextureMap;
use symbios_texture::normal::{BoundaryMode, height_to_normal};

use super::marks::{Coat, Facet, Ground, Lie, Spot};
use super::template::{Place, Template};
use crate::det::DetMath;
use crate::extras::Extra;
use crate::hair::Cut;
use crate::hair::painted::PaintedHair;
use crate::hair::style::BrowStyle;
use crate::hair::{FollicleParams, HairRecord};
use crate::plan::Composites;
use crate::texture::SkinParams;
use crate::texture::shade::{linear, srgb};

/// The height of the eyes in the paint's frame.
const EYES: f32 = 0.3031;
/// An eye's inner and outer corner.
const CORNERS: [Vec2; 2] = [Vec2::new(0.0205, 0.3005), Vec2::new(0.0440, 0.3004)];
/// The upper and the lower lid's edge between the corners, evenly spaced.
const UPPER: [f32; 14] = [
    0.30052, 0.30295, 0.30401, 0.30477, 0.30534, 0.30567, 0.30576, 0.30564, 0.30529, 0.30481,
    0.30415, 0.30323, 0.30201, 0.30037,
];
const LOWER: [f32; 14] = [
    0.30052, 0.29906, 0.29873, 0.29830, 0.29794, 0.29768, 0.29752, 0.29747, 0.29756, 0.29769,
    0.29806, 0.29848, 0.29911, 0.30037,
];
/// Where the lips meet at the side.
const LIP_CORNER: Vec2 = Vec2::new(0.0254, 0.2306);
/// The upper lip's upper edge and the lower lip's lower one, from the midline
/// to the corner, evenly spaced.
const LIP_TOP: [f32; 18] = [
    0.24086, 0.24109, 0.24132, 0.24152, 0.24163, 0.24161, 0.24140, 0.24096, 0.24030, 0.23955,
    0.23872, 0.23783, 0.23696, 0.23602, 0.23492, 0.23381, 0.23261, 0.23128,
];
const LIP_LOW: [f32; 18] = [
    0.22226, 0.22219, 0.22217, 0.22221, 0.22225, 0.22232, 0.22241, 0.22257, 0.22279, 0.22307,
    0.22344, 0.22390, 0.22449, 0.22520, 0.22596, 0.22675, 0.22762, 0.22890,
];
const NOSE: Vec3 = Vec3::new(0.0, 0.2749, 0.1292);
const CHIN: f32 = 0.1926;

/// How far past a triangle's edge its paint is carried, in texels, so that a
/// blurred sample at a seam finds skin.
const BLEED: f32 = 2.5;

/// What the skin's own roughness is, before the shine of a face.
const ROUGHNESS: f32 = 0.56;

/// Skin from the palest to the deepest, in linear light: warmer than a flat
/// chart's swatches, because a face is lit through as much as lit on.
const TONES: [Vec3; 7] = [
    Vec3::new(0.74, 0.49, 0.38),
    Vec3::new(0.67, 0.415, 0.30),
    Vec3::new(0.58, 0.34, 0.23),
    Vec3::new(0.42, 0.23, 0.145),
    Vec3::new(0.28, 0.145, 0.088),
    Vec3::new(0.165, 0.084, 0.053),
    Vec3::new(0.095, 0.050, 0.035),
];

/// The complexion itself: how deep, and how cool or warm.
pub(crate) fn tone(skin: &SkinParams) -> Vec3 {
    let along = skin.melanin.clamp(0.0, 1.0) * (TONES.len() - 1) as f32;
    let at = (along as usize).min(TONES.len() - 2);
    let tone = TONES[at].lerp(TONES[at + 1], along - at as f32);
    let warm = skin.undertone.clamp(-1.0, 1.0);
    tone * Vec3::new(1.0 - 0.01 * warm, 1.0 + 0.045 * warm, 1.0 - 0.07 * warm)
}

/// Where a place on the head lies in the body's frame, for a triangle that
/// joins the two.
fn on_body(place: &Place) -> Vec3 {
    if place.head {
        place.at * 0.964_37 + Vec3::new(0.0, 1.311_42, 0.017_78)
    } else {
        place.at
    }
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn bump(offset: f32) -> f32 {
    // Nearly nothing past three, and nothing is much quicker to say.
    if offset.abs() > 3.0 {
        return 0.0;
    }
    (-offset * offset).det_exp()
}

fn lid(edge: &[f32; 14], x: f32) -> f32 {
    let t = ((x - CORNERS[0].x) / (CORNERS[1].x - CORNERS[0].x)).clamp(0.0, 1.0) * 13.0;
    let at = (t as usize).min(12);
    edge[at] + (edge[at + 1] - edge[at]) * (t - at as f32)
}

fn sampled(edge: &[f32], share: f32) -> f32 {
    let t = share.clamp(0.0, 1.0) * (edge.len() - 1) as f32;
    let at = (t as usize).min(edge.len() - 2);
    edge[at] + (edge[at + 1] - edge[at]) * (t - at as f32)
}

/// How much a place on the face is lip: a clear edge above, a softer one below.
fn lips(at: Vec3) -> f32 {
    let x = at.x.abs();
    if at.z < 0.09 || x > LIP_CORNER.x + 0.002 || !(0.215..0.248).contains(&at.y) {
        return 0.0;
    }
    let share = x / LIP_CORNER.x;
    let (top, low) = (sampled(&LIP_TOP, share), sampled(&LIP_LOW, share));
    let soft = 0.0009;
    (1.0 - smooth(top - soft, top + soft, at.y))
        * smooth(low - soft * 1.6, low + soft * 1.6, at.y)
        * (1.0 - smooth(LIP_CORNER.x - 0.001, LIP_CORNER.x + 0.001, x))
}

/// The cut of an ordinary brow, which is painted as drawn.
const BROW: Cut = Cut {
    length: 0.5,
    thickness: 0.58,
    density: 0.75,
    droop: 0.5,
};

/// How a pair of brows is drawn.
struct Brows {
    /// The colour at the inner end, and at the tail.
    ink: [Vec3; 2],
    density: f32,
    /// How far the tail hangs, in metres.
    sag: f32,
    rise: f32,
    thick: f32,
    arch: f32,
    tilt: f32,
    span: [f32; 2],
}

/// Everything about one person the painter asks for.
struct Painter<'a> {
    /// Bare skin.
    ground: Painted,
    coat: Coat,
    lip: Vec3,
    lip_share: f32,
    blush: f32,
    freckles: f32,
    feminine: f32,
    ageing: f32,
    brows: Option<Brows>,
    painted: PaintedHair,
    regions: &'a FollicleParams,
    field: Simplex,
    scalp: Vec3,
    /// Whether the vest ends below the shoulders: under a dress or a top
    /// without sleeves its own would show.
    narrow: bool,
}

/// One texel's worth of skin.
#[derive(Clone, Copy)]
pub(crate) struct Painted {
    /// In linear light, as its glow is.
    pub colour: Vec3,
    pub roughness: f32,
    pub metal: f32,
    pub height: f32,
    /// The light it gives off.
    pub glow: Vec3,
    /// How much of the lips' own colour still shows over it.
    pub lips: f32,
}

impl Painted {
    const fn plain(colour: Vec3, roughness: f32) -> Self {
        Self {
            colour,
            roughness,
            metal: 0.0,
            height: 0.0,
            glow: Vec3::ZERO,
            lips: 1.0,
        }
    }
}

impl<'a> Painter<'a> {
    fn new(
        skin: &SkinParams,
        composites: &Composites,
        hair: &'a HairRecord,
        coat: Coat,
        field: Simplex,
    ) -> Self {
        let tone = tone(skin);
        let feminine = smooth(-1.0, 1.0, composites.femininity);
        // Lips are the skin's own colour with the blood near: less of it shows
        // through on deeper skin, which turns brown rather than pink.
        let deep = skin.melanin.clamp(0.0, 1.0);
        let lip = tone * Vec3::new(0.92, 0.42 + 0.16 * deep, 0.46 + 0.16 * deep);
        let painted = hair.painted();
        let brow = &hair.brows;
        let brows = (brow.style != BrowStyle::None || painted.brows.shows()).then(|| {
            let shape = &hair.regions.brows;
            let thick = match brow.style {
                BrowStyle::Thick => 1.35,
                BrowStyle::Sculpted => 0.85,
                BrowStyle::None | BrowStyle::Natural => 1.0,
            };
            let mix = |his: f32, hers: f32| his + (hers - his) * feminine;
            // What the cut asks for past an ordinary brow: bushy, long, sparse
            // or hanging.
            let cut = if brow.style == BrowStyle::None {
                BROW
            } else {
                brow.cut
            };
            let more = ((cut.thickness - BROW.thickness) / (1.0 - BROW.thickness)).max(0.0);
            let thick = thick
                * (0.35 + 0.65 * (cut.thickness / BROW.thickness).min(1.0))
                * (1.0 + 0.5 * more + 1.3 * more * more);
            let long = (cut.length - BROW.length) * 2.0;
            let ink = linear(painted.brows.tone()) * 0.75;
            let tail = linear(Vec3::from_array(brow.tips)) * 0.75;
            Brows {
                ink: [
                    ink,
                    if brow.style == BrowStyle::None {
                        ink
                    } else {
                        ink.lerp(tail, 0.6)
                    },
                ],
                density: painted.brows.density.clamp(0.0, 1.0)
                    * mix(1.05, 1.0)
                    * (0.25 + cut.density),
                sag: 0.011 * (cut.droop - BROW.droop),
                rise: mix(0.0002, 0.0010) + 0.004 * shape.rise,
                thick: mix(0.0050, 0.0038) * thick,
                arch: mix(0.0020, 0.0043) * (1.0 + 0.6 * shape.arch),
                tilt: mix(0.0004, -0.0004),
                span: [
                    mix(0.0110, 0.0125) + 0.0035 * shape.apart,
                    mix(0.0520, 0.0505)
                        + 0.0040 * shape.reach
                        + if long < 0.0 { 0.014 } else { 0.006 } * long,
                ],
            }
        });
        let mut ground = Painted::plain(tone, ROUGHNESS);
        let (mut lip, mut blood) = (lip, 1.0);
        if let Some(hide) = &coat.hide {
            ground = Painted {
                colour: hide.tone,
                roughness: hide.roughness,
                metal: hide.metal,
                height: 0.0,
                glow: hide.glow,
                lips: 1.0,
            };
            (lip, blood) = (hide.lip, hide.blood);
        }
        Self {
            ground,
            coat,
            lip,
            lip_share: 0.62 + 0.26 * feminine,
            blush: skin.blush * (1.0 - 0.6 * deep) * (0.9 + 0.5 * feminine) * blood,
            freckles: skin.freckles,
            feminine,
            ageing: composites.ageing(),
            brows,
            scalp: linear(painted.scalp.tone()),
            narrow: false,
            painted,
            regions: &hair.regions,
            field,
        }
    }

    fn noise(&self, at: Vec3, cycles: f32) -> f32 {
        let at = at * cycles;
        self.field
            .get([f64::from(at.x), f64::from(at.y), f64::from(at.z)]) as f32
    }

    fn at(&self, patch: &Patch, facet: usize, shares: [f32; 3]) -> Painted {
        let wet = Painted::plain;
        match patch.shows {
            Shows::Mouth => wet(Vec3::new(0.055, 0.012, 0.012), 0.4),
            Shows::Teeth => wet(Vec3::new(0.70, 0.66, 0.56), 0.25),
            Shows::Tongue => wet(Vec3::new(0.36, 0.10, 0.09), 0.4),
            Shows::Face => self.face(&patch.place(shares), facet),
            Shows::Body => self.body(patch.place(shares).at, facet),
        }
    }

    /// The body below the head: plain skin in a plain vest and shorts, which
    /// are the skin's own and stay on under everything.
    fn body(&self, at: Vec3, facet: usize) -> Painted {
        let mottle = self.noise(at, 9.0) * 0.045;
        let mut painted = self.ground;
        painted.colour *= Vec3::new(1.0 + 0.4 * mottle, 1.0 + mottle, 1.0 + mottle);
        let x = at.x.abs();
        let sleeve = Vec2::new(x - 0.176, at.y - 1.37).dot(Vec2::new(0.7013, -0.7129));
        let neck = Vec2::new(x / 0.105, (at.y - 1.435) / 0.085).length();
        let vest = if self.narrow {
            at.y > 0.94 && at.y < 1.27 - 0.5 * (x - 0.10).max(0.0) && x < 0.20
        } else {
            at.y > 0.94 && at.y < 1.45 && (sleeve < 0.045 || x < 0.20) && neck > 1.0
        };
        let shorts = at.y <= 0.94 && at.y > 0.60 && x < 0.27;
        if vest || shorts {
            let cloth = if vest { 0.52 } else { 0.10 };
            return Painted::plain(Vec3::new(cloth, cloth * 0.98, cloth * 0.94), 0.85);
        }
        self.marked(at, facet, 0.0, &mut painted);
        painted
    }

    /// Everything on the coat, at a place in the body's frame.
    fn marked(&self, at: Vec3, facet: usize, lips: f32, painted: &mut Painted) {
        if self.coat.marks.is_empty() {
            return;
        }
        let left = at.x >= 0.0;
        let at = Vec3::new(at.x.abs(), at.y, at.z);
        let spot = Spot {
            at,
            left,
            facet,
            lie: Lie::of(at),
            room: super::marks::room(at, lips),
            field: &self.field,
        };
        for mark in &self.coat.marks {
            mark(&spot, painted);
        }
    }

    fn face(&self, place: &Place, facet: usize) -> Painted {
        let at = place.at;
        let (x, y, z) = (at.x.abs(), at.y, at.z);
        let front = smooth(0.030, 0.060, z);
        let mottle = self.noise(at, 28.0) * 0.6 + self.noise(at, 75.0) * 0.4;
        let mut painted = self.ground;
        painted.colour *= Vec3::new(
            1.0 + 0.016 * mottle,
            1.0 + 0.040 * mottle,
            1.0 + 0.040 * mottle,
        );
        let mut colour = painted.colour;

        // Blood near the surface: cheeks, the nose's tip, ears and lids.
        let cheek = bump((x - 0.041) / 0.018) * bump((y - NOSE.y - 0.001) / 0.015) * front;
        let tip =
            ((at - NOSE - Vec3::new(0.0, -0.006, 0.012)) / Vec3::new(0.013, 0.012, 0.020)).length();
        let lids = bump((x - 0.032) / 0.017) * bump((y - EYES - 0.004) / 0.013) * front;
        let blood = (cheek * 1.05 + bump(tip) * 0.75 + place.ear * 0.75 + lids * 0.42) * self.blush;
        let blood = blood.clamp(0.0, 0.9);
        colour = colour.lerp(colour * Vec3::new(0.98, 0.62, 0.55), blood);

        // A shaven jaw's shadow, cooler than the skin, on the masculine half.
        let jaw = bump((y - CHIN - 0.010) / 0.030)
            * smooth(0.0, 0.05, z)
            * (1.0 - smooth(0.25, 0.75, self.feminine));
        colour *= Vec3::ONE - Vec3::new(0.46, 0.40, 0.33) * (0.34 * jaw);

        if self.freckles > 0.0 {
            let where_ = bump(x / 0.055) * bump((y - NOSE.y - 0.010) / 0.026) * front;
            let spot = self.noise(at, 330.0) + 0.35 * self.noise(at, 120.0);
            let spot = smooth(
                1.0 - 0.85 * self.freckles,
                1.15 - 0.55 * self.freckles,
                spot,
            );
            colour *= Vec3::ONE - Vec3::new(0.24, 0.42, 0.52) * (spot * where_);
        }

        // What is painted on lies over the blood and under the lips.
        let on_lips = lips(at);
        painted.colour = colour;
        self.marked(on_body(place), facet, on_lips, &mut painted);
        let Painted {
            mut colour,
            mut roughness,
            mut height,
            metal,
            glow,
            lips: own,
        } = painted;

        // Lips: their own colour, a darker line where they meet, a little shine.
        let lip = on_lips * self.lip_share * own;
        if lip > 0.0 {
            let grain = self.noise(at * Vec3::new(1.0, 0.18, 0.18), 900.0);
            let parting = bump((y - 0.2325 + 0.0012 * (x / LIP_CORNER.x)) / 0.0022);
            let shade = 1.0 + 0.05 * grain - 0.10 * smooth(0.232, 0.236, y) - 0.34 * parting;
            colour = colour.lerp(self.lip * shade, lip);
            roughness += (0.36 - roughness) * lip;
            height += 0.35 * grain * lip;
        }
        if front > 0.0 && (y - EYES).abs() < 0.025 {
            self.eye(at, front, &mut colour, &mut roughness);
        }

        if self.ageing > 0.0 {
            let (fold, spots) = self.folds(at, x);
            let fold = fold * front * (1.0 - on_lips);
            colour *= Vec3::ONE - Vec3::new(0.30, 0.42, 0.42) * fold.min(1.0);
            colour *= Vec3::ONE - Vec3::new(0.18, 0.28, 0.36) * spots;
            height -= 1.5 * fold;
        }

        // The shine of a face: forehead, nose and cheekbones.
        let shine = bump(x / 0.012) * smooth(NOSE.y - 0.005, NOSE.y + 0.02, y) * front
            + 0.5 * cheek
            + 0.6 * bump(x / 0.035) * bump((y - 0.350) / 0.018);
        roughness -= 0.13 * shine.min(1.0) * (1.0 - lip);

        if let Some(brows) = &self.brows
            && (EYES..EYES + 0.05).contains(&y)
        {
            let cover = brows.at(x, y) * front;
            let along = brows.along(x).clamp(0.0, 1.0);
            colour = colour.lerp(brows.ink[0].lerp(brows.ink[1], along), cover);
            roughness += 0.15 * cover;
            height += 0.6 * cover;
        }
        self.beard(place, &mut colour, &mut roughness, &mut height);
        self.crown(place, &mut colour, &mut roughness);
        Painted {
            colour,
            roughness,
            metal,
            height,
            glow,
            lips: own,
        }
    }

    /// Round an eye: a shade in the fold, a line along the upper lid that
    /// thickens outward, a soft one along the lower.
    fn eye(&self, at: Vec3, front: f32, colour: &mut Vec3, roughness: &mut f32) {
        let (x, y) = (at.x.abs(), at.y);
        let (upper, lower) = (lid(&UPPER, x), lid(&LOWER, x));
        let u = (x - CORNERS[0].x) / (CORNERS[1].x - CORNERS[0].x);
        let across = smooth(-0.02, 0.10, u) * (1.0 - smooth(1.05, 1.22, u));
        let made_up = 0.55 + 0.80 * self.feminine;
        let fold = bump((y - upper - 0.0035) / 0.0040) * across * front;
        *colour *= Vec3::ONE - Vec3::new(0.30, 0.46, 0.46) * (fold * (0.42 + 0.33 * self.feminine));
        if y < upper + 0.0004 && y > lower - 0.0004 && u > 0.0 && u < 1.0 && at.z > 0.05 {
            *colour *= Vec3::new(0.80, 0.55, 0.50);
            *roughness = 0.3;
        }
        let wing = 0.0011 * (u - 0.90).clamp(0.0, 0.2) / 0.12 * made_up;
        let thick = (0.0004 + 0.0011 * u.clamp(0.0, 1.1)) * made_up;
        let lash = (1.0 - smooth(thick * 0.8, thick * 1.5 + 0.0004, (y - upper - wing).abs()))
            * smooth(0.02, 0.18, u)
            * (1.0 - smooth(1.0, 1.13, u));
        let under = (1.0 - smooth(0.0002, 0.0010, (y - lower).abs()))
            * smooth(0.35, 0.80, u)
            * (1.0 - smooth(0.95, 1.05, u))
            * 0.45;
        let lash = (lash * 0.94).max(under) * front * made_up.min(1.0);
        *colour = colour.lerp(Vec3::new(0.016, 0.009, 0.008), lash);
    }

    /// The folds a life leaves in a face, and the spots.
    fn folds(&self, at: Vec3, x: f32) -> (f32, f32) {
        let y = at.y;
        let age = self.ageing.min(1.6);
        let waver = self.noise(at, 60.0);
        // From the nose's wing past the mouth's corner, and on down to the jaw.
        let run = (y - 0.232) / 0.040;
        let beside = bump((x - 0.031 + 0.015 * run) / 0.0024)
            * smooth(-0.40, 0.1, run)
            * (1.0 - smooth(0.75, 1.0, run));
        let down = bump((x - 0.0290 - 0.10 * (0.226 - y).max(0.0)) / 0.0018)
            * smooth(0.200, 0.212, y)
            * (1.0 - smooth(0.224, 0.229, y));
        // Rays from the eye's outer corner.
        let from = Vec2::new(x, y) - (CORNERS[1] + Vec2::new(-0.004, 0.0));
        let (reach, turn) = (from.length(), from.y.det_atan2(from.x.max(1.0e-4)));
        let rays = (0.5 + 0.5 * (turn * 11.0 + 0.8 + waver * 0.8).det_cos()).powi(4)
            * smooth(0.009, 0.013, reach)
            * (1.0 - smooth(0.019, 0.027, reach))
            * (1.0 - smooth(0.7, 1.1, turn.abs()));
        // Under the eye, following the socket's rim.
        let across = (x - 0.0315) / 0.0155;
        let rim = EYES - 0.0135 + 0.0050 * across * across;
        let bag = (bump((y - rim) / 0.0017) + 0.45 * bump((y - rim - 0.0042) / 0.0013))
            * (1.0 - smooth(0.80, 1.15, across.abs()));
        // Across the forehead, each line broken where it wants to be.
        let level = y + 0.0035 * (x * 40.0).det_cos() + 0.0011 * waver;
        let line = ((level - 0.3330) / 0.0088).floor();
        let broken = self.noise(Vec3::new(at.x, line * 0.37, 0.5), 21.0);
        let brow = bump(((level - 0.3330) / 0.0088 - line - 0.5) / 0.14)
            * smooth(0.330, 0.337, y)
            * (1.0 - smooth(0.366, 0.374, y))
            * (1.0 - smooth(0.030, 0.050, x))
            * smooth(-0.45, 0.15, broken);
        // Between the brows.
        let frown = bump((x - 0.0062 - 0.08 * (y - 0.3182)) / 0.0013)
            * smooth(0.306, 0.313, y)
            * (1.0 - smooth(0.324, 0.332, y));
        // Above the upper lip.
        let over = (0.5 + 0.5 * (x * 1500.0 + waver).det_sin()).powi(5)
            * smooth(0.2405, 0.2430, y)
            * (1.0 - smooth(0.2450, 0.2490, y))
            * (1.0 - smooth(0.014, 0.020, x));
        let fold = beside
            + 0.7 * down
            + 0.75 * rays
            + 0.65 * bag
            + 0.75 * brow
            + 0.7 * frown
            + 0.35 * over;
        let spot = smooth(0.52, 0.72, self.noise(at + Vec3::splat(3.1), 85.0))
            * smooth(0.6, 1.4, age)
            * smooth(0.035, 0.055, x);
        (fold * age.min(1.3) * 0.8, spot * 0.6)
    }

    /// Painted beard: a shaved jaw's shadow at a low density, stubble above it,
    /// and at a high one the ground under a grown beard.
    ///
    /// The three regions run into each other, so what they cover adds up to
    /// one beard with one soft edge: high over the cheek before the ear, down
    /// past the mouth's corner, round under the jaw.
    fn beard(&self, place: &Place, colour: &mut Vec3, roughness: &mut f32, height: &mut f32) {
        let regions = [
            &self.painted.moustache,
            &self.painted.chin,
            &self.painted.flanks,
        ];
        let at = place.at;
        if at.y > 0.32 || regions.iter().all(|paint| !paint.shows()) {
            return;
        }
        let (x, y, z) = (at.x.abs(), at.y, at.z);
        let over = y - 0.0012 - sampled(&LIP_TOP, x / LIP_CORNER.x);
        let neck = smooth(0.150, 0.182, y);
        // The middle of the chin gives way to the jaw's sides along the same
        // stretch, so nothing shows where they meet.
        let side = smooth(0.012, 0.036, x + 0.008 * (1.0 - self.regions.chin.width));
        // Bare on either side of the tuft under the lip.
        let bare = 0.75
            * smooth(0.004, 0.009, x)
            * (1.0 - smooth(0.014, 0.024, x))
            * smooth(0.204, 0.213, y);
        let cheek = 0.236 + 0.066 * smooth(0.034, 0.076, x);
        let held = [
            smooth(-0.002, 0.004, over)
                * (1.0 - smooth(0.007, 0.019, over))
                * (1.0 - smooth(0.020, 0.040, x))
                * smooth(0.05, 0.07, z),
            (1.0 - smooth(0.218, 0.231, y))
                * (1.0 - side)
                * (1.0 - bare)
                * neck
                * smooth(0.03, 0.06, z),
            (1.0 - smooth(cheek - 0.022, cheek + 0.006, y))
                * side
                * neck
                * smooth(-0.004, 0.022, z),
        ];
        let clear = (1.0 - lips(at)).powi(2) * (1.0 - place.ear);
        let (mut cover, mut tint) = (0.0, Vec3::ZERO);
        for (paint, held) in regions.into_iter().zip(held) {
            if paint.shows() {
                let share = held * clear * paint.density;
                cover += share;
                tint += linear(paint.tone()) * share;
            }
        }
        if cover < 0.004 {
            return;
        }
        let tint = tint / cover;
        // Hairs thin out toward the edge one by one, rather than fading as one.
        let strand = self.noise(at * Vec3::new(1.0, 0.45, 1.0), 900.0);
        let cover = cover.min(1.0);
        let grown = (cover * (0.62 + 0.76 * strand)).clamp(0.0, 0.95);
        // Few and short, they are a shade in the skin and not a colour on it.
        let shade = colour.lerp(tint, 0.35 + 0.65 * smooth(0.25, 0.75, cover));
        *colour = colour.lerp(shade * (0.62 + 0.38 * smooth(0.25, 0.75, cover)), grown);
        *roughness += 0.12 * grown;
        *height += 0.5 * grown * strand;
    }

    /// Hair on the scalp: the crop itself, or the ground under longer hair.
    fn crown(&self, place: &Place, colour: &mut Vec3, roughness: &mut f32) {
        let paint = &self.painted.scalp;
        if !paint.shows() {
            return;
        }
        let at = place.at;
        let round = at.x.abs().det_atan2(at.z - 0.022).to_degrees();
        let ripple = 0.0007 * (round * 0.31 + 1.7 * (round * 0.13).det_sin()).det_sin()
            + 0.0003 * (round * 0.9 + 2.0 * (round * 0.17).det_sin()).det_sin();
        // The same line the locks grow from, so the two end together.
        let above = super::hair::skull::above_hairline(at, &self.regions.scalp) - ripple;
        // The table runs round the ear already; an ear's own share spreads one
        // triangle past it, which is scalp.
        let cover = smooth(-0.0050, 0.0085, above)
            * (1.0 - smooth(0.45, 0.85, place.ear))
            * paint.density.clamp(0.0, 1.0);
        let grain = 0.92 + 0.08 * (round * 4.1 + 2.0 * (at.y * 160.0).det_sin()).det_sin();
        // Hair cut close shows the shade at its roots.
        *colour = colour.lerp(self.scalp * (0.70 * grain), cover);
        *roughness += 0.10 * cover;
    }
}

impl Brows {
    /// How far along the brow a place lies: nothing at its inner end, one at
    /// the tip of its tail.
    fn along(&self, x: f32) -> f32 {
        (x - self.span[0]) / (self.span[1] - self.span[0])
    }

    /// How much brow there is at a place: soft at the inner end, combed up
    /// there and outward along it, thin at the tail.
    fn at(&self, x: f32, y: f32) -> f32 {
        let t = self.along(x);
        if !(-0.2..1.2).contains(&t) {
            return 0.0;
        }
        let bow = (t - 0.64) / 0.64;
        let level =
            EYES + 0.0182 + self.rise + self.arch * (1.0 - bow * bow) + self.tilt * (1.0 - t)
                - self.sag * t.max(0.0) * t;
        let tail = ((t - 0.58) / 0.42).clamp(0.0, 1.0).det_powf(1.4);
        let half = self.thick * (0.70 + 0.55 * t).clamp(0.0, 1.0) * (1.0 - 0.80 * tail);
        let off = (y - level) / half.max(1.0e-5);
        let t01 = t.clamp(0.0, 1.0);
        let lean = (x - self.span[0]) * (0.35 + 1.1 * t01) - (y - level) * (1.25 - 1.1 * t01);
        let strokes = 0.5
            + 0.3 * (lean * 3100.0 + 2.4 * (x * 700.0).det_sin()).det_sin()
            + 0.2 * (lean * 1900.0 + 3.0 * (y * 900.0).det_sin()).det_sin();
        let past = (off.abs() - 0.25).max(0.0);
        let soft = (-past * past * if off > 0.0 { 1.9 } else { 2.6 }).det_exp();
        let ends = smooth(-0.10, 0.22, t) * (1.0 - smooth(0.86, 1.05, t));
        (ends * soft * (0.78 + 0.22 * strokes) * self.density * 1.12).clamp(0.0, 0.96)
    }
}

/// What a triangle of the atlas shows.
#[derive(Clone, Copy, PartialEq)]
enum Shows {
    Face,
    Body,
    Teeth,
    Tongue,
    Mouth,
}

/// One triangle of the atlas, ready to be asked for any place in it.
struct Patch {
    shows: Shows,
    places: [Place; 3],
    /// Its first corner in texels, and what turns a step from there into the
    /// shares of the other two.
    from: Vec2,
    shares: [Vec2; 2],
}

impl Patch {
    fn shares(&self, texel: Vec2) -> [f32; 3] {
        let step = texel - self.from;
        let [b, c] = self.shares.map(|of| of.dot(step));
        [1.0 - b - c, b, c]
    }

    fn place(&self, shares: [f32; 3]) -> Place {
        let [a, b, c] = &self.places;
        let blend = |read: fn(&Place) -> f32| {
            (read(a) * shares[0] + read(b) * shares[1] + read(c) * shares[2]).clamp(0.0, 1.0)
        };
        Place {
            at: a.at * shares[0] + b.at * shares[1] + c.at * shares[2],
            head: self.shows == Shows::Face,
            ear: blend(|place| place.ear),
            lip: blend(|place| place.lip),
            inside: false,
        }
    }
}

/// No triangle's.
const NOBODY: u16 = u16::MAX;

/// Every triangle that has a place of its own in an atlas `side` texels
/// square, and which of them each texel belongs to: the one that holds its
/// middle, or one that comes within [`BLEED`] of it.
fn charted(template: &Template, side: usize) -> (Vec<Patch>, Vec<u16>) {
    let shows = |island: u8| {
        let named = template.islands[usize::from(island)].as_str();
        match named {
            "mouth" => Shows::Mouth,
            "teeth_up" | "teeth_low" => Shows::Teeth,
            "tongue" => Shows::Tongue,
            _ => Shows::Body,
        }
    };
    let limbs = ["leg", "arm", "hand", "foot"].map(|name| template.island(name));
    let half = template.triangles.len() / 2;
    let mut patches = Vec::with_capacity(template.triangles.len());
    let mut owner = vec![NOBODY; side * side];
    let mut held = vec![false; side * side];
    for (at, triangle) in template.triangles.iter().enumerate() {
        let corners = triangle.map(|corner| template.corners[corner as usize]);
        // A limb's two sides share one place in the atlas.
        if at >= half && limbs.contains(&Some(corners[0].island)) {
            continue;
        }
        let mut places = corners.map(|corner| template.places[corner.point as usize]);
        let mut shows = shows(corners[0].island);
        if places.iter().all(|place| place.head) {
            if shows == Shows::Body {
                shows = Shows::Face;
            }
        } else {
            for place in &mut places {
                place.at = on_body(place);
            }
        }
        let ears = corners.map(|corner| corner.uv * side as f32);
        let area = (ears[1] - ears[0]).perp_dot(ears[2] - ears[0]);
        if area.abs() < 1.0e-9 {
            continue;
        }
        let patch = Patch {
            shows,
            places,
            from: ears[0],
            shares: [
                (ears[0] - ears[2]).perp() / area,
                (ears[1] - ears[0]).perp() / area,
            ],
        };
        let low = (ears[0].min(ears[1]).min(ears[2]) - BLEED).max(Vec2::ZERO);
        let high = (ears[0].max(ears[1]).max(ears[2]) + BLEED).min(Vec2::splat(side as f32 - 1.0));
        // How much of each share one texel is, away from the edge across.
        let slack = [
            (ears[2] - ears[1]).length(),
            (ears[0] - ears[2]).length(),
            (ears[1] - ears[0]).length(),
        ]
        .map(|edge| BLEED * edge / area.abs());
        let own = patches.len() as u16;
        for row in low.y as usize..=high.y as usize {
            for column in low.x as usize..=high.x as usize {
                let shares = patch.shares(Vec2::new(column as f32 + 0.5, row as f32 + 0.5));
                let inside = shares.iter().all(|&share| share >= -1.0e-4);
                let near = shares
                    .iter()
                    .zip(&slack)
                    .all(|(share, slack)| *share > -slack);
                let index = row * side + column;
                if near && (inside || !held[index]) {
                    held[index] |= inside;
                    owner[index] = own;
                }
            }
        }
        patches.push(patch);
    }
    (patches, owner)
}

/// The seed of the noise everything here is mottled with.
const FIELD: u32 = 11;

/// The resting figure's skin, facet by facet as the atlas is charted.
fn ground(patches: &[Patch]) -> Ground {
    let facets = patches
        .iter()
        .map(|patch| {
            let at = if patch.shows == Shows::Face {
                patch.places.map(|place| on_body(&place))
            } else {
                patch.places.map(|place| place.at)
            };
            // The mouth and what is in it take no paint, and lie out of reach.
            let away = matches!(patch.shows, Shows::Mouth | Shows::Teeth | Shows::Tongue);
            Facet {
                at: if away { [Vec3::NEG_X; 3] } else { at },
                out: (at[1] - at[0]).cross(at[2] - at[0]).normalize_or(Vec3::Z),
            }
        })
        .collect();
    Ground { facets }
}

/// Paints a person's atlas, `side` texels square; `narrow` is a vest without
/// sleeves.
pub(crate) fn paint(
    skin: &SkinParams,
    composites: &Composites,
    hair: &HairRecord,
    extras: &[Extra],
    narrow: bool,
    side: u32,
) -> TextureMap {
    let size = side as usize;
    let count = size * size;
    let (patches, owner) = charted(Template::get(), size);
    let coat = if Coat::worn(extras) {
        Coat::of(extras, &ground(&patches))
    } else {
        Coat::default()
    };
    let lit = coat.lit;
    let mut painter = Painter::new(skin, composites, hair, coat, Simplex::new(FIELD));
    painter.narrow = narrow;
    let mut albedo = Vec::with_capacity(count * 4);
    let mut orm = Vec::with_capacity(count * 4);
    let mut heights = Vec::with_capacity(count);
    let mut glow = Vec::with_capacity(if lit { count * 4 } else { 0 });
    for (index, &own) in owner.iter().enumerate() {
        // What no triangle reaches is plain skin, so nothing foreign bleeds in
        // when the atlas is drawn small.
        let facet = usize::from(own);
        let painted = patches.get(facet).map_or(painter.ground, |patch| {
            let texel = Vec2::new((index % size) as f32 + 0.5, (index / size) as f32 + 0.5);
            painter.at(patch, facet, patch.shares(texel))
        });
        let rgb = srgb(painted.colour.clamp(Vec3::ZERO, Vec3::ONE)) * 255.0;
        albedo.extend([rgb.x as u8, rgb.y as u8, rgb.z as u8, 255]);
        let least = 0.25 - 0.15 * painted.metal;
        orm.extend([
            255,
            (painted.roughness.clamp(least, 0.9) * 255.0) as u8,
            (painted.metal.clamp(0.0, 1.0) * 255.0) as u8,
            255,
        ]);
        heights.push(f64::from(painted.height));
        if lit {
            let rgb = srgb(painted.glow.clamp(Vec3::ZERO, Vec3::ONE)) * 255.0;
            glow.extend([rgb.x as u8, rgb.y as u8, rgb.z as u8, 255]);
        }
    }
    TextureMap {
        albedo,
        normal: height_to_normal(&heights, side, side, 0.15, BoundaryMode::Clamp),
        roughness: orm,
        emissive: lit.then_some(glow),
        width: side,
        height: side,
        mip_level_count: 1,
    }
}
