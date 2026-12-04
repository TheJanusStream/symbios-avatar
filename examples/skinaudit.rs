//! What the painted skin holds, and what painting it costs (#500).
//!
//! The skin texturing overhaul (milestone #24, "bake shape, not light") moves
//! light out of the skin atlas, and every step of it has to show what it
//! changed in the atlas and in the build's time. This is that instrument's
//! number half; `render -- --pass albedo` and the Bevy viewer are its eyes.
//!
//! **The body**: the default person, `AvatarRecord::new("Skin",
//! Archetype::default())`, with only its melanin moved, at four complexions
//! along the axis - I, III, V and VI at melanin 0, 0.4, 0.75 and 1. Nothing
//! else is rolled or restyled, so the lit shots of the same step can build the
//! very same records (`--records` writes them).
//!
//! **The histogram**: each body built at the default [`AvatarConfig`] (atlas
//! 1024), its painted albedo (`Avatar::skin.albedo`, RGBA8 sRGB) read per
//! channel - minimum, 1st, 5th, 50th, 95th and 99th percentile and maximum, by
//! nearest rank, and the share at 255, a channel the painter clamped (it
//! truncates `colour * 255`) - against Filament's sRGB floors for a non-metal
//! base colour, 30 tolerant and 50 strict, and its ceiling, 240, read two
//! ways: by the darkest (and brightest) channel, and by luminance (Rec. 709
//! over the linear channels, encoded back to sRGB), because a dark tone can
//! sit under a floor by one channel alone. Beside it the ORM map's red, the
//! occlusion the bake writes into the atlas, which the overhaul replaces.
//! Every share is of atlas texels, not of skin: the face's charts are packed
//! denser than the body's, so a share is not an area (`docs/instruments.md`).
//!
//! **Only covered texels count.** The painter leaves a texel no chart covers
//! as zero in all four bytes and writes alpha 255 into every texel it paints
//! (`texture::skin::paint_skin_with`), so alpha 0 is "not covered"; the run
//! checks that every alpha is one of the two and that the ORM's agrees.
//!
//! **The regions** are told apart through the public API, by rasterising the
//! built meshes' own triangles in atlas space (a texel belongs to a triangle
//! its centre lies in):
//!
//! - `head`: inside a skin triangle two of whose corners are held hardest by a
//!   joint of the head zone; `body`: inside any other skin triangle; `drawn`:
//!   the two together, the texels the skin mesh shows.
//! - `hair`: drawn, and its albedo moves when the same body is built with every
//!   hair region's style and paint turned off (`AvatarConfig::hair`): the
//!   painted hair layer, wherever it lies.
//! - `mouth`: drawn, no hair, and moved by the melanin axis less than half as
//!   far as a typical skin texel between I and VI: mostly not the complexion,
//!   which is the inside of the mouth and the teeth (they keep 15% of it). The
//!   run prints both distances.
//! - `skin` under `head`, and `body`, are what is left: the complexion itself.
//! - A covered texel inside a cloth triangle and no skin triangle is skin the
//!   clothes hide; one inside no drawn triangle is gutter: the bake's dilation
//!   and edge margin, which bilinear taps at a chart's edge read (the atlas
//!   carries no mip chain), and skin the bake paints but the drawn mesh cuts
//!   away (the wrist stubs `extremity::weld` removes). Both are counted, and
//!   are in `atlas`, which also counts a chart edge's colour once more for
//!   every texel the dilation copies it to: quote `drawn` and the regions.
//!
//! **A bridge is left out of the regions.** The skin mesh carries triangles
//! that join two charts across the atlas - where an attached hand is welded to
//! its wrist, a ring a centimetre wide on the body spans a quarter to half the
//! atlas - and rasterised, one would claim every texel of every chart it
//! passes over. The bake fills every texel a triangle it draws touches (its
//! margin, 0.71 texels, is half a texel's diagonal), so a skin triangle that
//! touches a texel no chart covers is not one it drew, and is a bridge. The
//! run prints how many, how many are on the limbs, the uncovered texels they
//! touch (the empty ones among those a renderer samples under them), and the
//! longest atlas edge of
//! a triangle kept against the shortest bridge's. A bridge that touched no
//! uncovered texel would be kept, and would claim what it lies over.
//!
//! **The cost**: the whole `Avatar::build_with` at atlas 1024 and at atlas 32,
//! per complexion; the difference is the cost that scales with the atlas,
//! which is the bake plus the paint - for this body, whose outfit wears no
//! texture (a textured outfit's cloth atlas, half the skin's side, would be
//! painted inside it too: `dress::cloth`), and less the bake's per-vertex
//! work, which does not scale. Each built avatar is dropped after its clock
//! stops. The bake and the paint are not timed apart here: the
//! build calls the crate's own `bake_measured` and `paint_skin_with`, and
//! feeding the public `bake` and `paint_skin` this body would need a second
//! copy of the build's recipe (the attached parts placed in body space, the
//! mouth channel, the follicles), which is an instrument measuring a copy of
//! the thing rather than the thing (`docs/instruments.md`).
//!
//! ```text
//! cargo run --release --example skinaudit                       # histograms
//! cargo run --release --example skinaudit -- --time 7           # and the cost, 7 samples
//! cargo run --release --example skinaudit -- --write exports/skin-matrix/atlas
//! cargo run --release --example skinaudit -- --records exports/skin-matrix/records
//! ```
//!
//! `--write DIR` writes each complexion's albedo, ORM and region map as PNGs
//! (`skin-I-albedo.png`, `skin-I-orm.png`, `skin-I-regions.png`: head skin
//! red, hair yellow, mouth magenta, body green, hidden under cloth blue,
//! gutter grey, uncovered black). `--records DIR` writes each complexion's
//! record as pretty JSON (`skin-I.json`, `skin-III.json`, `skin-V.json`,
//! `skin-VI.json`), the serialised `AvatarRecord` the build was given, and
//! reads it back to check it round-trips. Output belongs under `exports/`,
//! which git ignores.
//!
//! **Time it on a quiet machine, and compare two binaries, never two runs of
//! one.** Each figure is the fastest of its samples after one warm-up, the one
//! least disturbed by whatever else the desktop was doing; the median is
//! printed beside it so a noisy run shows itself. The web worker's cost of the
//! same builds is measured outside the crate, as a scratch `cdylib` timed in
//! node (the Overlands memory's #1330 method); #500 records the figures and
//! the method.

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;

use symbios_avatar::{
    Archetype, Avatar, AvatarConfig, AvatarRecord, HairRecord, MeshKind, PolyMesh, Rig, Vec2, Zone,
};

/// The four complexions: a label and the melanin it is built at.
const COMPLEXIONS: [(&str, f32); 4] = [("I", 0.0), ("III", 0.4), ("V", 0.75), ("VI", 1.0)];

/// Filament's floors for a non-metal base colour in sRGB, tolerant and strict.
const FLOORS: [u8; 2] = [30, 50];
/// And its ceiling.
const CEILING: u8 = 240;

/// The default person at one melanin, and nothing else moved.
fn record(melanin: f32) -> AvatarRecord {
    let mut record = AvatarRecord::new("Skin", Archetype::default());
    record.skin.melanin = melanin;
    record.sanitize();
    record
}

/// The default build settings with every hair region's style and paint off
/// ([`HairRecord::bald`]): the same body with no painted hair layer.
fn bald() -> AvatarConfig {
    AvatarConfig {
        hair: Some(HairRecord::bald()),
        ..AvatarConfig::default()
    }
}

/// What one texel of the atlas is, by the meshes drawn over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Region {
    /// No chart covers it: alpha 0, excluded from every count.
    Uncovered,
    /// Covered, and inside no triangle of the skin or the cloth.
    Gutter,
    /// Inside a cloth triangle and no skin triangle.
    Hidden,
    /// Inside a skin triangle not of the head.
    Body,
    /// Inside a skin triangle of the head.
    Head,
}

/// A triangle of a mesh's faces, fanned, as its three corners.
fn triangles(mesh: &PolyMesh) -> impl Iterator<Item = [u32; 3]> + '_ {
    mesh.faces.iter().flat_map(|face| {
        (1..face.len().saturating_sub(1)).map(|corner| [face[0], face[corner], face[corner + 1]])
    })
}

/// How near a texel's centre must lie to a triangle, in texels, for the
/// triangle to touch it: half a texel's diagonal, as the bake's own margin
/// (`texture::bake::COVER`, 0.71) reaches every texel a triangle crosses.
///
/// A copy of that private constant, which this test leans on: were `COVER`
/// ever cut under half a diagonal, triangles the bake drew would start to read
/// as bridges here, and the printed longest edge kept against the shortest
/// bridge's is where that would show.
const TOUCH: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// The distance in texels from `p` to the triangle `corners`, `0` inside.
fn distance_to(corners: [Vec2; 3], p: Vec2) -> f32 {
    let side = |a: Vec2, b: Vec2| (b - a).perp_dot(p - a);
    let area = (corners[1] - corners[0]).perp_dot(corners[2] - corners[0]);
    let inside = (0..3).all(|i| side(corners[i], corners[(i + 1) % 3]) * area.signum() >= 0.0);
    if inside && area != 0.0 {
        return 0.0;
    }
    (0..3)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 3]);
            let along = (b - a).length_squared();
            let t = if along > 0.0 {
                ((p - a).dot(b - a) / along).clamp(0.0, 1.0)
            } else {
                0.0
            };
            p.distance(a + (b - a) * t)
        })
        .fold(f32::INFINITY, f32::min)
}

/// The skin mesh's triangles split into skin and bridges. The bake fills every
/// texel any triangle it draws touches, so a triangle of the skin mesh that
/// touches a texel no chart covers is not one the bake drew: it joins two of
/// them across the atlas.
struct Bridges {
    /// Per mesh of [`Avatar::meshes`], per fanned triangle, whether a bridge.
    marks: Vec<Vec<bool>>,
    count: usize,
    /// How many of them are held hardest by a limb's joints, the wrist and
    /// ankle welds' zones.
    on_limbs: usize,
    /// The uncovered texels they touch.
    touched: usize,
    /// The longest atlas edge of a triangle kept, and the shortest of a
    /// bridge's longest, in texels.
    kept: f32,
    shortest: f32,
}

impl Bridges {
    fn of(avatar: &Avatar, albedo: &[u8]) -> Self {
        let side = avatar.skin.width;
        let mut touched = vec![false; (side * side) as usize];
        let (mut kept, mut shortest) = (0.0f32, f32::INFINITY);
        let mut on_limbs = 0;
        let mut marks = Vec::new();
        for drawn in &avatar.meshes {
            let mesh = &drawn.mesh;
            let mut mesh_marks = Vec::new();
            if drawn.kind == MeshKind::Skin && mesh.uvs.len() == mesh.positions.len() {
                for triangle in triangles(mesh) {
                    let corners = triangle.map(|v| mesh.uvs[v as usize] * side as f32);
                    let bridge = touch_uncovered(corners, albedo, side, &mut touched);
                    let longest = (0..3)
                        .map(|i| corners[i].distance(corners[(i + 1) % 3]))
                        .fold(0.0, f32::max);
                    if bridge {
                        shortest = shortest.min(longest);
                        let limbs = triangle
                            .iter()
                            .filter_map(|&v| held_by(mesh, &avatar.rig, v))
                            .filter(|zone| {
                                matches!(
                                    zone,
                                    Zone::UpperLimb(_) | Zone::LowerLimb(_) | Zone::Extremity(_)
                                )
                            })
                            .count();
                        on_limbs += usize::from(limbs >= 2);
                    } else {
                        kept = kept.max(longest);
                    }
                    mesh_marks.push(bridge);
                }
            }
            marks.push(mesh_marks);
        }
        let count = marks.iter().flatten().filter(|&&bridge| bridge).count();
        Self {
            marks,
            count,
            on_limbs,
            touched: touched.iter().filter(|&&t| t).count(),
            kept,
            shortest,
        }
    }
}

/// Whether the triangle `corners`, in texels, touches a texel `albedo` leaves
/// uncovered, marking each one it touches in `touched`.
fn touch_uncovered(corners: [Vec2; 3], albedo: &[u8], side: u32, touched: &mut [bool]) -> bool {
    // Every texel whose centre can lie within TOUCH, bounded as the bake
    // bounds its own: the floor below and the ceiling above, exclusive.
    let lo = (corners[0].min(corners[1]).min(corners[2]) - Vec2::splat(TOUCH)).floor();
    let hi = (corners[0].max(corners[1]).max(corners[2]) + Vec2::splat(TOUCH)).ceil();
    let (x0, y0) = (lo.x.max(0.0) as u32, lo.y.max(0.0) as u32);
    let (x1, y1) = (
        (hi.x.max(0.0) as u32).min(side),
        (hi.y.max(0.0) as u32).min(side),
    );
    let mut any = false;
    for y in y0..y1 {
        for x in x0..x1 {
            let at = (y * side + x) as usize;
            if albedo[at * 4 + 3] == 0
                && distance_to(corners, Vec2::new(x as f32 + 0.5, y as f32 + 0.5)) <= TOUCH
            {
                any = true;
                touched[at] = true;
            }
        }
    }
    any
}

/// Calls `mark` with the index of every texel whose centre lies inside
/// `triangle` of `mesh` in an atlas `side` texels across.
fn rasterise(mesh: &PolyMesh, triangle: [u32; 3], side: u32, mut mark: impl FnMut(usize)) {
    let [a, b, c] = triangle.map(|v| mesh.uvs[v as usize] * side as f32);
    let edge = |from: Vec2, to: Vec2, p: Vec2| (to - from).perp_dot(p - from);
    let area = edge(a, b, c);
    if area.abs() < 1e-9 {
        return;
    }
    let (lo, hi) = (a.min(b).min(c).floor(), a.max(b).max(c).ceil());
    let (x0, y0) = (lo.x.max(0.0) as u32, lo.y.max(0.0) as u32);
    let (x1, y1) = (
        (hi.x.max(0.0) as u32).min(side),
        (hi.y.max(0.0) as u32).min(side),
    );
    for y in y0..y1 {
        for x in x0..x1 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let inside = [edge(b, c, p), edge(c, a, p), edge(a, b, p)]
                .iter()
                .all(|&w| w * area.signum() >= 0.0);
            if inside {
                mark((y * side + x) as usize);
            }
        }
    }
}

/// The zone of the joint that holds `vertex` of `mesh` hardest.
fn held_by(mesh: &PolyMesh, rig: &Rig, vertex: u32) -> Option<Zone> {
    mesh.skin
        .get(vertex as usize)
        .and_then(|held| held.iter().max_by(|a, b| a.weight.total_cmp(&b.weight)))
        .map(|strongest| rig.joints[usize::from(strongest.joint)].zone)
}

/// Every texel's region, from the built meshes drawn over the atlas.
fn regions(avatar: &Avatar, albedo: &[u8], bridges: &Bridges) -> Vec<Region> {
    let side = avatar.skin.width;
    let mut out: Vec<Region> = albedo
        .as_chunks::<4>()
        .0
        .iter()
        .map(|texel| {
            if texel[3] == 0 {
                Region::Uncovered
            } else {
                Region::Gutter
            }
        })
        .collect();
    let drawable = |mesh: &PolyMesh| mesh.uvs.len() == mesh.positions.len();
    for drawn in &avatar.meshes {
        if drawn.kind == MeshKind::Cloth && drawable(&drawn.mesh) {
            for triangle in triangles(&drawn.mesh) {
                rasterise(&drawn.mesh, triangle, side, |at| {
                    if out[at] == Region::Gutter {
                        out[at] = Region::Hidden;
                    }
                });
            }
        }
    }
    for (drawn, marks) in avatar.meshes.iter().zip(&bridges.marks) {
        if drawn.kind != MeshKind::Skin || !drawable(&drawn.mesh) {
            continue;
        }
        let mesh = &drawn.mesh;
        for (triangle, _) in triangles(mesh).zip(marks).filter(|(_, bridge)| !**bridge) {
            let head = triangle
                .iter()
                .filter(|&&v| held_by(mesh, &avatar.rig, v) == Some(Zone::Head))
                .count()
                >= 2;
            rasterise(mesh, triangle, side, |at| {
                out[at] = if head { Region::Head } else { Region::Body };
            });
        }
    }
    out
}

/// An sRGB byte as linear light, by the piecewise curve a GPU decodes with.
fn linear(value: u8) -> f32 {
    let value = f32::from(value) / 255.0;
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear light encoded as sRGB on 0-255, unrounded.
fn encoded(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    255.0
        * if value <= 0.003_130_8 {
            value * 12.92
        } else {
            1.055 * value.powf(1.0 / 2.4) - 0.055
        }
}

/// A texel's luminance, Rec. 709 over its linear channels, as sRGB 0-255.
fn luminance(albedo: &[u8]) -> f32 {
    encoded(0.2126 * linear(albedo[0]) + 0.7152 * linear(albedo[1]) + 0.0722 * linear(albedo[2]))
}

/// One region's counts: a histogram per albedo channel and of the ORM's red.
struct Tally {
    channels: [[u64; 256]; 3],
    occlusion: [u64; 256],
    texels: u64,
    /// Per channel, texels at 255: clamped by the painter.
    clipped: [u64; 3],
    /// Under each floor by the darkest channel, and over the ceiling by the
    /// brightest.
    under: [u64; 2],
    over: u64,
    /// The same by luminance.
    dim: [u64; 2],
    bright: u64,
}

impl Tally {
    fn new() -> Self {
        Self {
            channels: [[0; 256]; 3],
            occlusion: [0; 256],
            texels: 0,
            clipped: [0; 3],
            under: [0; 2],
            over: 0,
            dim: [0; 2],
            bright: 0,
        }
    }

    fn add(&mut self, albedo: &[u8], orm: &[u8]) {
        for (channel, &value) in albedo[..3].iter().enumerate() {
            self.channels[channel][usize::from(value)] += 1;
            self.clipped[channel] += u64::from(value == 255);
        }
        self.occlusion[usize::from(orm[0])] += 1;
        self.texels += 1;
        let darkest = albedo[..3].iter().copied().min().unwrap_or(0);
        let brightest = albedo[..3].iter().copied().max().unwrap_or(0);
        for (count, floor) in self.under.iter_mut().zip(FLOORS) {
            *count += u64::from(darkest < floor);
        }
        self.over += u64::from(brightest > CEILING);
        let light = luminance(albedo);
        for (count, floor) in self.dim.iter_mut().zip(FLOORS) {
            *count += u64::from(light < f32::from(floor));
        }
        self.bright += u64::from(light > f32::from(CEILING));
    }

    fn share(&self, count: u64) -> f64 {
        100.0 * count as f64 / self.texels.max(1) as f64
    }
}

/// The value at quantile `q` of a histogram of `n` samples, by nearest rank:
/// `q = 0` is the minimum and `q = 1` the maximum.
fn quantile(histogram: &[u64; 256], n: u64, q: f64) -> u8 {
    let rank = ((q * n as f64).ceil() as u64).clamp(1, n.max(1));
    let mut seen = 0;
    for (value, &count) in histogram.iter().enumerate() {
        seen += count;
        if seen >= rank {
            return value as u8;
        }
    }
    255
}

/// The quantiles every channel is reported at.
const QUANTILES: [f64; 7] = [0.0, 0.01, 0.05, 0.5, 0.95, 0.99, 1.0];

fn print_tally(name: &str, tally: &Tally) {
    if tally.texels == 0 {
        println!("  {name:7} {:>8}  (none)", 0);
        return;
    }
    for (channel, label) in ["R", "G", "B"].into_iter().enumerate() {
        let values: Vec<String> = QUANTILES
            .iter()
            .map(|&q| format!("{:>4}", quantile(&tally.channels[channel], tally.texels, q)))
            .collect();
        if channel == 0 {
            print!("  {name:7} {:>8}", tally.texels);
        } else {
            print!("  {:7} {:>8}", "", "");
        }
        print!(
            "  {label} {} {:6.2}%",
            values.concat(),
            tally.share(tally.clipped[channel])
        );
        match channel {
            0 => println!(
                "   channel  <30 {:6.2}%  <50 {:6.2}%  >240 {:6.2}%",
                tally.share(tally.under[0]),
                tally.share(tally.under[1]),
                tally.share(tally.over)
            ),
            1 => println!(
                "   luma     <30 {:6.2}%  <50 {:6.2}%  >240 {:6.2}%",
                tally.share(tally.dim[0]),
                tally.share(tally.dim[1]),
                tally.share(tally.bright)
            ),
            _ => println!(
                "   ORM R min {:3}  p1 {:3}  median {:3}",
                quantile(&tally.occlusion, tally.texels, 0.0),
                quantile(&tally.occlusion, tally.texels, 0.01),
                quantile(&tally.occlusion, tally.texels, 0.5)
            ),
        }
    }
}

/// Writes an RGBA8 buffer as a PNG, saying so on failure.
fn write_png(path: &Path, side: u32, pixels: Vec<u8>) -> bool {
    let saved = image::RgbaImage::from_raw(side, side, pixels)
        .ok_or_else(|| "pixel buffer is the wrong size".to_owned())
        .and_then(|picture| picture.save(path).map_err(|e| e.to_string()));
    match saved {
        Ok(()) => {
            println!("wrote {}", path.display());
            true
        }
        Err(error) => {
            eprintln!("cannot write {}: {error}", path.display());
            false
        }
    }
}

/// Writes `record` as pretty JSON to `path` and checks it reads back as itself.
fn write_record(path: &Path, record: &AvatarRecord) -> Result<(), String> {
    let text = serde_json::to_string_pretty(record).map_err(|e| e.to_string())?;
    std::fs::write(path, &text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let read = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let back: AvatarRecord = serde_json::from_str(&read).map_err(|e| e.to_string())?;
    if &back != record {
        return Err(format!(
            "{} does not read back as the record",
            path.display()
        ));
    }
    let again = serde_json::to_string_pretty(&back).map_err(|e| e.to_string())?;
    if again != text {
        return Err(format!("{} does not write back the same", path.display()));
    }
    println!("wrote {} (round-trips)", path.display());
    Ok(())
}

/// The fastest and the median of `samples` timings of `run`, in milliseconds.
/// What `run` makes is dropped after its clock stops, so freeing it is not
/// timed.
fn clock<T>(samples: usize, mut run: impl FnMut() -> T) -> (f64, f64) {
    drop(run());
    let mut taken: Vec<f64> = (0..samples)
        .map(|_| {
            let started = Instant::now();
            let made = black_box(run());
            let elapsed = started.elapsed().as_secs_f64() * 1e3;
            drop(made);
            elapsed
        })
        .collect();
    taken.sort_by(f64::total_cmp);
    (taken[0], taken[taken.len() / 2])
}

/// One complexion, built: as the record asks, and with no hair.
struct Built {
    label: &'static str,
    record: AvatarRecord,
    avatar: Avatar,
    bare: Avatar,
}

impl Built {
    /// The base level of the albedo, the ORM and the hairless albedo.
    fn maps(&self) -> (&[u8], &[u8], &[u8]) {
        let skin = &self.avatar.skin;
        let base = (skin.width * skin.height * 4) as usize;
        (
            &skin.albedo[..base],
            &skin.roughness[..base],
            &self.bare.skin.albedo[..base],
        )
    }

    /// Per texel, whether the painted hair layer moved it.
    fn painted(&self) -> Vec<bool> {
        let (albedo, _, bare) = self.maps();
        albedo
            .as_chunks::<4>()
            .0
            .iter()
            .zip(bare.as_chunks::<4>().0.iter())
            .map(|(a, b)| a[3] != 0 && a[..3] != b[..3])
            .collect()
    }
}

/// The histograms of one complexion, its checks, and its PNGs if asked.
/// `fixed` is per texel whether the melanin axis barely moves it, with no hair
/// painted on it at either end: the mouth. False if a check failed.
fn audit(built: &Built, fixed: &[bool], write: Option<&Path>) -> bool {
    let (albedo, orm, bare) = built.maps();
    let avatar = &built.avatar;
    let total = albedo.len() / 4;
    let alphas = |buffer: &[u8], wanted: u8| {
        buffer
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|texel| texel[3] == wanted)
            .count()
    };
    let (covered, uncovered) = (alphas(albedo, 255), alphas(albedo, 0));
    let masks_agree = albedo
        .as_chunks::<4>()
        .0
        .iter()
        .zip(orm.as_chunks::<4>().0.iter())
        .all(|(a, o)| a[3] == o[3]);
    let bare_agrees = albedo
        .as_chunks::<4>()
        .0
        .iter()
        .zip(bare.as_chunks::<4>().0.iter())
        .all(|(a, b)| a[3] == b[3]);
    let bridges = Bridges::of(avatar, albedo);
    let map = regions(avatar, albedo, &bridges);
    let painted = built.painted();

    let mut atlas = Tally::new();
    let mut drawn = Tally::new();
    let mut head = Tally::new();
    let mut skin = Tally::new();
    let mut hair = Tally::new();
    let mut constant = Tally::new();
    let mut body = Tally::new();
    let (mut hidden, mut gutter) = (0usize, 0usize);
    let (mut hair_on_body, mut fixed_on_body) = (0usize, 0usize);
    for (at, region) in map.iter().enumerate() {
        let (a, o) = (&albedo[at * 4..at * 4 + 4], &orm[at * 4..at * 4 + 4]);
        match region {
            Region::Uncovered => continue,
            Region::Hidden => hidden += 1,
            Region::Gutter => gutter += 1,
            Region::Head | Region::Body => {
                drawn.add(a, o);
                let on_head = *region == Region::Head;
                if on_head {
                    head.add(a, o);
                }
                if painted[at] {
                    hair.add(a, o);
                    hair_on_body += usize::from(!on_head);
                } else if fixed[at] {
                    constant.add(a, o);
                    fixed_on_body += usize::from(!on_head);
                } else if on_head {
                    skin.add(a, o);
                } else {
                    body.add(a, o);
                }
            }
        }
        atlas.add(a, o);
    }

    println!();
    println!(
        "complexion {} (melanin {:.3}): {covered} of {total} texels covered, {uncovered} \
         excluded at alpha 0; {hidden} hidden under cloth, {gutter} gutter",
        built.label, built.record.skin.melanin
    );
    println!(
        "  bridges: {} of the skin's triangles ({} on the limbs), touching {} uncovered texels; \
         longest atlas edge kept {:.0} texels, shortest bridge's longest {:.0}",
        bridges.count, bridges.on_limbs, bridges.touched, bridges.kept, bridges.shortest
    );
    if hair_on_body + fixed_on_body > 0 {
        println!(
            "  on body triangles: {hair_on_body} hair texels, {fixed_on_body} mouth texels \
             (counted under hair and mouth)"
        );
    }
    let holds = covered + uncovered == total && masks_agree && bare_agrees;
    if !holds {
        println!(
            "  CHECK FAILED: other alphas {}, ORM mask agrees {masks_agree}, hairless build's \
             mask agrees {bare_agrees}",
            total - covered - uncovered
        );
    }
    print_tally("atlas", &atlas);
    print_tally("drawn", &drawn);
    print_tally("head", &head);
    print_tally("  skin", &skin);
    print_tally("  hair", &hair);
    print_tally("  mouth", &constant);
    print_tally("body", &body);

    let mut written = true;
    if let Some(dir) = write {
        let side = avatar.skin.width;
        let label = built.label;
        written &= write_png(
            &dir.join(format!("skin-{label}-albedo.png")),
            side,
            albedo.to_vec(),
        );
        written &= write_png(
            &dir.join(format!("skin-{label}-orm.png")),
            side,
            orm.to_vec(),
        );
        let colours: Vec<u8> = map
            .iter()
            .enumerate()
            .flat_map(|(at, region)| match region {
                Region::Head | Region::Body if painted[at] => [230, 200, 40, 255],
                Region::Head | Region::Body if fixed[at] => [200, 60, 200, 255],
                Region::Head => [210, 60, 50, 255],
                Region::Body => [60, 170, 80, 255],
                Region::Hidden => [60, 90, 200, 255],
                Region::Gutter => [128, 128, 128, 255],
                Region::Uncovered => [0, 0, 0, 255],
            })
            .collect();
        written &= write_png(
            &dir.join(format!("skin-{label}-regions.png")),
            side,
            colours,
        );
    }
    holds && written
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| {
        args.iter()
            .position(|arg| arg == flag)
            .and_then(|at| args.get(at + 1))
    };
    let write = value("--write").map(PathBuf::from);
    let records = value("--records").map(PathBuf::from);
    let samples: Option<usize> = match args.iter().position(|arg| arg == "--time") {
        None => None,
        Some(at) => match args.get(at + 1).map(|n| n.parse::<usize>()) {
            Some(Ok(n)) if n > 0 => Some(n),
            _ => {
                eprintln!("--time takes a sample count, a whole number from 1");
                std::process::exit(2);
            }
        },
    };
    for dir in write.iter().chain(&records) {
        if let Err(error) = std::fs::create_dir_all(dir) {
            eprintln!("cannot create {}: {error}", dir.display());
            std::process::exit(1);
        }
    }

    let config = AvatarConfig::default();
    let mut failed = false;
    let mut built = Vec::new();
    for (label, melanin) in COMPLEXIONS {
        let record = record(melanin);
        if let Some(dir) = &records
            && let Err(error) = write_record(&dir.join(format!("skin-{label}.json")), &record)
        {
            eprintln!("{error}");
            failed = true;
        }
        let (Some(avatar), Some(bare)) = (
            Avatar::build_with(&record, &config),
            Avatar::build_with(&record, &bald()),
        ) else {
            eprintln!("{label}: the body does not build");
            std::process::exit(1);
        };
        built.push(Built {
            label,
            record,
            avatar,
            bare,
        });
    }

    // What the melanin axis barely moves, from its two ends: a texel whose
    // colour moves less than half as far between them as a typical covered
    // texel's is mostly not the complexion. Its distance is its largest
    // channel's change; the typical one is the median over every covered
    // texel with no hair painted on it at either end, which is skin.
    let (palest, deepest) = (&built[0], &built[built.len() - 1]);
    let (fixed, typical): (Vec<bool>, u8) = {
        let (pale, _, _) = palest.maps();
        let (deep, _, _) = deepest.maps();
        let (pale_hair, deep_hair) = (palest.painted(), deepest.painted());
        let moved: Vec<Option<u8>> = pale
            .as_chunks::<4>()
            .0
            .iter()
            .zip(deep.as_chunks::<4>().0.iter())
            .enumerate()
            .map(|(at, (a, b))| {
                (a[3] != 0 && !pale_hair[at] && !deep_hair[at])
                    .then(|| (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0))
            })
            .collect();
        let mut sorted: Vec<u8> = moved.iter().flatten().copied().collect();
        sorted.sort_unstable();
        let typical = sorted.get(sorted.len() / 2).copied().unwrap_or(0);
        let fixed = moved
            .iter()
            .map(|distance| distance.is_some_and(|d| u16::from(d) * 2 < u16::from(typical)))
            .collect();
        (fixed, typical)
    };

    println!(
        "skinaudit: the default person at atlas {}, albedo sRGB 0-255 by channel",
        config.atlas
    );
    println!(
        "  mouth: a covered, hairless texel whose largest channel moves under {} between \
         I and VI; a typical one moves {typical}",
        typical.div_ceil(2)
    );
    println!(
        "  {:7} {:>8}    {:>4}{:>4}{:>4}{:>4}{:>4}{:>4}{:>4} {:>7}   shares of texels: \
         R by the darkest or brightest channel, G by luminance; B the ORM's red",
        "region", "texels", "min", "p1", "p5", "p50", "p95", "p99", "max", "at 255"
    );
    for complexion in &built {
        failed |= !audit(complexion, &fixed, write.as_deref());
    }
    drop(built);

    if let Some(samples) = samples {
        let small = AvatarConfig {
            atlas: 32,
            ..AvatarConfig::default()
        };
        println!();
        println!("build_with, fastest (median) of {samples} after one warm-up, ms");
        println!(
            "  {:10} {:>17} {:>17} {:>17}",
            "complexion", "atlas 1024", "atlas 32", "difference"
        );
        for (label, melanin) in COMPLEXIONS {
            let record = record(melanin);
            let full = clock(samples, || Avatar::build_with(black_box(&record), &config));
            let geometry = clock(samples, || Avatar::build_with(black_box(&record), &small));
            let cell = |(fast, middle): (f64, f64)| format!("{fast:8.2} ({middle:6.2})");
            println!(
                "  {label:10} {:>17} {:>17} {:>17}",
                cell(full),
                cell(geometry),
                cell((full.0 - geometry.0, full.1 - geometry.1))
            );
        }
    }

    if failed {
        std::process::exit(1);
    }
}
