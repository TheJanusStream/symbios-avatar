//! The second, coarser list of triangles a net gets: what the layers of
//! standing hair are drawn from.
//!
//! Edges are drawn together onto one of their own ends, so the list names only
//! corners the net has, and place on the sheet, hold, normal and hair come from
//! the same tables. How far a point that went lies from the coarse net is
//! asked **at its own place on the sheet**: that is one number for a flattened
//! curve and for paint that slides along the skin, and it is asked on many
//! animals at once, or what is flat on one would be a corner on another.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use glam::{Vec2, Vec3};
use symbios_avatar::rig::skin::Influence;

/// A net to make coarser.
pub struct Fine {
    /// Where its points lie on each animal that is asked, and how much what is
    /// off there counts.
    pub forms: Vec<(Vec<Vec3>, f32)>,
    /// What holds each point.
    pub holds: Vec<[Influence; 4]>,
    /// How far the coarse net may lie from each point.
    pub leave: Vec<f32>,
    /// Points that stay, and all triangles between them.
    pub stay: Vec<bool>,
    /// The corners: each its point, and its place on the sheet in texels.
    pub corners: Vec<(usize, Vec2)>,
    pub triangles: Vec<[u32; 3]>,
}

/// How far paint is carried past a chart's edge that a coarse one may reach
/// into, in texels: a little less than the engine's painter carries it.
const BLEED: f32 = 1.8;

/// What a whole hold more or less is worth, in withers' heights: how far apart
/// two bones move what they hold in a running leg.
const HELD: f32 = 0.06;

/// The coarse list, and what came of it at its worst.
pub struct Coarse {
    pub triangles: Vec<[u32; 3]>,
    /// The largest share of what was left to a point that was taken.
    pub worst: f32,
}

struct Pull {
    cost: f32,
    from: usize,
    to: usize,
    age: [u32; 2],
}
impl PartialEq for Pull {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Pull {}
impl PartialOrd for Pull {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Pull {
    fn cmp(&self, o: &Self) -> Ordering {
        // By their names where they cost the same, so that a cut is the same
        // each time.
        let names = (o.from, o.to).cmp(&(self.from, self.to));
        o.cost.total_cmp(&self.cost).then(names)
    }
}

struct Work<'a> {
    fine: &'a Fine,
    triangles: Vec<[u32; 3]>,
    alive: Vec<bool>,
    /// The triangles at each point.
    of: Vec<Vec<u32>>,
    /// The corners that went and lie on each triangle.
    on: Vec<Vec<u32>>,
    /// Whether a corner lies on its chart's edge.
    rim: Vec<bool>,
}

/// What a pull would leave: each triangle that changes with its new corners,
/// and where every corner that went lies then.
struct After {
    cost: f32,
    changed: Vec<(u32, [u32; 3])>,
    gone: Vec<u32>,
    lies: Vec<(u32, u32)>,
}

impl Work<'_> {
    fn point(&self, corner: u32) -> usize {
        self.fine.corners[corner as usize].0
    }
    fn uv(&self, corner: u32) -> Vec2 {
        self.fine.corners[corner as usize].1
    }
    fn round(&self, point: usize) -> Vec<usize> {
        let mut round: Vec<usize> = self.of[point]
            .iter()
            .flat_map(|&t| self.triangles[t as usize])
            .map(|corner| self.point(corner))
            .filter(|&other| other != point)
            .collect();
        round.sort_unstable();
        round.dedup();
        round
    }
    /// Whether a point lies on an edge of the net itself: on the midline of a
    /// half, or on the rim of a socket.
    fn open(&self, point: usize) -> bool {
        self.round(point).len() != self.of[point].len()
    }

    fn pulled(&self, from: usize, to: usize) -> Option<After> {
        let fine = self.fine;
        if fine.stay[from] {
            return None;
        }
        let (gone, kept): (Vec<u32>, Vec<u32>) = self.of[from].iter().partition(|&&t| {
            let t = self.triangles[t as usize];
            t.iter().any(|&corner| self.point(corner) == to)
        });
        // The net must stay one skin.
        let (a, b) = (self.round(from), self.round(to));
        let shared = a.iter().filter(|n| b.binary_search(n).is_ok()).count();
        if shared != gone.len() || kept.is_empty() {
            return None;
        }
        // An edge of the net is drawn together along itself alone.
        if self.open(from) && (gone.len() != 1 || !self.open(to)) {
            return None;
        }
        // Each corner of the point becomes the one its new place has on the
        // same chart. Where a chart's edge runs through the point that asks for
        // a pull along that edge, or one of its two corners finds none.
        let mut becomes: Vec<(u32, u32)> = Vec::new();
        for &t in &gone {
            let own = self.triangles[t as usize];
            let at = |point: usize| own.into_iter().find(|&corner| self.point(corner) == point);
            let pair = (at(from)?, at(to)?);
            match becomes.iter().find(|&&(old, _)| old == pair.0) {
                Some(&(_, new)) if new != pair.1 => return None,
                Some(_) => {}
                None => becomes.push(pair),
            }
        }
        let mut changed = Vec::with_capacity(kept.len());
        for &t in &kept {
            let mut new = self.triangles[t as usize];
            for corner in &mut new {
                if self.point(*corner) == from {
                    *corner = becomes.iter().find(|&&(old, _)| old == *corner)?.1;
                }
            }
            changed.push((t, new));
        }

        // No triangle turns over, on the sheet or on any animal, or gets thin.
        let mut thin = 0.0f32;
        for &(t, new) in &changed {
            let old = self.triangles[t as usize];
            let flat = |t: [u32; 3]| {
                let [a, b, c] = t.map(|corner| self.uv(corner));
                (b - a).perp_dot(c - a)
            };
            if flat(old) * flat(new) <= 0.0 {
                return None;
            }
            for (k, (form, _)) in fine.forms.iter().enumerate() {
                let sides = |t: [u32; 3]| {
                    let [a, b, c] = t.map(|corner| form[self.point(corner)]);
                    let long = [b - a, c - b, a - c].map(Vec3::length_squared);
                    ((b - a).cross(c - a), long.into_iter().fold(0.0, f32::max))
                };
                let ((was, _), (is, long)) = (sides(old), sides(new));
                if is.dot(was) < 0.4 * is.length() * was.length() {
                    return None;
                }
                if k == 0 {
                    let share = is.length() / long.max(1e-12);
                    if share < 0.12 {
                        return None;
                    }
                    thin = thin.max((0.5 - share).max(0.0));
                }
            }
        }

        // Where everything that went lies now, and how far off.
        let mut worst = 0.0f32;
        let mut lies = Vec::new();
        let went = self.of[from]
            .iter()
            .flat_map(|&t| self.on[t as usize].iter().copied())
            .chain(becomes.iter().map(|pair| pair.0));
        let mut edges: HashMap<(u32, u32), usize> = HashMap::new();
        for &(_, new) in &changed {
            for i in 0..3 {
                let (a, b) = (new[i], new[(i + 1) % 3]);
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        for corner in went {
            let at = self.uv(corner);
            let mut best = (f32::INFINITY, 0, [0.0; 3], [0; 3]);
            for &(t, new) in &changed {
                let (shares, off) = nearest(new.map(|corner| self.uv(corner)), at);
                if off < best.0 {
                    best = (off, t, shares, new);
                }
            }
            let (off, t, shares, new) = best;
            // Another chart's: it was no neighbour on the sheet.
            if off > 4.0 * BLEED {
                return None;
            }
            if self.rim[corner as usize] {
                let edge = edges
                    .iter()
                    .filter(|&(&(a, b), &count)| {
                        count == 1 && self.rim[a as usize] && self.rim[b as usize]
                    })
                    .map(|(&(a, b), _)| {
                        let (a, b) = (self.uv(a), self.uv(b));
                        let share = (at - a).dot(b - a) / (b - a).length_squared().max(1e-9);
                        a.lerp(b, share.clamp(0.0, 1.0)).distance(at)
                    })
                    .fold(f32::INFINITY, f32::min);
                if edge > BLEED {
                    return None;
                }
            }
            let point = self.point(corner);
            let points = new.map(|corner| self.point(corner));
            let mut far = 0.0f32;
            for (form, counts) in &fine.forms {
                let there: Vec3 = (0..3).map(|k| form[points[k]] * shares[k]).sum();
                far = far.max(there.distance(form[point]) * counts);
            }
            far += HELD * apart(points.map(|k| &fine.holds[k]), shares, &fine.holds[point]);
            worst = worst.max(far / fine.leave[point]);
            lies.push((corner, t));
        }
        Some(After {
            // An even net bends better and has fewer corners to a triangle.
            cost: worst + 0.25 * thin + 0.01 * self.of[to].len() as f32,
            changed,
            gone,
            lies,
        })
    }
}

/// The place of a triangle nearest to `at`: in shares of its corners, and how
/// far off.
fn nearest(t: [Vec2; 3], at: Vec2) -> ([f32; 3], f32) {
    let [a, b, c] = t;
    let whole = (b - a).perp_dot(c - a);
    let (u, v) = (
        (at - a).perp_dot(c - a) / whole,
        (b - a).perp_dot(at - a) / whole,
    );
    if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
        return ([1.0 - u - v, u, v], 0.0);
    }
    let mut best = ([1.0, 0.0, 0.0], f32::INFINITY);
    for i in 0..3 {
        let (from, to) = (t[i], t[(i + 1) % 3]);
        let share = (at - from).dot(to - from) / (to - from).length_squared().max(1e-9);
        let share = share.clamp(0.0, 1.0);
        let off = from.lerp(to, share).distance(at);
        if off < best.1 {
            let mut shares = [0.0; 3];
            shares[i] = 1.0 - share;
            shares[(i + 1) % 3] = share;
            best = (shares, off);
        }
    }
    best
}

/// How much of a hold two differ by, nought to one.
fn apart(three: [&[Influence; 4]; 3], shares: [f32; 3], own: &[Influence; 4]) -> f32 {
    let mut sums: Vec<(u16, f32)> = own.iter().map(|hold| (hold.joint, -hold.weight)).collect();
    for (holds, share) in three.into_iter().zip(shares) {
        for hold in holds {
            match sums.iter_mut().find(|sum| sum.0 == hold.joint) {
                Some(sum) => sum.1 += hold.weight * share,
                None => sums.push((hold.joint, hold.weight * share)),
            }
        }
    }
    sums.iter().map(|sum| sum.1.abs()).sum::<f32>() * 0.5
}

/// Makes a net coarser until the next pull would cost more than `most`.
pub fn thin(fine: &Fine, most: f32) -> Coarse {
    let points = fine.leave.len();
    let mut of = vec![Vec::new(); points];
    let mut sides: HashMap<(u32, u32), usize> = HashMap::new();
    for (t, corners) in fine.triangles.iter().enumerate() {
        for i in 0..3 {
            of[fine.corners[corners[i] as usize].0].push(t as u32);
            let (a, b) = (corners[i], corners[(i + 1) % 3]);
            *sides.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    let mut rim = vec![false; fine.corners.len()];
    for ((a, b), _) in sides.into_iter().filter(|&(_, count)| count == 1) {
        rim[a as usize] = true;
        rim[b as usize] = true;
    }
    let mut work = Work {
        fine,
        triangles: fine.triangles.clone(),
        alive: vec![true; fine.triangles.len()],
        of,
        on: vec![Vec::new(); fine.triangles.len()],
        rim,
    };
    let mut age = vec![0u32; points];
    let mut heap = BinaryHeap::new();
    let ask = |work: &Work, heap: &mut BinaryHeap<Pull>, age: &[u32], from: usize| {
        for to in work.round(from) {
            if let Some(after) = work.pulled(from, to) {
                heap.push(Pull {
                    cost: after.cost,
                    from,
                    to,
                    age: [age[from], age[to]],
                });
            }
        }
    };
    for point in 0..points {
        ask(&work, &mut heap, &age, point);
    }
    let mut worst = 0.0f32;
    while let Some(pull) = heap.pop() {
        if pull.cost > most {
            break;
        }
        let Pull { from, to, .. } = pull;
        if pull.age != [age[from], age[to]] {
            continue;
        }
        let Some(after) = work.pulled(from, to) else {
            continue;
        };
        if after.cost > pull.cost + 1e-4 {
            heap.push(Pull {
                cost: after.cost,
                ..pull
            });
            continue;
        }
        worst = worst.max(after.cost);
        for &t in work.of[from].clone().iter() {
            work.on[t as usize].clear();
        }
        for t in after.gone {
            work.alive[t as usize] = false;
            for corner in work.triangles[t as usize] {
                let point = work.point(corner);
                work.of[point].retain(|&own| own != t);
            }
        }
        for (t, new) in after.changed {
            work.triangles[t as usize] = new;
            work.of[to].push(t);
        }
        work.of[from].clear();
        for (corner, t) in after.lies {
            work.on[t as usize].push(corner);
        }
        // Whatever touches a triangle that changed is asked anew.
        age[from] = u32::MAX;
        let near = work.round(to);
        for &point in near.iter().chain([&to]) {
            age[point] += 1;
        }
        let mut again: Vec<usize> = near.iter().flat_map(|&point| work.round(point)).collect();
        again.extend(&near);
        again.push(to);
        again.sort_unstable();
        again.dedup();
        for point in again {
            ask(&work, &mut heap, &age, point);
        }
    }
    let left: Vec<[u32; 3]> = work
        .triangles
        .iter()
        .zip(&work.alive)
        .filter(|&(_, &alive)| alive)
        .map(|(&t, _)| t)
        .collect();
    Coarse {
        triangles: in_turn(&left),
        worst,
    }
}

/// How many corners a graphics card is taken to remember.
const KEPT: usize = 16;

/// The triangles in an order in which each has as many corners as can be
/// among the last few used, which are not worked out again.
pub fn in_turn(triangles: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let mut of: HashMap<u32, Vec<usize>> = HashMap::new();
    for (t, corners) in triangles.iter().enumerate() {
        for &corner in corners {
            of.entry(corner).or_default().push(t);
        }
    }
    let mut left: HashMap<u32, usize> = of
        .iter()
        .map(|(&corner, own)| (corner, own.len()))
        .collect();
    let mut done = vec![false; triangles.len()];
    let mut kept: Vec<u32> = Vec::new();
    let mut out = Vec::with_capacity(triangles.len());
    let mut first = 0;
    while out.len() < triangles.len() {
        // Forsyth's weights: what was used lately, and what is nearly done.
        let worth = |corner: u32| {
            let lately = kept.iter().position(|&own| own == corner);
            let lately = lately.map_or(0.0, |at| {
                if at < 3 {
                    0.75
                } else {
                    (1.0 - (at - 3) as f32 / (KEPT - 3) as f32).powf(1.5)
                }
            });
            lately + 2.0 / (left[&corner] as f32).sqrt()
        };
        let near = kept
            .iter()
            .flat_map(|corner| &of[corner])
            .copied()
            .filter(|&t| !done[t])
            .map(|t| (triangles[t].map(worth).iter().sum::<f32>(), t))
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        let t = near.map_or_else(
            || {
                while done[first] {
                    first += 1;
                }
                first
            },
            |(_, t)| t,
        );
        done[t] = true;
        out.push(triangles[t]);
        for corner in triangles[t] {
            *left.get_mut(&corner).unwrap() -= 1;
            kept.retain(|&own| own != corner);
            kept.insert(0, corner);
        }
        kept.truncate(KEPT);
    }
    out
}

/// How many corners are worked out for each triangle by a card that remembers
/// the last [`KEPT`], first in first out.
pub fn misses(triangles: &[[u32; 3]]) -> f32 {
    let mut kept = std::collections::VecDeque::new();
    let mut count = 0;
    for &corner in triangles.iter().flatten() {
        if !kept.contains(&corner) {
            count += 1;
            kept.push_back(corner);
            if kept.len() > KEPT {
                kept.pop_front();
            }
        }
    }
    count as f32 / triangles.len() as f32
}
