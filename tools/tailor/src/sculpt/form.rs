//! A sculpt before it is triangles: a list of shapes, each a distance in
//! metres that is below nought inside, laid over and cut out of one another.

use std::sync::Arc;

use glam::Vec3;
use rayon::prelude::*;

use crate::mesh::{Mesh, Tree};

/// A distance to a surface, negative inside.
pub type Field = Arc<dyn Fn(Vec3) -> f32 + Send + Sync>;

pub fn field(of: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> Field {
    Arc::new(of)
}

/// What a layer does to those before it.
#[derive(Clone, Copy, PartialEq)]
enum Act {
    /// Laid on, its edge blended over so many metres.
    Add(f32),
    Cut(f32),
    /// A furrow along where the field is nought: how deep and how wide.
    Groove(f32, f32),
    Paint,
}

#[derive(Clone)]
struct Layer {
    field: Field,
    act: Act,
    region: usize,
    /// Whether the right side has it too, as the left's image.
    both: bool,
    /// Farther from here than this it does nothing.
    ball: (Vec3, f32),
}

/// A sculpt: its layers, the box it lies in, and how fine its triangles are.
#[derive(Clone)]
pub struct Form {
    layers: Vec<Layer>,
    low: Vec3,
    high: Vec3,
    pub cell: f32,
}

/// The colours that stand for the regions of a garment in a sculpt, chosen so
/// that a blend of two is never a third.
pub const CODES: [[f32; 4]; 6] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [-1.0, 0.0, 0.0, 0.0],
    [0.0, -1.0, 0.0, 0.0],
    [0.0, 0.0, -1.0, 0.0],
];

/// The lesser of two distances, rounded where they meet, and how much of it
/// is the first.
pub fn blend(a: f32, b: f32, k: f32) -> (f32, f32) {
    if k <= 0.0 {
        return if a < b { (a, 1.0) } else { (b, 0.0) };
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    (b + (a - b) * h - k * h * (1.0 - h), h)
}

/// The lesser of two distances, rounded where they meet.
pub fn join(a: f32, b: f32, k: f32) -> f32 {
    blend(a, b, k).0
}

/// The greater of two distances, rounded where they meet.
pub fn meet(a: f32, b: f32, k: f32) -> f32 {
    -join(-a, -b, k)
}

/// Where a slab of two crossing distances is rounded by `r` at its edge.
pub fn edge(a: f32, b: f32, r: f32) -> f32 {
    let (a, b) = (a + r, b + r);
    a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - r
}

impl Form {
    pub fn new(low: Vec3, high: Vec3, cell: f32) -> Self {
        Self {
            layers: Vec::new(),
            low,
            high,
            cell,
        }
    }

    fn lay(&mut self, act: Act, region: usize, field: Field) -> &mut Self {
        self.layers.push(Layer {
            field,
            act,
            region,
            both: false,
            ball: (Vec3::ZERO, 9.0),
        });
        self
    }
    pub fn add(
        &mut self,
        region: usize,
        k: f32,
        of: impl Fn(Vec3) -> f32 + Send + Sync + 'static,
    ) -> &mut Self {
        self.lay(Act::Add(k), region, field(of))
    }
    pub fn cut(&mut self, k: f32, of: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> &mut Self {
        self.lay(Act::Cut(k), 0, field(of))
    }
    pub fn groove(
        &mut self,
        deep: f32,
        wide: f32,
        of: impl Fn(Vec3) -> f32 + Send + Sync + 'static,
    ) -> &mut Self {
        self.lay(Act::Groove(deep, wide), 0, field(of))
    }
    pub fn paint(
        &mut self,
        region: usize,
        of: impl Fn(Vec3) -> f32 + Send + Sync + 'static,
    ) -> &mut Self {
        self.lay(Act::Paint, region, field(of))
    }
    /// The layer just laid is on the right side as well.
    pub fn both(&mut self) -> &mut Self {
        self.layers.last_mut().unwrap().both = true;
        self
    }
    /// The layer just laid lies within `r` of `c`.
    pub fn near(&mut self, c: Vec3, r: f32) -> &mut Self {
        self.layers.last_mut().unwrap().ball = (c, r);
        self
    }

    /// A sheet of points, rows by columns, `thick` to either side.
    pub fn sheet(
        &mut self,
        region: usize,
        k: f32,
        thick: f32,
        [rows, columns]: [usize; 2],
        at: impl Fn(f32, f32) -> Vec3,
    ) -> &mut Self {
        let mut mesh = Mesh::default();
        for r in 0..=rows {
            for c in 0..=columns {
                mesh.points
                    .push(at(r as f32 / rows as f32, c as f32 / columns as f32));
            }
        }
        let wide = columns as u32 + 1;
        for r in 0..rows as u32 {
            for c in 0..columns as u32 {
                let a = r * wide + c;
                mesh.triangles
                    .extend([[a, a + 1, a + wide + 1], [a, a + wide + 1, a + wide]]);
            }
        }
        let (low, high) = mesh
            .points
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(l, h), &p| (l.min(p), h.max(p)));
        let tree = Tree::new(Box::leak(Box::new(mesh)));
        let ball = ((low + high) * 0.5, (high - low).length() * 0.5 + thick);
        self.add(region, k, move |p| {
            tree.nearest(p, 9.0, |_| true).map_or(9.0, |hit| hit.far) - thick
        })
        .near(ball.0, ball.1)
    }

    /// The distance and the colour of the region at a place.
    pub fn at(&self, p: Vec3) -> (f32, Vec3) {
        let code = |r: usize| Vec3::new(CODES[r][0], CODES[r][1], CODES[r][2]);
        let (mut d, mut colour) = (f32::MAX, code(0));
        for layer in &self.layers {
            let p = if layer.both {
                Vec3::new(p.x.abs(), p.y, p.z)
            } else {
                p
            };
            let near = (p - layer.ball.0).length() - layer.ball.1;
            match layer.act {
                Act::Add(k) => {
                    if near > d + k {
                        continue;
                    }
                    let own = (layer.field)(p);
                    if d == f32::MAX {
                        (d, colour) = (own, code(layer.region));
                        continue;
                    }
                    let (both, before) = blend(d, own, k);
                    colour = code(layer.region).lerp(colour, before);
                    d = both;
                }
                Act::Cut(k) => {
                    if near <= k - d {
                        d = meet(d, -(layer.field)(p), k);
                    }
                }
                Act::Groove(deep, wide) => {
                    if near <= wide * 3.0 {
                        let off = (layer.field)(p).max(0.0) / wide;
                        d += deep * (-off * off).exp();
                    }
                }
                Act::Paint => {
                    if near <= 0.002 {
                        let share = (0.5 - (layer.field)(p) / 0.001).clamp(0.0, 1.0);
                        colour = colour.lerp(code(layer.region), share);
                    }
                }
            }
        }
        (d, colour)
    }

    /// The surface as triangles: one point in every cell it runs through,
    /// pulled onto it.
    pub fn mesh(&self) -> Mesh {
        /// Cells to a block that is skipped when its middle is far off.
        const BLOCK: usize = 6;
        let cell = self.cell;
        let of = |p: Vec3| self.at(p).0;
        let size = ((self.high - self.low) / cell).ceil().as_uvec3() + 2;
        let [nx, ny, nz] = size.to_array().map(|n| n as usize);
        let place = |i: usize| {
            self.low + Vec3::new((i % nx) as f32, (i / nx % ny) as f32, (i / nx / ny) as f32) * cell
        };
        let [bx, by, bz] = [nx, ny, nz].map(|n| n.div_ceil(BLOCK));
        let block = cell * BLOCK as f32;
        let far: Vec<f32> = (0..bx * by * bz)
            .into_par_iter()
            .map(|i| {
                let at =
                    Vec3::new((i % bx) as f32, (i / bx % by) as f32, (i / bx / by) as f32) + 0.5;
                let own = of(self.low + at * block);
                if own.abs() > block * 2.3 {
                    own
                } else {
                    f32::NAN
                }
            })
            .collect();
        let d: Vec<f32> = (0..nx * ny * nz)
            .into_par_iter()
            .map(|i| {
                let own =
                    far[i % nx / BLOCK + bx * (i / nx % ny / BLOCK + by * (i / nx / ny / BLOCK))];
                if own.is_nan() { of(place(i)) } else { own }
            })
            .collect();
        let step = [1, nx, nx * ny];
        let mut own = vec![u32::MAX; d.len()];
        let mut points = Vec::new();
        for i in 0..d.len() {
            if i % nx + 1 >= nx || i / nx % ny + 1 >= ny || i / nx / ny + 1 >= nz {
                continue;
            }
            let corner = |k: usize| i + (k & 1) + (k >> 1 & 1) * nx + (k >> 2 & 1) * nx * ny;
            let (mut sum, mut count) = (Vec3::ZERO, 0.0);
            for a in 0..8 {
                for axis in 0..3 {
                    let b = a | 1 << axis;
                    if a == b || (d[corner(a)] < 0.0) == (d[corner(b)] < 0.0) {
                        continue;
                    }
                    let (da, db) = (d[corner(a)], d[corner(b)]);
                    sum += place(corner(a)).lerp(place(corner(b)), da / (da - db));
                    count += 1.0;
                }
            }
            if count > 0.0 {
                own[i] = points.len() as u32;
                points.push(sum / count);
            }
        }
        points.par_iter_mut().for_each(|p| {
            let from = *p;
            for _ in 0..5 {
                let off = of(*p);
                if off.abs() > cell * 1.5 {
                    break;
                }
                let h = cell * 0.2;
                let way = Vec3::new(
                    of(*p + Vec3::X * h) - of(*p - Vec3::X * h),
                    of(*p + Vec3::Y * h) - of(*p - Vec3::Y * h),
                    of(*p + Vec3::Z * h) - of(*p - Vec3::Z * h),
                ) / (2.0 * h);
                *p -= way * off * 0.8 / way.length_squared().max(0.3);
                *p = from + (*p - from).clamp_length_max(cell * 0.6);
            }
        });
        let mut triangles = Vec::new();
        for i in 0..d.len() {
            let at = [i % nx, i / nx % ny, i / nx / ny];
            for axis in 0..3 {
                let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
                if at[axis] + 1 >= [nx, ny, nz][axis] || at[b] == 0 || at[c] == 0 {
                    continue;
                }
                if (d[i] < 0.0) == (d[i + step[axis]] < 0.0) {
                    continue;
                }
                let k = [i, i - step[b], i - step[b] - step[c], i - step[c]].map(|cell| own[cell]);
                if k.contains(&u32::MAX) {
                    continue;
                }
                triangles.extend(if d[i] < 0.0 {
                    [[k[0], k[1], k[2]], [k[0], k[2], k[3]]]
                } else {
                    [[k[0], k[2], k[1]], [k[0], k[3], k[2]]]
                });
            }
        }
        let colours = points
            .par_iter()
            .map(|p| self.at(*p).1.extend(0.0).to_array())
            .collect();
        let mut mesh = Mesh {
            points,
            normals: Vec::new(),
            colours,
            triangles,
        };
        // The steps of the cells taken off the edges.
        mesh = mesh.calm(3);
        mesh.shade();
        mesh
    }
}

/// A distance held on a grid, read between its points.
pub struct Grid {
    low: Vec3,
    cell: f32,
    size: [usize; 3],
    d: Vec<f32>,
}

impl Grid {
    /// The distance to a mesh, `pad` metres past it, blurred `soft` times.
    pub fn of(mesh: &Mesh, cell: f32, pad: f32, soft: usize) -> Self {
        let tree = Tree::new(mesh);
        let (low, high) = mesh
            .points
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(l, h), &p| (l.min(p), h.max(p)));
        let low = low - pad;
        let size = (((high + pad - low) / cell).ceil().as_uvec3() + 1)
            .to_array()
            .map(|n| n as usize);
        let [nx, ny, nz] = size;
        let far = pad * 1.8;
        let mut d: Vec<f32> = (0..nx * ny * nz)
            .into_par_iter()
            .map(|i| {
                let p = low
                    + Vec3::new((i % nx) as f32, (i / nx % ny) as f32, (i / nx / ny) as f32) * cell;
                tree.nearest(p, far, |_| true).map_or(f32::NAN, |hit| {
                    let out = p - hit.mix(mesh, |k| mesh.points[k]);
                    hit.far
                        .copysign(out.dot(hit.mix(mesh, |k| mesh.normals[k])))
                })
            })
            .collect();
        // What lies too far for a sign takes its neighbour's along each row.
        for row in d.chunks_mut(nx) {
            let mut sign = 1.0;
            for own in row {
                if own.is_nan() {
                    *own = far * sign;
                } else {
                    sign = own.signum();
                }
            }
        }
        let mut grid = Self { low, cell, size, d };
        grid.blur(soft);
        grid
    }

    fn blur(&mut self, times: usize) {
        let [nx, ny, _] = self.size;
        for _ in 0..times {
            for step in [1, nx, nx * ny] {
                let old = self.d.clone();
                self.d.par_iter_mut().enumerate().for_each(|(i, own)| {
                    if i >= step && i + step < old.len() {
                        *own = 0.25 * old[i - step] + 0.5 * old[i] + 0.25 * old[i + step];
                    }
                });
            }
        }
    }

    pub fn softer(&self, times: usize) -> Self {
        let mut soft = Self {
            d: self.d.clone(),
            ..*self
        };
        soft.blur(times);
        soft
    }

    pub fn at(&self, p: Vec3) -> f32 {
        let [nx, ny, nz] = self.size;
        let top = Vec3::new(nx as f32, ny as f32, nz as f32) - 1.001;
        let g = (p - self.low) / self.cell;
        let q = g.clamp(Vec3::ZERO, top);
        let (i, f) = (q.floor(), q - q.floor());
        let first = i.x as usize + nx * (i.y as usize + ny * i.z as usize);
        let line = |k: usize| self.d[first + k] + (self.d[first + k + 1] - self.d[first + k]) * f.x;
        let face = |k: usize| line(k) + (line(k + nx) - line(k)) * f.y;
        let own = face(0) + (face(nx * ny) - face(0)) * f.z;
        own + (g - q).length() * self.cell
    }
}

impl Mesh {
    /// Writes the dump [`Mesh::open`] reads.
    pub fn save(&self, path: &str) {
        let mut out: Vec<u8> = Vec::new();
        for n in [self.points.len(), self.triangles.len()] {
            out.extend((n as u32).to_le_bytes());
        }
        let mut put = |v: Vec3| {
            v.to_array()
                .iter()
                .for_each(|x| out.extend(x.to_le_bytes()))
        };
        self.points
            .iter()
            .chain(&self.normals)
            .for_each(|&p| put(p));
        self.colours
            .iter()
            .for_each(|c| put(Vec3::new(c[0], c[1], c[2])));
        self.triangles
            .iter()
            .flatten()
            .for_each(|k| out.extend(k.to_le_bytes()));
        self.triangles
            .iter()
            .for_each(|_| out.extend(100u32.to_le_bytes()));
        std::fs::write(path, out).expect("the sculpt writes");
    }
}
