//! What is in a mouth: a tongue on the jaw, and teeth above and below it. All
//! of it is drawn with the eyes, coloured by its points.

use glam::{Quat, Vec3};

use super::hide::JAW;
use super::page::{Page, SKULL};
use super::parts::{Foot, OF_HEAD, held};
use super::sculpt::{Sculpt, along, lips_at, mouth_at, mouth_corner};
use crate::det::DetMath;
use crate::mesh::PolyMesh;

/// In sRGB, as an eye's colours are.
const TONGUE: Vec3 = Vec3::new(0.78, 0.36, 0.38);
const TOOTH: Vec3 = Vec3::new(0.93, 0.89, 0.78);

/// How thick the lips are over the teeth, in shares of the head.
const LIP: f32 = 0.030;

/// The tongue and the teeth of a page's head, `tall` metres at the withers.
pub(super) fn mouth(page: &Page, foot: Foot, tall: f32) -> PolyMesh {
    let sculpt = Sculpt::of(page, foot.hoofed());
    let mut all = tongue(page, &sculpt);
    for upper in [true, false] {
        let mut row = PolyMesh::new();
        teeth(&mut row, page, &sculpt, foot, upper);
        row.paint(TOOTH);
        row.skin = vec![held(if upper { OF_HEAD } else { JAW }); row.positions.len()];
        all.append(&row);
    }
    all.positions.iter_mut().for_each(|at| *at *= tall);
    all.set_normals(all.vertex_normals());
    all
}

/// The tongue alone, for one whose teeth nobody sees.
pub(super) fn toothless(page: &Page, foot: Foot, tall: f32) -> PolyMesh {
    let mut all = tongue(page, &Sculpt::of(page, foot.hoofed()));
    all.positions.iter_mut().for_each(|at| *at *= tall);
    all.set_normals(all.vertex_normals());
    all
}

/// The tongue, and a hunter's teeth: `many` a side in each jaw, all of them
/// points, long and short in turn as they grew.
pub(super) fn fanged(page: &Page, many: u8, tall: f32) -> PolyMesh {
    let sculpt = Sculpt::of(page, false);
    let mut all = tongue(page, &sculpt);
    let head = &sculpt.face.head;
    let (tip, corner) = (page.skull[SKULL - 1][0], mouth_corner(page));
    for upper in [true, false] {
        let mut row = PolyMesh::new();
        let way = if upper { -1.0 } else { 1.0 };
        for k in 0..many {
            let share = (f32::from(k) + if upper { 0.0 } else { 0.5 }) / f32::from(many);
            let z = tip + page.snout() * 0.35 - (tip - corner) * 0.80 * share;
            let x = within(page, z).max(0.016);
            // The longest a third of the way back, every other one half grown.
            let own = 0.070 - 0.055 * (share - 0.30).abs();
            let own = own * if k % 2 == 0 { 1.0 } else { 0.72 };
            let [long, wide, deep] = [own, 0.0095, 0.0135].map(|own| own * page.head[3]);
            let gum = lips_at(page, x, z.max(corner)) - way * 0.018;
            let run = head.up() * way;
            let (at, left) = behind_lips(&sculpt, head.at(x, gum, z), run * long, [wide, deep]);
            for side in [-1.0f32, 1.0] {
                let at = Vec3::new(at.x * side, at.y, at.z);
                tooth(&mut row, at, along(run), [wide, long * left, deep]);
            }
        }
        row.paint(TOOTH);
        row.skin = vec![held(if upper { OF_HEAD } else { JAW }); row.positions.len()];
        all.append(&row);
    }
    all.positions.iter_mut().for_each(|at| *at *= tall);
    all.set_normals(all.vertex_normals());
    all
}

/// Half how wide the mouth is inside its lips at `z` along the head.
fn within(page: &Page, z: f32) -> f32 {
    let [_, middle, _, down, wide, square] = page.skull_at(z);
    let low = ((middle - mouth_at(page, z)) / down).clamp(0.0, 0.95);
    let tip = page.skull[SKULL - 1][0];
    // Round before the last section.
    let front = 1.0 - ((z - tip) / page.snout()).clamp(0.0, 1.0).powi(2);
    wide * (1.0 - low.det_powf(square)).det_powf(1.0 / square) * front.sqrt() - LIP
}

fn tongue(page: &Page, sculpt: &Sculpt) -> PolyMesh {
    let head = &sculpt.face.head;
    const ROWS: usize = 7;
    const ROUND: usize = 8;
    let (from, to) = (mouth_corner(page) - 0.10, page.skull[SKULL - 1][0] - 0.02);
    let mut mesh = PolyMesh::new();
    for row in 0..ROWS {
        let t = row as f32 / (ROWS - 1) as f32;
        let z = from + (to - from) * t;
        // Round at its end, and hollow along its middle.
        let end = (1.0 - ((t - 0.72) / 0.29).max(0.0).powi(2)).max(0.0).sqrt();
        let wide = (within(page, z.max(mouth_corner(page))) * 0.72).max(0.01) * end;
        let up = mouth_at(page, z.max(mouth_corner(page))) - 0.022;
        // Behind the lips, however the head is bent.
        let mut wide = wide;
        while wide > 0.01 && sculpt.skin(head.at(wide, up, z)) > -0.8 * LIP * head.long() {
            wide *= 0.9;
        }
        for k in 0..ROUND {
            let turn = k as f32 / ROUND as f32 * std::f32::consts::TAU;
            let (x, y) = (turn.det_cos(), turn.det_sin());
            let groove = if y > 0.0 { 0.35 + 0.65 * x * x } else { 1.0 };
            mesh.positions
                .push(head.at(x * wide, up + y * 0.013 * end * groove, z));
            // Its front half bends by itself.
            let mut hold = held(JAW + 1);
            let own = ((t - 0.15) / 0.5).clamp(0.0, 1.0);
            hold[0].weight = own;
            hold[1].joint = JAW as u16;
            hold[1].weight = 1.0 - own;
            mesh.skin.push(hold);
        }
    }
    for row in 0..ROWS - 1 {
        for k in 0..ROUND {
            let (a, b) = (row * ROUND + k, row * ROUND + (k + 1) % ROUND);
            mesh.faces
                .push([a, b, b + ROUND, a + ROUND].map(|k| k as u32).to_vec());
        }
    }
    mesh.paint(TONGUE);
    mesh
}

/// One jaw's: a fang on either side, small teeth between them, and a row
/// of broad points behind; an animal on hooves has flat teeth and no fangs.
fn teeth(row: &mut PolyMesh, page: &Page, sculpt: &Sculpt, foot: Foot, upper: bool) {
    let head = &sculpt.face.head;
    let tip = page.skull[SKULL - 1][0];
    let corner = mouth_corner(page);
    let way = if upper { -1.0 } else { 1.0 };
    let long = tip - corner;
    // As long as the jaw is deep that has to hide them.
    let deep = (page.skull_at(tip)[3] / 0.110).clamp(0.45, 1.3);
    let put = |row: &mut PolyMesh, x: f32, z: f32, tall: f32, wide: f32, flat: f32| {
        let gum = lips_at(page, x, z.max(corner)) - way * if upper { 0.018 } else { 0.026 };
        let run = head.up() * way;
        let tall = tall * deep;
        let (at, share) = behind_lips(
            sculpt,
            head.at(x, gum, z),
            run * (tall * page.head[3]),
            [wide, wide * flat].map(|own| own * page.head[3]),
        );
        for side in [-1.0f32, 1.0] {
            let at = Vec3::new(at.x * side, at.y, at.z);
            tooth(
                row,
                at,
                along(run),
                [wide, tall * share, wide * flat].map(|own| own * page.head[3]),
            );
        }
    };
    if foot.hoofed() {
        for k in 0..3 {
            let x = 0.012 + 0.024 * k as f32;
            put(
                row,
                x,
                tip + page.snout() * (0.62 - 0.05 * (k * k) as f32),
                0.046,
                0.012,
                0.6,
            );
        }
        return;
    }
    // A lower fang stands before the upper one.
    let fang = tip - long * if upper { 0.02 } else { -0.05 };
    // Beside a cat's nose, however thick the pads are before it.
    let least = if page.muzzle[7] > 0.0 {
        page.nose[0] * 1.15
    } else {
        0.02
    };
    put(row, within(page, fang).max(least), fang, 0.080, 0.013, 1.1);
    for k in 0..3 {
        let x = 0.009 + 0.017 * k as f32;
        put(
            row,
            x,
            tip + page.snout() * (0.60 - 0.05 * (k * k) as f32),
            0.040,
            0.008,
            0.7,
        );
    }
    for k in 0..4 {
        let z = tip - long * (0.24 + 0.17 * k as f32) - if upper { 0.0 } else { long * 0.07 };
        put(
            row,
            within(page, z),
            z,
            0.042 + 0.006 * k as f32,
            0.010,
            2.0 + 0.4 * k as f32,
        );
    }
}

/// A tooth's root, moved in until all of the tooth lies behind closed lips:
/// one reaches past the line they meet on, where the other lip is another
/// width. Where there is no room it is the shorter: how much of it is left comes
/// second.
fn behind_lips(sculpt: &Sculpt, root: Vec3, tooth: Vec3, [wide, deep]: [f32; 2]) -> (Vec3, f32) {
    let head = &sculpt.face.head;
    let mut at = root;
    for _ in 0..8 {
        for share in [0.0, 0.5, 1.0] {
            let on = at + tooth * share;
            let over = sculpt.skin(on) + LIP * head.long();
            if over > 0.0 {
                let out = sculpt.skin_slope(on);
                let flat = out - head.up() * out.dot(head.up());
                // Before the chin the skin faces down, and says no way at all.
                let back = head.forward() * 0.3;
                let flat = if at.x < 0.004 {
                    flat.lerp(back, 0.5)
                } else {
                    flat
                };
                at -= flat * (over / flat.length_squared().max(0.05)).min(0.03);
            }
        }
        at.x = at.x.max(0.0);
    }
    // Over the edge of the jaw the skin faces down: then toward the middle.
    // A broad one's own corners count, where the lips turn to their end.
    let corners = [
        Vec3::X * wide,
        head.forward() * deep,
        head.forward() * -deep,
    ];
    let within = |at: Vec3| {
        sculpt.skin(at) < -0.95 * LIP * head.long()
            && corners
                .iter()
                .all(|&off| sculpt.distance(at + off) < -0.008 * head.long())
    };
    while at.x > 0.01 && !within(at) {
        at.x *= 0.93;
    }
    let mut left = 1.0;
    while left > 0.3 && !within(at + tooth * left) {
        left -= 0.1;
    }
    (at, left)
}

/// A point with four sides, a little fuller above its root.
fn tooth(row: &mut PolyMesh, at: Vec3, turn: Quat, [wide, tall, deep]: [f32; 3]) {
    let first = row.positions.len() as u32;
    for (up, full) in [(0.0, 0.9), (0.45, 0.82)] {
        for (x, z) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
            row.positions
                .push(at + turn * Vec3::new(x * wide * full, up * tall, z * deep * full));
        }
    }
    row.positions.push(at + turn * Vec3::Y * tall);
    for k in 0..4u32 {
        let next = (k + 1) % 4;
        row.faces
            .push([k, k + 4, next + 4, next].map(|k| first + k).to_vec());
        row.faces
            .push([k + 4, 8, next + 4].map(|k| first + k).to_vec());
    }
}
