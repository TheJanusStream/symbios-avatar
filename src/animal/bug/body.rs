//! Weaves the skin of a page: balls, legs in four pieces, feelers, jaws, horns,
//! the hard cases of a beetle, and wings.

use glam::Vec3;

use super::super::coat::step;
use super::bones::{Joints, PALM};
use super::net::{Chart, Held, Net, Piece, Point, Sweep, by_one, shared};
use super::page::{Arm, Cases, End, Feeler, Hand, Horn, Jaw, Leg, Lobe, Page, Tail};
use super::shape::{open, places, through};
use super::wing::{MIDDLE, Sail};
use crate::det::{DetMath, from_rotation_arc};
use crate::human::extras::{Finish, Grown, Hold};
use crate::mesh::PolyMesh;

/// The rings and the sides of a lobe.
const LOBE: [usize; 2] = [26, 16];

/// Where a piece lies on the sheet, which has another plan for what flies on
/// painted wings: those are most of what is seen of it.
pub(super) fn chart(piece: Piece, winged: bool) -> Chart {
    let small = |[x, y, wide, high]: [f32; 4]| {
        if winged {
            [x, 0.60 + y * 0.40, wide, high * 0.40]
        } else {
            [x, y, wide, high]
        }
    };
    Chart(match piece {
        Piece::Hind => small([0.0, 0.0, 0.5, 0.33]),
        Piece::Cases => small([0.5, 0.0, 0.5, 0.33]),
        Piece::Chest => small([0.0, 0.33, 0.36, 0.25]),
        Piece::Head => small([0.36, 0.33, 0.30, 0.25]),
        Piece::Tail => small([0.66, 0.33, 0.34, 0.125]),
        Piece::Arm => small([0.66, 0.455, 0.34, 0.125]),
        Piece::Leg(k) => small([0.0, 0.58 + 0.075 * f32::from(k), 1.0, 0.075]),
        Piece::Feeler => small([0.0, 0.88, 0.34, 0.06]),
        Piece::Jaw => small([0.34, 0.88, 0.33, 0.06]),
        Piece::Horn => small([0.67, 0.88, 0.33, 0.06]),
        Piece::Upper(k) if winged => [0.5 * f32::from(k), 0.0, 0.5, 0.30],
        Piece::Lower(k) if winged => [0.5 * f32::from(k), 0.30, 0.5, 0.30],
        Piece::Upper(k) => [0.25 * f32::from(k), 0.94, 0.25, 0.06],
        Piece::Lower(k) => [0.5 + 0.25 * f32::from(k), 0.94, 0.25, 0.06],
    })
}

/// A thing that runs along a line and is round about it.
struct Tube<'a> {
    piece: Piece,
    chart: Chart,
    line: &'a [Vec3],
    /// How thick it is half through, up from the line and beside it, at even steps
    /// along it.
    thick: &'a [[f32; 2]],
    /// The rings and the sides it has.
    steps: [usize; 2],
    /// Across the plane it lies in: its top is a quarter turn on from that.
    normal: Vec3,
    /// How much of its length either end takes to close, in its own thickness.
    ends: [f32; 2],
    /// Whether it lies in the middle, and only its left half is woven.
    half: bool,
}

/// A place on a line that goes smoothly through `of`.
fn on_line(of: &[Vec3], share: f32) -> Vec3 {
    if of.len() == 2 {
        return of[0].lerp(of[1], share);
    }
    let of: Vec<[f32; 3]> = of.iter().map(|at| at.to_array()).collect();
    through(&of, share).into()
}

impl Tube<'_> {
    fn long(&self) -> f32 {
        (0..12)
            .map(|k| {
                let at = |k: usize| on_line(self.line, k as f32 / 12.0);
                at(k).distance(at(k + 1))
            })
            .sum()
    }

    /// Which way it runs `t` along it, which way its top is and which its side.
    fn frame(&self, t: f32) -> [Vec3; 3] {
        let (a, b) = ((t - 0.02).max(0.0), (t + 0.02).min(1.0));
        let along = (on_line(self.line, b) - on_line(self.line, a)).normalize_or(Vec3::Z);
        let up = self.normal.cross(along).normalize_or(Vec3::Y);
        [along, up, up.cross(along)]
    }

    fn weave(&self, net: &mut Net, hold: impl Fn(f32) -> Held) {
        let long = self.long().max(1e-4);
        let first = self.thick[0][0].max(self.thick[0][1]);
        let last = self.thick[self.thick.len() - 1];
        let last = last[0].max(last[1]);
        let ends = [
            (self.ends[0] * first / long).clamp(0.01, 0.48),
            (self.ends[1] * last / long).clamp(0.01, 0.48),
        ];
        let places = places(self.steps[0], ends);
        let sweep = Sweep {
            piece: self.piece,
            chart: self.chart,
            places: &places,
            back: false,
            sides: self.steps[1],
            half: self.half,
        };
        let turn = if self.half { 0.5 } else { 1.0 } * std::f32::consts::TAU;
        net.sweep(
            &sweep,
            |t, round| {
                let [_, up, side] = self.frame(t);
                let [high, wide] = through(self.thick, t).map(|own| own * open(t, ends));
                let (sin, cos) = crate::det::sin_cos(round * turn);
                let mut at = on_line(self.line, t) + up * high * cos + side * wide * sin;
                if self.half && (round <= 0.0 || round >= 1.0) {
                    at.x = 0.0;
                }
                at
            },
            hold,
        );
    }
}

/// A small cone, a thorn or a tooth, from `root` to `tip`.
fn thorn(
    net: &mut Net,
    (piece, chart, t): (Piece, Chart, f32),
    ends: [Vec3; 2],
    thick: f32,
    hold: Held,
) {
    const SIDES: usize = 5;
    let [root, tip] = ends;
    let along = (tip - root).normalize_or(Vec3::Y);
    let up = along.any_orthonormal_vector();
    let side = up.cross(along);
    let mut put = |at: Vec3, round: f32| {
        let point = net.point(Point {
            at,
            hold,
            piece,
            lie: Vec3::ZERO,
        });
        net.corner(point, chart.at(t.clamp(0.0, 1.0), round))
    };
    let ring: Vec<u32> = (0..SIDES)
        .map(|k| {
            let round = k as f32 / SIDES as f32;
            let (sin, cos) = crate::det::sin_cos(round * std::f32::consts::TAU);
            put(root + (up * cos + side * sin) * thick, round)
        })
        .collect();
    let top = put(tip, 0.5);
    for k in 0..SIDES {
        net.triangle([ring[(k + 1) % SIDES], ring[k], top]);
    }
}

fn lobe(net: &mut Net, own: &Lobe, piece: Piece, chart: Chart, hold: impl Fn(f32) -> Held) {
    let places = places(LOBE[0], own.ends);
    net.sweep(
        &Sweep {
            piece,
            chart,
            places: &places,
            back: true,
            sides: LOBE[1],
            half: true,
        },
        |t, round| own.at(t, round, 0.0),
        hold,
    );
}

/// Across the plane a leg stands in: a quarter turn on from it and from the way a
/// piece of the leg runs is the piece's upper side.
fn across(leg: &Leg) -> Vec3 {
    let [hip, knee, tip] = [1, 2, 4].map(|k| Vec3::from(leg.at[k]));
    let out = Vec3::new(tip.x - hip.x, 0.0, tip.z - hip.z).normalize_or(Vec3::X);
    let plain = out.cross(Vec3::Y);
    let bent = (knee - hip).cross(tip - knee);
    let bent = if bent.dot(plain) < 0.0 { -bent } else { bent };
    bent.normalize_or(plain)
}

/// How many of the four pieces of a leg there are, and where each begins on its
/// chart.
const PIECES: usize = 4;

fn leg(
    net: &mut Net,
    own: &Leg,
    piece: Piece,
    chart: Chart,
    joints: &[usize; 4],
    scythe: f32,
    whole: bool,
) {
    let at = own.at.map(Vec3::from);
    let normal = across(own);
    let [body, hip, belly, knee, ankle, tip] = own.thick;
    let round = |own: f32| [own, own];
    let thick: [&[[f32; 2]]; PIECES] = [
        &[round(body), round(body * 1.04), round(hip * 1.05)],
        &[
            round(hip),
            [belly, belly * 0.9],
            [belly * 0.96, belly * 0.86],
            round(knee + (belly - knee) * 0.35),
            round(knee * 1.12),
        ],
        &[
            round(knee),
            round(knee * 0.86),
            round((knee + ankle) * 0.5),
            round(ankle * 1.06),
            round(ankle * 1.12),
        ],
        &[
            round(ankle * 0.86),
            round((ankle + tip) * 0.52),
            round(tip * 1.1),
            round(tip),
        ],
    ];
    let count = if whole { PIECES } else { PIECES - 1 };
    for k in 0..count {
        let line = [at[k], at[k + 1]];
        let steps = [[5, 9], [9, 11], [9, 10], [7, 8]][k];
        Tube {
            piece,
            chart: chart.part(k, PIECES),
            line: &line,
            thick: thick[k],
            steps,
            normal,
            ends: [0.9, if k == 3 { 1.6 } else { 0.9 }],
            half: false,
        }
        .weave(net, |_| by_one(joints[k]));
    }
    let up = |k: usize| normal.cross((at[k + 1] - at[k]).normalize_or(Vec3::Z));
    // The shin's thorns, on its two under edges.
    if own.thorns > 0.0 {
        for k in 0..5 {
            let t = 0.30 + 0.62 * k as f32 / 4.0;
            let root = at[2].lerp(at[3], t);
            let along = (at[3] - at[2]).normalize_or(Vec3::NEG_Y);
            for side in [-1.0f32, 1.0] {
                let out = (up(2) * -0.55 + normal * side * 0.8).normalize_or(Vec3::X);
                let from = root + out * ankle * 0.7;
                let to =
                    from + (out + along * 0.7).normalize() * own.thorns * (0.7 + 0.1 * k as f32);
                let on = (piece, chart.part(2, PIECES), t);
                thorn(net, on, [from, to], own.thorns * 0.16, by_one(joints[2]));
            }
        }
    }
    if scythe > 0.0 {
        // What shuts on what: thorns down the edges the thigh and the shin turn to
        // each other.
        for (k, many) in [(1usize, 7), (2, 9)] {
            let (a, b) = (at[k], at[k + 1]);
            let along = (b - a).normalize_or(Vec3::Z);
            let inner = -up(k);
            for step in 0..many {
                let t = if k == 1 { 0.42 } else { 0.08 }
                    + 0.52 * step as f32 / (many - 1) as f32 * if k == 1 { 1.0 } else { 1.6 };
                let side = if step % 2 == 0 { 1.0 } else { -1.0 };
                let thick = through(thick[k], t)[0];
                let from = a.lerp(b, t) + inner * thick * 0.75 + normal * side * thick * 0.4;
                let lean = if k == 1 { 0.25 } else { -0.35 };
                let size = scythe * if step % 3 == 0 { 1.3 } else { 0.8 };
                let to = from + (inner + normal * side * 0.35 + along * lean).normalize() * size;
                let on = (piece, chart.part(k, PIECES), t);
                thorn(net, on, [from, to], scythe * 0.16, by_one(joints[k]));
            }
        }
    }
    if own.claws > 0.0 && whole {
        let along = (at[4] - at[3]).normalize_or(Vec3::Z);
        let flat = Vec3::new(along.x, 0.0, along.z).normalize_or(Vec3::Z);
        for side in [-1.0f32, 1.0] {
            let aside = flat.cross(Vec3::Y) * side;
            let from = at[4] - along * tip * 0.4 + aside * tip * 0.35;
            let line = [
                from,
                from + (flat * 0.75 + aside * 0.45 + Vec3::Y * 0.25) * own.claws * 0.55,
                from + (flat * 0.85 + aside * 0.65 - Vec3::Y * 0.35) * own.claws,
            ];
            Tube {
                piece,
                chart: chart.spot(0.985, 0.5),
                line: &line,
                thick: &[round(tip * 0.45), round(tip * 0.34), round(tip * 0.08)],
                steps: [4, 5],
                normal: aside,
                ends: [0.5, 0.5],
                half: false,
            }
            .weave(net, |_| by_one(joints[3]));
        }
    }
}

fn arm(net: &mut Net, own: &Arm, chart: Chart, joints: &Joints) {
    let bones = &joints.arm[0];
    match own.hand {
        Hand::Tip => leg(net, &own.leg, Piece::Arm, chart, bones, 0.0, true),
        Hand::Scythe(thorns) => leg(net, &own.leg, Piece::Arm, chart, bones, thorns, true),
        Hand::Pincer([size, wide]) => {
            leg(net, &own.leg, Piece::Arm, chart, bones, 0.0, false);
            let wrist = Vec3::from(own.leg.at[3]);
            let way = (Vec3::from(own.leg.at[4]) - wrist).normalize_or(Vec3::Z);
            let out = (Vec3::X - way * way.x).normalize_or(Vec3::X);
            let high = way.cross(out);
            let at = |along: f32, aside: f32| wrist + (way * along + out * aside) * size;
            let w = wide / size;
            let palm = [at(-0.03, 0.0), at(0.2, 0.0), at(PALM + 0.10, 0.02 * w)];
            let last = chart.part(3, PIECES);
            let mut finger = |line: &[Vec3], thick: &[[f32; 2]], steps, joint, ends| {
                Tube {
                    piece: Piece::Arm,
                    chart: last,
                    line,
                    thick,
                    steps,
                    normal: -high,
                    ends,
                    half: false,
                }
                .weave(net, |_| by_one(joint));
            };
            finger(
                &palm,
                &[
                    [wide * 0.34, wide * 0.30],
                    [wide, wide * 0.72],
                    [wide * 1.02, wide * 0.78],
                    [wide * 0.70, wide * 0.52],
                ],
                [10, 12],
                bones[3],
                [0.9, 0.7],
            );
            for (joint, side) in [(bones[3], -1.0f32), (joints.finger[0], 1.0)] {
                let line = [
                    at(PALM - 0.03, 0.42 * w * side),
                    at(0.72, 0.66 * w * side),
                    at(1.0, 0.10 * w * side),
                ];
                finger(
                    &line,
                    &[
                        [wide * 0.40, wide * 0.38],
                        [wide * 0.27, wide * 0.26],
                        [wide * 0.07, wide * 0.07],
                    ],
                    [9, 8],
                    joint,
                    [0.8, 0.8],
                );
            }
        }
    }
}

fn feeler(net: &mut Net, own: &Feeler, chart: Chart, joints: &[usize; 3]) {
    let at = own.at.map(Vec3::from);
    let [root, tip] = own.thick;
    let thick = |t: f32| root + (tip - root) * t;
    let normal = {
        let bent = (at[1] - at[0]).cross(at[3] - at[1]);
        if bent.length() < 1e-5 {
            Vec3::X
        } else {
            bent.normalize()
        }
    };
    for (k, &joint) in joints.iter().enumerate() {
        let t = |s: f32| (k as f32 + s) / 3.0;
        let knob = match own.end {
            End::Knob(knob) if k == 2 => knob,
            _ => 0.0,
        };
        let steps: Vec<[f32; 2]> = (0..=6)
            .map(|s| {
                let s = s as f32 / 6.0;
                let own = thick(t(s)) + (knob - tip).max(0.0) * ((s - 0.5) * 2.0).clamp(0.0, 1.0);
                [own, own]
            })
            .collect();
        // Through the bend of the whole feeler, not straight from joint to joint.
        let line: Vec<Vec3> = (0..=3).map(|s| on_line(&at, t(s as f32 / 3.0))).collect();
        Tube {
            piece: Piece::Feeler,
            chart: chart.part(k, 3),
            line: &line,
            thick: &steps,
            steps: [8, 7],
            normal,
            ends: [0.8, 0.8],
            half: false,
        }
        .weave(net, |_| by_one(joint));
    }
    match own.end {
        End::Leaves(many, long) => {
            let along = (at[3] - at[2]).normalize_or(Vec3::Z);
            for k in 0..many {
                let share = f32::from(k) / f32::from(many.max(2) - 1);
                let way = (along * (1.1 - 0.2 * share)
                    + normal.cross(along) * (share - 0.35) * 1.6)
                    .normalize_or(along);
                let line = [
                    at[3] - along * tip,
                    at[3] + way * long * 0.55,
                    at[3] + way * long,
                ];
                Tube {
                    piece: Piece::Feeler,
                    chart: chart.part(2, 3),
                    line: &line,
                    thick: &[[tip, tip * 0.8], [tip * 1.8, tip], [tip * 1.5, tip * 0.9]],
                    steps: [6, 6],
                    normal,
                    ends: [0.8, 1.0],
                    half: false,
                }
                .weave(net, |_| by_one(joints[2]));
            }
        }
        End::Comb(long) => {
            const TEETH: usize = 13;
            for k in 0..TEETH {
                let t = 0.12 + 0.86 * k as f32 / (TEETH - 1) as f32;
                let joint = joints[((t * 3.0) as usize).min(2)];
                let from = on_line(&at, t);
                let along = (on_line(&at, (t + 0.03).min(1.0)) - on_line(&at, t - 0.03))
                    .normalize_or(Vec3::Z);
                let size = long * (1.0 - (t * 1.25 - 0.35).abs().det_powf(2.2)).max(0.15);
                for side in [-1.0f32, 1.0] {
                    let way = (normal.cross(along) * side + along * 0.55).normalize();
                    let line = [from, from + way * size];
                    Tube {
                        piece: Piece::Feeler,
                        chart: chart.part(2, 3),
                        line: &line,
                        thick: &[[tip * 0.9; 2], [tip * 0.8; 2], [tip * 0.4; 2]],
                        steps: [2, 4],
                        normal,
                        ends: [0.5, 0.8],
                        half: false,
                    }
                    .weave(net, |_| by_one(joint));
                }
            }
        }
        End::Plain | End::Knob(_) => {}
    }
}

fn jaw(net: &mut Net, own: &Jaw, chart: Chart, joint: usize) {
    let at = own.at.map(Vec3::from);
    let normal = {
        let bent = (at[1] - at[0]).cross(at[3] - at[1]);
        if bent.length() < 1e-5 {
            Vec3::Y
        } else {
            bent.normalize()
        }
    };
    let thick = own.thick.map(|own| [own, own * 0.8]);
    Tube {
        piece: Piece::Jaw,
        chart,
        line: &at,
        thick: &thick,
        steps: [14, 9],
        normal,
        ends: [0.8, 1.2],
        half: false,
    }
    .weave(net, |_| by_one(joint));
    for &[t, long, wide] in own.teeth {
        let from = on_line(&at, t);
        let along =
            (on_line(&at, (t + 0.03).min(1.0)) - on_line(&at, t - 0.03)).normalize_or(Vec3::Z);
        // Inward, to the other jaw.
        let level = along.cross(normal);
        let inner = level * if level.x > 0.0 { -1.0 } else { 1.0 };
        let to = from + (inner + along * 0.25).normalize() * long;
        thorn(net, (Piece::Jaw, chart, t), [from, to], wide, by_one(joint));
    }
}

fn horn(net: &mut Net, own: &Horn, chart: Chart, joint: usize) {
    let line = own.at.map(|[y, z]| Vec3::new(0.0, y, z));
    let thick = own.thick.map(|own| [own, own]);
    Tube {
        piece: Piece::Horn,
        chart,
        line: &line,
        thick: &thick,
        steps: [16, 8],
        normal: Vec3::X,
        ends: [0.8, 1.2],
        half: true,
    }
    .weave(net, |_| by_one(joint));
    if own.fork > 0.0 {
        let along = (line[3] - line[2]).normalize_or(Vec3::Y);
        let from = line[3] - along * own.thick[2];
        let ends = [
            from,
            from + (along * 0.8 + Vec3::X * 0.55) * own.fork * 0.55,
            from + (along * 1.1 + Vec3::X * 0.70) * own.fork,
        ];
        Tube {
            piece: Piece::Horn,
            chart,
            line: &ends,
            thick: &[
                [own.thick[2] * 0.95; 2],
                [own.thick[2] * 0.7; 2],
                [own.thick[2] * 0.2; 2],
            ],
            steps: [7, 7],
            normal: along.cross(Vec3::X),
            ends: [0.8, 1.0],
            half: false,
        }
        .weave(net, |_| by_one(joint));
    }
}

fn tail(net: &mut Net, own: &Tail, chart: Chart, joints: &[usize]) {
    let at = own.at.map(|[y, z]| Vec3::new(0.0, y, z));
    let [root, end, bulb] = own.thick;
    for k in 0..5 {
        let share = k as f32 / 4.0;
        let own = root + (end - root) * share;
        let line = [at[k], at[k + 1]];
        Tube {
            piece: Piece::Tail,
            chart: chart.part(k, 6),
            line: &line,
            thick: &[
                [own * 0.92; 2],
                [own * 1.02, own],
                [own * 1.06, own],
                [own * 0.94; 2],
            ],
            steps: [9, 8],
            normal: Vec3::X,
            ends: [0.35, 0.35],
            half: true,
        }
        .weave(net, |_| by_one(joints[k]));
    }
    let tip = Vec3::new(0.0, own.tip[0], own.tip[1]);
    let way = (at[5] - at[4]).normalize_or(Vec3::Z);
    let far = at[5].distance(tip);
    let line = [
        at[5],
        at[5] + way * far * 0.42,
        at[5].lerp(tip, 0.72) + way * far * 0.14,
        tip,
    ];
    Tube {
        piece: Piece::Tail,
        chart: chart.part(5, 6),
        line: &line,
        thick: &[
            [end * 0.7; 2],
            [bulb; 2],
            [bulb * 0.92; 2],
            [bulb * 0.34; 2],
            [bulb * 0.18; 2],
            [bulb * 0.05; 2],
        ],
        steps: [14, 8],
        normal: Vec3::X,
        ends: [0.8, 0.8],
        half: true,
    }
    .weave(net, |_| by_one(joints[5]));
}

/// One of a beetle's two cases: its outside, its inside and the rim between them.
fn cases(net: &mut Net, own: &Cases, chart: Chart, joint: usize) {
    let hold = by_one(joint);
    let along = places(LOBE[0] - 4, own.lobe.ends);
    const ROUND: usize = 12;
    let last = along.len() - 1;
    let mut sheet = |deep: f32| -> Vec<Vec<u32>> {
        along
            .iter()
            .enumerate()
            .map(|(row, &t)| {
                let pole = row == 0 || row == last;
                let mut first = 0;
                (0..=ROUND)
                    .map(|k| {
                        let share = k as f32 / ROUND as f32;
                        let round = own.edge * share;
                        let point = if pole && k > 0 {
                            first
                        } else {
                            // A hair's breadth off the middle, or both cases would be one.
                            let mut at = own.lobe.at(t, round, -deep);
                            at.x = at.x.max(0.0015);
                            net.point(Point {
                                at,
                                hold,
                                piece: Piece::Cases,
                                lie: Vec3::ZERO,
                            })
                        };
                        if k == 0 {
                            first = point;
                        }
                        net.corner(point, chart.at(t, share))
                    })
                    .collect()
            })
            .collect()
    };
    let (outer, inner) = (sheet(0.0), sheet(own.thick));
    for row in 1..=last {
        net.strip(&outer[row - 1], &outer[row]);
        net.strip(&inner[row], &inner[row - 1]);
        // The rim along the edge, and the one along the seam.
        let (a, b) = (row - 1, row);
        net.quad([
            inner[a][ROUND],
            outer[a][ROUND],
            outer[b][ROUND],
            inner[b][ROUND],
        ]);
        net.quad([outer[a][0], inner[a][0], inner[b][0], outer[b][0]]);
    }
}

/// How the shares of a wing's two joints change on the way out.
fn held(joints: [usize; 2], out: f32) -> Held {
    let far = ((out - MIDDLE) / 0.30 * 0.5 + 0.5).clamp(0.0, 1.0);
    shared(&[(joints[0], 1.0 - far), (joints[1], far)])
}

/// The same of a place on a clear wing, which one that is folded has no share of:
/// it is stiff on either side of the fold.
fn held_by(sail: &Sail<'_>, joints: [usize; 2], across: f32, out: f32) -> Held {
    match sail.is_folded(across, out) {
        Some(outer) => shared(&[(joints[usize::from(outer)], 1.0)]),
        None => held(joints, out),
    }
}

/// Both sides of a painted wing.
fn wing(net: &mut Net, sail: &Sail<'_>, which: u8, joints: [usize; 2], thick: f32, winged: bool) {
    const OUT: usize = 14;
    let across = sail.columns();
    for (piece, side) in [(Piece::Upper(which), 1.0f32), (Piece::Lower(which), -1.0)] {
        let chart = chart(piece, winged);
        let rows: Vec<Vec<u32>> = (0..=OUT)
            .map(|row| {
                let out = 0.02 + 0.98 * row as f32 / OUT as f32;
                (0..across)
                    .map(|k| {
                        let share = k as f32 / (across - 1) as f32;
                        let at = sail.at(share, out) + sail.up() * side * thick;
                        let point = net.point(Point {
                            at,
                            hold: held(joints, out),
                            piece,
                            lie: Vec3::ZERO,
                        });
                        net.corner(point, chart.at(out, share))
                    })
                    .collect()
            })
            .collect();
        for row in 1..rows.len() {
            if side < 0.0 {
                net.strip(&rows[row], &rows[row - 1]);
            } else {
                net.strip(&rows[row - 1], &rows[row]);
            }
        }
    }
}

/// Weaves all of a page but its clear wings.
pub(super) fn weave(net: &mut Net, page: &Page, joints: &Joints, winged: bool) {
    let chart = |piece: Piece| chart(piece, winged);
    let bends = joints.hind.len();
    lobe(net, &page.hind, Piece::Hind, chart(Piece::Hind), |t| {
        // Its joints stand at even steps from the waist on.
        let far = ((0.98 - t) / 0.72 * bends as f32).max(0.0);
        let k = (far as usize).min(bends - 1);
        let next = (far - k as f32 - 0.5).clamp(0.0, 0.5);
        if k + 1 < bends {
            shared(&[(joints.hind[k], 1.0 - next), (joints.hind[k + 1], next)])
        } else {
            by_one(joints.hind[k])
        }
    });
    lobe(net, &page.chest, Piece::Chest, chart(Piece::Chest), |_| {
        by_one(joints.trunk)
    });
    if let Some(head) = &page.head {
        lobe(net, head, Piece::Head, chart(Piece::Head), |_| {
            by_one(joints.head)
        });
    }
    for (k, own) in page.legs[..usize::from(page.pairs)].iter().enumerate() {
        let piece = Piece::Leg(k as u8);
        leg(net, own, piece, chart(piece), &joints.legs[k][0], 0.0, true);
    }
    if let Some(own) = &page.arm {
        arm(net, own, chart(Piece::Arm), joints);
    }
    if let Some(own) = &page.feeler {
        feeler(net, own, chart(Piece::Feeler), &joints.feeler[0]);
    }
    if let Some(own) = &page.jaw {
        jaw(net, own, chart(Piece::Jaw), joints.jaw[0]);
    }
    for own in page.horns.iter() {
        let joint = if own.on_head {
            joints.head
        } else {
            joints.trunk
        };
        horn(net, own, chart(Piece::Horn), joint);
    }
    if let Some(own) = &page.tail {
        tail(net, own, chart(Piece::Tail), &joints.tail);
    }
    if let Some(own) = &page.cases {
        cases(net, own, chart(Piece::Cases), joints.cases[0]);
    }
    for (k, own) in page.wings.iter().enumerate().filter(|own| !own.1.clear) {
        let sail = Sail::of(own);
        let thick = 0.0022 * own.size[0];
        wing(net, &sail, k as u8, joints.wings[k][0], thick, winged);
    }
}

/// The wings light passes through: a veil on each side of the body, and a net of
/// veins in it.
pub(super) fn gauze(
    page: &Page,
    joints: &Joints,
    [film, vein]: [Vec3; 2],
    long: f32,
    out: &mut Grown,
) {
    const OUT: usize = 9;
    for (own, both) in page.wings.iter().zip(&joints.wings) {
        if !own.clear {
            continue;
        }
        let sail = Sail::of(own);
        for (side, joints) in both.iter().enumerate() {
            let mirror = Vec3::new(if side == 0 { long } else { -long }, long, long);
            let columns = sail.columns();
            let mut mesh = PolyMesh::new();
            let mut holds = Vec::new();
            let mut shades = Vec::new();
            for row in 0..=OUT {
                let far = 0.02 + 0.98 * row as f32 / OUT as f32;
                for k in 0..columns {
                    let across = k as f32 / (columns - 1) as f32;
                    mesh.push_vertex(sail.at(across, far) * mirror);
                    holds.push(held_by(&sail, *joints, across, far));
                    // The colours of a soap film, shifting as it thins.
                    let turn = (far * 1.3 + across * 0.7) * std::f32::consts::TAU;
                    let shift = Vec3::new(
                        turn.det_sin(),
                        (turn + 2.1).det_sin(),
                        (turn + 4.2).det_sin(),
                    );
                    shades.push((film + shift * 0.06).clamp(Vec3::ZERO, Vec3::ONE));
                }
            }
            for row in 0..OUT {
                for k in 1..columns {
                    let at = |row: usize, k: usize| (row * columns + k) as u32;
                    mesh.push_face([
                        at(row, k - 1),
                        at(row, k),
                        at(row + 1, k),
                        at(row + 1, k - 1),
                    ]);
                }
            }
            mesh.set_colours(shades);
            out.add_veil(mesh, Finish::dull(0.12), &Hold::Each(holds));
            let lift = sail.up() * 0.003 * own.size[0];
            let mut line = |places: &[[f32; 2]], [root, tip]: [f32; 2]| {
                let points: Vec<Vec3> = places
                    .iter()
                    .map(|&[across, far]| sail.at(across, far) + lift)
                    .collect();
                let last = points.len() - 1;
                let mut mesh = PolyMesh::new();
                let mut holds = Vec::new();
                for (k, &at) in points.iter().enumerate() {
                    let along = points[(k + 1).min(last)] - points[k.saturating_sub(1)];
                    let aside = sail.up().cross(along).normalize_or(Vec3::X);
                    let half = (root + (tip - root) * k as f32 / last as f32) * own.size[0];
                    for way in [-1.0f32, 1.0] {
                        mesh.push_vertex((at + aside * half * way) * mirror);
                        holds.push(held_by(&sail, *joints, places[k][0], places[k][1]));
                    }
                    if k > 0 {
                        let k = 2 * k as u32;
                        mesh.push_face([k - 2, k - 1, k + 1, k]);
                    }
                }
                mesh.paint(vein);
                out.add(mesh, Finish::dull(0.4), &Hold::Each(holds));
            };
            let veins = sail.veins();
            let radial = |across: f32| -> Vec<[f32; 2]> {
                (0..=10)
                    .map(|k| [across, 0.02 + 0.98 * k as f32 / 10.0])
                    .collect()
            };
            for k in 0..=veins {
                let thick = if k == 0 {
                    [0.011, 0.006]
                } else {
                    [0.005, 0.002]
                };
                line(&radial(k as f32 / veins as f32), thick);
            }
            let round: Vec<[f32; 2]> = (0..columns)
                .map(|k| [k as f32 / (columns - 1) as f32, 1.0])
                .collect();
            line(&round, [0.004, 0.003]);
            for ring in 0..3 {
                let far = 0.42 + 0.20 * ring as f32;
                for k in 0..veins {
                    let of = |share: f32| {
                        [
                            (k as f32 + share) / veins as f32,
                            far + 0.05 * ((k + ring) % 3) as f32,
                        ]
                    };
                    line(&[of(0.0), of(0.5), of(1.0)], [0.0022, 0.0022]);
                }
            }
        }
    }
}

/// The eyes, whole, coloured and held by the head: glossy balls.
pub(super) fn eyes(
    page: &Page,
    colours: [Vec3; 2],
    spot: bool,
    head: usize,
    long: f32,
) -> PolyMesh {
    let mut out = PolyMesh::new();
    let [inner, outer] = colours;
    for own in page.eyes.iter() {
        for side in [1.0f32, -1.0] {
            let at = Vec3::new(own.at[0] * side, own.at[1], own.at[2]);
            let size = Vec3::from(own.size);
            let mut ball = crate::prim::sphere(1.0, 18, 24);
            // The dark spot in a light eye, which looks at whoever looks: the ball's
            // pole is in the middle of it, so that its rings make it round.
            let ahead = Vec3::new(0.45 * side, 0.05, 0.89).normalize();
            let turn = from_rotation_arc(Vec3::Y, ahead);
            for own in &mut ball.positions {
                *own = turn * *own;
            }
            let shades = ball
                .positions
                .iter()
                .map(|out| {
                    // Darker toward its rim, as what is looked at from outside is.
                    let rise = (out.y * 0.5 + 0.5).clamp(0.0, 1.0);
                    let dark = if spot {
                        step(0.93, 0.98, ahead.dot(*out))
                    } else {
                        0.0
                    };
                    inner.lerp(outer, rise).lerp(inner * 0.12, dark)
                })
                .collect();
            // Said here and not left to whoever draws it: a renderer that makes its own
            // may pass over triangles as small as these, and paint the eye grey.
            let normals = ball
                .positions
                .iter()
                .map(|out| (*out / size).normalize_or(Vec3::Y))
                .collect();
            for place in &mut ball.positions {
                *place = (at + *place * size) * long;
            }
            ball.set_normals(normals);
            ball.uvs.clear();
            ball.set_colours(shades);
            ball.bind_rigidly(head as u16);
            out.append(&ball);
        }
    }
    out
}
