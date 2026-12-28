//! The furrier: cuts the one hide every four-legged animal wears.
//!
//! The engine describes an animal as a distance to its skin, read off a page
//! of numbers. This tool takes one neutral animal, opens its eyes and its
//! mouth, lays a net of even triangles over it, finds what holds each point,
//! cuts the net into pieces that lie flat, and writes all that as
//! `assets/hide.bin`. The engine stretches the hide over every other animal.

#[allow(dead_code)]
#[path = "../../tailor/src/charts.rs"]
mod charts;
mod even;
mod feet;
#[allow(dead_code)]
#[path = "../../tailor/src/sculpt/form.rs"]
mod form;
mod hold;
mod look;
#[allow(dead_code)]
#[path = "../../tailor/src/mesh.rs"]
mod mesh;
mod open;
#[allow(dead_code)]
#[path = "../../tailor/src/reduce.rs"]
mod reduce;
mod thin;

use std::sync::Arc;

use glam::{Vec2, Vec3};
use symbios_avatar::AvatarConfig;
use symbios_avatar::animal::face::DEEP;
use symbios_avatar::animal::hide::{FINE, JAW, LIDS, NEUTRAL, Openings, neutral_rig};
use symbios_avatar::animal::parts::Foot;
use symbios_avatar::animal::{
    Animal, Fitted, HeadFrame, Hide, Page, Traits, build, kinds, species,
};
use symbios_avatar::plan::Zone;

struct On<'a>(&'a open::Opened);

impl even::Ground for On<'_> {
    fn grain(&self, at: Vec3) -> f32 {
        self.0.grain(at)
    }
    fn onto(&self, at: Vec3) -> Vec3 {
        let mut p = at;
        for _ in 0..4 {
            let off = self.0.distance(p);
            let way = self.0.sculpt.skin_slope(p);
            p -= way * off * 0.9 / way.length_squared().max(0.3);
        }
        at + (p - at).clamp_length_max(0.02)
    }
    fn onto_line(&self, line: even::On, at: Vec3) -> Vec3 {
        self.0.onto(line, at)
    }
}

fn cut(opened: Arc<open::Opened>) -> even::Net {
    let field = opened.clone();
    let mut sculpt = form::Form::new(
        Vec3::new(-0.012, -0.02, -1.35),
        Vec3::new(0.32, 1.50, 1.05),
        0.0028,
    );
    sculpt.add(0, 0.0, move |p| field.distance(p));
    let start = std::time::Instant::now();
    let fine = sculpt.mesh().left();
    println!(
        "sculpt: {} triangles, {:.1} s",
        fine.triangles.len(),
        start.elapsed().as_secs_f32()
    );
    let (piece, pieces) = fine.pieces();
    let mut size = vec![0usize; pieces];
    piece.iter().for_each(|&p| size[p] += 1);
    println!("pieces: {size:?}");
    let largest = (0..pieces).max_by_key(|&p| size[p]).unwrap();
    let whole = fine.only(|t| {
        let [a, b, c] = fine.corners(t);
        piece[fine.triangles[t][0] as usize] == largest && a + b + c != Vec3::ZERO
    });
    let weight: Vec<f32> = whole
        .points
        .iter()
        .map(|&p| (0.02 / opened.grain(p)).powi(2))
        .collect();
    let care = reduce::Care {
        weight: &weight,
        even: 3.0,
        half: true,
    };
    let rough = reduce::reduce(&whole, &care, 60_000);
    println!(
        "rough: {} triangles, {:.1} s",
        rough.triangles.len(),
        start.elapsed().as_secs_f32()
    );
    let mut net = even::Net {
        on: vec![even::On::Skin; rough.points.len()],
        lines: Default::default(),
        points: rough.points,
        triangles: rough.triangles,
    };
    opened.draw(&mut net);
    net.even(&On(&opened), 44);
    let mut least: Vec<f32> = net
        .triangles
        .iter()
        .map(|&t| net.least(t).to_degrees())
        .collect();
    least.sort_by(f32::total_cmp);
    println!(
        "even: {} points, {} triangles; least angles {:.0} worst, {:.0} at 1 %, {:.0} middle; {:.1} s",
        net.points.len(),
        net.triangles.len(),
        least[0],
        least[least.len() / 100],
        least[least.len() / 2],
        start.elapsed().as_secs_f32()
    );
    net
}

/// The net cut open and lined: half the hide.
struct Half {
    points: Vec<Vec3>,
    level: Vec<f32>,
    triangles: Vec<[u32; 3]>,
    openings: Openings,
}

/// The other half laid beside the first.
fn whole(half: &Half) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let count = half.points.len() as u32;
    let mut points = half.points.clone();
    points.extend(half.points.iter().map(|p| Vec3::new(-p.x, p.y, p.z)));
    let mut triangles = half.triangles.clone();
    triangles.extend(
        half.triangles
            .iter()
            .map(|&[a, b, c]| [a + count, c + count, b + count]),
    );
    (points, triangles)
}

/// The hide as it is written: one half, with both halves' places on the sheet.
struct Cut {
    net: Half,
    holds: Vec<Vec<(usize, f32)>>,
    /// The point of each corner, and its place on the left and the right side.
    corners: Vec<(u32, [Vec2; 2])>,
    triangles: Vec<[u32; 3]>,
    /// The chart each triangle lies on, and which of the net's it is.
    chart: Vec<(usize, usize)>,
}

/// How many texels wide the sheet is, and how many of its rows the hide takes:
/// below lie the tail, the ears and the four feet.
const SHEET: usize = 1024;
const ROWS: usize = 832;

fn sew(net: Half, opened: &open::Opened) -> Cut {
    let half = net.points.len();
    let (points, triangles) = whole(&net);
    let rig = neutral_rig();
    let shares = hold::hold(&points, &triangles, &rig, &|p| opened.sculpt.distance(p));
    let fixed: Vec<Option<f32>> = points
        .iter()
        .zip(&shares)
        .map(|(&p, row)| {
            let skull: f32 = (0..row.len())
                .filter(|&j| rig.joints[j].zone == Zone::Head)
                .map(|j| row[j])
                .sum();
            if skull < 0.5 {
                Some(0.0)
            } else {
                opened.jaw(p)
            }
        })
        .collect();
    // Upon the line between the lips a place says nothing: which lip does.
    let openings = net.openings;
    let mut fixed = fixed;
    for upper in [true, false] {
        for i in 0..openings.line {
            let own = opened.lip(net.points[openings.lip(i, true)], upper);
            let row = openings.mouth() + (i + if upper { 0 } else { openings.line }) * DEEP;
            let within = f32::from(u8::from(!upper));
            for side in [0, half] {
                fixed[side + openings.lip(i, upper)] = Some(own);
                for deep in 0..DEEP {
                    let share = ((deep + 1) as f32 / 3.0).min(1.0);
                    fixed[side + row + deep] = Some(own + (within - own) * share);
                }
            }
        }
    }
    for k in half - DEEP..half {
        fixed[k] = Some(0.5);
        fixed[k + half] = Some(0.5);
    }
    let jaw = hold::between(&points, &triangles, &fixed);
    let holds: Vec<Vec<(usize, f32)>> = (0..half)
        .map(|p| {
            let mut row = shares[p].clone();
            row.resize(JAW + 1, 0.0);
            let mut give = |joint: usize, share: f32| {
                row.iter_mut().for_each(|own| *own *= 1.0 - share);
                row[joint] += share;
            };
            give(JAW, jaw[p]);
            // The rows of a lid go with its edge, or they would part from it.
            let edge = if openings.lids().contains(&p) {
                openings.first + (p - openings.first) % openings.round
            } else {
                p
            };
            let [upper, lower] = opened.lids(points[edge]);
            give(LIDS, upper);
            give(LIDS + 1, lower);
            let mut row: Vec<(usize, f32)> = row.into_iter().enumerate().collect();
            row.sort_by(|a, b| b.1.total_cmp(&a.1));
            row.truncate(4);
            let sum: f32 = row.iter().map(|own| own.1).sum();
            row.iter_mut().for_each(|own| own.1 /= sum);
            row
        })
        .collect();
    // Cut into charts on one side, laid out for both. What lies within the lids
    // and the lips has charts of its own: it is taken for another piece, with
    // points of its own on their edges.
    let within = |t: &[u32; 3]| t.iter().any(|&k| net.level[k as usize] < 0.0);
    let mut apart = net.points.clone();
    let mut own: Vec<usize> = (0..half).collect();
    let mut again = std::collections::HashMap::new();
    let parted: Vec<[u32; 3]> = net
        .triangles
        .iter()
        .map(|t| {
            if !within(t) {
                return *t;
            }
            t.map(|k| {
                if net.level[k as usize] < 0.0 {
                    return k;
                }
                *again.entry(k).or_insert_with(|| {
                    apart.push(net.points[k as usize]);
                    own.push(k as usize);
                    apart.len() as u32 - 1
                })
            })
        })
        .collect();
    let flat = mesh::Mesh {
        normals: vec![Vec3::Y; apart.len()],
        colours: vec![[0.0; 4]; apart.len()],
        points: apart,
        triangles: parted,
    };
    let mut cut = charts::cut(&flat);
    for chart in &mut cut {
        for k in &mut chart.points {
            *k = own[*k as usize] as u32;
        }
    }
    println!("charts: {}", cut.len());
    let count = net.points.len() as u32;
    let mut both: Vec<charts::Chart> = cut.clone();
    both.extend(cut.iter().map(|chart| {
        charts::Chart {
            triangles: chart
                .triangles
                .iter()
                .map(|t| t + net.triangles.len())
                .collect(),
            points: chart.points.iter().map(|k| k + count).collect(),
            flat: chart.flat.iter().map(|p| Vec2::new(-p.x, p.y)).collect(),
            corners: chart.corners.clone(),
        }
    }));
    let all = mesh::Mesh {
        points: {
            let mut points = net.points.clone();
            points.extend(net.points.iter().map(|p| Vec3::new(-p.x, p.y, p.z)));
            points
        },
        normals: Vec::new(),
        colours: Vec::new(),
        triangles,
    };
    // A face is looked at closely, and the inside of a mouth is not.
    let share: Vec<f32> = both
        .iter()
        .map(|chart| {
            let middle = chart
                .points
                .iter()
                .map(|&k| all.points[k as usize])
                .sum::<Vec3>()
                / chart.points.len() as f32;
            if within(&net.triangles[chart.triangles[0] % net.triangles.len()]) {
                0.7
            } else if opened.head.local(middle).z > 0.0 {
                1.7
            } else {
                1.0
            }
        })
        .collect();
    let grain = vec![None; both.len()];
    let (laid, texels) = charts::lay_out(&all, &both, &share, &grain, [SHEET, ROWS]);
    println!("sheet: {texels:.0} texels to a withers' height");
    let (mut corners, mut on, mut chart) = (Vec::new(), Vec::new(), Vec::new());
    for (k, own) in cut.iter().enumerate() {
        let first = corners.len() as u32;
        let other = &laid[k + cut.len()];
        for ((&point, &left), &right) in own.points.iter().zip(&laid[k]).zip(other) {
            corners.push((point, [left, right].map(|at| at / SHEET as f32)));
        }
        for (corner, &t) in own.corners.iter().zip(&own.triangles) {
            on.push(corner.map(|c| first + c as u32));
            chart.push((k, t));
        }
    }
    Cut {
        net,
        holds,
        corners,
        triangles: on,
        chart,
    }
}

impl Cut {
    fn write(&self, path: &str, feet: &[feet::Foot]) {
        let mut out: Vec<u16> = Vec::new();
        let length = |v: f32| ((v / FINE).round() as i16).cast_unsigned();
        out.extend(
            [
                self.net.points.len(),
                self.corners.len(),
                self.triangles.len(),
                self.net.openings.round,
                self.net.openings.line,
            ]
            .map(|n| n as u16),
        );
        for p in &self.net.points {
            out.extend(p.to_array().map(length));
        }
        out.extend(self.net.level.iter().map(|&level| length(level)));
        for row in &self.holds {
            for i in 0..4 {
                let (joint, share) = row.get(i).copied().unwrap_or_default();
                out.push(u16::from_le_bytes([
                    joint as u8,
                    (share * 255.0).round() as u8,
                ]));
            }
        }
        for (_, sides) in &self.corners {
            for at in sides {
                out.extend(at.to_array().map(|v| (v * 65535.0).round() as u16));
            }
        }
        out.extend(self.corners.iter().map(|corner| corner.0 as u16));
        out.extend(self.triangles.iter().flatten().map(|&k| k as u16));
        feet.iter().for_each(|foot| foot.write(&mut out));
        let bytes: Vec<u8> = out.iter().flat_map(|word| word.to_le_bytes()).collect();
        println!("{path}: {} bytes", bytes.len());
        std::fs::write(path, bytes).unwrap();
    }
}

/// The animals a coarse net has to lie on: every species, and a wolf and a
/// corgi with each slider at either end. Those count for less: they are seldom
/// seen, and a neck twice as long is flattened by twice as much.
fn worn_by() -> Vec<(Page, bool, f32)> {
    let mut all: Vec<(Page, bool, f32)> = species::ALL
        .iter()
        .chain(&species::DRAFTS)
        .map(|kind| (*kind.page, kind.foot.hoofed(), 1.0))
        .collect();
    type Slide = fn(&mut Traits, f32);
    let slides: [Slide; 9] = [
        |by, much| by.young = much.max(0.0),
        |by, much| by.heft = much,
        |by, much| by.long = much,
        |by, much| by.legs = much,
        |by, much| by.neck = much,
        |by, much| by.head = much,
        |by, much| by.muzzle = much,
        |by, much| by.ears = much,
        |by, much| by.tail = much,
    ];
    for kind in [&species::GREY_WOLF, &species::CORGI] {
        for slide in slides {
            for much in [-1.0, 1.0] {
                let mut by = Traits::default();
                slide(&mut by, much);
                let bent = Animal::of(kind, &kind.coats[0]).bent(&by);
                all.push((bent.page, bent.foot.hoofed(), 0.5));
            }
        }
    }
    all
}

/// How much of what is left to a point the coarse nets of the hide and of the
/// feet may take: chosen by looking at running animals.
const MOST: [f32; 2] = [2.2, 2.2];

/// How far off a coarse net may lie where hair stands `long` over it: hair
/// hides a flattened curve as far as a share of its length.
fn leave(long: f32) -> f32 {
    0.0012 + 0.22 * long
}

/// The second, coarser list of triangles of half the hide, for the layers of
/// standing hair.
fn thin_hide(most: f32) -> Vec<[u32; 3]> {
    let hide = Hide::get();
    let corners = &hide.corners[..hide.corners.len() / 2];
    let triangles = &hide.triangles[..hide.triangles.len() / 2];
    let points = corners
        .iter()
        .map(|own| usize::from(own.point) + 1)
        .max()
        .unwrap();
    let forms = worn_by()
        .iter()
        .map(|(page, hoofed, counts)| {
            (Fitted::of(page, *hoofed).points[..points].to_vec(), *counts)
        })
        .collect();
    // A wolf's hair is long where every animal's is.
    let config = AvatarConfig {
        atlas: 16,
        ..AvatarConfig::default()
    };
    let kind = &species::GREY_WOLF;
    let wolf = build(kind, &kind.coats[0], &config).expect("a wolf");
    let long = &wolf.pelt.as_ref().expect("a pelt").long;
    let mut leaves = vec![leave(0.0); points];
    for (corner, long) in corners.iter().zip(long) {
        leaves[usize::from(corner.point)] = leave(long / kind.tall);
    }
    // Lids and lips have no hair on them, and they move by the millimetre.
    let mut stay: Vec<bool> = (0..points)
        .map(|k| {
            let lid = |own: &symbios_avatar::rig::skin::Influence| {
                (LIDS..JAW).contains(&usize::from(own.joint)) && own.weight > 0.02
            };
            k >= hide.openings.first || hide.holds[k].iter().any(lid)
        })
        .collect();
    let deep = stay.clone();
    for t in triangles {
        let t = t.map(|corner| usize::from(corners[corner as usize].point));
        if t.iter().any(|&k| deep[k]) {
            t.iter().for_each(|&k| stay[k] = true);
        }
    }
    let fine = thin::Fine {
        forms,
        holds: hide.holds[..points].to_vec(),
        leave: leaves,
        stay,
        corners: corners
            .iter()
            .map(|own| (usize::from(own.point), own.uv * SHEET as f32))
            .collect(),
        triangles: triangles.to_vec(),
    };
    told("the hide's half", &fine, thin::thin(&fine, most))
}

/// The same for a foot. Its lengths are in half widths of it, and the hair on
/// it is as short as hair gets that stands at all.
fn thin_foot(foot: Foot, most: f32) -> Vec<[u32; 3]> {
    let cast = &Hide::get().feet[foot as usize];
    let fine = thin::Fine {
        forms: vec![(cast.points.clone(), 1.0)],
        holds: vec![Default::default(); cast.points.len()],
        leave: vec![0.05; cast.points.len()],
        stay: cast.horn.clone(),
        corners: cast
            .corners
            .iter()
            .map(|own| (usize::from(own.point), own.uv * Vec2::new(128.0, 192.0)))
            .collect(),
        triangles: cast.triangles.clone(),
    };
    told(&format!("{foot:?}"), &fine, thin::thin(&fine, most))
}

fn told(what: &str, fine: &thin::Fine, coarse: thin::Coarse) -> Vec<[u32; 3]> {
    let used = |triangles: &[[u32; 3]]| {
        let mut all: Vec<u32> = triangles.iter().flatten().copied().collect();
        all.sort_unstable();
        all.dedup();
        all.len()
    };
    println!(
        "{what}: {} triangles and {} corners of {} and {}, worst {:.2}; corners worked out for a triangle: {:.2}, was {:.2}",
        coarse.triangles.len(),
        used(&coarse.triangles),
        fine.triangles.len(),
        used(&fine.triangles),
        coarse.worst,
        thin::misses(&coarse.triangles),
        thin::misses(&fine.triangles),
    );
    coarse.triangles
}

/// Writes the coarse lists behind what a cut wrote.
fn thinned(path: &str, most: [f32; 2]) {
    let bytes = std::fs::read(path).unwrap();
    let word = |at: usize| usize::from(u16::from_le_bytes([bytes[2 * at], bytes[2 * at + 1]]));
    // As long as the cut is: what lies behind it is an earlier list.
    let mut end = 5 + word(0) * 8 + word(1) * 5 + word(2) * 3;
    for _ in 0..4 {
        end += 3 + word(end) * 4 + word(end + 1) * 3 + word(end + 2) * 3;
    }
    let mut out = bytes[..2 * end].to_vec();
    let lists = [
        thin_hide(most[0]),
        thin_foot(Foot::Paw, most[1]),
        thin_foot(Foot::Hoof, most[1]),
        thin_foot(Foot::Cloven, most[1]),
        thin_foot(Foot::Talons, most[1]),
    ];
    for list in lists {
        out.extend((list.len() as u16).to_le_bytes());
        out.extend(
            list.iter()
                .flatten()
                .flat_map(|&k| (k as u16).to_le_bytes()),
        );
    }
    println!("{path}: {} bytes", out.len());
    std::fs::write(path, out).unwrap();
}

/// A colour of its own for every joint.
fn dye(joint: usize) -> Vec3 {
    let turn = joint as f32 * 0.618_034 * std::f32::consts::TAU;
    let wave = |at: f32| 0.5 + 0.45 * (turn + at).sin();
    Vec3::new(wave(0.0), wave(2.1), wave(4.2))
}

/// Draws the hide on some of the engine's animals.
fn try_on(out: &str, names: &[String], head: bool) {
    let hide = Hide::get();
    let triangles: Vec<[u32; 3]> = hide
        .triangles
        .iter()
        .map(|t| t.map(|c| u32::from(hide.corners[c as usize].point)))
        .collect();
    let clay = |_: usize, _: [f32; 3]| Vec3::new(0.62, 0.54, 0.46);
    let size = [800, 640];
    let mut tiles = Vec::new();
    for &(name, page) in kinds::PAGES.iter() {
        if !names.is_empty() && !names.iter().any(|own| own == name) {
            continue;
        }
        let start = std::time::Instant::now();
        let hoofed = species::ALL
            .iter()
            .chain(&species::DRAFTS)
            .any(|kind| std::ptr::eq(kind.page, page) && kind.foot.hoofed());
        let fitted = Fitted::of(page, hoofed);
        println!("{name}: {:.0} ms", start.elapsed().as_secs_f32() * 1e3);
        let frame = HeadFrame::of(page);
        let face = frame.at(0.0, 0.0, 0.55);
        let views = if head {
            [
                (65.0, 5.0, face, page.head[3] * 1.4),
                (15.0, 0.0, face, page.head[3] * 1.4),
            ]
        } else {
            let middle = Vec3::new(0.0, 0.75, -0.05);
            [(90.0, 4.0, middle, 1.75), (38.0, 10.0, middle, 1.75)]
        };
        for (i, (yaw, elev, middle, tall)) in views.into_iter().enumerate() {
            let view = look::View {
                yaw,
                elev,
                middle,
                tall,
            };
            tiles.push(look::draw(
                &fitted.points,
                &triangles,
                &clay,
                &view,
                size,
                i == 0,
            ));
        }
    }
    look::save(out, &tiles, size, 4);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let picture = args.get(1).map_or("exports/hide.png", String::as_str);
    match args.first().map(String::as_str) {
        Some("cut") => {}
        Some("thin") => {
            let most = |k: usize, or: f32| args.get(k).map_or(or, |v| v.parse().unwrap());
            return thinned("assets/hide.bin", [most(1, MOST[0]), most(2, MOST[1])]);
        }
        Some(what @ ("try" | "faces")) => {
            return try_on(picture, args.get(2..).unwrap_or(&[]), what == "faces");
        }
        _ => {
            eprintln!("furrier cut|thin|try|faces [PICTURE.png] [name ...]: see README.md");
            std::process::exit(2);
        }
    }
    let opened = Arc::new(open::Opened::of(&NEUTRAL));
    let net = cut(opened.clone());
    let (points, level, triangles, openings) = opened.cut(&net);
    println!(
        "cut open: {} points, {} triangles; {} points round the lids, {} along the lips",
        points.len(),
        triangles.len(),
        openings.round,
        openings.line
    );
    let half = Half {
        points,
        level,
        triangles,
        openings,
    };
    let cut = sew(half, &opened);
    let feet = feet::cut();
    cut.write("assets/hide.bin", &feet);
    let clay = |_: usize, _: [f32; 3]| Vec3::new(0.62, 0.54, 0.46);
    let tiles: Vec<Vec<Vec3>> = feet
        .iter()
        .flat_map(|foot| {
            let triangles: Vec<[u32; 3]> = foot
                .triangles
                .iter()
                .map(|t| t.map(|c| foot.corners[c as usize].0))
                .collect();
            [(55.0, 20.0), (10.0, 15.0)].map(|(yaw, elev)| {
                let view = look::View {
                    yaw,
                    elev,
                    middle: Vec3::new(0.0, 0.8, 0.4),
                    tall: 3.4,
                };
                look::draw(
                    &foot.points,
                    &triangles,
                    &clay,
                    &view,
                    [500, 500],
                    yaw > 20.0,
                )
            })
        })
        .collect();
    look::save(&picture.replace(".png", "_feet.png"), &tiles, [500, 500], 6);
    let (points, triangles) = whole(&cut.net);
    let half = cut.net.points.len();
    let count = cut.triangles.len();
    let dyed: Vec<Vec3> = cut
        .holds
        .iter()
        .map(|row| row.iter().map(|&(j, w)| dye(j) * w).sum())
        .collect();
    let clay = |_: usize, _: [f32; 3]| Vec3::new(0.62, 0.54, 0.46);
    let held = |t: usize, w: [f32; 3]| {
        let k = triangles[t].map(|k| dyed[k as usize % half]);
        k[0] * w[0] + k[1] * w[1] + k[2] * w[2]
    };
    let mut place = vec![0; count];
    for (i, &(_, t)) in cut.chart.iter().enumerate() {
        place[t] = i;
    }
    let charted = |t: usize, w: [f32; 3]| {
        let t = place[t % count];
        let at: Vec2 = cut.triangles[t]
            .iter()
            .zip([w[0], w[1], w[2]])
            .map(|(&c, w)| cut.corners[c as usize].1[0] * w)
            .sum();
        let square = (at * 48.0).floor();
        let tone = if (square.x + square.y) as i32 % 2 == 0 {
            1.0
        } else {
            0.6
        };
        dye(cut.chart[t].0 * 7 + 3) * tone
    };
    let view = |yaw, elev, y, z, tall| look::View {
        yaw,
        elev,
        middle: Vec3::new(0.0, y, z),
        tall,
    };
    type Dye<'a> = &'a (dyn Fn(usize, [f32; 3]) -> Vec3 + Sync);
    let size = [900, 700];
    let tiles: Vec<Vec<Vec3>> = [
        (view(90.0, 5.0, 0.70, -0.15, 1.55), true, &clay as Dye),
        (view(90.0, 5.0, 0.70, -0.15, 1.55), false, &charted),
        (view(20.0, -30.0, 0.60, -0.15, 1.55), false, &charted),
        (view(200.0, 20.0, 0.70, -0.15, 1.55), false, &charted),
        (view(60.0, 5.0, 1.12, 0.60, 0.42), false, &held),
        (view(20.0, -25.0, 1.12, 0.60, 0.42), false, &held),
    ]
    .iter()
    .map(|(view, wire, dye)| look::draw(&points, &triangles, *dye, view, size, *wire))
    .collect();
    look::save(picture, &tiles, size, 2);
}
