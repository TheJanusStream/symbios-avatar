//! Ambient occlusion measured on the mesh, and the table it is baked into
//! (#501).
//!
//! The only occlusion the skin had was the crease measure, and a crease is not
//! an ambient occlusion: the body is a smooth blend of swept capsules, so by
//! curvature it has almost no cavities at all, and the armpits, the skin under
//! the chin and the jaw and between the fingers took none (#64). What darkens
//! them is how much of the sky the rest of the body hides from them, and that
//! is measured here, once a vertex, on the body before its seam split and on
//! each attached part, with all of them as occluders in body space.
//!
//! **Bunnell's disk method** (GPU Gems 2, ch. 14): one oriented disk a vertex,
//! as large as its share of the faces round it, and each disk's shadow on
//! another approximated from the solid angle it subtends. Two passes: the
//! second weights each emitter by its own accessibility from the first, so a
//! disk already in shadow casts less, which takes out the double shadowing of
//! a single pass - and the two are averaged: see [`Tree::open`].
//! Deterministic and seedless, as a texture that must rebuild identically from
//! its record has to be, where rays would need a direction set.
//!
//! **The macro reach only**, about ten to twenty centimetres: see [`REACH`].
//! A millimetre reach resolves nothing at the body's vertex spacing, and fine
//! cavity is #503's, in the albedo.
//!
//! **Near linear, through a hierarchy.** The face is refined far more densely
//! than the body, so a vertex on the head has most of the head's disks within
//! the reach. The disks are sorted into an octree, and each node stands in for
//! everything under it once it is far enough away - see [`OPEN`] - so a
//! receiver reads the disks near it one by one and the far ones in clusters.
//!
//! Arithmetic and square roots only, in a fixed order, with no threads and no
//! hashed order: every platform reads the same bits, the bake's rule (see
//! `spreads`).

use glam::Vec3;

/// How far a disk shadows another, in metres: the macro reach.
///
/// Provenance: **inferred**, to be settled by render. The research's 10-20 cm
/// for armpits and between the legs, after Substance's own parameter; 15 cm,
/// the middle of it, is about the depth of an armpit and the width of the
/// skin under a jaw. In metres rather than a share of the body, so a tall
/// body and a short one get the same width of shade at a fold.
///
/// Each disk's shadow is faded to nothing at the reach, by `(1 - (d/R)^4)^2`,
/// whose value and slope are both zero there, so no ring shows where the
/// reach ends. Flat near the receiver and steep near the reach: a disk half
/// the reach away keeps 88 percent of its shadow. `(1 - (d/R)^2)^2`, the
/// first fade tried, kept 56 percent there, and an arm hanging beside the
/// chest left the armpit 0.81 of the sky.
pub(crate) const REACH: f32 = 0.15;

/// How many of its own radii away a cluster of disks must be to stand in for
/// them. Nearer, its children are read instead, and at the leaves the disks
/// one by one.
///
/// Provenance: **measured** at #501 on the default person, against every disk
/// read one by one (`the_hierarchy_agrees_with_the_disks_one_by_one`). Bunnell
/// used four. On the second pass alone, two read 0.021 apart at the 99th
/// percentile and 0.035 at most, two and a half 0.014 and 0.025, three 0.010
/// and 0.018 - two to five steps of a byte - and four 0.008 and 0.012: the
/// two passes took 21, 26, 32 and 43 ms in the test profile, and 122 with
/// every disk one by one. The two passes averaged ([`Tree::open`]), three
/// reads 0.012 and 0.018.
const OPEN: f32 = 3.0;

/// The most disks a leaf of the octree holds before it is split.
const LEAF: usize = 8;

/// How deep the octree may split, past which a leaf holds whatever it holds:
/// disks that close are one place on the body.
const DEPTH: u32 = 16;

/// Two disks nearer than this, in metres, are one place on the body - the two
/// copies a part's seam makes of one vertex - and do not shadow each other:
/// the direction between them is rounding.
const COINCIDENT: f32 = 1.0e-5;

/// How much less sky skin facing straight down sees than skin facing sideways
/// or up, as a share, in proportion to how far it faces down: the sky term's
/// facing half.
///
/// Provenance: **inferred**, to be settled on the moonlight shot (the
/// research's channel plan). Weak on purpose: the term goes into ORM red,
/// which Bevy applies to ambient light only, and sky light comes from above
/// whatever the key light does (owner's decision (a), 2026-12-04). If renders
/// show it reading as a painted top light, set this and [`SKY_HEIGHT`] to zero
/// and the term is gone. bevy_symbios_avatar's skin material lays ORM red on
/// direct light as well since its #66, so a lamp from below now takes this
/// share too; the lighting matrix's LAMP-BELOW shots showed nothing amiss.
///
/// **Nothing facing sideways or up is darkened**, and nothing above the waist
/// by [`SKY_HEIGHT`]: a first version darkened everything by its facing and its
/// height, which took a tenth off the open skin's ambient everywhere - the
/// atlas's median ORM red fell from 255 to 227 - and that is a dimmer ambient
/// light, not a sky.
const SKY_FACING: f32 = 0.15;

/// How much less sky the soles of the feet see than the waist and everything
/// above it, as a share, falling off linearly with height from half the
/// stature down to the feet: the sky term's height half. Provenance and switch
/// as [`SKY_FACING`].
const SKY_HEIGHT: f32 = 0.10;

/// One surface the occlusion is measured on and cast by: its vertices'
/// positions and unit normals, and its faces, in body space.
pub(crate) struct Surface<'a> {
    /// Each vertex's position.
    pub(crate) positions: &'a [Vec3],
    /// Each vertex's unit normal, the one the bake carries into the texels.
    pub(crate) normals: &'a [Vec3],
    /// Each face's corners, fanned from the first: only those that cast.
    pub(crate) faces: Vec<&'a [u32]>,
    /// The vertices that cast nothing whatever faces they stand on, one flag
    /// a vertex, or empty for none.
    pub(crate) silent: Vec<bool>,
}

/// How much ambient light reaches each vertex of each of `surfaces`, from `0`
/// to `1`: its accessibility within [`REACH`], times the sky term. The first
/// surface is the body, whose feet and stature the sky term is read against.
pub(crate) fn per_vertex(surfaces: &[Surface<'_>]) -> Vec<Vec<f32>> {
    let disks = Disks::of(surfaces);
    let tree = Tree::of(&disks);
    let open = tree.open(&disks, OPEN);
    let sky = Sky::of(surfaces.first());

    #[cfg(test)]
    LAST.with(|last| {
        *last.borrow_mut() = Some(Measured {
            counts: surfaces
                .iter()
                .map(|surface| surface.positions.len())
                .collect(),
            positions: disks.position.clone(),
            normals: disks.normal.clone(),
            open: open.clone(),
        });
    });

    let mut out = Vec::with_capacity(surfaces.len());
    let mut at = 0;
    for surface in surfaces {
        let count = surface.positions.len();
        out.push(
            (at..at + count)
                .map(|index| open[index] * sky.at(disks.position[index], disks.normal[index]))
                .collect(),
        );
        at += count;
    }
    out
}

/// The sky-from-above term: see [`SKY_FACING`] and [`SKY_HEIGHT`].
struct Sky {
    /// The body's lowest point, the soles of its feet.
    feet: f32,
    /// The body's height from there to its highest point.
    stature: f32,
}

impl Sky {
    /// The term over `body`'s height.
    fn of(body: Option<&Surface<'_>>) -> Self {
        let (feet, top) = body
            .map(|body| body.positions)
            .unwrap_or_default()
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.y), hi.max(p.y))
            });
        if feet.is_finite() && top > feet {
            Self {
                feet,
                stature: top - feet,
            }
        } else {
            Self {
                feet: 0.0,
                stature: 0.0,
            }
        }
    }

    /// The share of sky skin at `position`, facing `normal`, sees.
    fn at(&self, position: Vec3, normal: Vec3) -> f32 {
        let down = (-normal.y).clamp(0.0, 1.0);
        let low = if self.stature > 0.0 {
            (1.0 - 2.0 * (position.y - self.feet) / self.stature).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (1.0 - SKY_FACING * down) * (1.0 - SKY_HEIGHT * low)
    }
}

/// One disk a vertex of every surface, in the surfaces' order.
struct Disks {
    /// Where each sits.
    position: Vec<Vec3>,
    /// Which way each faces, unit, or zero where its vertex has no normal.
    normal: Vec<Vec3>,
    /// How much surface each stands for: a third of every triangle of the
    /// faces round its vertex, fanned as the bake fans them. Zero for a
    /// vertex no face uses, or with no normal, which then casts nothing.
    area: Vec<f32>,
}

impl Disks {
    /// The disks of `surfaces`.
    fn of(surfaces: &[Surface<'_>]) -> Self {
        let total = surfaces.iter().map(|surface| surface.positions.len()).sum();
        let mut disks = Self {
            position: Vec::with_capacity(total),
            normal: Vec::with_capacity(total),
            area: vec![0.0; total],
        };
        for surface in surfaces {
            let base = disks.position.len();
            let count = surface.positions.len();
            disks.position.extend_from_slice(surface.positions);
            disks.normal.extend((0..count).map(|vertex| {
                surface
                    .normals
                    .get(vertex)
                    .copied()
                    .filter(|normal| normal.is_finite())
                    .unwrap_or(Vec3::ZERO)
            }));
            for face in &surface.faces {
                for corner in 1..face.len().saturating_sub(1) {
                    let triangle = [face[0], face[corner], face[corner + 1]];
                    if triangle.iter().any(|&vertex| vertex as usize >= count) {
                        continue;
                    }
                    let [a, b, c] = triangle.map(|vertex| surface.positions[vertex as usize]);
                    let third = (b - a).cross(c - a).length() / 6.0;
                    for vertex in triangle {
                        disks.area[base + vertex as usize] += third;
                    }
                }
            }
            for (vertex, _) in surface
                .silent
                .iter()
                .enumerate()
                .filter(|(_, silent)| **silent)
            {
                if vertex < count {
                    disks.area[base + vertex] = 0.0;
                }
            }
        }
        for (area, normal) in disks.area.iter_mut().zip(&disks.normal) {
            if *normal == Vec3::ZERO {
                *area = 0.0;
            }
        }
        disks
    }
}

/// One node of the octree: a cluster of disks.
#[derive(Clone, Copy, Debug)]
struct Node {
    /// The area-weighted middle of its disks.
    centre: Vec3,
    /// How far from the centre its farthest disk's rim reaches.
    radius: f32,
    /// The surface its disks stand for together.
    area: f32,
    /// Its children, a range of [`Tree::nodes`]; empty for a leaf.
    kids: [u32; 2],
    /// Its disks, a range of [`Tree::order`].
    items: [u32; 2],
}

/// What a cluster casts, summed over its disks with one weight each - its
/// area, times its accessibility from the pass before: the weight `W`, the
/// weighted normals `s` and their second moment `M`.
///
/// **How much of a cluster faces a direction `v`** is the sum of each disk's
/// `w max(0, n.v)`, which no single normal holds where a cluster wraps round a
/// limb: the average normal of a finger's front and back is nothing at all.
/// Half of `|n.v| + n.v` is that clamp, and the sum of `w |n.v|` is close to
/// `sqrt(W v'Mv)` (Cauchy-Schwarz, exact for a flat cluster, 15 percent over
/// for a sphere and 11 for a cylinder seen side on), so a cluster faces `v` by
/// about `(sqrt(W v'Mv) + s.v) / 2`: one square root, whichever way the
/// cluster is turned.
#[derive(Clone, Copy, Debug, Default)]
struct Moments {
    /// `W`.
    weight: f32,
    /// `s`.
    sum: Vec3,
    /// `M`'s six distinct entries: xx, yy, zz, xy, xz, yz.
    second: [f32; 6],
}

impl Moments {
    /// One disk facing `normal`, with `weight`.
    fn one(normal: Vec3, weight: f32) -> Self {
        let n = normal;
        Self {
            weight,
            sum: n * weight,
            second: [
                n.x * n.x * weight,
                n.y * n.y * weight,
                n.z * n.z * weight,
                n.x * n.y * weight,
                n.x * n.z * weight,
                n.y * n.z * weight,
            ],
        }
    }

    /// These and `other` together.
    fn add(&mut self, other: &Self) {
        self.weight += other.weight;
        self.sum += other.sum;
        for (mine, theirs) in self.second.iter_mut().zip(other.second) {
            *mine += theirs;
        }
    }

    /// How much of the weight faces `v`, a unit direction: see the type.
    fn facing(&self, v: Vec3) -> f32 {
        let [xx, yy, zz, xy, xz, yz] = self.second;
        let quadratic = v.x * v.x * xx
            + v.y * v.y * yy
            + v.z * v.z * zz
            + 2.0 * (v.x * v.y * xy + v.x * v.z * xz + v.y * v.z * yz);
        0.5 * ((self.weight * quadratic).max(0.0).sqrt() + self.sum.dot(v))
    }
}

/// The disks sorted into an octree.
struct Tree {
    /// Every node, each parent before its children, the root first.
    nodes: Vec<Node>,
    /// The disks' indices, each leaf's a contiguous run.
    order: Vec<u32>,
}

impl Tree {
    /// The octree over `disks`: split by octant until a node holds no more
    /// than [`LEAF`] disks, each node's disks kept in index order.
    fn of(disks: &Disks) -> Self {
        let count = disks.position.len();
        let mut tree = Self {
            nodes: Vec::new(),
            order: (0..count as u32).collect(),
        };
        if count == 0 {
            return tree;
        }
        let (lo, hi) = disks.position.iter().fold(
            (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
            |(lo, hi), &p| (lo.min(p), hi.max(p)),
        );
        let side = (hi - lo).max_element().max(f32::MIN_POSITIVE);
        tree.nodes.push(Node {
            centre: Vec3::ZERO,
            radius: 0.0,
            area: 0.0,
            kids: [0, 0],
            items: [0, count as u32],
        });
        tree.split(disks, 0, lo, side, 0);
        tree.measure(disks);
        tree
    }

    /// Splits node `node`, the cube from `lo` `side` across, into its
    /// octants' children, and each of them in turn. A node's children are
    /// pushed together, so they are a contiguous run.
    fn split(&mut self, disks: &Disks, node: usize, lo: Vec3, side: f32, depth: u32) {
        let [start, end] = self.nodes[node].items.map(|at| at as usize);
        if end - start <= LEAF || depth >= DEPTH {
            return;
        }
        let half = side * 0.5;
        let middle = lo + Vec3::splat(half);
        let octant = |index: u32| {
            let p = disks.position[index as usize];
            usize::from(p.x >= middle.x)
                | usize::from(p.y >= middle.y) << 1
                | usize::from(p.z >= middle.z) << 2
        };
        // A stable partition: each octant's disks in the order they came.
        let mut buckets: [Vec<u32>; 8] = Default::default();
        for &index in &self.order[start..end] {
            buckets[octant(index)].push(index);
        }
        let first = self.nodes.len() as u32;
        let mut at = start;
        let mut corners = Vec::with_capacity(8);
        for (which, bucket) in buckets.iter().enumerate() {
            if bucket.is_empty() {
                continue;
            }
            self.order[at..at + bucket.len()].copy_from_slice(bucket);
            self.nodes.push(Node {
                centre: Vec3::ZERO,
                radius: 0.0,
                area: 0.0,
                kids: [0, 0],
                items: [at as u32, (at + bucket.len()) as u32],
            });
            corners.push(
                lo + Vec3::new(
                    (which & 1) as f32,
                    ((which >> 1) & 1) as f32,
                    ((which >> 2) & 1) as f32,
                ) * half,
            );
            at += bucket.len();
        }
        let last = self.nodes.len() as u32;
        // One octant holding every disk would split forever on a cluster of
        // coincident points; the depth stops that.
        self.nodes[node].kids = [first, last];
        for (offset, corner) in corners.into_iter().enumerate() {
            self.split(disks, first as usize + offset, corner, half, depth + 1);
        }
    }

    /// Each node's centre, radius and area, children before parents.
    fn measure(&mut self, disks: &Disks) {
        for index in (0..self.nodes.len()).rev() {
            let node = self.nodes[index];
            let [first, last] = node.kids.map(|at| at as usize);
            let (mut area, mut weighted) = (0.0f32, Vec3::ZERO);
            if first == last {
                for &disk in &self.order[node.items[0] as usize..node.items[1] as usize] {
                    let disk = disk as usize;
                    area += disks.area[disk];
                    weighted += disks.position[disk] * disks.area[disk];
                }
            } else {
                for kid in &self.nodes[first..last] {
                    area += kid.area;
                    weighted += kid.centre * kid.area;
                }
            }
            let centre = if area > 0.0 {
                weighted / area
            } else {
                // A cluster with no area casts nothing; its middle is where
                // its first disk is, so it still bounds its disks.
                disks.position[self.order[node.items[0] as usize] as usize]
            };
            let mut radius = 0.0f32;
            if first == last {
                for &disk in &self.order[node.items[0] as usize..node.items[1] as usize] {
                    let disk = disk as usize;
                    let rim = (disks.area[disk] / std::f32::consts::PI).sqrt();
                    radius = radius.max(disks.position[disk].distance(centre) + rim);
                }
            } else {
                for kid in &self.nodes[first..last] {
                    radius = radius.max(kid.centre.distance(centre) + kid.radius);
                }
            }
            let node = &mut self.nodes[index];
            node.centre = centre;
            node.radius = radius;
            node.area = area;
        }
    }

    /// Each node's [`Moments`], each disk weighted by its area times its
    /// `open` share, children before parents.
    fn moments(&self, disks: &Disks, open: &[f32]) -> Vec<Moments> {
        let mut all = vec![Moments::default(); self.nodes.len()];
        for index in (0..self.nodes.len()).rev() {
            let node = self.nodes[index];
            let [first, last] = node.kids.map(|at| at as usize);
            let mut moments = Moments::default();
            if first == last {
                for &disk in &self.order[node.items[0] as usize..node.items[1] as usize] {
                    let disk = disk as usize;
                    moments.add(&Moments::one(
                        disks.normal[disk],
                        disks.area[disk] * open[disk],
                    ));
                }
            } else {
                for kid in &all[first..last] {
                    moments.add(kid);
                }
            }
            all[index] = moments;
        }
        all
    }

    /// How much of the sky each disk sees: Bunnell's two passes, averaged, a
    /// cluster standing in for its disks once it is `opening` of its radii
    /// away.
    ///
    /// **Averaged, because the second pass alone lightens every fold.** The
    /// chapter: "After the second pass, we have removed any double shadowing.
    /// However, surfaces that are triple shadowed or more will end up being
    /// too light", which "a weighted average of the combined results of the
    /// first and second passes" approximates. Here it is worse than the
    /// chapter's triple shadow: an emitter casts with its front (see
    /// [`shade`]), so the two walls of a fold face each other and shade each
    /// other, and the second pass then weakens each wall's shadow by the
    /// shade the other cast on it - measured at #501, it lifted the armpit
    /// from 0.704 of the sky to 0.760 and between the fingers from 0.693 to
    /// 0.809, and the average reads 0.732 and 0.751. Halfway, the weight
    /// **inferred**: the chapter gives none.
    fn open(&self, disks: &Disks, opening: f32) -> Vec<f32> {
        let first = self.accessibility(disks, &vec![1.0; disks.position.len()], opening);
        let second = self.accessibility(disks, &first, opening);
        first
            .iter()
            .zip(&second)
            .map(|(once, twice)| 0.5 * (once + twice))
            .collect()
    }

    /// One pass of Bunnell's method: how much of the sky each disk sees, each
    /// emitter's shadow weighted by its `open` share from the pass before
    /// (all ones on the first pass), and a cluster standing in for its disks
    /// once it is `opening` of its radii away: see [`OPEN`].
    ///
    /// **The tree is walked once a leaf, not once a disk.** Walking it was most
    /// of the cost, and the disks of one leaf lie within a centimetre or so of
    /// each other, so they share one list of what shadows them: a cluster goes
    /// on it once it is `opening` of its radii from every disk of the leaf,
    /// and the disks of a leaf any nearer one by one. Each disk then reads the
    /// list with its own position and normal.
    fn accessibility(&self, disks: &Disks, open: &[f32], opening: f32) -> Vec<f32> {
        let count = disks.position.len();
        let mut out = vec![1.0f32; count];
        if self.nodes.is_empty() {
            return out;
        }
        let moments = self.moments(disks, open);
        let (mut stack, mut clusters, mut near) = (Vec::new(), Vec::new(), Vec::new());
        for leaf in &self.nodes {
            if leaf.kids[0] < leaf.kids[1] {
                continue;
            }
            self.gather(leaf, opening, &mut stack, &mut clusters, &mut near);
            for &receiver in &self.order[leaf.items[0] as usize..leaf.items[1] as usize] {
                let receiver = receiver as usize;
                let (p, n) = (disks.position[receiver], disks.normal[receiver]);
                if n == Vec3::ZERO {
                    continue;
                }
                let mut shadow = 0.0f32;
                for &index in &clusters {
                    let node = &self.nodes[index as usize];
                    let offset = node.centre - p;
                    let above = offset.dot(n);
                    let squared = offset.length_squared();
                    if above <= 0.0 || squared >= REACH * REACH {
                        continue;
                    }
                    let inverse = 1.0 / squared.sqrt();
                    let facing = (moments[index as usize].facing(-offset * inverse) / node.area)
                        .clamp(0.0, 1.0);
                    shadow += shade(squared, node.area, above * inverse, facing);
                }
                for &disk in &near {
                    let disk = disk as usize;
                    if disk == receiver {
                        continue;
                    }
                    let offset = disks.position[disk] - p;
                    // Below the receiver's horizon, or turned away from it, a
                    // disk casts nothing - see `shade` - and most are one or
                    // the other, so they are dropped before any square root.
                    // A disk with no area has no normal, so it is dropped here
                    // too.
                    let above = offset.dot(n);
                    let front = -disks.normal[disk].dot(offset);
                    if above <= 0.0 || front <= 0.0 {
                        continue;
                    }
                    let squared = offset.length_squared();
                    if squared < COINCIDENT * COINCIDENT || squared >= REACH * REACH {
                        continue;
                    }
                    let inverse = 1.0 / squared.sqrt();
                    let facing = (front * inverse).min(1.0) * open[disk];
                    shadow += shade(squared, disks.area[disk], above * inverse, facing);
                }
                out[receiver] = (1.0 - shadow).clamp(0.0, 1.0);
            }
        }
        out
    }

    /// What may shadow the disks of `leaf`: the clusters far enough from all
    /// of them to stand in for their own disks, and the disks of every leaf
    /// nearer than that, each list in the order a walk from the root, first
    /// child first, meets them. Nothing out of [`REACH`] of every disk of the
    /// leaf, and nothing with no area.
    fn gather(
        &self,
        leaf: &Node,
        opening: f32,
        stack: &mut Vec<u32>,
        clusters: &mut Vec<u32>,
        near: &mut Vec<u32>,
    ) {
        stack.clear();
        clusters.clear();
        near.clear();
        stack.push(0);
        while let Some(index) = stack.pop() {
            let node = &self.nodes[index as usize];
            if node.area <= 0.0 {
                continue;
            }
            let squared = (node.centre - leaf.centre).length_squared();
            let beyond = REACH + node.radius + leaf.radius;
            if squared >= beyond * beyond {
                continue;
            }
            let far = opening * node.radius + leaf.radius;
            let [first, last] = node.kids;
            if squared > far * far {
                clusters.push(index);
            } else if first < last {
                // Pushed last to first, so met first to last.
                for kid in (first..last).rev() {
                    stack.push(kid);
                }
            } else {
                near.extend_from_slice(&self.order[node.items[0] as usize..node.items[1] as usize]);
            }
        }
    }
}

/// How much of the sky above a receiver an emitter of `area` hides, `squared`
/// metres squared away at `cosine` to the receiver's normal, of which
/// `facing` is the share turned towards the receiver (GPU Gems 2, equation
/// 14-1): the solid angle of a disk that size, times the receiver's `min(1, 4
/// cos)` - which drops emitters below its horizon without a hard edge at it -
/// and faded to nothing at [`REACH`].
///
/// **An emitter casts with its front**: the chapter's text takes the angle
/// between the emitter's normal and the direction from the emitter to the
/// receiver. Of a closed surface's two sides between a receiver and the sky,
/// one is counted, so a limb casts once, not twice, and it is the near one.
/// The chapter's listing reads the other way round (`saturate(dot(
/// emitterNormal, v))`, `v` from the receiver to the emitter), which counts
/// the far side: with the reach faded to nothing at 15 cm, the far side of an
/// arm 14 cm thick cast almost nothing, and the armpit read 0.997 of the sky
/// against the open chest's 0.999.
fn shade(squared: f32, area: f32, cosine: f32, facing: f32) -> f32 {
    let reach = REACH * REACH;
    if squared >= reach || facing <= 0.0 {
        return 0.0;
    }
    let receiver = (4.0 * cosine).clamp(0.0, 1.0);
    if receiver <= 0.0 {
        return 0.0;
    }
    let solid = 1.0 - 1.0 / (area / (std::f32::consts::PI * squared) + 1.0).sqrt();
    let share = squared / reach;
    let fade = 1.0 - share * share;
    solid * facing * receiver * fade * fade
}

/// The occlusion a bake measured, one byte a texel, addressed like
/// [`super::bake::AtlasGeometry::texels`]: how much ambient light reaches the
/// skin there, `255` for all of it (#501).
///
/// **Beside the [`super::bake::AtlasGeometry`] rather than in a
/// [`super::bake::Texel`]**, which is public with every field public, so a
/// field added there breaks any crate that writes one out - and an `f32`
/// there is 4 MB more at atlas 1024, against this table's 1 MB, in a web
/// worker whose memory, once grown, is never handed back (#477). Measured
/// only for a body painted with a skin, as the [`super::bake::Footprints`]
/// are: see [`super::bake::bake_measured`].
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Occlusion {
    /// One byte a texel, row-major from the bottom-left; empty where nothing
    /// was measured.
    bytes: Vec<u8>,
}

impl Occlusion {
    /// Nothing measured yet, over an atlas `width` by `height` texels: every
    /// texel fully open.
    pub(super) fn over(width: u32, height: u32) -> Self {
        Self {
            bytes: vec![u8::MAX; width as usize * height as usize],
        }
    }

    /// How much ambient light reaches texel `index`, from `0` to `1`; `None`
    /// where nothing was measured.
    pub(crate) fn get(&self, index: usize) -> Option<f32> {
        self.bytes
            .get(index)
            .map(|&byte| f32::from(byte) / f32::from(u8::MAX))
    }

    /// The byte of texel `index`, to copy into a neighbour.
    pub(super) fn byte(&self, index: usize) -> u8 {
        self.bytes.get(index).copied().unwrap_or(u8::MAX)
    }

    /// Writes `byte` into texel `index`.
    pub(super) fn set(&mut self, index: usize, byte: u8) {
        if let Some(slot) = self.bytes.get_mut(index) {
            *slot = byte;
        }
    }

    /// Writes `open`, from `0` to `1`, into texel `index`, rounded to a byte.
    pub(super) fn write(&mut self, index: usize, open: f32) {
        self.set(index, Self::round(open));
    }

    /// Keeps the lighter of what texel `index` holds and `open`: for a texel
    /// two surfaces share (see `bake::rasterize`).
    pub(super) fn lighten(&mut self, index: usize, open: f32) {
        let byte = Self::round(open).max(self.byte(index));
        self.set(index, byte);
    }

    /// `open`, from `0` to `1`, rounded to a byte.
    fn round(open: f32) -> u8 {
        (open.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
    }

    /// What this table holds on the heap, in bytes.
    #[cfg(test)]
    pub(crate) fn heap(&self) -> usize {
        self.bytes.len()
    }
}

/// What [`per_vertex`] measured last on this thread: every disk's position
/// and normal and its accessibility, the two passes averaged and before the
/// sky term. How a test reads the occlusion of a real build, which keeps none
/// of it.
#[cfg(test)]
#[derive(Clone, Debug, Default)]
pub(crate) struct Measured {
    /// How many disks each surface brought, the body's first.
    pub(crate) counts: Vec<usize>,
    /// Every disk's position, the body's first and then each part's.
    pub(crate) positions: Vec<Vec3>,
    /// Every disk's normal.
    pub(crate) normals: Vec<Vec3>,
    /// Every disk's accessibility: see [`Tree::open`].
    pub(crate) open: Vec<f32>,
}

#[cfg(test)]
thread_local! {
    /// See [`Measured`].
    static LAST: std::cell::RefCell<Option<Measured>> = const { std::cell::RefCell::new(None) };
}

/// What [`per_vertex`] last measured on this thread, taken: see [`Measured`].
#[cfg(test)]
pub(crate) fn last_measured() -> Option<Measured> {
    LAST.with(std::cell::RefCell::take)
}

#[cfg(test)]
#[path = "occlusion_tests.rs"]
mod tests;
