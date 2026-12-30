//! Where the skin of a page lies.

use glam::{Vec2, Vec3};

use super::page::Lobe;
use crate::det::DetMath;

/// A place on a curve that runs through `of` at even steps, `share` along it.
pub(super) fn through<const N: usize>(of: &[[f32; N]], share: f32) -> [f32; N] {
    let place = share.clamp(0.0, 1.0) * (of.len() - 1) as f32;
    let k = (place as usize).min(of.len() - 2);
    let t = place - k as f32;
    let (a, b) = (of[k.saturating_sub(1)], of[k]);
    let (c, d) = (of[k + 1], of[(k + 2).min(of.len() - 1)]);
    std::array::from_fn(|i| {
        let (p, q, r, s) = (a[i], b[i], c[i], d[i]);
        q + 0.5 * t * (r - p + t * (2.0 * p - 5.0 * q + 4.0 * r - s + t * (3.0 * (q - r) + s - p)))
    })
}

/// How far a ball that closes over `end` of its length is open there.
pub(super) fn open(t: f32, [behind, before]: [f32; 2]) -> f32 {
    let close = |t: f32, end: f32| {
        let short = (1.0 - t / end.max(1e-4)).max(0.0);
        (1.0 - short * short).max(0.0).sqrt()
    };
    close(t, behind) * close(1.0 - t, before)
}

/// `steps` places from nought to one, close together where an end closes.
pub(super) fn places(steps: usize, ends: [f32; 2]) -> Vec<f32> {
    // Evenly along the arc its ends and its flank make together.
    const FINE: usize = 256;
    let [behind, before] = ends.map(|end| end.clamp(0.02, 0.98));
    let at = |t: f32| Vec2::new(t, 0.32 * open(t, [behind, before]));
    let mut far = vec![0.0; FINE + 1];
    // Fine near the ends, where the arc is steep.
    let of = |k: usize| {
        let s = k as f32 / FINE as f32;
        s * s * (3.0 - 2.0 * s)
    };
    for k in 1..=FINE {
        far[k] = far[k - 1] + at(of(k)).distance(at(of(k - 1)));
    }
    let whole = far[FINE];
    (0..=steps)
        .map(|step| {
            let want = whole * step as f32 / steps as f32;
            let k = far.partition_point(|&own| own < want).clamp(1, FINE);
            let share = (want - far[k - 1]) / (far[k] - far[k - 1]).max(1e-9);
            match step {
                0 => 0.0,
                _ if step == steps => 1.0,
                _ => of(k - 1) + (of(k) - of(k - 1)) * share,
            }
        })
        .collect()
}

/// A place on a piece, in shares of the piece.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub along: f32,
    pub past: f32,
    pub up: f32,
    pub aside: f32,
}

impl Spot {
    /// How far out it is: `1` on the skin of a piece as square as that.
    pub(super) fn out(self, square: f32) -> f32 {
        let sum = self.up.abs().det_powf(square) + self.aside.abs().det_powf(square);
        sum.det_powf(1.0 / square)
    }
}

impl Lobe {
    /// Where its middle line is, `t` along it.
    pub(super) fn middle(&self, t: f32) -> Vec3 {
        let [low, back] = self.from;
        let [high, fore] = self.to;
        let bow = self.bow * 4.0 * t * (1.0 - t);
        Vec3::new(0.0, low + (high - low) * t + bow, back + (fore - back) * t)
    }

    /// Which way that line runs, and which way is up from it.
    pub(super) fn frame(&self) -> [Vec3; 2] {
        let along = (self.middle(1.0) - self.middle(0.0)).normalize_or(Vec3::Z);
        [along, Vec3::new(0.0, along.z, -along.y)]
    }

    /// Where a place is as this piece sees it: how far along, how far up or down and
    /// aside in shares of what it reaches there, and how far past its end.
    pub(super) fn sees(&self, at: Vec3) -> Spot {
        let [along, above] = self.frame();
        let long = self.long().max(1e-4);
        let whole = (at - self.middle(0.0)).dot(along) / long;
        let t = whole.clamp(0.08, 0.92);
        let from = at - self.middle(t);
        let [up, down, wide] = self.reach(t).map(|own| own.max(1e-4));
        let high = from.dot(above);
        Spot {
            along: t,
            past: from.dot(along) / long,
            up: high / if high > 0.0 { up } else { down },
            aside: from.x / wide,
        }
    }

    /// Where that place is on this one.
    pub(super) fn shows(&self, spot: Spot) -> Vec3 {
        let [along, above] = self.frame();
        let [up, down, wide] = self.reach(spot.along);
        let high = spot.up * if spot.up > 0.0 { up } else { down };
        self.middle(spot.along)
            + along * spot.past * self.long()
            + above * high
            + Vec3::X * spot.aside * wide
    }

    /// How far a place is out of its skin: nought for one inside.
    pub(super) fn clear(&self, at: Vec3) -> f32 {
        let spot = self.sees(at);
        let far = at.distance(self.middle(spot.along));
        far - far / spot.out(self.square).max(1.0)
    }

    /// Whether a place is in it.
    pub(super) fn holds(&self, at: Vec3) -> bool {
        let spot = self.sees(at);
        spot.past.abs() < 0.08 && spot.out(self.square) < 0.94
    }

    /// How long it is.
    pub(super) fn long(&self) -> f32 {
        self.middle(0.0).distance(self.middle(1.0))
    }

    /// How far it reaches up, down and aside there.
    pub(super) fn reach(&self, t: f32) -> [f32; 3] {
        let open = open(t, self.ends);
        through(&self.rows, t).map(|own| own * open)
    }

    /// Its skin `t` along it and `round` half turns from the top, `off` further out.
    pub(super) fn at(&self, t: f32, round: f32, off: f32) -> Vec3 {
        let [up, down, wide] = through(&self.rows, t).map(|own| (own + off).max(0.0));
        let open = open(t, self.ends);
        let [_, above] = self.frame();
        let (sin, cos) = crate::det::sin_cos(round * std::f32::consts::PI);
        let bent = |own: f32| own.abs().det_powf(2.0 / self.square);
        let high = if cos >= 0.0 { up } else { -down } * bent(cos);
        let aside = if round <= 0.0 || round >= 1.0 {
            0.0
        } else {
            wide * bent(sin)
        };
        // Further out it is longer too.
        let long = self.long();
        let along = self.frame()[0] * (t * 2.0 - 1.0) * off.max(-0.2 * long);
        self.middle(t) + along + (above * high + Vec3::X * aside) * open
    }
}
