//! The neutral animal's skin with its eyes and its mouth opened: what the hide
//! is cut from.
//!
//! Where a face is open is the engine's to say (`src/animal/face.rs`), and it
//! says it for every page. Here the net gets a line of points and edges along
//! each of those curves before it is evened, is cut open along them after, and
//! is given the insides of the lids and the lips, row by row.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use glam::Vec3;
use symbios_avatar::animal::face::{DEEP, LID};
use symbios_avatar::animal::hide::{LID_ROWS, Openings};
use symbios_avatar::animal::sculpt::mouth_at;
use symbios_avatar::animal::{Face, HeadFrame, Page, SWING, Sculpt};

use crate::even::{Net, On, edge};

pub struct Opened {
    pub page: Page,
    pub sculpt: Sculpt,
    pub head: HeadFrame,
    pub face: Face,
    tip: f32,
}

/// The rows of a lid within its edge: how far toward its skin from the edge, in
/// radians, how far from the globe's middle, and how deep that counts for the
/// painter.
const LID_INSIDE: [([f32; 2], f32); LID_ROWS - 1] = [
    ([-0.030, 1.055], -0.0018),
    ([0.010, 1.030], -0.0040),
    ([0.220, 1.026], -0.0060),
];

/// The same of the rows of a lip.
const LIP_INSIDE: [f32; DEEP] = [-0.0030, -0.0100, -0.0200, -0.0200];

/// Where the lids meet when they are shut, from the lower one's edge up.
const MEET: f32 = 0.22;
/// How far the upper one goes past that, in radians.
const LAP: f32 = 0.035;
/// Over how much skin beyond its edge a lid's hold runs out, in radians.
const YIELDS: [f32; 2] = [0.62, 0.46];

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Opened {
    pub fn of(page: &Page) -> Self {
        let sculpt = Sculpt::of(page, false);
        Self {
            page: *page,
            head: HeadFrame::of(page),
            face: sculpt.face,
            sculpt,
            tip: page.skull[page.skull.len() - 1][0] + page.snout(),
        }
    }

    pub fn distance(&self, at: Vec3) -> f32 {
        self.sculpt.skin(at)
    }

    /// How long an edge should be here.
    pub fn grain(&self, at: Vec3) -> f32 {
        let globe = self.face.globe();
        let seen = self.face.from_eye(at);
        let way = seen.normalize_or(Vec3::Z);
        let [x, y, high] = Face::slit(way);
        // How far from the lids' edges, about.
        let beside = (Face::along(way).abs() - 1.0).max(0.0) * 1.2;
        let lids =
            ((y.abs() - high.max(0.0)).hypot(beside) * 1.5 + (seen.length() - LID).abs()) * globe;
        let lids = if x.is_finite() && way.z > -0.4 {
            lids
        } else {
            9.0
        };
        let p = self.head.local(at);
        let long = self.page.head[3];
        let lips = if p.z > self.face.corner() - 0.12 {
            self.face.from_line(p) * long
        } else {
            0.2
        };
        let nose = (at - self.head.at(0.0, 0.0, self.tip)).length();
        let head = 0.0150 + (-0.02 - p.z).max(0.0) * long * 0.11;
        let leg = 0.0236 + (at.y - 0.52).max(0.0) * 0.10;
        let trunk = 0.0442f32;
        trunk
            .min(leg)
            .min(head)
            .min(0.0044 + lids * 0.40)
            .min(0.0080 + lips * 0.38)
            .min(0.0085 + (nose - 0.05).max(0.0) * 0.25)
    }

    /// The place of a line of the net nearest to `at`.
    pub fn onto(&self, line: On, at: Vec3) -> Vec3 {
        match line {
            On::Upper | On::Lower => {
                let x = Face::along(self.face.from_eye(at));
                self.face.to_eye(Face::lid(x, line == On::Upper) * LID)
            }
            On::Lips => self.face.onto_lips(at, false, &|at| self.distance(at)),
            _ => at,
        }
    }

    /// Lays the lines into a net: chains of its edges near each curve, whose
    /// points are moved onto it.
    pub fn draw(&self, net: &mut Net) {
        let corners = [-1.0, 1.0].map(|x| self.face.to_eye(Face::lid(x, true) * LID));
        let globe = self.face.globe();
        for (upper, on) in [(true, On::Upper), (false, On::Lower)] {
            let way = |at: Vec3| -> f32 {
                let seen = self.face.from_eye(at);
                let [_, y, high] = Face::slit(seen);
                if (seen.length() - LID).abs() > 0.3 || (y > 0.0) != upper && y.abs() > 0.05 {
                    return 9.0;
                }
                (y.abs() - high).abs() * 1.5 * globe
            };
            self.chain(net, corners, on, &way);
        }
        let from = {
            let p = Vec3::new(
                self.page.skull_at(self.face.corner())[4],
                0.0,
                self.face.corner(),
            );
            let at = self.head.at(p.x, mouth_at(&self.page, p.z), p.z);
            self.face.onto_lips(at, true, &|at| self.distance(at))
        };
        let to = {
            let mut at = self.head.at(0.0, mouth_at(&self.page, self.tip), self.tip);
            at.x = 0.0;
            self.face.onto_lips(at, false, &|at| self.distance(at))
        };
        println!("lips from {from} to {to}");
        let long = self.page.head[3];
        self.chain(net, [from, to], On::Lips, &|at| {
            let p = self.head.local(at);
            if p.z < self.face.corner() - 0.01 {
                9.0
            } else {
                self.face.from_line(p) * long
            }
        });
    }

    /// One chain, from the point nearest one end to that nearest the other,
    /// along edges that `far` says lie by the curve.
    fn chain(&self, net: &mut Net, ends: [Vec3; 2], on: On, far: &dyn Fn(Vec3) -> f32) {
        let nearest = |net: &Net, to: Vec3| {
            (0..net.points.len())
                .filter(|&k| (net.points[k].x == 0.0) == (to.x == 0.0))
                .min_by(|&a, &b| {
                    let off = |k: usize| net.points[k].distance_squared(to);
                    off(a).total_cmp(&off(b))
                })
                .unwrap()
        };
        let [from, to] = ends.map(|end| nearest(net, end));
        for (k, at) in [(from, ends[0]), (to, ends[1])] {
            net.points[k] = at;
            net.on[k] = On::End;
        }
        let around = net.around();
        let mut best = vec![f32::MAX; net.points.len()];
        let mut before = vec![usize::MAX; net.points.len()];
        let mut open = BinaryHeap::new();
        best[from] = 0.0;
        open.push(Reverse((0u32, from)));
        while let Some(Reverse((_, k))) = open.pop() {
            for &next in &around[k] {
                if next != to && (net.on[next] != On::Skin || net.points[next].x == 0.0) {
                    continue;
                }
                let long = net.points[k].distance(net.points[next]);
                let off = if next == to {
                    0.0
                } else {
                    far(net.points[next])
                };
                let all = best[k] + long * (1.0 + 30.0 * (off / long.max(1e-5)).powi(2));
                if all < best[next] {
                    best[next] = all;
                    before[next] = k;
                    open.push(Reverse(((all * 1e6).min(4e9) as u32, next)));
                }
            }
        }
        let mut k = to;
        while k != from {
            let next = before[k];
            net.lines.insert(edge(k as u32, next as u32));
            if next != from {
                net.on[next] = on;
                net.points[next] = self.onto(on, net.points[next]);
            }
            k = next;
        }
    }

    /// Cuts the net open along its lines and lines the openings: the points come
    /// out in the order [`Openings`] says, with how deep each lies.
    pub fn cut(&self, net: &Net) -> (Vec<Vec3>, Vec<f32>, Vec<[u32; 3]>, Openings) {
        // What lies between the lids goes.
        let line = |a: u32, b: u32| net.lines.contains(&edge(a, b));
        let beside = net.beside();
        let middle = self.face.to_eye(Vec3::Z * LID);
        let centre = |t: usize| {
            net.triangles[t]
                .map(|k| net.points[k as usize])
                .iter()
                .sum::<Vec3>()
                / 3.0
        };
        let first = (0..net.triangles.len())
            .min_by(|&a, &b| {
                let off = |t: usize| centre(t).distance_squared(middle);
                off(a).total_cmp(&off(b))
            })
            .unwrap();
        let mut gone = HashSet::from([first]);
        let mut open = vec![first];
        while let Some(t) = open.pop() {
            let f = net.triangles[t];
            for i in 0..3 {
                let (a, b) = (f[i], f[(i + 1) % 3]);
                if !line(a, b) {
                    for &next in &beside[&edge(a, b)] {
                        if gone.insert(next as usize) {
                            open.push(next as usize);
                        }
                    }
                }
            }
        }
        println!("between the lids: {} triangles", gone.len());
        assert!(gone.len() < 400);
        let mut skin: Vec<[u32; 3]> = (0..net.triangles.len())
            .filter(|t| !gone.contains(t))
            .map(|t| net.triangles[t])
            .collect();

        // Once round the slit, the way the skin's own edges run.
        let lid = |k: u32| matches!(net.on[k as usize], On::Upper | On::Lower | On::End);
        let mut next: HashMap<u32, u32> = HashMap::new();
        for f in &skin {
            for i in 0..3 {
                let (a, b) = (f[i], f[(i + 1) % 3]);
                if line(a, b) && lid(a) && lid(b) {
                    next.insert(a, b);
                }
            }
        }
        let start = *next
            .keys()
            .filter(|&&k| net.on[k as usize] == On::End)
            .min()
            .unwrap();
        let mut round = vec![start];
        while next[round.last().unwrap()] != start {
            round.push(next[round.last().unwrap()]);
        }
        assert_eq!(round.len(), next.len());

        // From the lips' corner to the midline.
        let mut along: HashMap<u32, Vec<u32>> = HashMap::new();
        for &(a, b) in &net.lines {
            if !(lid(a) && lid(b)) {
                along.entry(a).or_default().push(b);
                along.entry(b).or_default().push(a);
            }
        }
        let end = *along
            .keys()
            .find(|&&k| along[&k].len() == 1 && net.points[k as usize].x != 0.0)
            .unwrap();
        let mut lips = vec![end];
        loop {
            let last = *lips.last().unwrap();
            let Some(&next) = along[&last].iter().find(|k| !lips.contains(k)) else {
                break;
            };
            lips.push(next);
        }
        assert_eq!(net.points[*lips.last().unwrap() as usize].x, 0.0);

        // The points anew: the open skin, then the openings.
        let mut to = vec![u32::MAX; net.points.len()];
        let (mut points, mut level) = (Vec::new(), Vec::new());
        let on_line: HashSet<u32> = round.iter().chain(&lips).copied().collect();
        for &k in skin.iter().flatten() {
            if to[k as usize] == u32::MAX && !on_line.contains(&k) {
                to[k as usize] = points.len() as u32;
                points.push(net.points[k as usize]);
                level.push(0.0);
            }
        }
        let openings = Openings {
            first: points.len(),
            round: round.len(),
            line: lips.len(),
        };
        let mut lids: Vec<Vec3> = round
            .iter()
            .map(|&k| self.face.from_eye(net.points[k as usize]).normalize())
            .collect();
        for (i, &k) in round.iter().enumerate() {
            to[k as usize] = (openings.first + i) as u32;
        }
        points.extend(lids.iter().map(|&way| self.face.to_eye(way * LID)));
        level.extend(vec![0.0; lids.len()]);
        let count = lids.len();
        // Out of the slit, square to its edge.
        let out: Vec<Vec3> = (0..count)
            .map(|i| {
                let run = lids[(i + 1) % count] - lids[(i + count - 1) % count];
                let out = run.cross(lids[i]).normalize();
                let from = Face::lid(0.0, true) + Face::lid(0.0, false);
                if out.dot(lids[i] - from * 0.5) < 0.0 {
                    -out
                } else {
                    out
                }
            })
            .collect();
        for ([turn, far], deep) in LID_INSIDE {
            points.extend((0..count).map(|i| {
                self.face
                    .to_eye((lids[i] * turn.cos() + out[i] * turn.sin()) * far)
            }));
            level.extend(vec![deep; count]);
        }
        lids.clear();
        let line: Vec<Vec3> = lips.iter().map(|&k| net.points[k as usize]).collect();
        points.extend(&line);
        points.extend(&line[1..]);
        level.extend(vec![0.0; 2 * line.len() - 1]);
        points.extend(self.face.mouth(&line));
        level.extend((0..2 * line.len() + 1).flat_map(|_| LIP_INSIDE));
        assert_eq!(points.len(), openings.first + openings.count());

        // The skin's triangles: at the lips each goes to its own.
        let place: HashMap<u32, usize> = lips.iter().enumerate().map(|(i, &k)| (k, i)).collect();
        for f in &mut skin {
            let middle = f.map(|k| net.points[k as usize]).iter().sum::<Vec3>() / 3.0;
            let own = self.head.local(middle);
            let upper = own.y > mouth_at(&self.page, own.z);
            *f = f.map(|k| match place.get(&k) {
                Some(&i) => openings.lip(i, upper) as u32,
                None => to[k as usize],
            });
        }
        // The rows within, seen from the other side of each edge.
        for row in 0..LID_ROWS - 1 {
            let at = |row: usize, i: usize| (openings.first + row * count + i % count) as u32;
            for i in 0..count {
                let (a, b) = (at(row, i), at(row, i + 1));
                let (c, d) = (at(row + 1, i), at(row + 1, i + 1));
                skin.extend([[b, a, c], [b, c, d]]);
            }
        }
        let many = lips.len();
        for upper in [true, false] {
            // How the skin of this lip walks along the line.
            let edges: HashSet<(u32, u32)> = skin
                .iter()
                .flat_map(|f| (0..3).map(|i| (f[i], f[(i + 1) % 3])))
                .collect();
            let ahead =
                edges.contains(&(openings.lip(1, upper) as u32, openings.lip(2, upper) as u32));
            let at = |i: usize, deep: usize| -> u32 {
                let row = match (i, upper) {
                    (0, _) => 2 * many,
                    (i, true) => i - 1,
                    (i, false) => many + i - 1,
                };
                if deep == 0 {
                    openings.lip(i.saturating_sub(1), upper) as u32
                } else {
                    (openings.mouth() + row * DEEP + deep - 1) as u32
                }
            };
            for i in 0..many {
                for deep in 0..DEEP {
                    let (a, b) = (at(i, deep), at(i + 1, deep));
                    let (c, d) = (at(i, deep + 1), at(i + 1, deep + 1));
                    for t in [[b, a, c], [b, c, d]] {
                        if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
                            skin.push(if ahead { t } else { [t[0], t[2], t[1]] });
                        }
                    }
                }
            }
        }
        (points, level, skin, openings)
    }

    /// How much of the way over the globe each lid carries a place: as much as
    /// makes both meet along one line when they are shut.
    pub fn lids(&self, at: Vec3) -> [f32; 2] {
        let seen = self.face.from_eye(at);
        if seen.length() > 1.9 || seen.z < -0.3 {
            return [0.0; 2];
        }
        let way = seen.normalize();
        // Seen along the line the lids turn about, by the angle round it.
        let x = way.x;
        let round = |way: Vec3| way.y.atan2(way.z);
        let edge = |upper: bool| {
            let (mut low, mut high) = (-1.0f32, 1.0f32);
            for _ in 0..30 {
                let half = (low + high) * 0.5;
                if Face::lid(half, upper).x < x {
                    low = half;
                } else {
                    high = half;
                }
            }
            round(Face::lid(low, upper))
        };
        let (up, down) = (edge(true), edge(false));
        let open = (up - down).max(0.0);
        let meets = down + open * MEET;
        let own = round(way);
        let upper = own > meets;
        let (turn, most, beyond, over) = if upper {
            (
                up - meets + LAP * ease(open / 0.3),
                SWING[0],
                own - up,
                YIELDS[0],
            )
        } else {
            (meets - down, SWING[1], down - own, YIELDS[1])
        };
        // Skin that is held in part goes straight and not round.
        let share = turn.sin() / (turn.sin() + (most - turn).max(0.0).sin());
        // Before the corners a lid holds nothing.
        let ends = 1.0 - ease((Face::along(way).abs() - 1.0) / 0.12);
        let share = share.clamp(0.0, 1.0) * (1.0 - ease(beyond / over)) * ends;
        if upper { [share, 0.0] } else { [0.0, share] }
    }

    /// Whether a point is the jaw's (one), the skull's (nought), or between.
    pub fn jaw(&self, at: Vec3) -> Option<f32> {
        let p = self.head.local(at);
        let line = mouth_at(&self.page, p.z.max(0.20));
        if p.z < 0.08 || p.y > line + 0.06 {
            return Some(0.0);
        }
        if p.z > self.face.corner() + 0.07 {
            return Some(f32::from(u8::from(p.y < line)));
        }
        (p.z > 0.27 && p.y < line - 0.11).then_some(1.0)
    }

    /// The same of a place on a lip: at the corner they part softly.
    pub fn lip(&self, at: Vec3, upper: bool) -> f32 {
        let from = (self.head.local(at).z - self.face.corner()) / 0.07;
        let parted = ease(0.5 + from * 0.5) - 0.5;
        if upper { 0.5 - parted } else { 0.5 + parted }
    }
}
