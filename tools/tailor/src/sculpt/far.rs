//! Clothes of other places and other times.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use super::body::{Arm, Body, bell, ss};
use super::cloth::{Folds, Hang, Neck, back, belt, cord, fall, flutes, front, hang, shell, skirt};
use super::form::{Form, edge, field, join};
use super::overs::over_belt;

/// Cloth wrapped across the front, the left side over the right as the living
/// wear it: how the two edges run, as the wearer's own left has it.
#[derive(Clone, Copy)]
struct Crossed {
    neck: Neck,
    /// Where the two edges meet on the midline, and how steeply they run.
    meet: f32,
    slope: f32,
    /// How far over the edge runs at most, and from where on it hangs down.
    over: f32,
    sash: f32,
}

impl Crossed {
    /// How far to the left the left edge lies; to the right of the midline it
    /// is below nought.
    fn runs(&self, y: f32) -> f32 {
        if y > self.meet {
            (self.slope * (y - self.meet)).min(0.075)
        } else {
            (self.slope * (y - self.meet)).max(-self.over)
        }
    }
    /// Above nought in the opening, and so far below it elsewhere; the edge
    /// that the other side hides does not count.
    fn open(&self, p: Vec3) -> f32 {
        let hole = self.neck.hole(p);
        if p.z < 0.0 {
            return hole;
        }
        let across = (1.0 + self.slope * self.slope).sqrt().recip();
        let left = p.x - self.runs(p.y);
        let own = if left > 0.0 {
            left
        } else {
            -p.x - self.runs(p.y)
        };
        hole.max(-own * across)
    }
    /// How far under the left side's edge a place on the right lies: below
    /// nought on the left side itself.
    fn under(&self, p: Vec3) -> f32 {
        if p.z < 0.0 {
            return -1.0;
        }
        self.runs(p.y.min(self.meet)) - p.x
    }
}

/// A sleeve that hangs from the arm as a flat bag, `deep` metres down from it,
/// between two places on the arm. It hangs behind the arm: beside the body
/// there is no room.
fn bag(line: &Arm, p: Vec3, [from, to]: [f32; 2], deep: f32, wide: f32) -> f32 {
    /// Which way it hangs, as the arm counts its angles.
    const WAY: f32 = 118.0;
    let at = line.find(p);
    let turn = at.angle - WAY.to_radians();
    let (u, v) = (at.off * turn.cos(), at.off * turn.sin());
    // Thinner and thinner toward its lower edge.
    let t = (u / deep).clamp(0.0, 1.0);
    let thick = wide + (0.016 - wide) * t.powf(0.8);
    let wave = 0.004 * t * (at.down * 34.0).sin();
    let flat = (v - wave).hypot((u - deep).max(0.0).max(-u)) - thick;
    let along = (from + 0.05 * (1.0 - t) - at.down).max(at.down - to);
    // Round at its lower corners.
    let corner = 0.05;
    let (a, b) = (along + corner, u - deep + corner);
    let round = a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - corner;
    flat.max(round)
}

/// Where on a kimono a place lies: on the sleeve's bag, how far down the arm
/// and off it, or on the skirt, how far round and how high.
enum Place {
    Sleeve(f32, f32),
    Skirt(f32, f32),
}

fn place(line: &Arm, p: Vec3) -> Place {
    if p.x.abs() > 0.25 && p.y > 0.62 {
        let at = line.find(p);
        Place::Sleeve(at.down, at.off)
    } else {
        Place::Skirt(p.x.atan2(p.z), p.y)
    }
}

/// A blossom of five petals, below nought on it, with a bare heart.
fn blossom(q: Vec2, r: f32) -> f32 {
    let (far, turn) = (q.length(), q.x.atan2(q.y));
    let petals = 0.66 + 0.34 * (turn * 2.5).cos().abs().sqrt();
    (far - r * petals).max(r * 0.17 - far)
}

/// A kimono: a straight column of cloth to the ankle, wrapped left over right,
/// deep square sleeves, and a broad stiff sash with its drum of a knot behind.
pub fn kimono(b: &Body) -> Vec<Form> {
    const UNDER: usize = 2;
    const SASH: usize = 3;
    const CORD: usize = 4;
    const DEEP: usize = 5;
    /// Blossoms on the skirt: how far round it, how high and how large.
    const STREWN: [[f32; 3]; 12] = [
        [0.120, 0.230, 0.036],
        [0.205, 0.330, 0.026],
        [0.060, 0.360, 0.018],
        [0.300, 0.190, 0.028],
        [-0.150, 0.170, 0.028],
        [0.010, 0.160, 0.020],
        [0.230, 0.455, 0.018],
        [-0.420, 0.280, 0.036],
        [0.480, 0.230, 0.032],
        [0.560, 0.360, 0.024],
        [-0.560, 0.180, 0.024],
        [0.400, 0.330, 0.018],
    ];
    let (hip, neck) = (b.hip(), b.neck());
    let low = 0.100;
    let sash = [hip + 0.085, hip + 0.245];
    let line = b.arm.clone();
    let long = line.wrist - 0.030;
    let upper = hang(
        b,
        &Hang {
            lean: [0.05, 0.10, 0.06],
            hull: 0.97,
            low: -0.10,
            ease: vec![(-0.10, 0.030), (0.10, 0.020), (0.30, 0.022), (0.47, 0.015)],
            top: 0.0125,
            sleeve: vec![
                (0.0, 0.014, 0.022),
                (0.4, 0.018, 0.030),
                (1.0, 0.022, 0.030),
            ],
            least: over_belt(b),
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.232, 0.205),
            (0.45, 0.222, 0.176),
            (0.75, 0.208, 0.152),
            (hip, 0.194, 0.138),
        ],
        0.014,
        5.0,
        0.0060,
    );
    let arm = line.clone();
    let w = field(move |p| {
        let below = ss(hip + 0.12, hip + 0.00, p.y);
        let mut d = 0.0;
        if below < 1.0 {
            let mut own = upper(p);
            if p.x.abs() > 0.20 {
                own = join(own, bag(&arm, p, [0.130, long + 0.16], 0.235, 0.048), 0.03);
            }
            d += own * (1.0 - below);
        }
        if below > 0.0 {
            let mut own = falls(p);
            if p.x.abs() > 0.24 && p.y > 0.62 {
                own = own.min(bag(&arm, p, [0.130, long + 0.16], 0.235, 0.048));
            }
            d += own * below;
        }
        d
    });
    let cross = Crossed {
        neck: Neck::new(b, -0.004, [0.092, 0.098], 0.012),
        meet: neck.y - 0.150,
        slope: 0.46,
        over: 0.105,
        sash: sash[0],
    };
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0050);
    let hem = move |p: Vec3| low + 0.012 * ss(-0.02, 0.12, p.z) * ss(0.10, -0.12, p.x);
    let w = field(move |p| {
        let d = w(p) - folds.at(p);
        if d.abs() > 0.02 || p.x.abs() > 0.22 {
            return d;
        }
        let inside = -cross.open(p);
        // The collar: a folded band all the way down to the sash.
        let on = if p.y > cross.sash { 1.0 } else { 0.0 };
        let band = 0.0032 * ss(0.012, 0.0145, inside) * ss(0.064, 0.060, inside);
        let seam = 0.0016 * bell((inside - 0.0640) / 0.0022);
        // The left side lies over the right.
        let under = cross.under(p);
        let step = (0.0046 * ss(0.0010, -0.0010, under) - 0.0020 * bell((under - 0.003) / 0.003))
            * ss(0.0, 0.03, p.z);
        d - on * (band - seam) - step
    });
    let mut f = Form::new(
        Vec3::new(-0.68, low - 0.03, -0.34),
        Vec3::new(0.68, neck.y + 0.10, 0.34),
        0.0028,
    );
    {
        let arm = line.clone();
        shell(&mut f, &w, 0.0080, move |p| {
            let end = if p.x.abs() > 0.26 && p.y > 0.55 {
                // Longer at its lower corner, which hangs past the hand.
                let at = arm.find(p);
                let back = ss(0.05, 0.25, at.off);
                at.down - long - 0.120 * back
            } else {
                -1.0
            };
            cross.open(p).max(hem(p) - p.y).max(end)
        });
    }
    // The white collar of what is worn beneath.
    f.paint(UNDER, move |p| {
        if p.y > cross.sash && p.x.abs() < 0.22 {
            // It goes under the left side where the two meet.
            -cross.open(p) - 0.0125 * ss(cross.meet - 0.012, cross.meet + 0.030, p.y) + 0.0004
        } else {
            1.0
        }
    });
    // Toward the hems the cloth is dyed deeper, up to a line like far hills,
    // and blossoms in the colour of the sash are strewn over it.
    {
        let arm = line.clone();
        f.paint(DEEP, move |p| match place(&arm, p) {
            Place::Sleeve(_, u) => 0.150 - u,
            Place::Skirt(a, y) => {
                y - 0.250 - 0.050 * (a * 2.0 + 0.7).sin() - 0.022 * (a * 5.0).cos()
            }
        });
        let arm = line.clone();
        f.paint(SASH, move |p| {
            let (at, own): (Vec2, &[[f32; 3]]) = match place(&arm, p) {
                Place::Sleeve(t, u) => (
                    Vec2::new(t, u),
                    &[
                        [0.33, 0.165, 0.030],
                        [0.41, 0.105, 0.020],
                        [0.24, 0.125, 0.018],
                    ],
                ),
                Place::Skirt(a, y) => (Vec2::new(a * 0.215, y), &STREWN),
            };
            own.iter()
                .map(|&[x, y, r]| blossom(at - Vec2::new(x, y), r))
                .fold(1.0, f32::min)
        });
    }
    // The edge of the left side has its shadow, or nobody would see it.
    f.paint(DEEP, move |p| {
        if p.y < cross.sash && p.z > 0.0 {
            (cross.under(p) - 0.0035).abs() - 0.0045
        } else {
            1.0
        }
    });
    // The sash is stiff and hides the waist: a drum, not a scarf.
    let own = w.clone();
    f.add(SASH, 0.0, move |p| {
        let mid = (p.y - (sash[0] + sash[1]) * 0.5).abs();
        let fold = 0.0012 * bell((p.y - sash[0] - 0.118) / 0.0022);
        belt(own(p) + fold, p, p.y, sash, 0.0100 - 0.10 * mid * mid)
    });
    // Its knot: a flat drum on the back, open below, with its tail under it.
    let belted = |angle: f32, y: f32, lift: f32| {
        let (s, c) = angle.to_radians().sin_cos();
        let out = Vec3::new(s, 0.0, c);
        // From inside of where the arms hang.
        fall(&w, Vec3::new(0.0, y, 0.01) + out * 0.255, -out, lift)
    };
    let behind = belted(180.0, sash[1] - 0.060, 0.010);
    let drum = behind + Vec3::new(0.0, -0.020, -0.022);
    f.add(SASH, 0.004, move |p| {
        let q = p - drum;
        let bulge = 0.020 * (1.0 - (q.x / 0.13).powi(2)).max(0.0);
        let (x, y) = (q.x.abs() - 0.118, q.y.abs() - 0.098);
        edge(x.max(-0.05), y, 0.012).max(edge(
            q.z.abs() - 0.024 - bulge * f32::from(u8::from(q.z < 0.0)),
            x.max(y),
            0.012,
        ))
    })
    .near(drum, 0.20);
    f.add(SASH, 0.002, move |p| {
        let q = p - drum - Vec3::new(0.0, -0.118, 0.014);
        edge(
            q.z.abs() - 0.0055,
            (q.x.abs() - 0.095).max(q.y.abs() - 0.050),
            0.005,
        )
    })
    .near(drum + Vec3::new(0.0, -0.118, 0.0), 0.14);
    // The cord round the middle of it, tied in front.
    let level = (sash[0] + sash[1]) * 0.5 - 0.004;
    let ring: Vec<Vec3> = (0..=72)
        .map(|i| {
            let angle = i as f32 * 5.0;
            let p = belted(angle, level, 0.0125);
            let off = (p.x - drum.x).abs();
            if p.z < 0.0 && off < 0.13 {
                p.with_z(drum.z - 0.046 + 0.9 * (off - 0.09).max(0.0))
            } else {
                p
            }
        })
        .collect();
    let middle = Vec3::new(0.0, level, 0.0);
    f.add(CORD, 0.0, move |p| {
        if (p.y - level).abs() > 0.02 || p.x.abs() > 0.24 {
            return 0.02;
        }
        let twist = 0.0006 * ((p.x.atan2(p.z) * 24.0 + p.y / 0.008) * TAU * 0.5).cos();
        cord(&ring, p) - 0.0052 - twist
    })
    .near(middle, 0.40);
    let tied = belted(0.0, level, 0.0135);
    f.add(CORD, 0.002, move |p| {
        let q = (p - tied) / Vec3::new(0.017, 0.0105, 0.0085);
        (q.length() - 1.0) * 0.0085
    })
    .near(tied, 0.03);
    vec![f]
}

/// A poncho: one woven square with a hole for the head, a corner before and a
/// corner behind, striped along its edges and fringed all round.
pub fn poncho(b: &Body) -> Vec<Form> {
    const FRINGE: usize = 2;
    const PALE: usize = 3;
    const DARK: usize = 4;
    /// How long the fringe is, and how far apart its strands stand.
    const LONG: f32 = 0.055;
    const STRAND: f32 = 0.034;
    let (hip, neck, arm) = (b.hip(), b.neck(), b.shoulder());
    let line = b.arm.clone();
    let trunk = hang(
        b,
        &Hang {
            lean: [0.0, 0.0, 0.0],
            hull: 1.0,
            low: -0.22,
            ease: vec![(-0.20, 0.050), (0.10, 0.042), (0.30, 0.032), (0.47, 0.018)],
            top: 0.0165,
            sleeve: vec![(0.0, 0.0165, 0.030), (1.0, 0.0200, 0.030)],
            least: over_belt(b),
        },
    );
    // Where the corner before and behind ends, and how steeply the edges run
    // up from it to where they cross the arms.
    let (tip, rise) = (hip - 0.190, 0.86);
    let edge = move |p: Vec3| {
        (p.y - tip - rise * p.x.abs().hypot(0.030) + rise * 0.030) / (1.0 + rise * rise).sqrt()
    };
    let slope = 0.84;
    let reach = line.clone();
    let w = field(move |p| {
        let own = trunk(p);
        // Between the arms and the trunk it hangs as one cloth: a tent.
        let down = (arm.y + 0.058 - p.y).max(0.0);
        let x = (arm.x + down / slope).min(0.62);
        let z = 0.100 + 0.055 * ss(0.0, 0.30, down) - 0.010 * ss(0.3, 0.6, down);
        let (a, c) = (p.x.abs() / x, (p.z + 0.006) / z);
        let g = a.hypot(c).max(1e-3);
        let tent = (g - 1.0) * g / (a / x).hypot(c / z).max(1e-3) * 0.85;
        let tent = tent.max(p.y - arm.y - 0.02);
        let at = reach.find(p);
        // The arms are not in it farther down than it reaches.
        let own = if p.x.abs() > 0.30 && at.down > 0.46 {
            own.max(at.down - 0.46)
        } else {
            own
        };
        let all = join(own, tent, 0.05);
        // A few big folds that fall from the shoulders, deeper toward the edge.
        let q = p.x.abs().atan2(p.z);
        let deep = 0.013 * ss(arm.y + 0.01, hip, p.y);
        all - deep * ((q * 7.0 + 0.5).cos() + 0.4 * (q * 11.0).sin())
    });
    let mut folds = Folds::default();
    for (y, sag, high) in [(0.075, 0.060, 0.0075), (0.150, 0.085, 0.0085)] {
        for side in [front, back] {
            let fold: Vec<Vec3> = (0..5)
                .map(|i| {
                    let u = i as f32 / 4.0 * 2.0 - 1.0;
                    side(&w, u * 0.150, arm.y - y - sag * (1.0 - u * u), 0.0)
                })
                .collect();
            folds.add(&fold, high, 0.017, 2);
        }
    }
    let n = Neck::new(b, 0.002, [0.090, 0.102], 0.022);
    let w = field(move |p| {
        let d = w(p) - folds.at(p);
        if d.abs() > 0.02 {
            return d;
        }
        // Heavier at its seams: the band round the neck, and where the fringe
        // is knotted.
        d - 0.0030 * ss(0.024, 0.020, -n.hole(p)) - 0.0030 * bell((edge(p) - LONG - 0.005) / 0.006)
    });
    let mut f = Form::new(
        Vec3::new(-0.60, tip - 0.03, -0.32),
        Vec3::new(0.60, neck.y + 0.10, 0.34),
        0.0028,
    );
    shell(&mut f, &w, 0.0080, move |p| {
        let off = edge(p);
        // The strands of the fringe, a little ragged.
        let along = p.x.abs() * (1.0 + rise * rise).sqrt() / STRAND;
        let gap = (0.33 - (along.rem_euclid(1.0) - 0.5).abs()) * STRAND;
        let ragged = 0.006 * (along.floor() * 2.4).sin();
        n.hole(p).max(ragged - off).max((-gap).min(LONG - off))
    });
    f.paint(FRINGE, move |p| edge(p) - LONG);
    f.paint(FRINGE, move |p| -n.hole(p) - 0.022);
    // Its stripes run beside its edges, broad and narrow.
    for (region, from, to) in [
        (FRINGE, 0.080, 0.112),
        (PALE, 0.120, 0.132),
        (DARK, 0.140, 0.190),
        (PALE, 0.198, 0.210),
        (FRINGE, 0.218, 0.240),
        (DARK, 0.300, 0.314),
        (PALE, 0.322, 0.334),
    ] {
        f.paint(region, move |p| (from - edge(p)).max(edge(p) - to));
    }
    vec![f]
}

/// A shirt of mail to the thigh with sleeves to the elbow, and over it a
/// tabard open at the sides, gathered by a broad belt.
pub fn mail(b: &Body) -> Vec<Form> {
    const TABARD: usize = 2;
    const HIDE: usize = 3;
    const STEEL: usize = 4;
    const BORDER: usize = 5;
    let (hip, neck, arm) = (b.hip(), b.neck(), b.shoulder());
    let line = b.arm.clone();
    let (waist, hem, low) = (hip + 0.105, hip - 0.215, hip - 0.400);
    let w = hang(
        b,
        &Hang {
            lean: [0.10, 0.30, 0.18],
            hull: 0.96,
            low: -0.40,
            ease: vec![
                (-0.40, 0.085),
                (-0.20, 0.062),
                (-0.02, 0.038),
                (0.085, 0.020),
                (0.125, 0.020),
                (0.170, 0.032),
                (0.30, 0.024),
                (0.47, 0.014),
            ],
            top: 0.0125,
            sleeve: vec![
                (0.0, 0.0130, 0.022),
                (0.30, 0.0130, 0.024),
                (0.60, 0.0130, 0.027),
            ],
            least: over_belt(b),
        },
    );
    let w = field(move |p| {
        let q = p.x.atan2(p.z);
        let below = ss(waist - 0.02, low, p.y);
        let above = ss(waist + 0.13, waist + 0.045, p.y) * ss(waist + 0.006, waist + 0.032, p.y);
        w(p) - 0.0150 * below * flutes(q, 7.0) - 0.0036 * above * flutes(q, 13.0)
    });
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0055);
    let w = field(move |p| w(p) - folds.at(p));
    let n = Neck::new(b, 0.0, [0.088, 0.096], 0.030);
    let mut f = Form::new(
        Vec3::new(-0.52, low - 0.03, -0.30),
        Vec3::new(0.52, neck.y + 0.10, 0.32),
        0.0027,
    );
    let long = line.elbow + 0.020;
    {
        // Mail hangs heavy: its edges run in points.
        let teeth = |along: f32| 0.010 * ((along * TAU).sin().abs() - 0.5);
        let line = line.clone();
        shell(&mut f, &w, 0.0085, move |p| {
            let round = p.x.atan2(p.z);
            let end = if p.x.abs() > 0.20 && p.y > hip {
                let at = line.find(p);
                if at.off - at.reach < 0.12 {
                    at.down - long + teeth(at.angle * 5.0 / TAU)
                } else {
                    -1.0
                }
            } else {
                -1.0
            };
            n.hole(p)
                .max(hem + teeth(round * 12.0 / TAU) - p.y)
                .max(end)
        });
    }
    // The tabard: a long cloth before and behind, a little wider below.
    let cut = Neck::new(b, 0.0, [0.104, 0.122], 0.008);
    let wide = move |y: f32| 0.120 + 0.105 * ((arm.y - y) / (arm.y - low)).max(0.0);
    let side = move |p: Vec3| {
        let foot = low + 0.006 * (p.x * 40.0).cos();
        (p.x.abs() - wide(p.y)).max(foot - p.y).max(cut.hole(p))
    };
    let own = w.clone();
    let tabard = field(move |p| own(p) - 0.0115 - 0.0022 * bell((side(p) + 0.006) / 0.005));
    let own = tabard.clone();
    f.add(TABARD, 0.0, move |p| {
        // Laid on the mail without a gap: a slit would be all holes.
        let d = own(p);
        edge(d, (-d - 0.0150).max(side(p)), 0.0028)
    });
    let own = tabard.clone();
    f.paint(TABARD, move |p| {
        (own(p) + 0.0050)
            .max(side(p) - 0.002)
            .max(p.y - hem + 0.012)
    });
    // Its border and its device: a star over a chevron.
    let own = tabard.clone();
    f.paint(BORDER, move |p| {
        let off = -side(p);
        if off > -0.004 && own(p) > -0.0040 {
            off - 0.020
        } else {
            1.0
        }
    });
    let breast = arm.y - 0.165;
    let own = tabard.clone();
    f.paint(BORDER, move |p| {
        if p.z < 0.0 || own(p) < -0.004 {
            return 1.0;
        }
        let (x, y) = (p.x.abs(), p.y - breast);
        let star = ((x / 0.055).powf(0.60) + (y.abs() / 0.066).powf(0.60) - 1.0) * 0.03;
        let bars = ((p.y - hip + 0.185 + 0.55 * x).abs() - 0.014)
            .min((p.y - hip + 0.235 + 0.55 * x).abs() - 0.014);
        star.min(bars)
    });
    // The belt over both.
    let own = w.clone();
    let strap = move |p: Vec3| {
        let on = ss(wide(waist) + 0.012, wide(waist) - 0.012, p.x.abs());
        own(p) - 0.0115 * on
    };
    let band = strap.clone();
    f.add(HIDE, 0.0010, move |p| {
        belt(band(p), p, p.y, [waist - 0.025, waist + 0.025], 0.0065)
    });
    let band = strap.clone();
    f.add(HIDE, 0.0010, move |p| {
        let (x, y) = (p.x + 0.050 + 0.06 * (waist - p.y), p.y - waist);
        edge(
            (band(p) - 0.0090).max(-0.002 - band(p)),
            (x.abs() - 0.0175).max(y - 0.010).max(-0.190 - y).max(-p.z),
            0.0020,
        )
    });
    f.add(STEEL, 0.0, move |p| {
        let (x, y) = ((p.x - 0.006).abs(), (p.y - waist).abs());
        let ring = edge(x - 0.036, y - 0.034, 0.008).max(-edge(x - 0.025, y - 0.023, 0.005));
        let pin = (y - 0.0030).max(x - 0.034);
        edge(
            (strap(p) - 0.0115).max(0.002 - strap(p)),
            ring.min(pin).max(-p.z),
            0.0020,
        )
    });
    vec![f]
}

/// The jacket of a martial art: thick cotton to the thigh, wrapped left over
/// right with a broad stitched collar, wide sleeves that end short of the
/// wrist, and a belt tied in front.
pub fn gi(b: &Body) -> Vec<Form> {
    const BAND: usize = 2;
    const BELT: usize = 3;
    let (hip, neck) = (b.hip(), b.neck());
    let line = b.arm.clone();
    let (waist, low) = (hip + 0.060, hip - 0.190);
    let w = hang(
        b,
        &Hang {
            lean: [0.04, 0.12, 0.08],
            hull: 0.97,
            low: low - hip,
            ease: vec![
                (low - hip, 0.056),
                (-0.03, 0.030),
                (0.040, 0.020),
                (0.080, 0.020),
                (0.140, 0.036),
                (0.30, 0.028),
                (0.47, 0.016),
            ],
            top: 0.0130,
            sleeve: vec![
                (0.0, 0.0150, 0.026),
                (0.45, 0.0220, 0.046),
                (0.85, 0.0280, 0.060),
            ],
            least: over_belt(b),
        },
    );
    let w = field(move |p| {
        let q = p.x.atan2(p.z);
        let below = ss(waist - 0.02, low, p.y);
        let above = ss(waist + 0.14, waist + 0.045, p.y) * ss(waist + 0.006, waist + 0.032, p.y);
        w(p) - 0.0065 * below * flutes(q, 6.0) - 0.0038 * above * flutes(q, 12.0)
    });
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0070);
    folds.sleeve(b, &w, 0.0065);
    let cross = Crossed {
        neck: Neck::new(b, -0.002, [0.090, 0.098], 0.020),
        meet: neck.y - 0.215,
        slope: 0.37,
        over: 0.085,
        sash: low - 0.1,
    };
    let long = line.wrist * 0.80;
    let arms = line.clone();
    let w = field(move |p| {
        let mut d = w(p) - folds.at(p);
        if d.abs() > 0.02 {
            return d;
        }
        let at = arms.find(p);
        if p.x.abs() > 0.22 && p.y > hip && at.off - at.reach < 0.10 {
            // The seam of the hem of the sleeve.
            return d - 0.0014 * ss(long - 0.032, long - 0.030, at.down);
        }
        let inside = -cross.open(p);
        // The collar: thick, and sewn through in rows.
        let rows = 0.0010 * bell(((inside / 0.0125).fract() - 0.5) / 0.20);
        d -= (0.0056 - rows) * ss(0.052, 0.0485, inside) - 0.0014 * bell((inside - 0.054) / 0.0024);
        let under = cross.under(p);
        d -= (0.0048 * ss(0.0010, -0.0010, under) - 0.0022 * bell((under - 0.003) / 0.003))
            * ss(0.0, 0.03, p.z);
        d + 0.0012 * bell((p.y - low - 0.030) / 0.0024)
    });
    let mut f = Form::new(
        Vec3::new(-0.66, low - 0.03, -0.27),
        Vec3::new(0.66, neck.y + 0.10, 0.30),
        0.0027,
    );
    {
        let arms = line.clone();
        shell(&mut f, &w, 0.0085, move |p| {
            let end = if p.x.abs() > 0.22 && p.y > hip - 0.30 {
                arms.along(p) - long
            } else {
                -1.0
            };
            // Slit at the sides, so that one can kick.
            let slit = (0.002 + 0.10 * (low + 0.105 - p.y) - (p.z + 0.005).abs())
                .min(p.y.mul_add(-1.0, low + 0.105))
                .min(p.x.abs() - 0.10);
            cross.open(p).max(low - p.y).max(end).max(slit)
        });
    }
    let own = w.clone();
    f.paint(BAND, move |p| {
        if p.x.abs() < 0.22 && own(p) > -0.004 {
            -cross.open(p) - 0.0510
        } else {
            1.0
        }
    });
    let own = w.clone();
    f.add(BELT, 0.0010, move |p| {
        let two = 0.0016 * bell((p.y - waist) / 0.0024);
        belt(own(p) + two, p, p.y, [waist - 0.022, waist + 0.022], 0.0075)
    });
    // Tied in front: a flat knot, and two ends that stand a little apart.
    let knot = front(&w, 0.0, waist, 0.011);
    f.add(BELT, 0.003, move |p| {
        let q = p - knot;
        let (x, y) = (q.x.abs(), q.y - 0.15 * q.x);
        edge(
            q.z.abs() - 0.0080 - 0.004 * bell(x / 0.014),
            (x - 0.030 + 0.25 * y.abs()).max(y.abs() - 0.021),
            0.006,
        )
    })
    .near(knot, 0.05);
    for (side, x1, long) in [(1.0f32, 0.088, 0.250), (-1.0, 0.072, 0.225)] {
        let own = w.clone();
        f.sheet(BELT, 0.002, 0.0034, [30, 6], move |u, v| {
            let x = side * (0.014 + (x1 - 0.014) * u.powf(0.8)) + (v - 0.5) * 0.041;
            let y = waist - 0.008 - long * u + side * (v - 0.5) * 0.014 * (1.0 - u);
            front(&own, x, y, 0.0085 + 0.006 * (1.0 - u))
        });
    }
    vec![f]
}

/// A sari: one long cloth, wrapped to the ankle and pleated in front, then
/// drawn round the right side and across the breast, over the left shoulder,
/// and hanging down behind to the knee. A close top is worn beneath it.
pub fn sari(b: &Body) -> Vec<Form> {
    const BORDER: usize = 2;
    const LINE: usize = 3;
    let (hip, arm) = (b.hip(), b.shoulder());
    let (waist, low) = (hip + 0.110, 0.070);
    let upper = hang(
        b,
        &Hang {
            lean: [0.22, 0.46, 0.30],
            hull: 0.80,
            low: -0.06,
            ease: vec![(0.0, 0.026), (0.14, 0.018), (0.30, 0.0175), (0.45, 0.014)],
            top: 0.0125,
            sleeve: vec![(0.0, 0.0125, 0.0150)],
            least: over_belt(b),
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.255, 0.225),
            (0.45, 0.225, 0.185),
            (0.70, 0.200, 0.150),
            (hip, 0.186, 0.128),
        ],
        0.0100,
        5.0,
        0.0060,
    );
    // The upper edge on the right side runs down from the midline to under
    // the arm; the left has it hidden under the part over the shoulder.
    let top = move |p: Vec3| arm.y - 0.112 - 0.24 * p.x.abs();
    let w = field(move |p| {
        let below = ss(waist + 0.02, waist - 0.09, p.y);
        let mut d = 0.0;
        if below < 1.0 {
            d += upper(p) * (1.0 - below);
        }
        if below > 0.0 {
            d += falls(p) * below;
        }
        if p.z > 0.0 && p.y < waist {
            // The pleats, folded to the left and tucked in at the middle.
            let open = (waist - p.y) / (waist - low);
            let wide = 0.050 + 0.060 * open;
            let u = p.x / wide;
            let on = ss(1.10, 0.80, u.abs()) * ss(0.0, 0.06, open);
            let turn = u * 1.75 * TAU;
            let fold = (turn + 0.55 * turn.sin()).cos();
            d -= on * (0.0060 + (0.0050 + 0.0075 * open) * fold);
        }
        if p.y > waist {
            // Drawn across the breast it lies in folds that all run up to the
            // left shoulder.
            let along = p.y - arm.y - 0.62 * p.x;
            let run = (along / 0.040 * TAU).cos();
            d -= 0.0030 * run * ss(waist, waist + 0.05, p.y) * ss(-0.02, 0.04, p.z);
        }
        d
    });
    let mut f = Form::new(
        Vec3::new(-0.33, low - 0.03, -0.30),
        Vec3::new(0.33, arm.y + 0.04, 0.32),
        0.0027,
    );
    shell(&mut f, &w, 0.0070, move |p| {
        (p.y - top(p)).max(low - p.y).max(p.x.abs() - 0.29)
    });
    f.paint(BORDER, move |p| {
        (p.y - low - 0.062).min(top(p) - p.y - 0.032)
    });
    f.paint(LINE, move |p| (p.y - low - 0.078).abs() - 0.0042);
    f.paint(LINE, move |p| (top(p) - p.y - 0.044).abs() - 0.0038);

    // Over the shoulder: a sheet of its own, on the left alone.
    let over = {
        let w = w.clone();
        let skin = b.flesh(true);
        // Over the round of the shoulder there is only the body to lie on.
        field(move |p| join(w(p), skin(p) - 0.0150, 0.01))
    };
    let turn = Vec3::new(0.0, arm.y - 0.090, -0.015);
    let last = 0.560;
    let lay = move |u: f32, v: f32, lift: f32| -> Vec3 {
        // Along it: from the midline, where it goes on what is drawn round the
        // right side, up to the shoulder, over it, and down the back.
        let (a, c) = (0.30, 0.46);
        let up = (u / a).min(1.0);
        let shoulder = 0.050 + 0.108 * v;
        if u < a {
            let from = arm.y - 0.112 - (0.112 + arm.y - turn.y) * v;
            let bent = up + 0.10 * (up * PI).sin() * (0.5 - v);
            front(
                &over,
                0.003 + (shoulder - 0.003) * up,
                from + (turn.y - from) * bent,
                lift,
            )
        } else if u < c {
            let angle = (90.0 - 180.0 * (u - a) / (c - a)).to_radians();
            let out = Vec3::new(0.0, angle.cos(), angle.sin());
            fall(&over, turn.with_x(shoulder) + out * 0.34, -out, lift)
        } else {
            // Below the shoulder blades it hangs by itself, wider than the
            // waist it passes.
            let down = (u - c) / (1.0 - c);
            let x = shoulder - 0.020 * down + 0.055 * down * v;
            let y = turn.y + (last - turn.y) * down;
            let trunk = fall(&over, Vec3::new(0.27, y, -0.02), Vec3::NEG_X, lift).x;
            // Below the armpit the arm is in the way of that measure.
            back(&over, x.min(0.80 * trunk).min(0.120), y, lift).with_x(x)
        }
    };
    let folded = move |u: f32, v: f32| {
        // Its pleats spread toward the free end.
        let deep = 0.0036 + 0.0050 * ss(0.5, 1.0, u);
        // It comes out of the cloth beneath it at the midline.
        ss(0.0, 0.10, u) * (0.0105 + deep * (v * 4.0 * TAU + 0.6).cos()) - 0.0020
    };
    let mut g = Form::new(
        Vec3::new(-0.01, last - 0.04, -0.34),
        Vec3::new(0.26, arm.y + 0.12, 0.30),
        0.0026,
    );
    for (region, k, from, to) in [
        (0, 0.0, 0.0, 1.0),
        (BORDER, 0.0, 0.0, 0.16),
        (LINE, 0.0, 0.19, 0.225),
    ] {
        let lift = if region == 0 { 0.0 } else { 0.0009 };
        let lay = lay.clone();
        g.sheet(region, k, 0.0034, [110, 26], move |u, v| {
            let v = from + (to - from) * v;
            lay(u, v, folded(u, v) + lift)
        });
    }
    // The end is all border, with lines across it.
    for (region, from, to) in [
        (BORDER, 0.880, 1.0),
        (LINE, 0.845, 0.857),
        (LINE, 0.925, 0.937),
    ] {
        let lift = if region == LINE { 0.0018 } else { 0.0012 };
        let lay = lay.clone();
        g.sheet(region, 0.0, 0.0034, [20, 26], move |u, v| {
            let u = from + (to - from) * u;
            lay(u, v, folded(u, v) + lift)
        });
    }
    vec![f, g]
}
