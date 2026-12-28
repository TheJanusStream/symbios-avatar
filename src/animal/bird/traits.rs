//! What the sliders of [`super::super::traits`] do to a bird: the same words, each
//! bending the page of a bird as a whole.

use super::super::traits::Traits;
use super::page::{NECK, Page};
use super::shape::Shape;
use super::{Bird, crown};
use crate::det::DetMath;

/// The largest an eye may be in shares of the head, unless a species has it larger:
/// past it the two sockets meet within the skull.
const EYE: f32 = 0.135;
/// How far the neck may be drawn in: the head stands on the shoulders.
const SHORTEST: f32 = 0.86;

impl Bird {
    /// The same bird bent by its sliders, and how many times as tall it is.
    pub(in crate::animal) fn bent(mut self, by: &Traits) -> (Self, f32) {
        let times = |slider: f32, most: f32, young: f32| {
            most.det_powf(slider) * young.det_powf(by.young.clamp(0.0, 1.0))
        };
        let before = crown(&Shape::of(&self.page));
        let page = &mut self.page;
        let own = *page;

        page.beak[0] *= times(by.muzzle, 1.6, 0.58);
        page.beak[1] *= times(by.muzzle * 0.3, 1.6, 0.92);
        let eye = own.eye[3].max(EYE);
        page.eye[3] = (own.eye[3] * times(by.eyes, 1.45, 1.34)).min(eye * 1.12);
        // A young one looks out from lower and further before.
        page.face[0] *= times(0.0, 1.0, 0.35);

        let head = times(by.head, 1.4, 1.42);
        page.head[3] *= head;
        // A long neck gives more than an owl's, which has none to give.
        let stands = own.head[0].min(1.0);
        let neck = times(by.neck, 1.7, 1.0 - 0.45 * stands).max(if own.head[0] < 0.26 {
            SHORTEST
        } else {
            0.0
        });
        for (k, row) in page.neck.iter_mut().enumerate() {
            row[0] *= neck;
            row[1] *= neck;
            // As wide above as the head has grown, and below as it was.
            let share = (k + 1) as f32 / NECK as f32;
            for reach in &mut row[2..] {
                *reach *= 1.0 + (head.det_powf(0.9) - 1.0) * share;
            }
        }
        page.head[0] *= neck;
        page.head[1] *= neck;

        let heft = times(by.heft, 1.32, 1.05) * times(by.fur, 1.07, 1.03);
        for row in &mut page.trunk {
            for reach in &mut row[1..4] {
                *reach *= heft;
            }
        }
        for row in &mut page.neck[..NECK - 1] {
            for reach in &mut row[2..] {
                *reach *= 1.0 + (heft - 1.0) * 0.7;
            }
        }
        for radius in &mut page.girth {
            *radius *= times(by.heft, 1.22, 1.22);
        }
        page.toes[0] *= times(0.0, 1.0, 1.10);
        page.toes[1] *= times(by.heft, 1.15, 1.20);

        legs(page, times(by.legs, 1.5, 0.80));
        for bone in &mut page.arm[..4] {
            *bone *= times(0.0, 1.0, 0.84);
        }
        for quill in &mut page.quills[..2] {
            *quill *= times(0.0, 1.0, 0.72);
        }
        let tail = times(by.tail, 1.5, 0.62);
        page.tail[0] *= tail;
        page.tail[1] *= tail;
        self.grown[0] *= times(by.ears, 1.6, 0.80) * head;
        self.grown[1] *= tail;

        clear(page);

        // A longer body is all the rest smaller against it.
        let long = times(by.long, 1.28, 0.94);
        shrink(page, 1.0 / long);
        self.grown[0] /= long;
        self.grown[1] /= long;
        let after = crown(&Shape::of(&self.page));
        (self, long * after / before)
    }
}

/// How far the belly keeps off the ground, in trunk lengths.
const CLEAR: f32 = 0.075;

/// Stands a bird up as far as its belly needs.
fn clear(page: &mut Page) {
    let shape = Shape::of(page);
    let end = shape.marks()[0];
    let low = (0..=16)
        .map(|k| shape.at(end * k as f32 / 16.0, std::f32::consts::PI).y)
        .fold(f32::MAX, f32::min);
    let short = CLEAR - low;
    if short > 0.0 {
        let ball = page.leg[3][0];
        legs(page, 1.0 + short / (page.leg[0][0] - ball).max(0.05));
    }
}

/// Longer or shorter legs under the same feet.
fn legs(page: &mut Page, by: f32) {
    let ball = page.leg[3][0];
    for [y, z, _] in &mut page.leg[..3] {
        *y = ball + (*y - ball) * by;
        *z *= by.min(1.0) * 0.5 + 0.5;
    }
}

/// Everything but the trunk's length so many times as large.
fn shrink(page: &mut Page, by: f32) {
    for row in &mut page.trunk {
        for reach in &mut row[1..4] {
            *reach *= by;
        }
    }
    for reach in page.neck.iter_mut().flatten() {
        *reach *= by;
    }
    for own in [0, 1, 3] {
        page.head[own] *= by;
    }
    page.seat[1] *= by;
    for reach in page.leg.iter_mut().flatten().chain(&mut page.girth) {
        *reach *= by;
    }
    page.toes[0] *= by;
    page.toes[1] *= by;
    for bone in &mut page.arm[..4] {
        *bone *= by;
    }
    page.arm[5] *= by;
    for own in [0, 1] {
        page.quills[own] *= by;
        page.tail[own] *= by;
    }
}
