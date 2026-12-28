//! Feet: toes with their claws, and the skin between them.

use glam::Vec3;

use super::net::{self, Held, Net, Part, Point, by_one, shared};
use super::page::Page;
use crate::det::{self, DetMath};
use crate::rig::{Rig, Role};

/// How the toes stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toes {
    /// Three before and one behind.
    Three,
    /// Two before and two behind, a parrot's.
    Paired,
    /// Two before, one to the side and one behind, an owl's.
    Turned,
}

/// How many joints a toe has.
const JOINTS: usize = 3;
/// How many corners go round a toe.
const ROUND: usize = 8;
/// How far along a toe its rings stand, one the claw's root, and how thick it is
/// there.
const RINGS: [(f32, f32); 8] = [
    (0.0, 1.35),
    (0.16, 1.05),
    (0.32, 1.10),
    (0.48, 0.90),
    (0.64, 1.00),
    (0.80, 0.80),
    (0.93, 0.88),
    (1.03, 0.52),
];

/// One toe of the left foot.
struct Toe {
    /// How far it turns out from straight ahead, in radians.
    turn: f32,
    long: f32,
    /// Its joints on the rig.
    joints: [usize; JOINTS],
}

impl Toe {
    fn ahead(&self) -> Vec3 {
        let (sin, cos) = det::sin_cos(self.turn);
        Vec3::new(sin, 0.0, cos)
    }
}

/// How far each toe of a foot turns out, in shares of how far they spread or,
/// past ten, in degrees, and how long it is against the middle one; the hind
/// toe's length is the page's.
fn plan(toes: Toes, page: &Page) -> [(f32, f32); 4] {
    let [_, _, spread, _, hind, _] = page.toes;
    match toes {
        Toes::Three => [(-spread, 0.80), (0.0, 1.0), (spread, 0.86), (172.0, hind)],
        Toes::Paired => [
            (-spread * 0.45, 0.74),
            (spread * 0.45, 1.0),
            (180.0 - spread * 0.5, 0.92),
            (180.0 + spread * 0.6, hind),
        ],
        Toes::Turned => [
            (-spread, 0.88),
            (spread * 0.12, 1.0),
            (92.0, 0.88),
            (172.0, hind),
        ],
    }
}

/// Where a place of a toe is, `t` from the ball to the claw's root.
fn on(page: &Page, toe: &Toe, t: f32) -> Vec3 {
    let [ball_y, ball_z, ball_x] = page.leg[3];
    let ball = Vec3::new(ball_x, ball_y.min(page.girth[4]), ball_z);
    let thick = page.toes[1];
    let falls = (t / 0.30).min(1.0);
    // Knuckles stand a little off the ground.
    let arch = (std::f32::consts::PI * t.clamp(0.0, 1.0)).det_sin() * thick * 0.35;
    let high = ball.y + (thick * 0.95 - ball.y) * falls * (2.0 - falls);
    Vec3::new(ball.x, high + arch, ball.z) + toe.ahead() * toe.long * t
}

/// Hangs the toes of both feet on the rig, the left foot's first, and says which
/// joint is across from which.
pub(super) fn hang(
    rig: &mut Rig,
    page: &Page,
    toes: Toes,
    balls: [usize; 2],
    long: f32,
    pairs: &mut Vec<u16>,
) -> Option<Vec<[usize; JOINTS]>> {
    let mut all = Vec::with_capacity(4);
    for (turn, size) in plan(toes, page) {
        let toe = Toe {
            turn: turn.to_radians(),
            long: page.toes[0] * size,
            joints: [0; JOINTS],
        };
        let mut own = [balls; JOINTS];
        let mut above = balls;
        for (k, slot) in own.iter_mut().enumerate() {
            let at = on(page, &toe, [0.12, 0.45, 0.78][k]) * long;
            let left = rig.attach(above[0], at, Role::Digit)?;
            let right = rig.attach(above[1], Vec3::new(-at.x, at.y, at.z), Role::Digit)?;
            pairs.extend([right as u16, left as u16]);
            for joint in [left, right] {
                rig.joints[joint].radius = page.toes[1] * long;
            }
            above = [left, right];
            *slot = above;
        }
        all.push(own.map(|[left, _]| left));
    }
    Some(all)
}

/// Weaves the left foot's toes; `joints` as [`hang`] hung them.
pub(super) fn weave(
    net: &mut Net,
    page: &Page,
    toes: Toes,
    ball: usize,
    joints: &[[usize; JOINTS]],
) {
    let all: Vec<Toe> = plan(toes, page)
        .into_iter()
        .zip(joints)
        .map(|((turn, size), &joints)| Toe {
            turn: turn.to_radians(),
            long: page.toes[0] * size,
            joints,
        })
        .collect();
    for (which, toe) in all.iter().enumerate() {
        weave_toe(net, page, toe, ball, which);
    }
    if page.toes[5] > 0.05 {
        let mut front: Vec<&Toe> = all.iter().filter(|toe| toe.turn.abs() < 1.2).collect();
        front.sort_by(|a, b| a.turn.total_cmp(&b.turn));
        for pair in front.windows(2) {
            web(net, page, pair[0], pair[1], ball);
        }
    }
}

fn held(toe: &Toe, ball: usize, t: f32) -> Held {
    let at = [0.12, 0.45, 0.78];
    let own = at.iter().take_while(|&&from| from <= t).count();
    let joint = |k: usize| if k == 0 { ball } else { toe.joints[k - 1] };
    let near = |k: usize| ((t - at[k]) / 0.10).clamp(-1.0, 1.0);
    if own > 0 && near(own - 1) < 1.0 {
        let share = 0.5 + 0.5 * near(own - 1);
        shared(&[(joint(own), share), (joint(own - 1), 1.0 - share)])
    } else if own < JOINTS && near(own) > -1.0 {
        let share = 0.5 + 0.5 * near(own);
        shared(&[(joint(own + 1), share), (joint(own), 1.0 - share)])
    } else {
        by_one(joint(own))
    }
}

fn weave_toe(net: &mut Net, page: &Page, toe: &Toe, ball: usize, which: usize) {
    let [_, thick, _, claw, _, _] = page.toes;
    let ahead = toe.ahead();
    let side = Vec3::Y.cross(ahead);
    let ring = |net: &mut Net, at: Vec3, up: Vec3, size: [f32; 2], t: f32| -> Vec<u32> {
        let mut row: Vec<u32> = Vec::with_capacity(ROUND + 1);
        for k in 0..=ROUND {
            let share = k as f32 / ROUND as f32;
            let uv = net::TOES.at(share, t / 2.0);
            if k == ROUND {
                let first = net.corners[row[0] as usize].0;
                row.push(net.corner(first, uv));
                break;
            }
            // From above on round.
            let (sin, cos) = det::sin_cos(std::f32::consts::TAU * share);
            let mut off = up * cos * size[1] + side * sin * size[0];
            if cos < 0.0 {
                // It lies flat on the ground.
                off -= up * cos * size[1] * 0.25;
            }
            let point = net.point(Point {
                at: at + off,
                hold: held(toe, ball, t),
                part: Part::Toe,
                on: Vec3::new(t, share, which as f32),
                lie: ahead,
            });
            row.push(net.corner(point, uv));
        }
        row
    };
    let mut before: Vec<u32> = Vec::new();
    let mut last = Vec3::ZERO;
    for (t, wide) in RINGS {
        let at = on(page, toe, t);
        let wide = thick * wide;
        let next = ring(net, at, Vec3::Y, [wide, wide * 0.96], t);
        if before.is_empty() {
            // Closed behind as well, within the ball of the foot.
            let root = net.point(Point {
                at: at - ahead * thick * 0.5,
                hold: by_one(ball),
                part: Part::Toe,
                on: Vec3::new(0.0, 0.0, which as f32),
                lie: ahead,
            });
            let hub = net.corner(root, net::TOES.at(0.5, 0.0));
            for k in 1..next.len() {
                net.triangle([next[k - 1], next[k], hub]);
            }
        } else {
            net.strip(&next, &before);
        }
        before = next;
        last = at;
    }
    // The claw stands up out of the toe and bows down to the ground.
    let long = claw * page.toes[0];
    let hook = (claw * 1.5).min(0.6);
    let root = last - ahead * thick * 0.1 + Vec3::Y * thick * 0.05;
    let over = root + ahead * long * 0.62 + Vec3::Y * long * hook;
    let point = Vec3::new(root.x, thick * 0.12, root.z) + ahead * long * (0.98 - 0.25 * hook);
    let place = |t: f32| root.lerp(over, t).lerp(over.lerp(point, t), t);
    for (t, wide) in [(0.0f32, 0.55f32), (0.35, 0.44), (0.70, 0.26)] {
        let run = (place(t + 0.05) - place((t - 0.05).max(0.0))).normalize_or(ahead);
        let up = run.cross(side);
        let next = ring(
            net,
            place(t),
            up,
            [thick * wide * 0.8, thick * wide],
            1.05 + t * 0.9,
        );
        net.strip(&next, &before);
        before = next;
    }
    let tip = net.point(Point {
        at: place(1.0),
        hold: held(toe, ball, 2.0),
        part: Part::Toe,
        on: Vec3::new(2.0, 0.0, which as f32),
        lie: ahead,
    });
    let hub = net.corner(tip, net::TOES.at(0.5, 1.0));
    for k in 1..before.len() {
        net.triangle([before[k], before[k - 1], hub]);
    }
}

/// The skin between two toes: two sheets back to back.
fn web(net: &mut Net, page: &Page, a: &Toe, b: &Toe, ball: usize) {
    const ROWS: usize = 5;
    const COLUMNS: usize = 4;
    let reach = page.toes[5];
    let thin = page.toes[1] * 0.18;
    let mut edges: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
    for (which, side) in [1.0f32, -1.0].into_iter().enumerate() {
        let mut grid: Vec<Vec<u32>> = Vec::with_capacity(ROWS + 1);
        for row in 0..=ROWS {
            let mut next = Vec::with_capacity(COLUMNS + 1);
            for k in 0..=COLUMNS {
                let share = k as f32 / COLUMNS as f32;
                // Its edge hangs in from toe to toe.
                let hangs = 1.0 - 0.20 * (std::f32::consts::PI * share).det_sin();
                let t = 0.05 + (reach * 0.97 * hangs - 0.05) * row as f32 / ROWS as f32;
                let at = on(page, a, t).lerp(on(page, b, t), share);
                let mut hold: Vec<(usize, f32)> = Vec::new();
                for (toe, by) in [(a, 1.0 - share), (b, share)] {
                    hold.extend(
                        held(toe, ball, t).map(|own| (usize::from(own.joint), own.weight * by)),
                    );
                }
                let point = net.point(Point {
                    at: at + Vec3::Y * (thin * side - page.toes[1] * 0.35),
                    hold: shared(&hold),
                    part: Part::Web,
                    on: Vec3::new(row as f32 / ROWS as f32, share, 0.0),
                    lie: a.ahead(),
                });
                next.push(net.corner(point, net::WEB.at(share, row as f32 / ROWS as f32)));
            }
            if let Some(before) = grid.last() {
                if side > 0.0 {
                    net.strip(&next, before);
                } else {
                    net.strip(before, &next);
                }
            }
            grid.push(next);
        }
        // Once round it, to sew the two sheets together there.
        edges[which] = (0..COLUMNS)
            .map(|k| grid[0][k])
            .chain((0..ROWS).map(|row| grid[row][COLUMNS]))
            .chain((1..=COLUMNS).rev().map(|k| grid[ROWS][k]))
            .chain((0..=ROWS).rev().map(|row| grid[row][0]))
            .collect();
    }
    let [over, under] = edges;
    net.strip(&over, &under);
}
