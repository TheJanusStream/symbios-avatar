//! Wings.
//!
//! Every wing hangs on the same arm: a shoulder at the blade of the back, an
//! elbow and a wrist, each a joint of its own ([`Frame`]). What grows on the arm
//! is a style's: feathers ([`feathered`]), skin between fingers ([`leather`]),
//! gauze ([`gauze`]) or machinery ([`machine`]).
//!
//! A wing is drawn flat, in a frame of its own - `x` out along the wing, `y`
//! up, `z` toward the front of the body - and laid onto its place behind the
//! back at the end, which bends it: swept back from the blade, cupped forward
//! again toward its tip, so it is a sail and not a board. The left one is built
//! and the right one is its image.

pub(in crate::human::extras) mod feathered;
mod gauze;
mod leather;
mod machine;

use glam::{Vec2, Vec3};

use super::make::mirrored;
use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::{DetMath, Rot};
use crate::extras::{Kind, Slider, Style};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::{Influence, Moving, Role};

const FEATHERED: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Spread, "Open"),
    (Slider::Length, "Feather length"),
    (Slider::Width, "Feather width"),
    (Slider::Curve, "Curl of the tips"),
    (Slider::Twist, "Height of the arch"),
    (Slider::Lean, "Swept forward"),
    (Slider::Place, "Place on the back"),
    (Slider::Detail, "Number of feathers"),
];

const LEATHER: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Spread, "Open"),
    (Slider::Length, "Finger length"),
    (Slider::Width, "Thickness of the bones"),
    (Slider::Curve, "Scallop of the edge"),
    (Slider::Twist, "Height of the arch"),
    (Slider::Lean, "Swept forward"),
    (Slider::Place, "Place on the back"),
    (Slider::Detail, "Number of fingers"),
];

const GAUZE: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Spread, "Open"),
    (Slider::Length, "Length"),
    (Slider::Width, "Breadth"),
    (Slider::Curve, "Wavy edge"),
    (Slider::Twist, "Lower wings"),
    (Slider::Lean, "Swept forward"),
    (Slider::Place, "Place on the back"),
    (Slider::Detail, "Pattern"),
];

const MACHINE: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Spread, "Open"),
    (Slider::Length, "Blade length"),
    (Slider::Width, "Blade width"),
    (Slider::Curve, "Bend of the blades"),
    (Slider::Twist, "Height of the arch"),
    (Slider::Lean, "Swept forward"),
    (Slider::Place, "Place on the back"),
    (Slider::Detail, "Number of blades"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    glow: f32,
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow,
        sliders,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "wings",
        label: "Wings",
        group: "Back",
        styles: &[
            style(
                "angel",
                "Angel",
                [[0.95, 0.93, 0.90], [0.86, 0.87, 0.90]],
                0.0,
                FEATHERED,
            ),
            style(
                "raven",
                "Raven",
                [[0.085, 0.085, 0.11], [0.12, 0.13, 0.24]],
                0.0,
                FEATHERED,
            ),
            style(
                "hawk",
                "Hawk",
                [[0.48, 0.32, 0.20], [0.86, 0.76, 0.62]],
                0.0,
                FEATHERED,
            ),
            style(
                "phoenix",
                "Phoenix",
                [[0.72, 0.12, 0.05], [1.0, 0.70, 0.18]],
                0.55,
                FEATHERED,
            ),
            style(
                "bat",
                "Bat",
                [[0.15, 0.12, 0.13], [0.36, 0.23, 0.23]],
                0.0,
                LEATHER,
            ),
            style(
                "demon",
                "Demon",
                [[0.13, 0.07, 0.08], [0.52, 0.08, 0.07]],
                0.0,
                LEATHER,
            ),
            style(
                "dragon",
                "Dragon",
                [[0.13, 0.24, 0.18], [0.66, 0.42, 0.20]],
                0.0,
                LEATHER,
            ),
            style(
                "skeletal",
                "Skeletal",
                [[0.86, 0.81, 0.70], [0.24, 0.17, 0.15]],
                0.0,
                LEATHER,
            ),
            style(
                "fairy",
                "Fairy",
                [[0.60, 0.88, 0.95], [0.93, 0.72, 0.96]],
                0.35,
                GAUZE,
            ),
            style(
                "dragonfly",
                "Dragonfly",
                [[0.72, 0.92, 0.88], [0.55, 0.78, 0.95]],
                0.0,
                GAUZE,
            ),
            style(
                "butterfly",
                "Butterfly",
                [[0.95, 0.47, 0.08], [0.06, 0.045, 0.05]],
                0.0,
                GAUZE,
            ),
            style(
                "morpho",
                "Blue butterfly",
                [[0.10, 0.42, 0.95], [0.03, 0.04, 0.10]],
                0.0,
                GAUZE,
            ),
            style(
                "moth",
                "Moth",
                [[0.72, 0.60, 0.46], [0.34, 0.23, 0.19]],
                0.0,
                GAUZE,
            ),
            style(
                "mechanical",
                "Mechanical",
                [[0.62, 0.64, 0.68], [1.0, 0.55, 0.18]],
                0.9,
                MACHINE,
            ),
            style(
                "energy",
                "Energy blades",
                [[0.25, 0.75, 1.0], [0.80, 0.97, 1.0]],
                1.0,
                MACHINE,
            ),
        ],
    },
    grow,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    match piece.style.name {
        "angel" | "raven" | "hawk" | "phoenix" => feathered::grow(piece, body, grown),
        "bat" | "demon" | "dragon" | "skeletal" => leather::grow(piece, body, grown),
        "mechanical" | "energy" => machine::grow(piece, body, grown),
        _ => gauze::grow(piece, body, grown),
    }
}

/// The joint both wings hang from: the upper chest, which the arms' swing does
/// not turn.
const CHEST: usize = 7;

/// How open a wing stands: `0` folded, `0.5` as designed, `1` spread.
fn open(piece: &Piece, body: &Body) -> f32 {
    let asked = piece.extra.spread;
    if body.upright {
        return (0.5 + 0.5 * asked).clamp(0.0, 1.08);
    }
    // Folding ends at folded; spreading may go a little past flat.
    let step = if asked < 0.0 { 0.22 } else { 0.20 };
    (0.5 + step * asked).clamp(0.0, 1.08)
}

/// A number that is `folded`, `half` or `spread` as the wing is.
fn as_open(open: f32, [folded, half, spread]: [f32; 3]) -> f32 {
    if open < 0.5 {
        folded + (half - folded) * open * 2.0
    } else {
        half + (spread - half) * (open - 0.5) * 2.0
    }
}

/// The flat frame of the left wing, and how it lies behind the back.
#[derive(Clone, Copy, Debug)]
struct Frame {
    /// Where the wing leaves the back.
    at: Vec3,
    /// Away from the back there.
    out: Vec3,
    /// How far it is swept back from the body's own width, in radians.
    sweep: f32,
    /// How much of that it gives up again by each metre out.
    cup: f32,
    /// How far its lower edge trails, by each metre down, squared.
    trail: f32,
    /// How far it leans back, by each metre up.
    lean: f32,
    /// How far the whole wing is turned in its own plane, up toward the head,
    /// in radians.
    forward: f32,
    /// This person's height over the reference figure's.
    scale: f32,
}

impl Frame {
    /// An animal's wing leaves the shoulder's side rather than the blade. What
    /// sweeps a person's back raises an animal's, and folded it lies down along
    /// the flank.
    fn beast(piece: &Piece, body: &Body, open: f32) -> Self {
        let seat = body.on_body(Vec3::new(0.10, 1.352 + 0.035 * piece.extra.place, -0.052));
        Self {
            at: seat.at + seat.out * 0.006 * body.scale,
            out: seat.out,
            sweep: as_open(open, [-1.20, 0.66, 0.30]),
            cup: as_open(open, [0.0, 0.62, 0.45]) / body.scale,
            trail: as_open(open, [0.0, 0.10, 0.10]) / body.scale,
            lean: 0.0,
            forward: 0.22 * piece.extra.lean,
            scale: body.scale,
        }
    }

    fn new(piece: &Piece, body: &Body, open: f32) -> Self {
        if body.upright {
            return Self::beast(piece, body, open);
        }
        let up = 1.352 + 0.035 * piece.extra.place;
        let seat = body.on_body(Vec3::new(0.052, up, -0.095));
        let sweep = as_open(open, [0.92, 0.72, 0.42]) - 0.16 * piece.extra.lean;
        Self {
            at: seat.at + seat.out * 0.018 * body.scale,
            out: seat.out,
            sweep: sweep.clamp(-0.1, 1.35),
            cup: as_open(open, [0.55, 0.62, 0.45]) / body.scale,
            trail: 0.10 / body.scale,
            lean: 0.16,
            forward: 0.0,
            scale: body.scale,
        }
    }

    /// A point of the flat wing where it belongs.
    fn place(&self, flat: Vec3) -> Vec3 {
        let flat = if self.forward == 0.0 {
            flat
        } else {
            Rot::z(self.forward) * flat
        };
        let turned = (self.cup * flat.x).clamp(-1.4, 1.4);
        // It never bends back past straight out.
        let (x, back) = if turned.abs() < 1.0e-3 {
            (flat.x * self.sweep.det_cos(), flat.x * self.sweep.det_sin())
        } else {
            let run = turned / flat.x;
            let to = self.sweep - turned;
            (
                (self.sweep.det_sin() - to.det_sin()) / run,
                (to.det_cos() - self.sweep.det_cos()) / run,
            )
        };
        let facing = self.sweep - turned;
        let front = Vec3::new(facing.det_sin(), 0.0, facing.det_cos());
        let down = (-flat.y).max(0.0);
        self.at + Vec3::new(x, flat.y, -back) + front * flat.z
            - Vec3::Z * (self.trail * down * down + self.lean * flat.y.max(0.0))
    }
}

/// The joints of one side's wing.
#[derive(Clone, Copy, Debug)]
struct Arm {
    root: usize,
    elbow: usize,
    wrist: usize,
}

/// How much of a part each joint of the arm carries.
type Shares = [f32; 3];

const AT_ROOT: Shares = [1.0, 0.0, 0.0];
const AT_ELBOW: Shares = [0.0, 1.0, 0.0];
const AT_WRIST: Shares = [0.0, 0.0, 1.0];

/// The shares of a part standing `along` the arm: at the root up to `0`, with
/// the forearm at `1`, with the hand from `2`.
fn along_arm(along: f32) -> Shares {
    let blend = |share: f32| share.clamp(0.0, 1.0);
    if along < 1.0 {
        let on = blend(along);
        [1.0 - on, on, 0.0]
    } else {
        let on = blend(along - 1.0);
        [0.0, 1.0 - on, on]
    }
}

impl Arm {
    fn skin(&self, shares: Shares) -> VertexSkin {
        std::array::from_fn(|at| match at {
            0..3 => Influence {
                joint: [self.root, self.elbow, self.wrist][at] as u16,
                weight: shares[at],
            },
            _ => Influence {
                joint: self.root as u16,
                weight: 0.0,
            },
        })
    }
}

/// How a wing stirs while its body stands: about which way each joint swings,
/// how far, and how often in a second.
struct Stir {
    rate: f32,
    /// In radians: the whole wing opening, the forearm lifting, the hand
    /// following late.
    swings: [f32; 3],
    /// Whether the last joint is a wing's own far part, hung from the root,
    /// rather than the hand on the end of an arm.
    late: bool,
    /// How it beats while the body is off the ground: so many strokes a
    /// second, so many radians to either side at the root.
    beat: [f32; 2],
}

impl Stir {
    const SLOW: Self = Self {
        rate: 0.17,
        swings: [0.045, 0.022, 0.050],
        late: false,
        beat: [1.9, 0.42],
    };
}

/// One pair of wings under construction: the left one's parts, by finish.
struct Pair {
    frame: Frame,
    parts: Vec<(Finish, bool, PolyMesh, Vec<Shares>)>,
}

impl Pair {
    fn new(frame: Frame) -> Self {
        Self {
            frame,
            parts: Vec::new(),
        }
    }

    /// Adds a part drawn in the flat frame.
    fn flat(
        &mut self,
        mut mesh: PolyMesh,
        finish: Finish,
        veil: bool,
        shares: impl Fn(Vec3) -> Shares,
    ) {
        let shares: Vec<Shares> = mesh.positions.iter().map(|&at| shares(at)).collect();
        for at in &mut mesh.positions {
            *at = self.frame.place(*at);
        }
        self.placed(mesh, finish, veil, shares);
    }

    /// Adds a part already where it belongs.
    fn placed(&mut self, mesh: PolyMesh, finish: Finish, veil: bool, shares: Vec<Shares>) {
        let slot = self
            .parts
            .iter()
            .position(|part| part.0 == finish && part.1 == veil);
        let slot = slot.unwrap_or_else(|| {
            self.parts.push((finish, veil, PolyMesh::new(), Vec::new()));
            self.parts.len() - 1
        });
        self.parts[slot].2.append(&mesh);
        self.parts[slot].3.extend(shares);
    }

    /// Hangs the joints on the rig and hands both wings over. `at` is where the
    /// elbow and the wrist are, in the flat frame.
    fn finish(self, body: &mut Body, grown: &mut Grown, at: [Vec3; 2], stir: &Stir) {
        let Self { frame, mut parts } = self;
        // Nothing drags on the floor: a wing too long for its body is drawn in
        // toward the back until its lowest feather clears it.
        let low = parts
            .iter()
            .flat_map(|part| &part.2.positions)
            .fold(f32::MAX, |low, at| low.min(at.y));
        // An animal's trail behind it.
        let floor = if body.upright {
            f32::MIN
        } else {
            0.035 * frame.scale
        };
        let fit = if low < floor {
            ((frame.at.y - floor) / (frame.at.y - low)).clamp(0.05, 1.0)
        } else {
            1.0
        };
        for part in &mut parts {
            for at in &mut part.2.positions {
                *at = frame.at + (*at - frame.at) * fit;
            }
            let normals = part.2.vertex_normals();
            part.2.set_normals(normals);
        }
        let [elbow, wrist] = at.map(|flat| frame.at + (frame.place(flat) - frame.at) * fit);
        for left in [true, false] {
            let side = |at: Vec3| {
                if left {
                    at
                } else {
                    at * crate::human::template::MIRROR
                }
            };
            // A turn seen in a mirror goes the other way about the mirrored axis.
            let axis = |of: Vec3| {
                if left {
                    of
                } else {
                    Vec3::new(of.x, -of.y, -of.z)
                }
            };
            let Some(root) = body.attach(CHEST, side(frame.at), Role::Helper) else {
                return;
            };
            let Some(elbow) = body.attach(root, side(elbow), Role::Helper) else {
                return;
            };
            let Some(wrist) = body.attach(
                if stir.late { root } else { elbow },
                side(wrist),
                Role::Helper,
            ) else {
                return;
            };
            let facing = Vec3::new(frame.sweep.det_sin(), 0.0, frame.sweep.det_cos());
            let [fore, far] = if stir.late { [Vec3::Y; 2] } else { [facing; 2] };
            for (joint, about, swing, phase) in [
                (root, Vec3::Y, stir.swings[0], 0.0),
                (elbow, fore, stir.swings[1], 0.85),
                (wrist, far, stir.swings[2], 0.72),
            ] {
                grown.moving.push(Moving::swinging(
                    joint,
                    axis(about),
                    stir.rate,
                    swing,
                    phase,
                ));
            }
            // A stroke begins downward. An arm follows its shoulder and a hand
            // its arm; an insect's wing claps about the line down the back.
            let [often, far] = stir.beat;
            let strokes = if stir.late {
                vec![(root, Vec3::Y, 1.0, 0.0), (wrist, Vec3::Y, 0.35, 0.86)]
            } else {
                // Down is another way for whoever goes on four feet.
                let (about, far) = if body.upright {
                    (Vec3::Y, 1.45)
                } else {
                    (facing, 1.0)
                };
                vec![
                    (root, about, far, 0.5),
                    (elbow, about, 0.45 * far, 0.36),
                    (wrist, about, 0.75 * far, 0.26),
                ]
            };
            for (joint, about, share, phase) in strokes {
                grown.moving.push(Moving::beating(
                    joint,
                    axis(about),
                    often,
                    far * share,
                    phase,
                ));
            }
            let arm = Arm { root, elbow, wrist };
            for (finish, veil, mesh, shares) in &parts {
                let hold = Hold::Each(shares.iter().map(|&shares| arm.skin(shares)).collect());
                let mesh = if left { mesh.clone() } else { mirrored(mesh) };
                if *veil {
                    grown.add_veil(mesh, *finish, &hold);
                } else {
                    grown.add(mesh, *finish, &hold);
                }
            }
        }
    }
}

/// The way `heading` radians from outward, turning up.
fn way(heading: f32) -> Vec3 {
    Vec3::new(heading.det_cos(), heading.det_sin(), 0.0)
}

/// Where a flat outline point lies.
fn flat(at: Vec2, front: f32) -> Vec3 {
    at.extend(front)
}
