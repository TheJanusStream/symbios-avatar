//! Lines drawn on the skin: a pen that walks over the figure, and how deep in
//! its ink a texel lies.

use glam::Vec3;

use super::strewn::{Cells, Near};
use super::{Ground, Lie};
use crate::det::Rot;
use crate::human::extras::seat::closest;

/// One stretch of a line, or a dot where both its ends are one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stroke {
    pub from: Vec3,
    pub to: Vec3,
    /// Half its breadth at either end.
    pub wide: [f32; 2],
    /// How much of a dot is left open in its middle.
    pub open: f32,
    /// How bright this stretch is, from its line's start to its end.
    pub along: f32,
}

/// Where a pen stands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Foot {
    pub at: Vec3,
    pub out: Vec3,
}

/// A pen on the figure's left half.
pub(crate) struct Pen<'a> {
    ground: &'a Ground,
    cells: Cells,
    pub strokes: Vec<Stroke>,
}

/// The side of the cubes the skin is looked up in.
const SIDE: f32 = 0.022;

impl<'a> Pen<'a> {
    #[must_use]
    pub fn on(ground: &'a Ground) -> Self {
        let mut cells = Cells::new(SIDE);
        for (index, facet) in ground.facets.iter().enumerate() {
            let middle = (facet.at[0] + facet.at[1] + facet.at[2]) / 3.0;
            if middle.x > -0.004 {
                cells.put(middle, index as u32);
            }
        }
        Self {
            ground,
            cells,
            strokes: Vec::new(),
        }
    }

    /// The skin nearest to a place.
    #[must_use]
    pub fn foot(&self, at: Vec3) -> Option<Foot> {
        for reach in [SIDE, 3.0 * SIDE] {
            let best = self
                .cells
                .within(at, reach)
                .map(|index| {
                    let facet = &self.ground.facets[index as usize];
                    let shares = closest(at, facet.at);
                    let [a, b, c] = facet.at;
                    let foot = Foot {
                        at: a * shares[0] + b * shares[1] + c * shares[2],
                        out: facet.out,
                    };
                    (foot.at.distance_squared(at), foot)
                })
                .min_by(|(a, _), (b, _)| a.total_cmp(b));
            if let Some((_, foot)) = best {
                return Some(foot);
            }
        }
        None
    }

    /// Walks from a place, heading `ahead`, for `length` in steps of `step`,
    /// turning a little at each as `turn` says for its share of the way, and
    /// draws a line as broad there as `wide` says. Returns where it ends and
    /// where it is heading.
    pub fn walk(
        &mut self,
        from: Vec3,
        ahead: Vec3,
        [length, step]: [f32; 2],
        mut turn: impl FnMut(f32, &Foot, Vec3) -> Vec3,
        wide: impl Fn(f32) -> f32,
    ) -> Option<(Foot, Vec3)> {
        let mut foot = self.foot(from)?;
        let mut ahead = level(ahead, foot.out);
        let steps = ((length / step).round() as usize).max(1);
        for index in 0..steps {
            let (share, next) = (
                index as f32 / steps as f32,
                (index + 1) as f32 / steps as f32,
            );
            ahead = level(turn(share, &foot, ahead), foot.out);
            let on = self.foot(foot.at + ahead * step)?;
            if on.at.x < 0.0 || on.at.distance(foot.at) < step * 0.3 {
                break;
            }
            self.strokes.push(Stroke {
                from: foot.at,
                to: on.at,
                wide: [wide(share), wide(next)],
                open: 0.0,
                along: share,
            });
            foot = on;
            ahead = level(ahead, foot.out);
        }
        Some((foot, ahead))
    }

    /// Draws a dot `wide` across half of it, a ring if `open` is not zero.
    pub fn dot(&mut self, at: Vec3, wide: f32, open: f32) {
        self.strokes.push(Stroke {
            from: at,
            to: at,
            wide: [wide; 2],
            open,
            along: 0.0,
        });
    }

    /// Straight lines drawn on the plane that touches the skin at a place:
    /// across, then down, in units of `size`.
    pub fn glyph(&mut self, at: Vec3, down: Vec3, size: f32, wide: f32, lines: &[[f32; 4]]) {
        let Some(foot) = self.foot(at) else {
            return;
        };
        let down = level(down, foot.out);
        let across = down.cross(foot.out);
        for &[x0, y0, x1, y1] in lines {
            let place =
                |x: f32, y: f32| foot.at + (across * (x - 0.5) * 0.72 + down * (y - 0.5)) * size;
            // Laid down in short pieces, so that it follows a curved cheek.
            let (from, to) = (place(x0, y0), place(x1, y1));
            let pieces = ((from.distance(to) / 0.006).ceil() as usize).max(1);
            let mut last = self.foot(from).map_or(from, |foot| foot.at);
            for piece in 1..=pieces {
                let aim = from.lerp(to, piece as f32 / pieces as f32);
                let next = self.foot(aim).map_or(aim, |foot| foot.at);
                self.strokes.push(Stroke {
                    from: last,
                    to: next,
                    wide: [wide; 2],
                    open: 0.0,
                    along: y0,
                });
                last = next;
            }
        }
    }

    /// The finished lines.
    #[must_use]
    pub fn done(self) -> Drawn {
        let near = Near::list(
            self.ground,
            self.strokes.iter().map(|stroke| {
                let reach =
                    stroke.from.distance(stroke.to) * 0.5 + stroke.wide[0].max(stroke.wide[1]);
                ((stroke.from + stroke.to) * 0.5, reach + HALO)
            }),
        );
        Drawn {
            strokes: self.strokes,
            near,
        }
    }
}

/// How far from a line its light still falls on the skin.
pub(crate) const HALO: f32 = 0.006;

/// Lines on the skin, ready to be asked for.
pub(crate) struct Drawn {
    strokes: Vec<Stroke>,
    near: Near,
}

impl Drawn {
    /// How deep inside a line a spot lies, less than zero outside, and how far
    /// along that line. Nothing further off than [`HALO`] is told.
    #[must_use]
    pub fn at(&self, at: Vec3, facet: usize) -> Option<(f32, f32)> {
        self.near
            .of(facet)
            .iter()
            .map(|&index| {
                let stroke = &self.strokes[index as usize];
                let run = stroke.to - stroke.from;
                let share = ((at - stroke.from).dot(run) / run.length_squared().max(1.0e-12))
                    .clamp(0.0, 1.0);
                let far = at.distance(stroke.from + run * share);
                let wide = stroke.wide[0] + (stroke.wide[1] - stroke.wide[0]) * share;
                let mut deep = wide - far;
                if stroke.open > 0.0 {
                    deep = deep.min(far - wide * stroke.open);
                }
                (deep, stroke.along)
            })
            .filter(|(deep, _)| *deep > -HALO)
            .max_by(|(a, _), (b, _)| a.total_cmp(b))
    }
}

/// A direction laid down on the plane square to `out`.
#[must_use]
pub(crate) fn level(ahead: Vec3, out: Vec3) -> Vec3 {
    (ahead - out * ahead.dot(out)).normalize_or(out.any_orthonormal_vector())
}

/// A direction turned about the way the skin faces.
#[must_use]
pub(crate) fn turned(ahead: Vec3, out: Vec3, by: f32) -> Vec3 {
    Rot::axis_angle(out, by) * ahead
}

/// How broad a pen is drawn with here, so that the atlas can still show it.
#[must_use]
pub(crate) fn nib(at: Vec3) -> f32 {
    let lie = Lie::of(at);
    let body = 0.0030 + (0.0018 - 0.0030) * lie.arm;
    body + (0.0011 - body) * lie.head
}
