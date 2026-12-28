//! Wings somebody built: steel blades on a jointed strut, and blades of light
//! that nothing visible holds.

use glam::{Vec2, Vec3};

use super::{
    AT_ELBOW, AT_ROOT, AT_WRIST, Frame, Pair, Shares, Stir, along_arm, as_open, open, way,
};
use crate::det::DetMath;
use crate::extras::Slider;
use crate::human::extras::make::{plate, ramp, sheet, turned};
use crate::human::extras::seat::Body;
use crate::human::extras::{Finish, Grown, Piece};
use crate::mesh::PolyMesh;

pub(super) fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    if piece.style.name == "energy" {
        light(piece, body, grown);
    } else {
        steel(piece, body, grown);
    }
}

/// How the machines stand, by how far they are open.
struct Fan {
    elbow: Vec3,
    wrist: Vec3,
    finger: Vec3,
    /// Which way a blade points at the elbow, the wrist and the end.
    ways: [f32; 3],
}

impl Fan {
    fn new(piece: &Piece, open: f32, size: f32) -> Self {
        let arch = 0.16 * piece.extra.twist;
        let elbow = way(as_open(open, [0.90, 0.30, 0.05]) + arch) * 0.190 * size;
        let wrist = elbow + way(as_open(open, [1.45, 1.08, 0.62]) + arch) * 0.310 * size;
        let finger = wrist + way(as_open(open, [-0.95, 0.10, 0.38]) + arch * 0.6) * 0.180 * size;
        let ways = [
            as_open(open, [-1.64, -1.62, -1.50]),
            as_open(open, [-1.58, -1.32, -1.02]),
            as_open(open, [-1.50, -0.66, 0.14]),
        ];
        Self {
            elbow,
            wrist,
            finger,
            ways,
        }
    }

    /// Where a blade is hinged, `1` at the elbow, `2` the wrist, `3` the end,
    /// and which way it points there.
    fn at(&self, along: f32) -> (Vec3, f32) {
        if along < 2.0 {
            let share = (along - 1.0).max(-1.0);
            let root = if share < 0.0 {
                self.elbow * (1.0 + share)
            } else {
                self.elbow.lerp(self.wrist, share)
            };
            (
                root,
                self.ways[0] + (self.ways[1] - self.ways[0]) * share.max(0.0),
            )
        } else {
            let share = along - 2.0;
            (
                self.wrist.lerp(self.finger, share),
                self.ways[1] + (self.ways[2] - self.ways[1]) * share,
            )
        }
    }
}

fn steel(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let open = open(piece, body);
    let mut frame = Frame::new(piece, body, open);
    frame.at += frame.out * 0.022 * frame.scale;
    let size = body.scale * piece.grown(Slider::Size, 1.05, 0.30);
    let long = size * piece.grown(Slider::Length, 1.0, 0.28);
    let broad = piece.grown(Slider::Width, 1.0, 0.25);
    let bend = 0.12 + 0.20 * piece.extra.curve;
    let blades = (9.0 * piece.grown(Slider::Detail, 1.0, 0.20))
        .round()
        .clamp(4.0, 16.0) as usize;
    let fan = Fan::new(piece, open, size);
    let mut pair = Pair::new(frame);

    let steel = Finish::STEEL;
    let dark = Finish {
        roughness: 0.42,
        ..Finish::STEEL
    };
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let frame_tone = piece.colour * 0.42;

    // The blades, the longest at the end, and a short one over each root.
    for at in 0..blades {
        let along = 3.0 - 2.35 * at as f32 / (blades - 1) as f32;
        let (root, heading) = fan.at(along);
        let hand = ramp(1.2, 2.9, along);
        let gap = 0.66 * size / blades as f32;
        let shares = along_arm(along);
        let tone = 0.92 + 0.10 * (at % 2) as f32;
        for over in [false, true] {
            let reach = long * (0.42 + 0.44 * hand) * if over { 0.40 } else { 1.0 };
            let wide = (gap * 0.94 + 0.030 * size) * broad * if over { 1.06 } else { 1.0 };
            // A long blade with one slanted end, its back edge straight.
            let outline = [
                [-0.16, 0.00],
                [0.20, 0.00],
                [0.50, 0.16],
                [0.50, 0.80],
                [0.30, 0.93],
                [-0.44, 1.00],
                [-0.50, 0.90],
                [-0.42, 0.14],
            ]
            .map(|[x, y]: [f32; 2]| Vec2::new(x * wide, y * reach));
            let deep = 0.0065 * size;
            let lift = if over { -0.0125 } else { -0.001 } * size - 0.0007 * size * at as f32 * 0.4;
            let place = |at: Vec3| {
                let turn = -bend * at.y / reach;
                let ahead = way(heading + turn * 0.5);
                let side = way(heading + turn - std::f32::consts::FRAC_PI_2);
                // Each lies aslant, over the next.
                root + ahead * at.y + side * at.x + Vec3::Z * (at.z + lift + 0.12 * at.x)
            };
            let shade = |at: Vec2, front: bool| {
                let worn = 0.80 + 0.28 * at.y / reach;
                piece.colour * (tone * worn * if front { 0.94 } else { 1.18 })
            };
            // Its front faces the back of the body, so it is turned over.
            let mesh = plate(
                &outline,
                deep,
                0.0045 * size,
                |at| place(Vec3::new(-at.x, at.y, -at.z)),
                shade,
            );
            pair.flat(mesh, if over { dark } else { steel }, false, |_| shares);
            if !over {
                // A lit slit, seen from both sides.
                for face in [-1.0f32, 1.0] {
                    let slit = sheet([2, 2], |row, column| {
                        // On the straight line between the blade's own
                        // corners, however far that one bends.
                        let on = [0.47, 0.98][row];
                        let x = wide
                            * (if face > 0.0 { -0.27 } else { 0.30 }
                                + 0.07
                                    * (column as f32 * 2.0 - 1.0)
                                    * face
                                    * (1.0 - 0.5 * row as f32));
                        let [low, high] = [0.16, 0.80].map(|y| {
                            place(Vec3::new(
                                x,
                                y * reach,
                                -face * (deep * 0.5 + 0.0014 * size),
                            ))
                        });
                        (low.lerp(high, on), piece.tip)
                    });
                    pair.flat(slit, lamp, false, |_| shares);
                }
            }
        }
    }

    // The struts: two rails to each stretch, and a drum at every joint.
    let mut rail =
        |from: Vec3, to: Vec3, wide: f32, tone: Vec3, finish: Finish, shares: [Shares; 2]| {
            let axis = to - from;
            let long = axis.length();
            let profile = [(0.0, wide, tone), (long, wide, tone)];
            let mesh = turned(from, axis, 6, &profile);
            let halfway = (from + to) * 0.5;
            pair.flat(mesh, finish, false, |at| {
                if (at - halfway).dot(axis) < 0.0 {
                    shares[0]
                } else {
                    shares[1]
                }
            });
        };
    let shoulder = Vec3::ZERO;
    let apart = |of: Vec3| Vec3::new(-of.y, of.x, 0.0).normalize_or(Vec3::Y) * 0.013 * size;
    let strut = Vec3::Z * 0.004 * size;
    for (from, to, shares) in [
        (shoulder, fan.elbow, [AT_ROOT; 2]),
        (fan.elbow, fan.wrist, [AT_ELBOW; 2]),
        (fan.wrist, fan.finger, [AT_WRIST; 2]),
    ] {
        let side = apart(to - from);
        rail(
            from + side + strut,
            to + side + strut,
            0.0095 * size,
            frame_tone,
            dark,
            shares,
        );
        rail(
            from - side * 0.7 + strut,
            to - side * 0.7 + strut,
            0.0065 * size,
            piece.colour,
            steel,
            shares,
        );
    }
    // A piston that would lift the forearm.
    let foot = fan.elbow * 0.35 + Vec3::new(0.0, -0.055, 0.012) * size;
    let head = fan.elbow.lerp(fan.wrist, 0.48) + Vec3::new(0.0, 0.0, 0.016) * size;
    let sleeve = foot.lerp(head, 0.55);
    rail(foot, sleeve, 0.0115 * size, frame_tone, dark, [AT_ROOT; 2]);
    rail(
        foot.lerp(head, 0.45),
        head,
        0.0062 * size,
        Vec3::splat(0.85),
        steel,
        [AT_ROOT, AT_ELBOW],
    );

    for (at, wide, shares) in [
        (shoulder, 0.036, AT_ROOT),
        (fan.elbow, 0.030, AT_ELBOW),
        (fan.wrist, 0.032, AT_WRIST),
        (fan.finger, 0.017, AT_WRIST),
    ] {
        let wide = wide * size;
        let deep = wide * 0.62;
        let profile = [
            (-deep, wide * 0.78, piece.colour),
            (-deep * 0.8, wide, piece.colour),
            (deep * 0.8, wide, piece.colour * 0.7),
            (deep, wide * 0.78, piece.colour),
        ];
        pair.flat(turned(at, Vec3::Z, 10, &profile), steel, false, |_| shares);
        for face in [-1.0, 1.0] {
            let mut lens = PolyMesh::new();
            for step in 0..8 {
                let turn = std::f32::consts::TAU * step as f32 / 8.0 * face;
                lens.push_vertex(
                    at + (way(turn) * wide * 0.50) + Vec3::Z * face * (deep + 0.0012 * size),
                );
            }
            lens.push_face((0..8).collect::<Vec<u32>>());
            lens.paint(piece.tip);
            pair.flat(lens, lamp, false, |_| shares);
        }
    }

    // A mount bolted onto the shoulder blade.
    let (at, out) = (frame.at - frame.out * 0.040 * frame.scale, frame.out);
    let scale = 0.9 * size;
    let mount = [
        (-0.045 * scale, 0.060 * scale, frame_tone),
        (0.0, 0.060 * scale, frame_tone),
        (0.012 * scale, 0.050 * scale, piece.colour),
        (0.030 * scale, 0.034 * scale, piece.colour),
        (0.040 * scale, 0.028 * scale, frame_tone),
    ];
    let mesh = crate::human::extras::make::cut(&turned(at, out, 8, &mount));
    let whole = vec![AT_ROOT; mesh.vertex_count()];
    pair.placed(mesh, dark, false, whole);
    pair.finish(
        body,
        grown,
        [fan.elbow, fan.wrist],
        &Stir {
            rate: 0.11,
            swings: [0.030, 0.026, 0.040],
            late: false,
            beat: [1.6, 0.34],
        },
    );
}

fn light(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let open = open(piece, body);
    let frame = Frame::new(piece, body, open);
    let size = body.scale * piece.grown(Slider::Size, 1.05, 0.30);
    let long = size * piece.grown(Slider::Length, 1.0, 0.28);
    let broad = size * piece.grown(Slider::Width, 0.030, 0.35);
    let bend = 0.34 + 0.25 * piece.extra.curve;
    let blades = (7.0 + 1.5 * piece.extra.detail).round().clamp(3.0, 12.0) as usize;
    let lift = 0.10 * piece.extra.twist;
    let mut pair = Pair::new(frame);
    let core = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let haze = Finish::dull(0.3).lit(piece.colour, piece.glow * 0.7);

    let first = as_open(open, [0.35, 0.92, 1.05]) + lift;
    let last = as_open(open, [-1.45, -1.20, -1.05]) + lift * 0.4;
    for at in 0..blades {
        let share = at as f32 / (blades - 1) as f32;
        let heading = first + (last - first) * share;
        let reach = long * (0.80 - 0.36 * (share - 0.28).abs() - 0.16 * share);
        // They float off the emitter, each a little further than the last.
        let root = way(heading) * (0.135 + 0.020 * (at % 2) as f32) * size + Vec3::Y * 0.02 * size;
        let shares = if share < 0.34 {
            AT_WRIST
        } else if share < 0.67 {
            AT_ROOT
        } else {
            AT_ELBOW
        };
        let blade = |swell: f32, from: f32, to: f32, tones: [Vec3; 2]| {
            const ROWS: usize = 7;
            let path: Vec<Vec3> = (0..ROWS)
                .map(|row| {
                    let along = from + (to - from) * row as f32 / (ROWS - 1) as f32;
                    root + way(heading - bend * along * 0.5) * reach * along
                })
                .collect();
            let outlines: Vec<Vec<Vec2>> = (0..ROWS)
                .map(|row| {
                    let along = row as f32 / (ROWS - 1) as f32;
                    let wide = broad
                        * swell
                        * (0.10 + 0.90 * ramp(0.0, 0.30, along))
                        * (1.0 - along.det_powf(2.4)).max(0.004);
                    [[1.0, 0.0], [0.0, 0.22], [-1.0, 0.0], [0.0, -0.22]]
                        .map(|[x, y]: [f32; 2]| Vec2::new(x, y) * wide)
                        .to_vec()
                })
                .collect();
            let across = way(heading + std::f32::consts::FRAC_PI_2);
            let mut mesh: PolyMesh = crate::prim::sweep_outline(&path, &outlines, across);
            let colours = (0..mesh.vertex_count())
                .map(|at| {
                    tones[0].lerp(tones[1], (at / 4).min(ROWS - 1) as f32 / (ROWS - 1) as f32)
                })
                .collect();
            mesh.set_colours(colours);
            mesh
        };
        pair.flat(
            blade(
                0.62,
                0.03,
                0.93,
                [piece.tip, piece.tip.lerp(piece.colour, 0.35)],
            ),
            core,
            false,
            |_| shares,
        );
        pair.flat(
            blade(1.45, -0.01, 1.0, [piece.colour, piece.colour * 0.8]),
            haze,
            true,
            |_| shares,
        );
    }
    // Two arcs of light round the emitter.
    for (wide, thick, from, to) in [(0.098, 0.0050, 1.35, -1.55), (0.112, 0.0022, 0.9, -1.1)] {
        const STEPS: usize = 14;
        for face in [-1.0f32, 1.0] {
            let arc = sheet([STEPS, 2], |row, column| {
                let turn = from + (to - from) * row as f32 / (STEPS - 1) as f32 + lift;
                let aside = (column as f32 * 2.0 - 1.0) * face * thick;
                (
                    way(turn) * (wide + aside) * size + Vec3::new(0.0, 0.02, face * 0.0006) * size,
                    piece.tip,
                )
            });
            pair.flat(arc, core, false, |_| AT_ROOT);
        }
    }
    // The emitter: a slim steel plate on the blade of the back with a lit slit.
    let steel = Vec3::new(0.30, 0.32, 0.36);
    let out = frame.out;
    let up =
        (Vec3::Y + Vec3::X * 0.22 - out * out.dot(Vec3::Y + Vec3::X * 0.22)).normalize_or(Vec3::Y);
    let side = up.cross(out);
    let hex = |wide: f32, tall: f32| {
        [
            [1.0, -0.62],
            [1.0, 0.62],
            [0.35, 1.0],
            [-0.7, 1.0],
            [-1.0, 0.5],
            [-1.0, -0.7],
            [-0.3, -1.0],
            [0.6, -1.0],
        ]
        .map(|[x, y]: [f32; 2]| Vec2::new(x * wide, y * tall) * size)
    };
    let middle = frame.at - out * 0.012 * frame.scale;
    let lay =
        |deep: f32| move |at: Vec3| middle + side * at.x + up * at.y + out * (at.z + deep * size);
    let shell = plate(
        &hex(0.027, 0.074),
        0.052 * size,
        0.008 * size,
        lay(0.0),
        |_, front| steel * if front { 1.0 } else { 0.6 },
    );
    let slit = plate(
        &hex(0.0055, 0.050),
        0.010 * size,
        0.0,
        lay(0.024),
        |_, _| piece.tip,
    );
    for (mesh, finish) in [(shell, Finish::STEEL), (slit, core)] {
        let whole = vec![AT_ROOT; mesh.vertex_count()];
        pair.placed(mesh, finish, false, whole);
    }
    let spots = [
        Vec3::new(0.03, -0.12, 0.0) * size,
        Vec3::new(0.05, 0.12, 0.0) * size,
    ];
    pair.finish(
        body,
        grown,
        spots,
        &Stir {
            rate: 0.23,
            swings: [0.045, 0.065, 0.055],
            late: true,
            beat: [2.4, 0.22],
        },
    );
}
