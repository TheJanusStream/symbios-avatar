//! A scaled animal's outer form.
//!
//! Two things say it. **The line**: from the tail's tip through trunk and neck to
//! the nose, with a section round it everywhere, so a tail grows out of its trunk
//! without a step and every place has a name: so far along, so far round. **The
//! flesh**: the masses every other animal is sculpted of too ([`super::super::sculpt`]),
//! with a tail among them, which the woven net is then drawn onto, so shoulder and
//! thigh swell out of the flank.

use glam::{Vec2, Vec3};

use super::super::form::{Form, Key};
use super::super::page::{NECK, Page, SKULL, TAIL};
use super::super::sculpt::{self, HeadFrame, along, place};
use super::Scaly;
use crate::det::{self, DetMath};

/// One section in the middle plane: where its middle stands (y, z), its reach
/// up and down, its half width and its squareness.
type Row = [f32; 6];

/// Which of a page's sections of the trunk and of the neck the line runs
/// through: the last ones of the trunk are the breast below the neck.
const OF_TRUNK: usize = 7;
const OF_NECK: std::ops::Range<usize> = 1..NECK - 1;
const ROWS: usize = (TAIL - 1) + OF_TRUNK + (NECK - 2) + (SKULL - 1);

/// A place on the line: the section there and how it stands.
#[derive(Clone, Copy, Debug)]
pub(super) struct Section {
    pub middle: Vec3,
    /// The way the line runs, toward the nose.
    pub along: Vec3,
    /// The way to the back, the nape and the crown.
    pub up: Vec3,
    pub reach: [f32; 2],
    pub wide: f32,
    pub square: f32,
}

/// The whole form.
#[derive(Clone, Debug)]
pub(super) struct Shape {
    rows: [Row; ROWS],
    slopes: [Row; ROWS],
    /// How far along the line each section stands.
    pub knots: [f32; ROWS],
    pub head: HeadFrame,
    flesh: Form,
    trunk: Form,
    /// Whether its legs stand under it, and do not reach out to the side.
    pub upright: bool,
}

fn power(of: f32, to: f32) -> f32 {
    of.signum() * of.abs().det_powf(to)
}

/// How high and how wide the tail is at a point of the page against its radius:
/// as thick as it is there at its root, and more and more the kind's own.
fn flat(scaly: &Scaly, k: f32) -> [f32; 2] {
    let share = (k / 2.5).min(1.0);
    scaly.tail.map(|own| 1.0 + (own - 1.0) * share)
}

/// How far down from its middle at `y` a tail may reach: not into the ground.
fn under(y: f32, reach: f32) -> f32 {
    reach.min((y - 0.03).max(0.008))
}

impl Shape {
    pub fn of(page: &Page, scaly: &Scaly) -> Self {
        let head = HeadFrame::of(page);
        let mut rows = [[0.0; 6]; ROWS];
        let tail = (1..TAIL).rev().map(|k| {
            let [y, z, radius] = page.tail[k];
            let [high, wide] = flat(scaly, k as f32);
            [
                y,
                z,
                radius * high,
                under(y, radius * high),
                radius * wide,
                2.0,
            ]
        });
        let trunk = page.trunk[..OF_TRUNK]
            .iter()
            .map(|&[z, top, bottom, wide, widest]| {
                let middle = bottom + (top - bottom) * widest;
                [middle, z, top - middle, middle - bottom, wide, 2.15]
            });
        let neck = page.neck[OF_NECK]
            .iter()
            .map(|&[y, z, nape, throat, wide]| [y, z, nape, throat, wide, 2.0]);
        let skull = page.skull[1..].iter().map(|own| {
            let at = head.at(0.0, own[1], own[0]);
            let sizes = [own[2], own[3], own[4]].map(|size| size * head.long());
            [at.y, at.z, sizes[0], sizes[1], sizes[2], own[5]]
        });
        for (row, own) in rows
            .iter_mut()
            .zip(tail.chain(trunk).chain(neck).chain(skull))
        {
            *row = own;
        }
        let mut knots = [0.0; ROWS];
        for i in 1..ROWS {
            let far = Vec2::new(rows[i][0] - rows[i - 1][0], rows[i][1] - rows[i - 1][1]);
            knots[i] = knots[i - 1] + far.length().max(1e-4);
        }
        let slopes = std::array::from_fn(|i| {
            let (before, after) = (i.max(1) - 1, (i + 1).min(ROWS - 1));
            std::array::from_fn(|c| {
                if i == 0 || i == ROWS - 1 {
                    return (rows[after][c] - rows[before][c]) / (knots[after] - knots[before]);
                }
                let (a, b) = (knots[i] - knots[before], knots[after] - knots[i]);
                let rising = (rows[i][c] - rows[before][c]) / a;
                let on = (rows[after][c] - rows[i][c]) / b;
                (rising * b + on * a) / (a + b)
            })
        });
        let mut alone = Form::default();
        sculpt::trunk(&mut alone, page);
        Self {
            rows,
            slopes,
            knots,
            head,
            flesh: flesh(page, scaly),
            trunk: alone,
            upright: upright(page, scaly),
        }
    }

    /// Where the line leaves the tail, where it leaves the trunk, where it reaches
    /// the skull, and its end.
    pub fn marks(&self) -> [f32; 4] {
        const TRUNK_AT: usize = TAIL - 1;
        const NECK_AT: usize = TRUNK_AT + OF_TRUNK;
        [
            self.knots[TRUNK_AT],
            self.knots[NECK_AT - 1],
            self.knots[NECK_AT + NECK - 2],
            self.knots[ROWS - 1],
        ]
    }

    /// How far along the line the place nearest to one in the middle plane is.
    pub fn along(&self, at: Vec3) -> f32 {
        let mut best = (f32::MAX, 0.0);
        for i in 1..ROWS {
            let [a, b] = [i - 1, i].map(|k| Vec2::new(self.rows[k][0], self.rows[k][1]));
            let run = b - a;
            let share =
                ((Vec2::new(at.y, at.z) - a).dot(run) / run.length_squared()).clamp(0.0, 1.0);
            let far = (a + run * share).distance_squared(Vec2::new(at.y, at.z));
            if far < best.0 {
                best = (
                    far,
                    self.knots[i - 1] + (self.knots[i] - self.knots[i - 1]) * share,
                );
            }
        }
        best.1
    }

    /// How far outside the trunk alone a place lies.
    pub fn off_trunk(&self, at: Vec3) -> f32 {
        self.trunk.distance(at)
    }

    /// How far outside all its flesh a place lies.
    pub fn off(&self, at: Vec3) -> f32 {
        self.flesh.distance(at)
    }

    /// Which way the flesh faces near a place.
    pub fn facing(&self, at: Vec3) -> Vec3 {
        self.flesh.normal(at, 0.003)
    }

    fn row(&self, s: f32) -> Row {
        let i = (1..ROWS - 1).take_while(|&i| self.knots[i] <= s).count();
        let step = self.knots[i + 1] - self.knots[i];
        let t = ((s - self.knots[i]) / step).clamp(0.0, 1.0);
        let (t2, t3) = (t * t, t * t * t);
        let stand = [
            2.0 * t3 - 3.0 * t2 + 1.0,
            (t3 - 2.0 * t2 + t) * step,
            3.0 * t2 - 2.0 * t3,
            (t3 - t2) * step,
        ];
        let (a, b, da, db) = (
            &self.rows[i],
            &self.rows[i + 1],
            &self.slopes[i],
            &self.slopes[i + 1],
        );
        std::array::from_fn(|c| {
            a[c] * stand[0] + da[c] * stand[1] + b[c] * stand[2] + db[c] * stand[3]
        })
    }

    pub fn section(&self, s: f32) -> Section {
        let own = self.row(s);
        // Which way the line runs is asked over as long a piece of it as the body
        // is thick there: a thick neck that turns into the head at once would
        // else have its sections cross each other.
        let window = (own[2] + own[3]) * 0.45;
        let end = self.knots[ROWS - 1];
        let mut along = Vec3::ZERO;
        for share in [0.5, 1.0, 1.5] {
            let (a, b) = (
                self.row((s - window * share).max(0.0)),
                self.row((s + window * share).min(end)),
            );
            along += Vec3::new(0.0, b[0] - a[0], b[1] - a[1]).normalize_or_zero();
        }
        let along = along.normalize_or(Vec3::Z);
        // The skull stands by its own frame.
        let [_, _, skull, _] = self.marks();
        let own_way = ((s - skull) / (window * 1.6)).clamp(0.0, 1.0);
        let along = along.lerp(self.head.forward(), own_way).normalize_or(along);
        Section {
            middle: Vec3::new(0.0, own[0], own[1]),
            along,
            up: Vec3::new(0.0, along.z, -along.y),
            reach: [own[2].max(1e-3), own[3].max(1e-3)],
            wide: own[4].max(1e-3),
            square: own[5].max(1.4),
        }
    }

    /// The place `s` along the line and `round` from the back, in radians: nought
    /// the back, a half turn the belly, the left flank between them.
    pub fn at(&self, s: f32, round: f32) -> Vec3 {
        let own = self.section(s);
        let (sin, cos) = det::sin_cos(round);
        let reach = own.reach[usize::from(cos <= 0.0)];
        let to = 2.0 / own.square;
        own.middle + Vec3::X * (own.wide * power(sin, to)) + own.up * (reach * power(cos, to))
    }
}

/// The tail as one mass, strung on the straight way from its root to its tip.
fn tail(form: &mut Form, page: &Page, scaly: &Scaly) {
    let end = |k: usize| Vec3::new(0.0, page.tail[k][0], page.tail[k][1]);
    let (from, turn) = (end(0), along(end(TAIL - 1) - end(0)));
    // Its root lies in the rump, or the two would meet in a groove.
    let back = turn.inverse() * (end(0) - end(1));
    let [_, _, first] = page.tail[0];
    let mut keys: Vec<Key> = vec![[back.y * 0.7, back.z * 0.5, first, first, first, 2.0]];
    keys.extend((0..TAIL).map(|k| {
        let own = turn.inverse() * (end(k) - from);
        let radius = page.tail[k][2];
        let [high, wide] = flat(scaly, k as f32);
        [
            own.y,
            own.z,
            radius * wide,
            radius * high,
            under(page.tail[k][0], radius * high),
            2.0,
        ]
    }));
    form.loft(from, turn, keys, 0.10 * page.soft);
}

/// Whether its elbows stand out to the side and not under it.
fn sprawls(page: &Page) -> bool {
    let [_, shoulder, elbow, ..] = page.fore;
    elbow[2] - shoulder[2] > 0.09
}

/// Whether its legs stand under it. A dinosaur stood on upright legs, however broad
/// it was between them.
fn upright(page: &Page, scaly: &Scaly) -> bool {
    !sprawls(page) || scaly.dino.is_some()
}

/// The foreleg of an animal that lies between its elbows: a round upper arm out
/// of the shoulder's side, and a forearm that stands under the elbow.
fn arm(form: &mut Form, page: &Page) {
    let soft = page.soft;
    let [_, point, elbow, wrist, knuckle] = page.fore.map(place);
    let [arm, wrist_r, cannon, blade, upper] = page.arm;
    let out = elbow - point;
    form.ball(
        point - out * 0.10 + Vec3::Y * blade * 0.10,
        Vec3::new(blade * 0.95, blade * 0.92, blade * 1.25),
        glam::Quat::IDENTITY,
        0.09 * soft,
    );
    form.cone(point, elbow, [upper, arm * 1.02], 1.0, 0.07 * soft);
    form.ball(
        point.lerp(elbow, 0.45) - Vec3::Z * upper * 0.12,
        Vec3::new(upper * 0.86, out.length() * 0.42, upper * 1.02),
        along(out),
        0.05 * soft,
    );
    form.cone(elbow, wrist, [arm * 0.98, wrist_r * 0.90], 1.0, 0.03 * soft);
    form.ball(
        elbow.lerp(wrist, 0.30),
        Vec3::new(arm * 1.04, elbow.distance(wrist) * 0.34, arm * 1.10),
        along(wrist - elbow),
        0.03 * soft,
    );
    form.cone(wrist, knuckle, [wrist_r, cannon], 1.0, 0.02 * soft);
}

/// And its hind leg.
fn thigh(form: &mut Form, page: &Page) {
    let soft = page.soft;
    let [hip, stifle, hock, knuckle, _] = page.hind.map(place);
    let [gaskin, hock_r, cannon, deep, _] = page.leg;
    let out = stifle - hip;
    form.cone(hip, stifle, [deep * 0.86, gaskin * 1.05], 1.0, 0.10 * soft);
    form.ball(
        hip + out * 0.42 - Vec3::Z * deep * 0.16,
        Vec3::new(deep * 0.66, out.length() * 0.52, deep * 0.80),
        along(out),
        0.08 * soft,
    );
    form.cone(stifle, hock, [gaskin, hock_r * 0.90], 1.0, 0.03 * soft);
    form.ball(
        stifle.lerp(hock, 0.32) - Vec3::Z * gaskin * 0.18,
        Vec3::new(gaskin * 0.98, stifle.distance(hock) * 0.36, gaskin * 1.08),
        along(hock - stifle),
        0.03 * soft,
    );
    form.cone(hock, knuckle, [hock_r, cannon], 1.0, 0.02 * soft);
}

/// The hind leg of an animal that stands on it as a great cat does: a broad
/// haunch, and below it no more than bone in a round sleeve.
fn haunch(form: &mut Form, page: &Page) {
    let soft = page.soft;
    let [hip, stifle, hock, knuckle, seat] = page.hind.map(place);
    let [gaskin, hock_r, cannon, deep, wide] = page.leg;
    let run = stifle - hip;
    form.ball(
        hip + run * 0.40,
        Vec3::new(wide, run.length() * 0.80, deep * 0.80),
        along(run),
        0.08 * soft,
    );
    let low = stifle.lerp(hock, 0.20);
    form.cone(seat, low, [wide * 0.80, gaskin * 0.95], 1.0, 0.09 * soft);
    form.cone(
        stifle,
        hock,
        [gaskin * 1.06, hock_r * 0.94],
        1.0,
        0.05 * soft,
    );
    form.ball(
        stifle.lerp(hock, 0.36) - Vec3::Z * gaskin * 0.24,
        Vec3::new(gaskin * 0.92, stifle.distance(hock) * 0.40, gaskin * 1.02),
        along(hock - stifle),
        0.05 * soft,
    );
    form.cone(hock, knuckle, [hock_r, cannon], 1.0, 0.03 * soft);
    // The heel stands out behind, with the tendon down to it.
    let heel = hock + Vec3::new(0.0, hock_r * 0.35, -hock_r * 0.80);
    form.cone(
        stifle.lerp(hock, 0.45) - Vec3::Z * gaskin * 0.45,
        heel,
        [gaskin * 0.40, hock_r * 0.52],
        1.0,
        0.05 * soft,
    );
}

/// Everything it is made of.
fn flesh(page: &Page, scaly: &Scaly) -> Form {
    let mut form = Form::default();
    sculpt::trunk(&mut form, page);
    tail(&mut form, page, scaly);
    if upright(page, scaly) {
        sculpt::fore(&mut form, page, false);
        haunch(&mut form, page);
    } else {
        arm(&mut form, page);
        thigh(&mut form, page);
    }
    sculpt::neck(&mut form, page);
    sculpt::skull(&mut form, page, false);
    let head = HeadFrame::of(page);
    let long = head.long();
    // Where the jaw's muscle stands out behind the lips' corner.
    if scaly.jowl > 0.0 {
        let [at, middle, up, down, wide, _] = page.skull[2];
        form.ball(
            head.at(wide * 0.72, middle - down * 0.18, at - 0.06),
            Vec3::new(wide * 0.50, (up + down) * 0.36, 0.17) * long * scaly.jowl,
            head.lying(0.0),
            0.05 * page.soft,
        );
    }
    // A pair of low ridges along the muzzle that end in the nostrils.
    if scaly.ridge > 0.0 {
        let [tip, middle, up, _, wide, _] = page.skull[SKULL - 1];
        let r = 0.05 * long * scaly.ridge;
        form.ball(
            head.at(wide * 0.52, middle + up * 0.80, tip - 0.01),
            Vec3::new(1.0, 0.85, 1.5) * r,
            head.lying(12.0),
            0.9 * r,
        );
        let [eye_at, _, eye_up, radius, _] = page.eye;
        let from = head.at(
            page.eye_out() * 0.72,
            eye_up + radius * 1.3,
            eye_at + radius * 1.2,
        );
        let to = head.at(wide * 0.50, middle + up * 0.70, tip - 0.06);
        form.cone(from, to, [r * 0.62, r * 0.42], 1.0, r * 1.1);
    }
    // The bony roof over the eye, which looks out from under it.
    if scaly.brow > 0.0 {
        let [eye_at, _, eye_up, radius, _] = page.eye;
        let r = radius * long * 0.62 * scaly.brow;
        let up = eye_up + radius * (1.05 + 0.35 * scaly.brow);
        let from = head.at(
            page.eye_out() * 0.84,
            up - radius * 0.30,
            eye_at + radius * 1.9,
        );
        let to = head.at(
            page.eye_out() * 1.03,
            up + radius * 0.35,
            eye_at - radius * 1.7,
        );
        form.cone(from, to, [r * 0.75, r], 1.0, r * 0.8);
    }
    if let Some(own) = scaly.dino {
        super::dino::masses(&mut form, page, own);
    }
    form
}
