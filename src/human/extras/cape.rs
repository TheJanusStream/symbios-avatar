//! What hangs from the shoulders: capes, a torn cloak, a mantle with a collar
//! of fur, and a scarf whose ends blow.
//!
//! The cloth is laid over whatever is worn on the back and falls free from
//! the shoulder blades down on three chains of springs, so it swings late in
//! a turn, streams out behind a runner and lifts in a jump.

use glam::Vec3;

use super::make::{chance, horn, mirrored, ramp, sheet, turned};
use super::seat::{Body, Seat};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::{Influence, Moving, Role};

const CLOTH: &[(Slider, &str)] = &[
    (Slider::Size, "Fullness"),
    (Slider::Length, "Length"),
    (Slider::Spread, "Off the back"),
    (Slider::Curve, "Folds"),
    (Slider::Detail, "Collar"),
];

const TORN: &[(Slider, &str)] = &[
    (Slider::Size, "Fullness"),
    (Slider::Length, "Length"),
    (Slider::Spread, "Off the back"),
    (Slider::Curve, "Folds"),
    (Slider::Detail, "Tears"),
];

const SCARF: &[(Slider, &str)] = &[
    (Slider::Size, "Thickness"),
    (Slider::Length, "Ends' length"),
    (Slider::Width, "Ends' breadth"),
    (Slider::Spread, "Off the back"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 0.0,
        sliders,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "cape",
        label: "Capes and scarves",
        group: "Back",
        styles: &[
            style(
                "hero",
                "Hero's cape",
                [[0.66, 0.07, 0.09], [0.90, 0.66, 0.24]],
                CLOTH,
            ),
            style(
                "tattered",
                "Tattered cloak",
                [[0.17, 0.17, 0.20], [0.42, 0.40, 0.38]],
                TORN,
            ),
            style(
                "royal",
                "Royal mantle",
                [[0.30, 0.09, 0.40], [0.94, 0.92, 0.88]],
                CLOTH,
            ),
            style(
                "scarf",
                "Long scarf",
                [[0.80, 0.32, 0.12], [0.95, 0.80, 0.50]],
                SCARF,
            ),
        ],
    },
    grow,
};

/// The joint everything here hangs on.
const UPPER_CHEST: usize = 7;

/// How many springs each chain has.
const LINKS: usize = 4;

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    // A scarf goes over a cape, but a second cape would hang in the first.
    let scarfed = piece.style.name == "scarf";
    if std::mem::replace(&mut grown.draped[usize::from(scarfed)], true) {
        return;
    }
    if scarfed {
        scarf(piece, body, grown);
    } else {
        cape(piece, body, grown);
    }
}

/// Where the first three rows of a cape lie on the reference body, from the
/// spine to the front edge: round the neck to a clasp under the collarbone,
/// over the top of the shoulder, and across the blade.
const LAID: [[(f32, Vec3); 4]; 3] = [
    [
        (0.0, Vec3::new(0.0, 1.505, -0.060)),
        (0.40, Vec3::new(0.060, 1.503, -0.046)),
        (0.75, Vec3::new(0.090, 1.488, 0.012)),
        (1.0, Vec3::new(0.074, 1.448, 0.064)),
    ],
    [
        (0.0, Vec3::new(0.0, 1.455, -0.068)),
        (0.40, Vec3::new(0.070, 1.463, -0.074)),
        (0.75, Vec3::new(0.132, 1.480, 0.006)),
        (1.0, Vec3::new(0.128, 1.408, 0.074)),
    ],
    [
        (0.0, Vec3::new(0.0, 1.385, -0.080)),
        (0.40, Vec3::new(0.085, 1.390, -0.095)),
        (0.75, Vec3::new(0.172, 1.446, -0.062)),
        (1.0, Vec3::new(0.196, 1.428, 0.018)),
    ],
];

/// The last row of the cloth that lies on the wearer: these three, and one
/// between each two of them.
const LAST: usize = 4;

/// The place on such a line.
fn along(line: &[(f32, Vec3); 4], on: f32) -> Vec3 {
    let at = line.iter().rposition(|own| own.0 <= on).unwrap_or(0).min(2);
    let ((from, a), (to, b)) = (line[at], line[at + 1]);
    a.lerp(b, ((on - from) / (to - from)).clamp(0.0, 1.0))
}

/// How far back the wearer reaches, clothes and all, at any height: slices of
/// the trunk and the legs from the floor up.
struct Rear {
    slice: f32,
    back: Vec<f32>,
}

impl Rear {
    fn of(body: &Body) -> Self {
        let slice = 0.04 * body.scale;
        let mut back = vec![0.0f32; 48];
        for (at, place) in body.template.places.iter().enumerate() {
            let point = body.shaped.points[at];
            if place.head || point.x.abs() > 0.19 * body.scale {
                continue;
            }
            let own = &mut back[((point.y / slice).max(0.0) as usize).min(47)];
            let out = body.shaped.normals[at] * body.cloth(at);
            *own = own.min(point.z + out.z);
        }
        Self { slice, back }
    }

    fn at(&self, high: f32) -> f32 {
        let place = (high / self.slice).max(0.0) as usize;
        let near = place.saturating_sub(1)..=(place + 1).min(47);
        self.back[near.start().to_owned().min(47)..=near.end().to_owned()]
            .iter()
            .fold(0.0, |low, &own| low.min(own))
    }
}

/// A chain of springs down a line: its joints, and how far down each hangs.
struct Chain {
    joints: Vec<usize>,
    highs: Vec<f32>,
}

impl Chain {
    fn hang(
        body: &mut Body,
        grown: &mut Grown,
        line: impl Fn(f32) -> Vec3,
        phase: f32,
    ) -> Option<Self> {
        let (mut joints, mut highs) = (Vec::new(), Vec::new());
        let mut parent = UPPER_CHEST;
        for link in 0..=LINKS {
            let at = line(link as f32 / LINKS as f32);
            let role = if link == 0 {
                Role::Helper
            } else {
                Role::Spring
            };
            parent = body.attach(parent, at, role)?;
            joints.push(parent);
            highs.push(at.y);
            if link < LINKS {
                // It breathes a little even in still air.
                grown.moving.push(Moving::swinging(
                    parent,
                    Vec3::X,
                    0.21,
                    0.012 + 0.010 * link as f32,
                    phase - 0.12 * link as f32,
                ));
            }
        }
        Some(Self { joints, highs })
    }

    /// Who carries what hangs at a height: a joint and the next one's share.
    fn carries(&self, high: f32) -> [(usize, f32); 2] {
        for link in 1..=LINKS {
            let (top, low) = (self.highs[link - 1], self.highs[link]);
            if high >= low || link == LINKS {
                // What hangs under a joint goes with it from half way on.
                let on = ((top - high) / (top - low).max(1.0e-4)).clamp(0.0, 1.0);
                let share = ramp(0.35, 1.0, on) * 0.5;
                let before = ramp(0.5, 0.0, on) * 0.5;
                return if on < 0.5 && link > 1 {
                    [
                        (self.joints[link - 1], 1.0 - before),
                        (self.joints[link - 2], before),
                    ]
                } else {
                    [
                        (self.joints[link - 1], 1.0 - share),
                        (self.joints[link], share),
                    ]
                };
            }
        }
        [(self.joints[0], 1.0), (self.joints[0], 0.0)]
    }
}

/// The strongest few of several shares, adding up to one.
fn held(mut all: Vec<(usize, f32)>) -> VertexSkin {
    let mut sums: Vec<(usize, f32)> = Vec::new();
    all.sort_by_key(|own| own.0);
    for (joint, share) in all {
        match sums.last_mut() {
            Some(last) if last.0 == joint => last.1 += share,
            _ => sums.push((joint, share)),
        }
    }
    sums.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    sums.truncate(4);
    let whole: f32 = sums.iter().map(|own| own.1).sum();
    std::array::from_fn(|at| {
        sums.get(at).map_or(
            Influence {
                joint: sums[0].0 as u16,
                weight: 0.0,
            },
            |own| Influence {
                joint: own.0 as u16,
                weight: own.1 / whole.max(f32::EPSILON),
            },
        )
    })
}

fn cape(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    const COLUMNS: usize = 21;
    const ROWS: usize = 14;
    let name = piece.style.name;
    let unit = body.scale;
    let full = piece.grown(Slider::Size, 1.0, 0.16);
    let off = 0.022 * unit * piece.grown(Slider::Spread, 1.0, 0.45);
    let folds = 0.026 * unit * piece.grown(Slider::Curve, 1.0, 0.35);
    let rear = Rear::of(body);
    let shoulder = body.joint(UPPER_CHEST).y + 0.225 * unit;
    let long = (0.98 * piece.grown(Slider::Length, 1.0, 0.18)).clamp(0.40, 1.34) * unit;
    let hem = (shoulder - long).max(0.045 * unit);
    let across = |column: usize| column as f32 / (COLUMNS - 1) as f32 * 2.0 - 1.0;

    // The first rows lie on the shoulders: round the neck, over the
    // shoulders, across the blades.
    let mut laid: Vec<Vec<Seat>> = (0..=LAST)
        .map(|row| {
            let (from, to) = (&LAID[row / 2], &LAID[row.div_ceil(2)]);
            (0..COLUMNS)
                .map(|column| {
                    let u = across(column);
                    let place = along(from, u.abs()).lerp(along(to, u.abs()), 0.5);
                    body.on_body(Vec3::new(place.x * u.signum(), place.y, place.z))
                })
                .collect()
        })
        .collect();
    // Cloth spans the small hollows and seams under it.
    for line in &mut laid {
        let was: Vec<(Vec3, Vec3)> = line.iter().map(|seat| (seat.at, seat.out)).collect();
        for (seat, near) in line[1..].iter_mut().zip(was.windows(3)) {
            seat.at = (near[0].0 + near[1].0 * 2.0 + near[2].0) * 0.25;
            seat.out = (near[0].1 + near[1].1 * 2.0 + near[2].1).normalize_or(near[1].1);
        }
    }
    // From there down it falls straight from the furthest it was held out.
    let blade: f32 = laid[LAST].iter().map(|seat| seat.at.y).sum::<f32>() / COLUMNS as f32;
    let mut depth = Vec::new();
    let mut back = laid[LAST][COLUMNS / 2].at.z.min(rear.at(blade)) - off;
    for row in LAST + 1..ROWS {
        let on = (row - LAST) as f32 / (ROWS - 1 - LAST) as f32;
        let high = blade + (hem - blade) * on;
        back = (back - 0.0125 * unit).min(rear.at(high) - off);
        depth.push((high, back));
    }
    let torn = |column: usize| -> f32 {
        if name != "tattered" {
            return 0.0;
        }
        let deep = 0.10 * piece.grown(Slider::Detail, 1.0, 0.30);
        let own = chance(column * 13 + 7);
        deep * if column.is_multiple_of(2) {
            0.15 * own
        } else {
            0.45 + 0.75 * own
        }
    };
    let place = |row: usize, column: usize, lift: f32| -> Vec3 {
        let u = across(column);
        if row <= LAST {
            let seat = &laid[row][column];
            // Its edge lies down on what it covers.
            let down = 1.0 - 0.5 * ramp(0.75, 1.0, u.abs());
            let stand = [0.011, 0.014, 0.016, 0.018, 0.019][row] * unit * down + lift;
            return seat.at + seat.out * stand;
        }
        let (high, back) = depth[row - LAST - 1];
        let on = (row - LAST) as f32 / (ROWS - 1 - LAST) as f32;
        let wide = (0.200 + 0.090 * on) * unit * (1.0 + (full - 1.0) * (0.3 + 0.7 * on));
        // Folds run down it, deeper toward the hem, no two alike.
        let wave = (u * 10.6).det_cos() * (0.75 + 0.5 * (u * 3.1 + 0.8).det_sin());
        let fold = folds * ramp(0.0, 0.75, on) * wave;
        // The sides come forward round the hips.
        let round = 0.034 * unit * u * u * u * u * (1.0 - 0.5 * on);
        let up = torn(column) * unit * ramp(0.72, 1.0, on);
        // Out of the last row on the skin and into the fall.
        let start = laid[LAST][column].at + laid[LAST][column].out * 0.019 * unit;
        let fall = Vec3::new(u * wide, high + up, back + round - fold.abs() * 0.4 - fold);
        let ease = ramp(0.0, 0.24, on);
        Vec3::new(
            start.x + (fall.x - start.x) * ease,
            fall.y,
            (start.z + (fall.z - start.z) * ease).min(start.z),
        ) - Vec3::Z * lift
    };

    // Three chains: left, middle, right.
    let mut chains = Vec::new();
    for (which, share) in [-0.72f32, 0.0, 0.72].into_iter().enumerate() {
        let column = ((share + 1.0) * 0.5 * (COLUMNS - 1) as f32).round() as usize;
        let line = |on: f32| -> Vec3 {
            let down = (LAST + 1) as f32 + on * (ROWS - 2 - LAST) as f32;
            let row = (down as usize).min(ROWS - 2);
            let (a, b) = (place(row, column, 0.0), place(row + 1, column, 0.0));
            let at = a.lerp(b, down - row as f32);
            Vec3::new(at.x, at.y, depth[row - LAST - 1].1)
        };
        let Some(chain) = Chain::hang(body, grown, line, 0.23 * which as f32) else {
            return;
        };
        chains.push(chain);
    }
    let skin = |row: usize, column: usize, at: Vec3| -> VertexSkin {
        let mut all = Vec::new();
        let free = match row {
            0..=2 => 0.0,
            3 => 0.10,
            4 => 0.25,
            5 => 0.75,
            _ => 1.0,
        };
        if free < 1.0 {
            let own = laid[row.min(LAST)][column].skin;
            all.extend(
                own.iter()
                    .map(|held| (usize::from(held.joint), held.weight * (1.0 - free))),
            );
        }
        if free > 0.0 {
            let side = (across(column) / 0.72).clamp(-1.0, 1.0) + 1.0;
            let first = (side as usize).min(1);
            for (chain, share) in [
                (first, 1.0 - (side - first as f32)),
                (first + 1, side - first as f32),
            ] {
                let carries = chains[chain].carries(at.y);
                all.extend(carries.map(|(joint, own)| (joint, own * share * free)));
            }
        }
        held(all)
    };
    // The cloth, and its lining, which is the other colour.
    let lining = if name == "royal" {
        piece.colour * 0.55
    } else {
        piece.tip
    };
    for inside in [false, true] {
        let mesh = sheet([ROWS, COLUMNS], |row, column| {
            let at = place(row, column, if inside { -0.0030 * unit } else { 0.0 });
            let on = row as f32 / (ROWS - 1) as f32;
            let u = across(column);
            let shade = 0.90 + 0.10 * (u * 10.6).det_cos() * ramp(0.2, 0.6, on);
            let tone = if inside {
                lining * 0.85
            } else if name == "royal" && (row < LAST || row == ROWS - 1) {
                piece.tip
            } else if name == "tattered" {
                piece.colour.lerp(piece.tip, 0.55 * ramp(0.75, 1.0, on)) * shade
            } else {
                piece.colour * shade
            };
            (at, tone)
        });
        let points = mesh.positions.iter().enumerate();
        let skins = points
            .map(|(which, &at)| skin(which / COLUMNS, which % COLUMNS, at))
            .collect();
        grown.add(
            facing(mesh, if inside { Vec3::Z } else { Vec3::NEG_Z }),
            Finish::dull(0.86),
            &Hold::Each(skins),
        );
    }

    let gold = Finish {
        roughness: 0.26,
        ..Finish::STEEL
    };
    let metal = if name == "tattered" {
        Vec3::new(0.40, 0.38, 0.36)
    } else {
        Vec3::new(0.92, 0.70, 0.30)
    };
    // A clasp at each end, and the chain between them.
    let end = &laid[0][COLUMNS - 1];
    let at = end.at + end.out * 0.013 * unit;
    let clasp = turned(
        at - end.out * 0.006 * unit,
        end.out,
        10,
        &[
            (0.0, 0.019 * unit, metal * 0.7),
            (0.008 * unit, 0.018 * unit, metal),
            (0.011 * unit, 0.013 * unit, metal * 1.1),
            (0.010 * unit, 0.010 * unit, metal * 0.6),
            (0.014 * unit, 0.005 * unit, piece.colour * 1.3),
        ],
    );
    grown.add(mirrored(&clasp), gold, &Hold::Skin(end.mirrored().skin));
    grown.add(clasp, gold, &Hold::Skin(end.skin));

    // The chain hangs across the chest.
    const LINKED: usize = 12;
    let mut path: Vec<Vec3> = (0..=LINKED)
        .map(|step| {
            let u = step as f32 / LINKED as f32 * 2.0 - 1.0;
            let seat = body.on_body(Vec3::new(
                0.070 * u,
                1.420 + 0.026 * u * u,
                0.075 - 0.010 * u * u,
            ));
            seat.at + seat.out * 0.010 * unit
        })
        .collect();
    for _ in 0..3 {
        let was = path.clone();
        for step in 1..LINKED {
            let mean = (was[step - 1] + was[step] * 2.0 + was[step + 1]) * 0.25;
            path[step] = mean.with_z(mean.z.max(was[step].z));
        }
    }
    let breast = body.on_body(Vec3::new(0.0, 1.420, 0.075)).skin;
    let chain = horn(&path, 5, |_| 0.0036 * unit, |_, _| 0.0, |_, _| metal);
    grown.add(chain, gold, &Hold::Skin(breast));

    // The collar: fur for a king, a band of the cloth itself for others.
    let rich = piece.extra.detail;
    if name == "royal" {
        collar_of_fur(piece, body, grown, &laid, rich);
    } else if name == "hero" && rich > -1.5 {
        let high = 0.034 * unit * piece.grown(Slider::Detail, 1.0, 0.30);
        let nape = &laid[0][COLUMNS / 2];
        let middle = nape.at + Vec3::Z * 0.060 * unit;
        for inside in [false, true] {
            let mesh = sheet([3, COLUMNS], |row, column| {
                let seat = &laid[0][column];
                // It stands behind the neck and lies down toward the clasps.
                let on = ramp(0.92, 0.50, across(column).abs());
                let up = high * [-0.25, 0.45, 1.0][row] * on + 0.002 * unit;
                let flare =
                    (0.013 + 0.009 * row as f32 * on - if inside { 0.004 } else { 0.0 }) * unit;
                let from = (seat.at - middle).with_y(0.0).normalize_or(Vec3::NEG_Z);
                let out = from.lerp(seat.out, 1.0 - on).normalize_or(from);
                (
                    seat.at + out * flare + Vec3::Y * up,
                    if inside {
                        lining * 0.85
                    } else {
                        piece.colour * 1.05
                    },
                )
            });
            let skins = (0..3 * COLUMNS).map(|which| laid[0][which % COLUMNS].skin);
            let skins = skins.collect();
            let mesh = facing_from(mesh, middle, inside);
            grown.add(mesh, Finish::dull(0.84), &Hold::Each(skins));
        }
    }
}

/// Locks of white fur over the shoulders with a king's black tails in it.
fn collar_of_fur(piece: &Piece, body: &Body, grown: &mut Grown, laid: &[Vec<Seat>], rich: f32) {
    let unit = body.scale;
    let mut mesh = PolyMesh::new();
    let (mut colours, mut normals, mut skins) = (Vec::new(), Vec::new(), Vec::new());
    let around = (22.0 + 4.0 * rich).round().clamp(12.0, 34.0) as usize;
    for (row, on) in [(4usize, 0.0f32), (3, 0.4), (2, 0.2), (1, 0.0), (0, 0.0)] {
        for step in 0..around {
            let which = row * 97 + (on * 40.0) as usize * 31 + step;
            let place = (step as f32 + 0.6 * (chance(which) - 0.5)) / (around - 1) as f32;
            let place = place.clamp(0.0, 0.999) * (laid[0].len() - 1) as f32;
            let column = place as usize;
            let mix = |of: fn(&Seat) -> Vec3| -> Vec3 {
                let line = |row: usize| {
                    of(&laid[row][column]).lerp(of(&laid[row][column + 1]), place - column as f32)
                };
                line(row).lerp(line((row + 1).min(LAST)), on)
            };
            let (at, out) = (
                mix(|seat| seat.at),
                mix(|seat| seat.out).normalize_or(Vec3::Y),
            );
            // Away from the neck, and down.
            let away = Vec3::new(at.x, -0.10 * unit, at.z + 0.02 * unit).normalize_or(Vec3::NEG_Y);
            let ahead = (away - out * away.dot(out)).normalize_or(Vec3::NEG_Y);
            let flat = ahead.cross(out);
            let long = unit * (0.052 + 0.020 * chance(which + 5));
            let wide = unit * 0.024;
            let root = at + out * unit * (0.019 + 0.004 * chance(which + 9));
            let end = root + ahead * long + out * long * 0.03;
            let middle = root.lerp(end, 0.45) + out * long * 0.13;
            let spot = chance(which + 77) > 0.90;
            let tone = if spot {
                Vec3::splat(0.05)
            } else {
                piece.tip * (0.86 + 0.20 * chance(which + 3))
            };
            let first = mesh.vertex_count() as u32;
            for (point, tone) in [
                (root, tone * 0.82),
                (middle + flat * wide * 0.5, tone),
                (end, tone * 1.05),
                (middle - flat * wide * 0.5, tone),
            ] {
                mesh.push_vertex(point);
                colours.push(tone);
                normals.push((out + ahead * 0.2).normalize_or(out));
                skins.push(laid[row][column].skin);
            }
            mesh.push_face([first, first + 1, first + 2, first + 3]);
        }
    }
    mesh.set_colours(colours);
    mesh.set_normals(normals);
    grown.add(mesh, Finish::FEATHER, &Hold::Each(skins));
}

/// The same sheet with its faces turned toward `way` on the whole.
fn facing(mut mesh: PolyMesh, way: Vec3) -> PolyMesh {
    let sum: f32 = mesh
        .triangulated()
        .iter()
        .map(|face| {
            let [a, b, c] = face.map(|at| mesh.positions[at as usize]);
            (b - a).cross(c - a).dot(way)
        })
        .sum();
    // In triangles, so that a cloth and its lining fold along the same lines.
    mesh.faces = mesh
        .triangulated()
        .iter()
        .map(|face| face.to_vec())
        .collect();
    if sum < 0.0 {
        mesh.faces.iter_mut().for_each(|face| face.reverse());
    }
    mesh
}

/// The same sheet with its faces turned away from a place, or toward it.
fn facing_from(mut mesh: PolyMesh, middle: Vec3, toward: bool) -> PolyMesh {
    let sum: f32 = mesh
        .triangulated()
        .iter()
        .map(|face| {
            let [a, b, c] = face.map(|at| mesh.positions[at as usize]);
            (b - a).cross(c - a).dot((a + b + c) / 3.0 - middle)
        })
        .sum();
    mesh.faces = mesh
        .triangulated()
        .iter()
        .map(|face| face.to_vec())
        .collect();
    if (sum < 0.0) != toward {
        mesh.faces.iter_mut().for_each(|face| face.reverse());
    }
    mesh
}

/// A scarf wound round the neck, its two ends down the back.
fn scarf(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    const AROUND: usize = 18;
    const SIDES: usize = 7;
    let unit = body.scale;
    let thick = 0.032 * unit * piece.grown(Slider::Size, 1.0, 0.17);
    let off = 0.018 * unit * piece.grown(Slider::Spread, 1.0, 0.45);
    let rear = Rear::of(body);
    let wool = Finish::dull(0.92);
    let stripe = |on: f32, tone: f32| {
        let band = (on * 9.0).rem_euclid(1.0) > 0.68;
        (if band { piece.tip } else { piece.colour }) * tone
    };
    // Two turns of it, the lower one the looser.
    for (turn, (up, wide)) in [(1.478f32, 0.090f32), (1.512, 0.072)]
        .into_iter()
        .enumerate()
    {
        let seats: Vec<Seat> = (0..AROUND)
            .map(|step| {
                let round = std::f32::consts::TAU * step as f32 / AROUND as f32;
                let (aside, front) = (round.det_sin(), round.det_cos());
                body.on_body(Vec3::new(
                    wide * aside,
                    up - 0.022 * front.max(0.0),
                    -0.012 + wide * 0.92 * front,
                ))
            })
            .collect();
        let mut mesh = PolyMesh::new();
        let (mut colours, mut skins) = (Vec::new(), Vec::new());
        for (step, seat) in seats.iter().enumerate() {
            let out = seat.out.with_y(0.0).normalize_or(Vec3::Z);
            let own = 1.0 + 0.16 * (step as f32 * 2.3 + turn as f32).det_sin();
            let middle = seat.at + out * thick * 0.75 + Vec3::Y * thick * 0.35;
            for side in 0..SIDES {
                let round = std::f32::consts::TAU * side as f32 / SIDES as f32;
                let (a, b) = (round.det_cos(), round.det_sin());
                mesh.push_vertex(
                    middle + (out * a * 0.80 + Vec3::Y * b * 1.45 + out * b * 0.2) * thick * own,
                );
                colours.push(stripe(
                    step as f32 / AROUND as f32 + 0.05 * turn as f32,
                    0.82 + 0.16 * b,
                ));
                skins.push(seat.skin);
            }
        }
        for step in 0..AROUND {
            for side in 0..SIDES {
                let of = |step: usize, side: usize| ((step % AROUND) * SIDES + side % SIDES) as u32;
                mesh.push_face([
                    of(step, side),
                    of(step + 1, side),
                    of(step + 1, side + 1),
                    of(step, side + 1),
                ]);
            }
        }
        mesh.set_colours(colours);
        let mesh = facing_ring(mesh, SIDES);
        grown.add(mesh, wool, &Hold::Each(skins));
    }

    // The ends, from behind the neck down the back.
    const ROWS: usize = 11;
    let long = (0.56 * piece.grown(Slider::Length, 1.0, 0.24)).clamp(0.20, 1.10) * unit;
    let broad = 0.045 * unit * piece.grown(Slider::Width, 1.0, 0.25);
    for (which, (aside, share)) in [(0.045f32, 1.0f32), (-0.050, 0.80)].into_iter().enumerate() {
        let start = body.on_body(Vec3::new(aside, 1.475, -0.085));
        let top = start.at + start.out * thick * 1.3 + Vec3::Y * thick * 0.6;
        let mut line = vec![top];
        for row in 1..ROWS {
            let was = line[row - 1];
            let high = was.y - long * share / (ROWS - 1) as f32;
            let back =
                (was.z - 0.003 * unit).min(rear.at(high) - off - 0.012 * unit * which as f32);
            line.push(Vec3::new(
                was.x + aside.signum() * 0.004 * unit,
                high.max(0.05 * unit),
                was.z + (back - was.z) * 0.6,
            ));
        }
        let along = |on: f32| {
            let place = on.clamp(0.0, 1.0) * (ROWS - 1) as f32;
            let row = (place as usize).min(ROWS - 2);
            line[row].lerp(line[row + 1], place - row as f32)
        };
        let Some(chain) = Chain::hang(body, grown, along, 0.4 * which as f32) else {
            return;
        };
        for inside in [false, true] {
            let mesh = sheet([ROWS + 1, 4], |row, column| {
                let on = (row.min(ROWS - 1)) as f32 / (ROWS - 1) as f32;
                let across = column as f32 / 3.0 * 2.0 - 1.0;
                // The last row is a fringe.
                let fringe = if row == ROWS {
                    0.030 * unit * (0.6 + 0.8 * chance(column + 9 * which))
                } else {
                    0.0
                };
                let wide = broad * (0.62 + 0.38 * ramp(0.0, 0.35, on));
                let sag = 0.010 * unit * (across * 2.6 + which as f32).det_cos();
                let at = line[row.min(ROWS - 1)]
                    + Vec3::X * across * wide
                    + Vec3::NEG_Z * (sag + if inside { -0.0045 * unit } else { 0.0 })
                    - Vec3::Y * fringe;
                (at, stripe(on * 1.3, if inside { 0.72 } else { 0.95 }))
            });
            let points = mesh.positions.iter().enumerate();
            let skins = points
                .map(|(which, at)| {
                    let on = (which / 4).min(ROWS - 1) as f32 / (ROWS - 1) as f32;
                    let free = ramp(0.0, 0.18, on);
                    let mut all: Vec<(usize, f32)> = start
                        .skin
                        .iter()
                        .map(|own| (usize::from(own.joint), own.weight * (1.0 - free)))
                        .collect();
                    all.extend(chain.carries(at.y).map(|(joint, own)| (joint, own * free)));
                    held(all)
                })
                .collect();
            grown.add(
                facing(mesh, if inside { Vec3::Z } else { Vec3::NEG_Z }),
                wool,
                &Hold::Each(skins),
            );
        }
    }
}

/// A closed ring laid in rounds of `sides`, facing outward.
fn facing_ring(mut mesh: PolyMesh, sides: usize) -> PolyMesh {
    let first = &mesh.faces[0];
    let [a, b, c] = [first[0], first[1], first[2]].map(|at| mesh.positions[at as usize]);
    let middle: Vec3 = mesh.positions[..sides].iter().sum::<Vec3>() / sides as f32;
    if (b - a).cross(c - a).dot(a - middle) < 0.0 {
        mesh.faces.iter_mut().for_each(|face| face.reverse());
    }
    mesh
}
