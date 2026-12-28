//! The one sculpt every animal on four legs is: bones, and the muscles over
//! them, read off a [`Page`].
//!
//! It is the closed outer skin without what is put on it: ears, feet, tail,
//! horns and globes are parts of their own, and the eyes and the mouth are
//! opened by the template that is laid over it ([`super::hide`]).

use glam::{Mat3, Quat, Vec3};

use super::face::Face;
use super::form::{Form, Join, Key, Shape};
use super::page::{Page, SKULL};
use crate::det::Rot;

/// An animal's outer skin, in shares of its height at the withers.
#[derive(Clone, Debug)]
pub struct Sculpt {
    form: Form,
    /// Where it is open.
    pub face: Face,
}

/// A point of a leg: y, z and how far out, as a place.
pub(super) fn place([y, z, x]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The turn that lays the y axis along `run` and keeps x across.
pub(super) fn along(run: Vec3) -> Quat {
    let y = run.normalize_or(Vec3::Y);
    let x = (Vec3::X - y * y.x).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

/// The head's own frame: x across, y along from the back of the skull to the
/// nose, z down.
#[derive(Clone, Copy, Debug)]
pub struct HeadFrame {
    from: Vec3,
    turn: Quat,
    long: f32,
}

impl HeadFrame {
    /// The frame of a page's head.
    #[must_use]
    pub fn of(page: &Page) -> Self {
        let [y, z, dip, long] = page.head;
        Self {
            from: Vec3::new(0.0, y, z),
            turn: Rot::x((90.0 + dip).to_radians()),
            long,
        }
    }

    /// The place `across`, `up` and `along` it, in shares of its length.
    #[must_use]
    pub fn at(&self, across: f32, up: f32, along: f32) -> Vec3 {
        self.from + self.turn * (Vec3::new(across, along, -up) * self.long)
    }

    /// A place in shares of the head: across, up, along.
    #[must_use]
    pub fn local(&self, at: Vec3) -> Vec3 {
        let own = self.turn.inverse() * (at - self.from) / self.long;
        Vec3::new(own.x, -own.z, own.y)
    }

    /// Its length, in shares of the withers' height.
    #[must_use]
    pub fn long(&self) -> f32 {
        self.long
    }

    /// The way from the back of the skull to the nose.
    #[must_use]
    pub fn forward(&self) -> Vec3 {
        self.turn * Vec3::Y
    }

    /// The way out of the top of the skull.
    #[must_use]
    pub fn up(&self) -> Vec3 {
        self.turn * Vec3::NEG_Z
    }

    /// The turn of a ball laid along the head.
    pub(super) fn lying(&self, yaw: f32) -> Quat {
        self.turn * Rot::x(-std::f32::consts::FRAC_PI_2) * Rot::y(yaw.to_radians())
    }

    /// The right eye's own turn: z the way it looks, y up.
    #[must_use]
    pub fn gaze(&self, outward: f32) -> Quat {
        self.lying(outward)
    }
}

impl Sculpt {
    /// The sculpt of a page.
    #[must_use]
    pub fn of(page: &Page, hoofed: bool) -> Self {
        let mut form = Form::default();
        trunk(&mut form, page);
        fore(&mut form, page, hoofed);
        hind(&mut form, page);
        neck(&mut form, page);
        skull(&mut form, page, hoofed);
        let face = Face::of(page);
        Self { form, face }
    }

    /// How far a place lies outside the skin; below nought inside.
    #[must_use]
    pub fn distance(&self, at: Vec3) -> f32 {
        self.form.distance(at)
    }

    /// Which way the skin faces near a place.
    #[must_use]
    pub fn normal(&self, at: Vec3) -> Vec3 {
        self.form.normal(at, 0.0015)
    }

    /// How far a place lies outside the skin as it is worn, with its lids on
    /// their globes and its lips drawn in: see [`Face::worn`].
    #[must_use]
    pub fn skin(&self, at: Vec3) -> f32 {
        self.face.worn(at, self.form.distance(at))
    }

    /// Which way that skin faces near a place, and how steeply it falls off.
    #[must_use]
    pub fn skin_slope(&self, at: Vec3) -> Vec3 {
        // As fine as the lids and lips are on this head.
        let step = 0.003 * self.face.head.long;
        // Four places at a tetrahedron's corners say as much as six on the axes.
        [
            Vec3::new(1.0, -1.0, -1.0),
            Vec3::new(-1.0, -1.0, 1.0),
            Vec3::new(-1.0, 1.0, -1.0),
            Vec3::new(1.0, 1.0, 1.0),
        ]
        .map(|way| way * self.skin(at + way * step))
        .into_iter()
        .sum::<Vec3>()
            / (4.0 * step)
    }
}

pub(super) fn trunk(form: &mut Form, page: &Page) {
    let keys = page
        .trunk
        .iter()
        .map(|&[z, top, bottom, wide, widest]| -> Key {
            let middle = bottom + (top - bottom) * widest;
            [z, -middle, wide, middle - bottom, top - middle, 2.15]
        })
        .collect();
    form.loft(Vec3::ZERO, Rot::x(std::f32::consts::FRAC_PI_2), keys, 0.0);
}

pub(super) fn neck(form: &mut Form, page: &Page) {
    let end = |[y, z, ..]: [f32; 5]| Vec3::new(0.0, y, z);
    let from = end(page.neck[0]);
    let turn = along(end(page.neck[page.neck.len() - 1]) - from);
    let keys = page
        .neck
        .iter()
        .map(|&[y, z, nape, throat, wide]| -> Key {
            let own = turn.inverse() * (Vec3::new(0.0, y, z) - from);
            [own.y, own.z, wide, throat, nape, 2.0]
        })
        .collect();
    form.loft(from, turn, keys, 0.07 * page.soft);
}

/// A long mass laid from `a` to `b`: how far past the two it reaches, and its
/// radii across and fore and aft.
fn muscle(form: &mut Form, a: Vec3, b: Vec3, reach: f32, radii: [f32; 2], blend: f32, off: Vec3) {
    let run = b - a;
    let long = Vec3::new(radii[0], run.length() * reach, radii[1]);
    form.ball((a + b) * 0.5 + off, long, along(run), blend);
}

pub(super) fn fore(form: &mut Form, page: &Page, hoofed: bool) {
    let soft = page.soft;
    let [top, point, elbow, wrist, knuckle] = page.fore.map(place);
    // Drawn in toward the withers, which stand so far ahead of the blade's top.
    let ahead = point.z - (top.z + 0.02);
    let point = point - Vec3::new(0.0, 0.012, 0.0) - Vec3::Z * (ahead * 0.20);
    let [arm, wrist_r, cannon, blade, upper] = page.arm;
    // The blade: a long flat mass from its top to the point of the shoulder.
    let run = point - top;
    form.ball(
        top + run * 0.52 - Vec3::X * 0.02,
        Vec3::new(blade * 0.62, run.length() * 0.56, blade * 1.25),
        along(run),
        0.06 * soft,
    );
    form.ball(
        point + Vec3::new(0.0, 0.012, 0.0) - Vec3::new(blade * 0.22, 0.0, blade * 0.42),
        Vec3::new(blade * 0.42, blade * 0.66, blade * 0.55),
        Quat::IDENTITY,
        0.07 * soft,
    );
    // The triceps, from the back of the blade to the point of the elbow.
    let high = Vec3::new(
        point.x - 0.025,
        top.y + (point.y - top.y) * 0.62,
        top.z + (point.z - top.z) * 0.55 - blade * 0.9,
    );
    let off = Vec3::new(0.0, 0.01, -0.005);
    muscle(
        form,
        high,
        elbow,
        0.60,
        [upper * 0.72, upper * 1.15],
        0.045 * soft,
        off,
    );
    form.cone(
        point.lerp(elbow, 0.22),
        elbow,
        [upper * 0.62, arm * 1.05],
        1.0,
        0.05 * soft,
    );
    form.ball(
        elbow + Vec3::new(-0.004, 0.012, -arm * 0.55),
        Vec3::new(arm * 0.62, arm * 0.62, arm * 0.85),
        Quat::IDENTITY,
        0.02 * soft,
    );
    // The forearm: thick above, tendons below.
    form.cone(
        elbow + Vec3::new(0.0, -0.01, 0.004),
        wrist,
        [arm, wrist_r * 0.86],
        0.88,
        0.03 * soft,
    );
    form.ball(
        elbow.lerp(wrist, 0.28) + Vec3::new(arm * 0.08, 0.0, arm * 0.22),
        Vec3::new(arm * 0.88, (elbow.y - wrist.y) * 0.32, arm * 0.98),
        Quat::IDENTITY,
        0.03 * soft,
    );
    form.ball(
        wrist + Vec3::Z * 0.002,
        Vec3::new(1.02, 1.35, 1.10) * wrist_r,
        Quat::IDENTITY,
        0.018 * soft,
    );
    let behind = if hoofed { 0.40 } else { 0.62 };
    form.ball(
        wrist + Vec3::new(0.0, 0.004, -wrist_r * behind),
        Vec3::new(0.45, 0.85, 0.50) * wrist_r,
        Quat::IDENTITY,
        0.022 * soft,
    );
    form.cone(wrist, knuckle, [wrist_r * 0.88, cannon], 1.0, 0.02 * soft);
}

pub(super) fn hind(form: &mut Form, page: &Page) {
    let soft = page.soft;
    let [hip, stifle, hock, knuckle, seat] = page.hind.map(place);
    let [gaskin, hock_r, cannon, deep, wide] = page.leg;
    // The thigh: a broad flat mass between hip, stifle and seat bone.
    let run = stifle - hip;
    form.ball(
        hip + run * 0.42 - Vec3::X * 0.012,
        Vec3::new(wide, run.length() * 0.72, deep * 0.80),
        along(run),
        0.07 * soft,
    );
    let low = stifle.lerp(hock, 0.34) - Vec3::Z * (gaskin * 0.55);
    let run = low - seat;
    form.ball(
        seat + run * 0.48 + Vec3::new(0.004, 0.0, deep * 0.30),
        Vec3::new(wide * 0.78, run.length() * 0.62, deep * 0.52),
        along(run),
        0.07 * soft,
    );
    form.ball(
        stifle - Vec3::Z * 0.004,
        Vec3::new(0.74, 1.05, 0.84) * gaskin,
        Quat::IDENTITY,
        0.07 * soft,
    );
    // The gaskin with its calf, and the tendon to the point of the hock.
    form.cone(stifle, hock, [gaskin, hock_r * 0.80], 0.82, 0.04 * soft);
    let calf = stifle.lerp(hock, 0.30);
    form.ball(
        calf - Vec3::new(0.0, 0.004, gaskin * 0.42),
        Vec3::new(0.76, 1.5, 0.95) * gaskin,
        Quat::IDENTITY,
        0.04 * soft,
    );
    let heel = hock + Vec3::new(0.0, hock_r * 0.95, -hock_r * 1.15);
    form.cone(
        calf - Vec3::new(0.0, 0.02, gaskin * 0.95),
        heel,
        [gaskin * 0.42, hock_r * 0.42],
        1.0,
        0.03 * soft,
    );
    form.ball(
        hock,
        Vec3::new(0.80, 1.25, 1.02) * hock_r,
        Quat::IDENTITY,
        0.02 * soft,
    );
    let half = hock.lerp(knuckle, 0.5);
    form.cone(heel, half, [hock_r * 0.52, cannon * 0.85], 1.0, 0.02 * soft);
    form.cone(hock, knuckle, [hock_r * 0.80, cannon], 1.0, 0.02 * soft);
}

pub(super) fn skull(form: &mut Form, page: &Page, hoofed: bool) {
    let head = HeadFrame::of(page);
    let long = head.long;
    // A small head is not run into its neck as widely as a large one: it would
    // be all neck, and its eyes under it.
    let soft = page.soft * (long / 0.35).min(1.0);
    let keys = page
        .skull
        .iter()
        .map(|&[at, middle, up, down, wide, square]| -> Key {
            [
                at * long,
                -middle * long,
                wide * long,
                down * long,
                up * long,
                square,
            ]
        })
        .collect();
    form.loft(head.from, head.turn, keys, 0.05 * soft);

    // The cheek: the arch under the eye and the jaw's muscle behind it.
    if page.cheek > 0.0 {
        let [at, middle, _, down, wide, _] = page.skull[2];
        let lying = head.lying(0.0);
        form.ball(
            head.at(wide * 0.74, middle - down * 0.30, at + 0.05),
            Vec3::new(wide * 0.30, down * 0.26, 0.17) * long * page.cheek,
            lying,
            0.03 * soft,
        );
        form.ball(
            head.at(wide * 0.66, middle - down * 0.62, at - 0.03),
            Vec3::new(wide * 0.30, down * 0.36, 0.13) * long * page.cheek,
            lying,
            0.04 * soft,
        );
    }

    // The eye: a hollow before it, the lids over the globe, the brow above.
    let [along_eye, _, up, radius, outward] = page.eye;
    let eye = head.at(page.eye_out(), up, along_eye);
    let gaze = head.gaze(outward);
    let r = radius * long;
    form.lay(
        Shape::Ball {
            at: eye + head.forward() * r * 1.35 + gaze * Vec3::Z * r * 0.55,
            radii: Vec3::new(1.1, 0.95, 1.25) * r,
            turn: gaze,
        },
        0.55 * r,
        Join::Cut,
        false,
    );
    form.ball(eye, Vec3::new(1.24, 1.10, 1.13) * r, gaze, 0.45 * r);
    if page.brow > 0.0 {
        // A weak one lies deeper; a thinner one would jut out like a shelf.
        let sunk = 0.25 + 0.75 * (1.0 - page.brow).max(0.0);
        let slant = if hoofed { 0.22 } else { -0.10 };
        form.ball(
            eye + head.up() * r * 1.05 - gaze * Vec3::Z * r * sunk,
            Vec3::new(1.35, 0.42 * page.brow.max(1.0), 0.95) * r,
            gaze * Rot::z(slant),
            0.6 * r,
        );
    }

    // Lips and chin, and the nose at the end of the round snout.
    let [reach, behind, runs, chin, nose_deep, nostril, aside, ..] = page.muzzle;
    let last = page.skull[SKULL - 1];
    let [_, middle, _, down, wide, _] = page.skull[SKULL - 2];
    let tip = last[0];
    if page.pads > 0.0 {
        form.ball(
            head.at(wide * 0.44, middle - down * 0.10, tip - behind),
            Vec3::new(wide * 0.55, down * 0.50, reach) * long * page.pads,
            head.lying(14.0),
            runs * soft,
        );
        form.lay(
            Shape::Ball {
                at: head.at(0.0, middle - down * 0.72, tip - 0.01),
                radii: Vec3::new(wide * 0.58, down * 0.34, 0.075) * long * chin,
                turn: head.lying(0.0),
            },
            0.012 * soft,
            Join::Add,
            true,
        );
    }
    let [nose_wide, nose_high] = page.nose;
    let at = nose_at(page);
    if nose_deep > 0.0 {
        form.lay(
            Shape::Ball {
                at: head.at(0.0, at[0], at[1]),
                radii: Vec3::new(nose_wide, nose_high, nose_high * nose_deep) * long,
                turn: head.lying(0.0),
            },
            0.006,
            Join::Add,
            true,
        );
        form.ball(
            head.at(
                nose_wide * 0.66,
                at[0] - nose_high * 0.08,
                at[1] - nose_high * 0.22 * nose_deep,
            ),
            Vec3::new(
                nose_wide * 0.48,
                nose_high * 0.72,
                nose_high * 0.85 * nose_deep,
            ) * long,
            head.lying(28.0),
            0.005,
        );
    }
    if nostril > 0.0 {
        // A deep comma in the side of the muzzle, open to the front.
        let hole = nose_high * nostril;
        form.lay(
            Shape::Ball {
                at: head.at(nose_wide * aside, at[0], at[1]),
                radii: Vec3::new(0.40, 0.70, 1.0) * hole * long,
                turn: head.lying(42.0) * Rot::x(0.5),
            },
            0.50 * hole * long,
            Join::Cut,
            false,
        );
    }
}

/// How far the bows of a cat's lips hang below the line, and how high they are
/// where they end, in shares of how far their middle rises.
const BOW: [f32; 2] = [0.6, -0.2];

/// Where the nose's leather stands: up and along, in shares of the head.
pub(super) fn nose_at(page: &Page) -> [f32; 2] {
    let [tip, middle, up, ..] = page.skull[SKULL - 1];
    [middle + up * 0.52, tip + page.snout() * 0.86]
}

/// The height of the mouth's line at `along`, in shares of the head: a share of
/// the way down the jaw, higher toward the lips' corner.
#[must_use]
pub fn mouth_at(page: &Page, along: f32) -> f32 {
    let tip = page.skull[SKULL - 1][0];
    let corner = mouth_corner(page);
    let back = ((tip - along) / (tip - corner)).clamp(0.0, 1.0);
    let [_, middle, _, down, _, _] = page.skull_at(along);
    // A cat's hangs under the cheek and comes up again to its corner.
    let hang = page.muzzle[7] * (1.9 * back * (1.0 - back) - 1.5 * back * back);
    middle - down * (0.40 + 0.12 * back) - hang
}

/// The same `across` from the middle of the head as well: before a cat's muzzle
/// the line rises to the nose, and hangs in a bow under the pad on either side.
#[must_use]
pub fn lips_at(page: &Page, across: f32, along: f32) -> f32 {
    let line = mouth_at(page, along);
    let tip = page.skull[SKULL - 1][0];
    let before = ((along - tip) / 0.06 + 1.0).clamp(0.0, 1.0);
    if page.muzzle[7] == 0.0 || before == 0.0 {
        return line;
    }
    // From the middle to where the muzzle turns to its side.
    let share = (across.abs() / page.skull[SKULL - 2][4]).min(1.0);
    let off = (2.0 * share - 1.0) * (2.0 * share - 1.0);
    let end = if share < 0.5 { 1.0 } else { BOW[1] };
    line + page.muzzle[7] * (off * (end + BOW[0]) - BOW[0]) * before
}

/// How far along the head the corner of the mouth lies.
#[must_use]
pub fn mouth_corner(page: &Page) -> f32 {
    let (eye, tip) = (page.eye[0], page.skull[SKULL - 1][0]);
    eye + (tip - eye) * page.muzzle[8]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animal::kinds;

    #[test]
    fn a_sculpt_is_the_same_left_and_right() {
        let sculpt = Sculpt::of(&kinds::WOLF, false);
        for at in [
            Vec3::new(0.1, 0.5, 0.0),
            Vec3::new(0.05, 1.1, 0.5),
            Vec3::new(0.12, 0.3, -0.8),
        ] {
            let twin = Vec3::new(-at.x, at.y, at.z);
            assert!((sculpt.distance(at) - sculpt.distance(twin)).abs() < 1e-6);
        }
    }

    #[test]
    fn a_sculpt_is_the_same_wherever_its_page_stands() {
        for (name, page) in kinds::PAGES {
            let mut moved = *page;
            moved.shift(0.25);
            let [own, moved] = [page, &moved].map(|page| Sculpt::of(page, false));
            for i in 0..600 {
                let part = |by: f32| (i as f32 * by).fract();
                let at = Vec3::new(
                    part(0.618) * 0.3,
                    part(0.755) * 1.3,
                    part(0.569) * 2.4 - 1.4,
                );
                let off = own.skin(at) - moved.skin(at + Vec3::Z * 0.25);
                assert!(off.abs() < 1e-4, "{name}: {at} lies {off} otherwise");
            }
        }
    }

    #[test]
    fn the_bones_lie_inside_the_skin() {
        for (name, page) in kinds::PAGES {
            let sculpt = Sculpt::of(page, false);
            for joint in page.fore[1..4].iter().chain(&page.hind[..3]) {
                let deep = sculpt.distance(place(*joint));
                assert!(deep < 0.0, "{name}: {joint:?} lies {deep} outside");
            }
        }
    }
}
