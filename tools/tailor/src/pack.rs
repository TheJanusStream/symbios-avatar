//! A sewn garment as few bytes: what [`crate::file`] squeezes is chosen so
//! that the neighbours, on the mesh and on the sheet, foretell most of it.
//! `src/human/wardrobe.rs` of the engine is the other end.

use std::collections::{HashMap, VecDeque};

use glam::{IVec2, IVec3, Vec2, Vec3};

use crate::bake::Texel;
use crate::bind::HELD;
use crate::file::{Number, Odds, Out, Squeeze, tree};

/// One point of the cloth.
#[derive(Clone, Debug, Default)]
pub struct Point {
    pub at: Vec3,
    /// Which anchors of the skin hold it, and their shares.
    pub hold: Vec<(u16, f32)>,
    pub along: Option<f32>,
    pub gap: f32,
}

/// One chart: its corners as points and places on the sheet, for a right side
/// painted apart the places of that too, and its triangles.
#[derive(Clone, Debug, Default)]
pub struct Chart {
    /// Whether the right side has it as well.
    pub paired: bool,
    pub corners: Vec<(u32, Vec2)>,
    pub right: Vec<Vec2>,
    pub triangles: Vec<[u32; 3]>,
}

/// A garment as it was sewn, nothing rounded yet.
#[derive(Default)]
pub struct Sewn {
    pub name: String,
    /// How its length works, whether it is a shoe, hangs free, lies turned.
    pub marks: [u8; 4],
    pub measure: f32,
    pub density: f32,
    pub size: [usize; 2],
    pub points: Vec<Point>,
    pub charts: Vec<Chart>,
    pub covers: Vec<bool>,
    pub texels: Vec<Option<Texel>>,
}

/// A garment between sewing and packing, as a row of numbers.
struct Row(Vec<f32>, usize);

impl Row {
    fn put(&mut self, x: f32) {
        self.0.push(x);
    }
    fn next(&mut self) -> f32 {
        self.1 += 1;
        self.0[self.1 - 1]
    }
    fn count(&mut self) -> usize {
        self.next() as usize
    }
}

impl Sewn {
    pub fn save(&self, path: &str) {
        let mut r = Row(Vec::new(), 0);
        self.marks.iter().for_each(|m| r.put(f32::from(*m)));
        [
            self.measure,
            self.density,
            self.size[0] as f32,
            self.size[1] as f32,
        ]
        .iter()
        .for_each(|x| r.put(*x));
        r.put(self.points.len() as f32);
        for p in &self.points {
            p.at.to_array().iter().for_each(|x| r.put(*x));
            r.put(p.hold.len() as f32);
            p.hold
                .iter()
                .for_each(|(to, share)| [f32::from(*to), *share].iter().for_each(|x| r.put(*x)));
            r.put(p.along.unwrap_or(-9.0));
            r.put(p.gap);
        }
        r.put(self.charts.len() as f32);
        for c in &self.charts {
            [
                f32::from(u8::from(c.paired)),
                c.corners.len() as f32,
                c.right.len() as f32,
                c.triangles.len() as f32,
            ]
            .iter()
            .for_each(|x| r.put(*x));
            c.corners
                .iter()
                .for_each(|(k, at)| [*k as f32, at.x, at.y].iter().for_each(|x| r.put(*x)));
            c.right
                .iter()
                .for_each(|at| [at.x, at.y].iter().for_each(|x| r.put(*x)));
            c.triangles.iter().flatten().for_each(|k| r.put(*k as f32));
        }
        r.put(self.covers.len() as f32);
        self.covers
            .iter()
            .for_each(|c| r.put(f32::from(u8::from(*c))));
        for t in &self.texels {
            match t {
                None => r.put(-1.0),
                Some(t) => [f32::from(t.region), t.lean[0], t.lean[1], t.shade]
                    .iter()
                    .for_each(|x| r.put(*x)),
            }
        }
        let bytes: Vec<u8> = r.0.iter().flat_map(|x| x.to_le_bytes()).collect();
        std::fs::write(path, bytes).expect("the garment writes");
    }

    pub fn open(path: &str, name: &str) -> Self {
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut r = Row(
            bytes
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                .collect(),
            0,
        );
        let mut out = Self {
            name: name.to_owned(),
            marks: std::array::from_fn(|_| r.next() as u8),
            ..Self::default()
        };
        (out.measure, out.density) = (r.next(), r.next());
        out.size = [r.count(), r.count()];
        for _ in 0..r.count() {
            let at = Vec3::new(r.next(), r.next(), r.next());
            let hold = (0..r.count())
                .map(|_| (r.next() as u16, r.next()))
                .collect();
            let along = Some(r.next()).filter(|x| *x > -5.0);
            out.points.push(Point {
                at,
                hold,
                along,
                gap: r.next(),
            });
        }
        for _ in 0..r.count() {
            let paired = r.next() > 0.0;
            let [corners, right, triangles] = std::array::from_fn(|_| r.count());
            out.charts.push(Chart {
                paired,
                corners: (0..corners)
                    .map(|_| (r.next() as u32, Vec2::new(r.next(), r.next())))
                    .collect(),
                right: (0..right).map(|_| Vec2::new(r.next(), r.next())).collect(),
                triangles: (0..triangles)
                    .map(|_| std::array::from_fn(|_| r.next() as u32))
                    .collect(),
            });
        }
        out.covers = (0..r.count()).map(|_| r.next() > 0.0).collect();
        out.texels = (0..out.size[0] * out.size[1])
            .map(|_| {
                let region = r.next();
                (region >= 0.0).then(|| Texel {
                    region: region as u8,
                    lean: [r.next(), r.next()],
                    shade: r.next(),
                })
            })
            .collect();
        out
    }

    /// Writes it. `anchors` are where the skin points lie that hold cloth, on
    /// the body it was sewn on. `fine` is how coarse the sheet is rounded.
    pub fn pack(&self, anchors: &[Vec3], fine: f32, file: &mut Out) -> [usize; 2] {
        file.name(&self.name);
        self.marks.iter().for_each(|m| file.u8(*m));
        file.f32(self.measure);
        file.f32(self.density);
        file.u16(self.size[0] as u16);
        file.u16(self.size[1] as u16);
        let mesh = self.mesh(anchors);
        let sheet = self.sheet(fine);
        file.u32(mesh.len());
        file.u32(sheet.len());
        file.0.extend(&mesh);
        file.0.extend(&sheet);
        [mesh.len(), sheet.len()]
    }

    fn mesh(&self, anchors: &[Vec3]) -> Vec<u8> {
        let mut to = Squeeze::new();
        let mut covers = [Odds::default(); 8];
        let mut last = 0usize;
        for &c in &self.covers {
            to.bit(&mut covers[last], c);
            last = (last * 2 + usize::from(c)) & 7;
        }
        let mut order: Vec<&Chart> = self.charts.iter().collect();
        order.sort_by_key(|c| !c.paired);
        let mut out = Cloth {
            points: &self.points,
            anchors,
            odds: Kinds::default(),
            known: HashMap::new(),
            done: Vec::new(),
        };
        let mut count = Number::default();
        count.put(&mut to, order.len() as i32);
        for chart in order {
            count.put(&mut to, i32::from(chart.paired));
            count.put(&mut to, i32::from(!chart.right.is_empty()));
            count.put(&mut to, chart.triangles.len() as i32);
            out.chart(&mut to, chart);
        }
        // What the reader checks that it read all of it by.
        count.put(&mut to, 1905);
        to.end()
    }
}

/// How fine the places on the sheet are: steps a texel.
const STEPS: f32 = 4.0;
/// How fine the offsets are: steps a metre.
const LENGTH: f32 = 4000.0;
/// How fine the shares are.
const SHARES: f32 = 256.0;

/// The odds of everything a mesh is made of.
struct Kinds {
    /// What lies across an edge: nothing, a new corner, one there is.
    across: [[Odds; 4]; 3],
    old: Number,
    place: [Number; 2],
    right: [Number; 2],
    which: [Odds; 4],
    seen: Number,
    offset: [Number; 3],
    gap: Number,
    off: [Odds; 3],
    along: Number,
    count: [Odds; 16],
    kept: [Odds; 5],
    anchor: Vec<Odds>,
    share: [Number; 2],
}

impl Default for Kinds {
    fn default() -> Self {
        Self {
            across: Default::default(),
            old: Number::default(),
            place: Default::default(),
            right: Default::default(),
            which: Default::default(),
            seen: Number::default(),
            offset: Default::default(),
            gap: Number::default(),
            off: Default::default(),
            along: Number::default(),
            count: Default::default(),
            kept: Default::default(),
            anchor: vec![Odds::default(); 1024],
            share: Default::default(),
        }
    }
}

/// A point as the reader has it, in whole steps.
#[derive(Clone, Default)]
struct Done {
    offset: IVec3,
    hold: Vec<(u16, i32)>,
    along: Option<i32>,
    gap: i32,
}

struct Cloth<'a> {
    points: &'a [Point],
    anchors: &'a [Vec3],
    odds: Kinds,
    /// The points written so far, and which of them each is.
    known: HashMap<u32, usize>,
    done: Vec<Done>,
}

impl Cloth<'_> {
    /// Its triangles in the order one finds them walking from edge to edge.
    fn chart(&mut self, to: &mut Squeeze, chart: &Chart) {
        let mut across: HashMap<(u32, u32), usize> = HashMap::new();
        for (t, own) in chart.triangles.iter().enumerate() {
            for k in 0..3 {
                across.insert((own[k], own[(k + 1) % 3]), t);
            }
        }
        let place = |k: u32| (chart.corners[k as usize].1 * STEPS).round().as_ivec2();
        let twin = |k: u32| (chart.right[k as usize] * STEPS).round().as_ivec2();
        let mut there: HashMap<u32, usize> = HashMap::new();
        let mut list: Vec<u32> = Vec::new();
        let mut drawn = vec![false; chart.triangles.len()];
        let mut edges: VecDeque<[u32; 3]> = VecDeque::new();
        let mut left = chart.triangles.len();
        while left > 0 {
            let (kind, own) = if let Some([a, b, c]) = edges.pop_front() {
                // The far side of the edge from a to b, c being on this one.
                let next = across.get(&(b, a)).copied().filter(|&t| !drawn[t]);
                let Some(t) = next else {
                    tree(to, &mut self.odds.across[0], 2, 0);
                    continue;
                };
                drawn[t] = true;
                let far = *chart.triangles[t]
                    .iter()
                    .find(|k| **k != a && **k != b)
                    .unwrap();
                let new = !there.contains_key(&far);
                tree(to, &mut self.odds.across[0], 2, if new { 1 } else { 2 });
                if new {
                    let guess = place(a) + place(b) - place(c);
                    let near = [a, b, c].map(|k| self.known[&chart.corners[k as usize].0]);
                    self.corner(to, chart, far, guess, &near);
                    if !chart.right.is_empty() {
                        let off = twin(far) - (twin(a) + twin(b) - twin(c));
                        (0..2).for_each(|k| self.odds.right[k].put(to, off[k]));
                    }
                    there.insert(far, list.len());
                    list.push(far);
                } else {
                    self.odds.old.put(to, (list.len() - 1 - there[&far]) as i32);
                }
                (0, [b, a, far])
            } else {
                let t = drawn.iter().position(|d| !d).unwrap();
                drawn[t] = true;
                let own = chart.triangles[t];
                for k in own {
                    let new = !there.contains_key(&k);
                    to.bit(&mut self.odds.across[1][1], new);
                    if new {
                        let before = list.last().map_or(IVec2::ZERO, |&k| place(k));
                        let near: Vec<usize> = match list.last() {
                            Some(&l) => vec![self.known[&chart.corners[l as usize].0]],
                            None => self.done.len().checked_sub(1).into_iter().collect(),
                        };
                        self.corner(to, chart, k, before, &near);
                        if !chart.right.is_empty() {
                            let off = twin(k) - list.last().map_or(IVec2::ZERO, |&k| twin(k));
                            (0..2).for_each(|k| self.odds.right[k].put(to, off[k]));
                        }
                        there.insert(k, list.len());
                        list.push(k);
                    } else {
                        self.odds.old.put(to, (list.len() - 1 - there[&k]) as i32);
                    }
                }
                (1, own)
            };
            left -= 1;
            // The edge it was come over by is done.
            for k in usize::from(kind == 0)..3 {
                edges.push_back([own[k], own[(k + 1) % 3], own[(k + 2) % 3]]);
            }
        }
    }

    /// A corner not seen before: its place, and its point if that is new too.
    fn corner(&mut self, to: &mut Squeeze, chart: &Chart, k: u32, guess: IVec2, near: &[usize]) {
        let (point, at) = chart.corners[k as usize];
        let off = (at * STEPS).round().as_ivec2() - guess;
        (0..2).for_each(|k| self.odds.place[k].put(to, off[k]));
        if let Some(&seen) = self.known.get(&point) {
            tree(to, &mut self.odds.which, 2, 2);
            self.odds.seen.put(to, (self.done.len() - 1 - seen) as i32);
            return;
        }
        let own = &self.points[point as usize];
        tree(to, &mut self.odds.which, 2, u32::from(own.at.x == 0.0));
        let done = self.point(to, own, near);
        self.known.insert(point, self.done.len());
        self.done.push(done);
    }

    fn point(&mut self, to: &mut Squeeze, own: &Point, near: &[usize]) -> Done {
        let around: Vec<Done> = near.iter().map(|&k| self.done[k].clone()).collect();
        // Two of them lie on the edge; the third is farther off.
        let close = &around[..around.len().min(2)];
        let mean = |of: &dyn Fn(&Done) -> i32| match close {
            [] => 0,
            [a] => of(a),
            [a, b, ..] => (of(a) + of(b)).div_euclid(2),
        };
        // Which anchors: those of the neighbours first, one odds each.
        let known = shared(&around);
        let mut hold = own.hold.clone();
        hold.sort_by_key(|(k, _)| *k);
        tree(to, &mut self.odds.count, 4, hold.len() as u32);
        let mut kept = Vec::with_capacity(HELD);
        for &(k, times) in &known {
            if kept.len() == hold.len() {
                break;
            }
            let has = hold.iter().any(|(own, _)| *own == k);
            to.bit(&mut self.odds.kept[times], has);
            if has {
                kept.push(k);
            }
        }
        let new: Vec<u16> = hold
            .iter()
            .map(|(k, _)| *k)
            .filter(|k| !kept.contains(k))
            .collect();
        for k in new {
            tree(to, &mut self.odds.anchor, 10, u32::from(k));
            kept.push(k);
        }
        let mut rest = SHARES as i32;
        let mut out = Vec::with_capacity(kept.len());
        for (i, &k) in kept.iter().enumerate() {
            let share = if i + 1 == kept.len() {
                rest
            } else {
                let share =
                    (hold.iter().find(|(own, _)| *own == k).unwrap().1 * SHARES).round() as i32;
                let guess = foretold(&around, k);
                self.odds.share[usize::from(guess.is_some())].put(to, share - guess.unwrap_or(0));
                share
            };
            rest -= share;
            out.push((k, share));
        }
        // From where these really hold it to where it hangs.
        let held: Vec3 = out
            .iter()
            .map(|&(k, share)| self.anchors[usize::from(k)] * (share as f32 / SHARES))
            .sum();
        let offset = ((own.at - held) * LENGTH).round().as_ivec3();
        for k in 0..3 {
            self.odds.offset[k].put(to, offset[k] - mean(&|d| d.offset[k]));
        }
        let gap = (own.gap * LENGTH).round().clamp(0.0, 255.0) as i32;
        self.odds.gap.put(to, gap - mean(&|d| d.gap));
        let along = own
            .along
            .map(|t| (t * 100.0).round().clamp(-120.0, 120.0) as i32);
        let before: Vec<i32> = close.iter().filter_map(|d| d.along).collect();
        to.bit(&mut self.odds.off[before.len().min(2)], along.is_some());
        if let Some(along) = along {
            let guess = if before.is_empty() {
                0
            } else {
                before.iter().sum::<i32>().div_euclid(before.len() as i32)
            };
            self.odds.along.put(to, along - guess);
        }
        Done {
            offset,
            hold: out,
            along,
            gap,
        }
    }
}

/// The anchors several points hang on, and how many of them each holds.
fn shared(around: &[Done]) -> Vec<(u16, usize)> {
    let mut all: Vec<(u16, usize)> = Vec::new();
    for &(k, _) in around.iter().flat_map(|d| &d.hold) {
        match all.iter_mut().find(|(own, _)| *own == k) {
            Some(own) => own.1 += 1,
            None => all.push((k, 1)),
        }
    }
    all.sort_by_key(|&(k, times)| (std::cmp::Reverse(times), k));
    all
}

/// What share an anchor has among the neighbours that hang on it.
fn foretold(around: &[Done], anchor: u16) -> Option<i32> {
    let own: Vec<i32> = around
        .iter()
        .flat_map(|d| &d.hold)
        .filter(|(k, _)| *k == anchor)
        .map(|(_, share)| *share)
        .collect();
    (!own.is_empty()).then(|| own.iter().sum::<i32>().div_euclid(own.len() as i32))
}

/// The way through a block of 8 by 8, slow waves first.
fn zigzag() -> [usize; 64] {
    let mut all: Vec<usize> = (0..64).collect();
    all.sort_by_key(|k| {
        let (x, y) = (k % 8, k / 8);
        (x + y, if (x + y) % 2 == 0 { x } else { y })
    });
    all.try_into().unwrap()
}

/// How wide the steps of a wave are, against the slowest.
fn coarse(k: usize) -> f32 {
    1.0 + 0.16 * (k % 8 + k / 8) as f32
}

/// The odds of one channel's blocks.
struct Waves {
    first: Number,
    last: [[Odds; 64]; 6],
    some: [[[Odds; 3]; 3]; 10],
    more: [[Odds; 14]; 10],
    huge: Number,
    sign: Odds,
}

impl Default for Waves {
    fn default() -> Self {
        Self {
            first: Number::default(),
            last: [[Odds::default(); 64]; 6],
            some: Default::default(),
            more: Default::default(),
            huge: Number::default(),
            sign: Odds::default(),
        }
    }
}

/// How busy the blocks round one are, in six grades.
fn busy(around: usize) -> usize {
    match around {
        0 => 0,
        1..=2 => 1,
        3..=6 => 2,
        7..=14 => 3,
        15..=30 => 4,
        _ => 5,
    }
}

/// Which waves share their odds.
fn zone(k: usize) -> usize {
    match k {
        1..=2 => 0,
        3..=5 => 1,
        6..=9 => 2,
        10..=14 => 3,
        15..=20 => 4,
        21..=27 => 5,
        28..=35 => 6,
        36..=44 => 7,
        45..=54 => 8,
        _ => 9,
    }
}

impl Sewn {
    fn sheet(&self, fine: f32) -> Vec<u8> {
        let [w, h] = self.size;
        let mut to = Squeeze::new();
        self.regions(&mut to);
        let plane = |of: &dyn Fn(&Texel) -> f32| -> Vec<f32> {
            let known: Vec<Option<f32>> = self.texels.iter().map(|t| t.as_ref().map(of)).collect();
            fill(&known, w, h)
        };
        let taken: Vec<bool> = self.texels.iter().map(Option::is_some).collect();
        let x = plane(&|t| t.lean[0] * 127.0);
        let y = plane(&|t| t.lean[1] * 127.0);
        // Light has no edges as fine as folds have: half as many texels do.
        let light = plane(&|t| t.shade * 127.0);
        let (hw, hh) = (w / 2, h / 2);
        let small: Vec<f32> = (0..hw * hh)
            .map(|i| {
                let at = i / hw * 2 * w + i % hw * 2;
                (light[at] + light[at + 1] + light[at + w] + light[at + w + 1]) * 0.25
            })
            .collect();
        let half: Vec<bool> = (0..hw * hh)
            .map(|i| {
                let at = i / hw * 2 * w + i % hw * 2;
                taken[at] || taken[at + 1] || taken[at + w] || taken[at + w + 1]
            })
            .collect();
        let mut counts = vec![0usize; w / 8 * (h / 8)];
        waves(&mut to, &x, &taken, [w, h], fine, &mut counts);
        waves(&mut to, &y, &taken, [w, h], fine, &mut counts);
        let mut counts = vec![0usize; hw / 8 * (hh / 8)];
        waves(&mut to, &small, &half, [hw, hh], fine * 1.3, &mut counts);
        Number::default().put(&mut to, 1905);
        to.end()
    }

    /// Which part each texel is: mostly what the one before it is.
    fn regions(&self, to: &mut Squeeze) {
        let [w, h] = self.size;
        let mut of = vec![0u8; w * h];
        let mut same = [Odds::default(); 32];
        let mut up = [Odds::default(); 32];
        let mut named = [[Odds::default(); 8]; 8];
        for at in 0..w * h {
            let (x, y) = (at % w, at / w);
            let west = if x > 0 {
                of[at - 1]
            } else if y > 0 {
                of[at - w]
            } else {
                0
            };
            let north = if y > 0 { of[at - w] } else { west };
            let corner = if x > 0 && y > 0 {
                of[at - w - 1]
            } else {
                north
            };
            let past = if x + 1 < w && y > 0 {
                of[at - w + 1]
            } else {
                north
            };
            let round = usize::from(north == west)
                + 2 * usize::from(corner == west)
                + 4 * usize::from(past == west)
                + 8 * usize::from(corner == north)
                + 16 * usize::from(past == north);
            let own = self.texels[at].as_ref().map_or(west, |t| t.region);
            of[at] = own;
            to.bit(&mut same[round], own != west);
            if own != west {
                if north != west {
                    to.bit(&mut up[round], own != north);
                }
                if north == west || own != north {
                    tree(to, &mut named[usize::from(west)], 3, u32::from(own));
                }
            }
        }
    }
}

/// Fills what nobody sees with what lies round it, so that no edge is there.
fn fill(known: &[Option<f32>], w: usize, h: usize) -> Vec<f32> {
    if w < 2 || h < 2 || known.iter().all(Option::is_some) {
        let (sum, n) = known
            .iter()
            .flatten()
            .fold((0.0, 0.0f32), |(s, n), x| (s + x, n + 1.0));
        return known
            .iter()
            .map(|x| x.unwrap_or(sum / n.max(1.0)))
            .collect();
    }
    let (hw, hh) = (w.div_ceil(2), h.div_ceil(2));
    let half: Vec<Option<f32>> = (0..hw * hh)
        .map(|i| {
            let (x, y) = (i % hw * 2, i / hw * 2);
            let own: Vec<f32> = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)]
                .iter()
                .filter(|(x, y)| *x < w && *y < h)
                .filter_map(|(x, y)| known[y * w + x])
                .collect();
            (!own.is_empty()).then(|| own.iter().sum::<f32>() / own.len() as f32)
        })
        .collect();
    let half = fill(&half, hw, hh);
    let mut out: Vec<f32> = (0..w * h)
        .map(|i| known[i].unwrap_or(half[i / w / 2 * hw + i % w / 2]))
        .collect();
    for _ in 0..4 {
        let old = out.clone();
        for i in (0..w * h).filter(|&i| known[i].is_none()) {
            let (x, y) = (i % w, i / w);
            let at = |x: usize, y: usize| old[y.min(h - 1) * w + x.min(w - 1)];
            out[i] = (at(x.saturating_sub(1), y)
                + at(x + 1, y)
                + at(x, y.saturating_sub(1))
                + at(x, y + 1))
                * 0.25;
        }
    }
    out
}

/// One channel in blocks of waves. `counts` is how many waves each block of
/// the channel before had, and becomes how many this has.
fn waves(
    to: &mut Squeeze,
    of: &[f32],
    taken: &[bool],
    [w, h]: [usize; 2],
    fine: f32,
    counts: &mut [usize],
) {
    let way = zigzag();
    let wave: [[f32; 8]; 8] = std::array::from_fn(|k| {
        std::array::from_fn(|x| {
            let size = if k == 0 { 0.125f32.sqrt() } else { 0.5 };
            size * (std::f32::consts::PI * k as f32 * (2 * x + 1) as f32 / 16.0).cos()
        })
    });
    let mut odds = Waves::default();
    let (bw, bh) = (w / 8, h / 8);
    let mut first = vec![0i32; bw * bh];
    let mut own = vec![0usize; bw * bh];
    for b in 0..bw * bh {
        let (bx, by) = (b % bw, b / bw);
        let guess = match (bx > 0, by > 0) {
            (true, true) => (first[b - 1] + first[b - bw]).div_euclid(2),
            (true, false) => first[b - 1],
            (false, true) => first[b - bw],
            _ => 0,
        };
        let at = |x: usize, y: usize| (by * 8 + y) * w + bx * 8 + x;
        let empty = (0..64).all(|k| !taken[at(k % 8, k / 8)]);
        let mut steps = [0i32; 64];
        if empty {
            steps[0] = guess;
        } else {
            for (k, step) in steps.iter_mut().enumerate() {
                let (u, v) = (k % 8, k / 8);
                let sum: f32 = (0..64)
                    .map(|i| of[at(i % 8, i / 8)] * wave[u][i % 8] * wave[v][i / 8])
                    .sum::<f32>()
                    / (fine * coarse(k));
                // What is hardly there is left out.
                let dead = if k == 0 { 0.5 } else { 0.36 };
                *step = (sum.abs() + dead).floor().copysign(sum) as i32;
            }
        }
        odds.first.put(to, steps[0] - guess);
        first[b] = steps[0];
        let round = [bx > 0, by > 0];
        let around = counts[b]
            + if round[0] { own[b - 1] } else { 0 }
            + if round[1] { own[b - bw] } else { 0 };
        let grade = busy(around);
        let last = (1..64).rev().find(|&k| steps[way[k]] != 0).unwrap_or(0);
        tree(to, &mut odds.last[grade], 6, last as u32);
        let (mut one, mut two, mut n) = (0, 0, 0);
        for k in 1..=last {
            let value = steps[way[k]];
            let z = zone(k);
            if k < last {
                to.bit(&mut odds.some[z][one + two][grade / 2], value != 0);
            }
            (two, one) = (one, usize::from(value != 0));
            if value == 0 {
                continue;
            }
            n += 1;
            let size = value.unsigned_abs() as usize - 1;
            for more in 0..size.min(14) {
                to.bit(&mut odds.more[z][more], true);
            }
            if size < 14 {
                to.bit(&mut odds.more[z][size], false);
            } else {
                odds.huge.put(to, size as i32 - 14);
            }
            to.bit(&mut odds.sign, value < 0);
        }
        own[b] = n;
    }
    counts.copy_from_slice(&own);
}
