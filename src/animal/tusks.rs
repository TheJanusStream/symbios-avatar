//! What an animal has of ivory and horn on its muzzle: tusks from the corners of
//! the mouth, a rhinoceros's horns on the nose, and what a tail may end in.

use glam::Vec3;

use super::bones::{CRANIUM, TAILS};
use super::page::{Page, TAIL};
use super::sculpt::{HeadFrame, mouth_at};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::extras::make::{horn, mirrored};
use crate::human::extras::{Finish, Grown, Hold, Piece};

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Curve"),
    (Slider::Spread, "Spread"),
];

const PLAIN: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Curve"),
];

const PADDLE: &[(Slider, &str)] = &[(Slider::Width, "Breadth")];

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

const IVORY: [[f32; 3]; 2] = [[0.80, 0.71, 0.55], [0.93, 0.89, 0.79]];

/// A beaver's front teeth have iron in them.
const ENAMEL: [[f32; 3]; 2] = [[0.42, 0.17, 0.045], [0.60, 0.34, 0.13]];

/// Teeth that show with the mouth shut.
pub const TUSKS: Kind = Kind {
    name: "tusks",
    label: "Tusks",
    group: "Head",
    styles: &[
        style("elephant", "Elephant's", IVORY, SLIDERS),
        style("mammoth", "Mammoth's", IVORY, SLIDERS),
        style("sabre", "Sabre teeth", IVORY, SLIDERS),
        style("walrus", "Walrus's", IVORY, SLIDERS),
        style("boar", "Boar's", IVORY, SLIDERS),
        style("gnawing", "Gnawing teeth", ENAMEL, PLAIN),
    ],
};

/// Horn that stands on the bridge of the nose.
pub const NOSE_HORN: Kind = Kind {
    name: "nose horn",
    label: "Nose horn",
    group: "Head",
    styles: &[
        style(
            "two",
            "Two, one behind the other",
            [[0.27, 0.23, 0.19], [0.46, 0.41, 0.34]],
            PLAIN,
        ),
        style(
            "one",
            "One",
            [[0.27, 0.23, 0.19], [0.46, 0.41, 0.34]],
            PLAIN,
        ),
    ],
};

/// What a tail ends in.
pub const TAIL_END: Kind = Kind {
    name: "tail end",
    label: "End of the tail",
    group: "Back",
    styles: &[
        // The tail itself, flat and broad: see [`super::parts::tail`].
        style("paddle", "Paddle", [[0.5; 3]; 2], PADDLE),
        style(
            "sting",
            "Sting",
            [[0.17, 0.08, 0.06], [0.06, 0.04, 0.04]],
            PLAIN,
        ),
    ],
};

/// How far a tail is spread to a paddle: nought is round.
pub(super) fn paddle(piece: Option<&Piece>) -> f32 {
    piece
        .filter(|piece| piece.style.name == "paddle")
        .map_or(0.0, |piece| piece.grown(Slider::Width, 1.0, 0.18))
}

/// How a pair of tusks grows.
struct Cut {
    /// Where the root lies: along the head, and how far out of the muzzle's half
    /// width and over the line of the lips, all in shares of the head.
    root: [f32; 3],
    /// Its length and half its thickness in shares of the head.
    long: f32,
    thick: f32,
    /// Which way it goes from the head's own forward, in radians down: at the
    /// root and at the tip; and how far it leaves the middle at both.
    down: [f32; 2],
    out: [f32; 2],
}

fn cut(style: &str) -> Cut {
    match style {
        "mammoth" => Cut {
            root: [0.70, 0.70, -0.02],
            long: 2.30,
            thick: 0.078,
            down: [0.55, -2.15],
            out: [0.55, -0.95],
        },
        "sabre" => Cut {
            root: [0.80, 0.56, 0.02],
            long: 1.02,
            thick: 0.050,
            down: [1.36, 1.98],
            out: [0.05, 0.0],
        },
        "walrus" => Cut {
            root: [0.80, 0.50, 0.02],
            long: 0.80,
            thick: 0.036,
            down: [1.45, 1.75],
            out: [0.10, -0.05],
        },
        "boar" => Cut {
            root: [0.76, 0.80, -0.02],
            long: 0.27,
            thick: 0.028,
            down: [-0.55, -2.05],
            out: [0.75, 0.25],
        },
        _ => Cut {
            root: [0.70, 0.70, -0.02],
            long: 1.10,
            thick: 0.062,
            down: [0.62, -0.85],
            out: [0.30, 0.0],
        },
    }
}

/// How many steps a tusk is bent in, and how many sides it has.
const STEPS: usize = 14;
const SIDES: usize = 8;

/// Grows a pair of tusks, on an animal `tall` metres at the withers.
pub(super) fn grow(piece: &Piece, page: &Page, tall: f32, grown: &mut Grown) {
    if piece.style.name == "gnawing" {
        return gnawing(piece, page, tall, grown);
    }
    let head = HeadFrame::of(page);
    let cut = cut(piece.style.name);
    let size = head.long() * tall * piece.grown(Slider::Size, 1.0, 0.20);
    let long = size * piece.grown(Slider::Length, cut.long, 0.22);
    let thick = size * piece.grown(Slider::Width, cut.thick, 0.20);
    let bent = piece.moved(Slider::Curve, 1.0, 0.30);
    let apart = piece.moved(Slider::Spread, 0.0, 0.16);
    let [along, across, over] = cut.root;
    let wide = page.skull_at(along)[4];
    let mut at = head.at(across * wide, mouth_at(page, along) + over, along) * tall;
    let mut path = Vec::with_capacity(STEPS + 1);
    let step = long / STEPS as f32;
    for index in 0..=STEPS {
        let share = index as f32 / STEPS as f32;
        let down = cut.down[0] + (cut.down[1] - cut.down[0]) * share * bent;
        let out = cut.out[0] + (cut.out[1] - cut.out[0]) * share + apart * (1.0 - share);
        let way = (head.forward() * down.det_cos() - head.up() * down.det_sin()) * out.det_cos()
            + Vec3::X * out.det_sin();
        if index == 0 {
            // Its root is in the jaw.
            at -= way * (thick * 1.6);
        } else {
            at += way * step;
        }
        path.push(at);
    }
    // No tusk is pushed into the ground its bearer stands on.
    let floor = 0.03 * tall + thick;
    for at in &mut path {
        at.y = at.y.max(floor);
    }
    let mesh = horn(
        &path,
        SIDES,
        |share| thick * (1.0 - 0.94 * share * share),
        |_, _| 0.0,
        |share, _| piece.shade(share * 2.2),
    );
    let hold = Hold::Joint(CRANIUM);
    grown.add(mirrored(&mesh), Finish::BONE, &hold);
    grown.add(mesh, Finish::BONE, &hold);
}

/// The pair of chisels that hangs over a gnawer's lower lip.
fn gnawing(piece: &Piece, page: &Page, tall: f32, grown: &mut Grown) {
    let head = HeadFrame::of(page);
    let size = head.long() * tall * piece.grown(Slider::Size, 1.0, 0.20);
    let long = size * piece.grown(Slider::Length, 0.135, 0.22);
    let wide = size * piece.grown(Slider::Width, 0.034, 0.20);
    let bent = piece.moved(Slider::Curve, 0.35, 0.30);
    let last = page.skull[page.skull.len() - 1];
    // Before the lips, out of the split in the upper one.
    let along = last[0] + page.snout() * 0.76;
    let mut at = head.at(0.0, mouth_at(page, last[0]) + 0.030, along) * tall + Vec3::X * wide;
    let mut path = vec![at];
    for index in 0..STEPS {
        let share = (index as f32 + 0.5) / STEPS as f32;
        let down = 1.45 + bent * share;
        at +=
            (head.forward() * down.det_cos() - head.up() * down.det_sin()) * (long / STEPS as f32);
        path.push(at);
    }
    let mesh = horn(
        &path,
        SIDES,
        // As broad at its edge as at its root.
        |share| wide * (1.0 - 0.12 * share) * if share < 1.0 { 1.0 } else { 0.55 },
        |_, _| 0.0,
        |share, _| piece.shade(share),
    );
    let hold = Hold::Joint(CRANIUM);
    grown.add(mirrored(&mesh), Finish::BONE, &hold);
    grown.add(mesh, Finish::BONE, &hold);
}

/// Grows a rhinoceros's horns.
pub(super) fn on_the_nose(piece: &Piece, page: &Page, tall: f32, grown: &mut Grown) {
    let head = HeadFrame::of(page);
    let size = head.long() * tall * piece.grown(Slider::Size, 1.0, 0.20);
    let bent = piece.moved(Slider::Curve, 0.75, 0.30);
    let end = page.skull[page.skull.len() - 1][0];
    let horns: &[[f32; 3]] = if piece.style.name == "one" {
        &[[0.90, 0.42, 0.105]]
    } else {
        &[[0.90, 0.56, 0.100], [0.70, 0.27, 0.080]]
    };
    for &[along, long, thick] in horns {
        let along = along * end;
        let long = size * piece.grown(Slider::Length, long, 0.24);
        let thick = size * piece.grown(Slider::Width, thick, 0.16);
        let [_, middle, up, ..] = page.skull_at(along);
        let mut at = head.at(0.0, middle + up - 0.05, along) * tall;
        let mut path = vec![at];
        for index in 0..STEPS {
            let share = (index as f32 + 0.5) / STEPS as f32;
            let back = 1.25 + bent * share;
            at += (head.forward() * back.det_cos() + head.up() * back.det_sin())
                * (long / STEPS as f32);
            path.push(at);
        }
        let mesh = horn(
            &path,
            10,
            |share| {
                // Broad where it grows out of the skin, and then even.
                let left = 1.0 - share;
                thick * (0.70 * left.det_powf(0.72) + 0.30 * left * left * left * left)
            },
            |share, turn| 0.05 * (turn * 5.0).det_sin() * (1.0 - share),
            |share, _| piece.shade(share),
        );
        grown.add(mesh, Finish::HORN, &Hold::Joint(CRANIUM));
    }
}

/// Grows what a tail ends in that is no hair.
pub(super) fn on_the_tail(piece: &Piece, page: &Page, tall: f32, grown: &mut Grown) {
    if piece.style.name != "sting" {
        return;
    }
    let point = |k: usize| {
        let [y, z, _] = page.tail[k];
        Vec3::new(0.0, y, z)
    };
    let (tip, run) = (
        point(TAIL - 1),
        (point(TAIL - 1) - point(TAIL - 3)).normalize_or(Vec3::NEG_Z),
    );
    let size = tall * piece.grown(Slider::Size, 1.0, 0.22);
    let long = size * piece.grown(Slider::Length, 0.27, 0.22);
    let thick = size * piece.grown(Slider::Width, 0.052, 0.18);
    // It hooks on the way the tail has been bending.
    let was = (point(TAIL - 3) - point(TAIL - 5)).normalize_or(run);
    let side = run.z * was.y - run.y * was.z;
    let hook = if side < 0.0 { -1.0 } else { 1.0 } * piece.moved(Slider::Curve, 1.0, 0.35);
    let mut at = (tip - run * 0.02) * tall;
    let mut path = vec![at];
    for index in 0..STEPS {
        let share = (index as f32 + 0.5) / STEPS as f32;
        let way = crate::det::Rot::x(hook * 1.35 * share * share) * run;
        at += way * (long / STEPS as f32);
        path.push(at);
    }
    let mesh = horn(
        &path,
        10,
        |share| {
            // A bulb, and the needle out of it.
            let bulb = (1.0 - ((share - 0.24) / 0.27).powi(2)).max(0.0).sqrt();
            let needle = 0.34 * (1.0 - share);
            thick * bulb.max(needle)
        },
        |_, _| 0.0,
        |share, _| piece.shade(share * 1.4 - 0.2),
    );
    grown.add(mesh, Finish::SHELL, &Hold::Joint(TAILS[TAILS.len() - 1]));
}
