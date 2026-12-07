//! The face's crease lines (#502), on real builds and on a curve drawn by
//! hand.

use glam::Vec3;

use super::lines::{self, Lines};
use crate::face::guides::{Guide, Kind, Point};
use crate::plan::{Archetype, Zone};
use crate::texture::bake::bake_measured;
use crate::texture::skin::{Condition, Measured, paint_skin_measured, width_across};
use crate::{Avatar, AvatarConfig, AvatarRecord, PolyMesh, QuadrupedParams, WingedParams};

/// The default person, the body every skin audit of milestone #24 reads.
fn person() -> AvatarRecord {
    AvatarRecord::new("Skin", Archetype::default())
}

/// A person built, with the lines its build drew with.
fn built(record: &AvatarRecord) -> (Avatar, Lines) {
    let _ = lines::last();
    let avatar = Avatar::build(record).expect("a person builds");
    let lines = lines::last().expect("a person's build draws lines");
    (avatar, lines)
}

/// The kinds found on one side of the face and mirrored to the other.
fn paired(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Nostril | Kind::Fold | Kind::Lid | Kind::Jaw | Kind::Ear
    )
}

/// The plane the paired curves mirror across: the mean `x` of their ends,
/// which is the head's middle when every one of them has its twin.
fn middle(lines: &Lines) -> f32 {
    let xs: Vec<f32> = lines
        .segments()
        .filter(|segment| paired(segment.3))
        .flat_map(|(ends, ..)| ends.map(|end| end.x))
        .collect();
    xs.iter().sum::<f32>() / xs.len() as f32
}

/// `at` mirrored across the plane `x = middle`.
fn mirrored(at: Vec3, middle: f32) -> Vec3 {
    Vec3::new(2.0 * middle - at.x, at.y, at.z)
}

/// A direction mirrored across any plane of constant `x`.
fn flipped(direction: Vec3) -> Vec3 {
    direction * Vec3::new(-1.0, 1.0, 1.0)
}

/// The distance from `at` to segment `ends`.
fn distance([from, to]: [Vec3; 2], at: Vec3) -> f32 {
    let span = to - from;
    let along = ((at - from).dot(span) / span.length_squared()).clamp(0.0, 1.0);
    at.distance(from + span * along)
}

/// How far past a stroke's reach nothing is left: a segment is binned in
/// every cell whose middle lies within its reach and half a cell's diagonal,
/// and a point of such a cell can lie another half diagonal on (cells of
/// 8 mm, a diagonal of 13.9 mm).
const PAST: f32 = 0.014;

#[test]
fn two_builds_of_one_record_draw_the_same_lines() {
    // **A texture that must rebuild identically from its record**: the
    // curves are cast and bisected with arithmetic and square roots alone,
    // in a fixed order, and binned in a grid that hashes nothing.
    let record = person();
    let (first, lines) = built(&record);
    let (second, again) = built(&record);
    assert!(lines == again, "the lines differ between two builds");
    assert_eq!(first.skin.albedo, second.skin.albedo, "albedo bytes differ");
    println!(
        "segments by kind {:?} of {:?}; the table holds {} bytes",
        lines.counts(),
        Kind::ALL,
        lines.heap()
    );
    // Every curve found something on the default person: none was left out.
    for (kind, count) in Kind::ALL.into_iter().zip(lines.counts()) {
        assert!(count > 0, "no {kind:?} drawn");
    }
}

#[test]
fn a_lines_skirt_falls_on_its_occluded_side_only() {
    // A straight curve drawn by hand, its skin facing `+z` and its shade
    // falling toward `+y`: the core is the same on both sides, the skirt on
    // `+y` alone.
    let point = |x: f32| Point {
        at: Vec3::new(x, 0.0, 0.0),
        side: Vec3::Y,
        normal: Vec3::Z,
        weight: 1.0,
    };
    for kind in Kind::ALL {
        let lines = Lines::of(&[Guide {
            kind,
            points: (-4..=4).map(|step| point(step as f32 * 0.0025)).collect(),
        }]);
        let on_a_part = kind == Kind::Ear;
        let aa = 0.000_1;
        let mask = |at: Vec3| lines.mask(at, Vec3::Z, on_a_part, |_| aa);
        let (width, reach) = Lines::reach(kind);
        let full = mask(Vec3::ZERO);
        assert!(full > 0.0, "{kind:?} draws nothing on its own curve");
        assert!(
            (mask(Vec3::new(0.0, -0.5 * width, 0.0)) - full).abs() < 1e-6,
            "{kind:?}: the core is not flat on the open side"
        );
        let end = Lines::end(kind);
        let mut offset = width + 1.01 * aa;
        while offset < end - aa {
            let shaded = mask(Vec3::new(0.0, offset, 0.0));
            let open = mask(Vec3::new(0.0, -offset, 0.0));
            assert_eq!(open, 0.0, "{kind:?}: {offset} m on the open side");
            assert!(shaded > 0.0, "{kind:?}: {offset} m on the occluded side");
            offset += 0.000_25;
        }
        // Past the stroke's end nothing at all, not a tail; at the reach,
        // under 2% of the line; past every cell that holds it, nothing on
        // either side.
        assert_eq!(mask(Vec3::new(0.0, end + aa, 0.0)), 0.0, "{kind:?}");
        assert!(mask(Vec3::new(0.0, reach, 0.0)) < 0.02 * full, "{kind:?}");
        for sign in [-1.0, 1.0] {
            assert_eq!(mask(Vec3::new(0.0, sign * (reach + PAST), 0.0)), 0.0);
        }
        // **The guards, on the same curve.** Skin facing away from the
        // curve's takes none of it, and a curve draws only on what drew it:
        // an ear's fold on an ear, every other line on the head's own skin.
        assert_eq!(lines.mask(Vec3::ZERO, -Vec3::Z, on_a_part, |_| aa), 0.0);
        assert_eq!(lines.mask(Vec3::ZERO, Vec3::Y, on_a_part, |_| aa), 0.0);
        assert_eq!(lines.mask(Vec3::ZERO, Vec3::Z, !on_a_part, |_| aa), 0.0);
    }
}

#[test]
fn a_coarse_texel_takes_a_fainter_line_not_a_wider_one() {
    // **The defect it guards** (#502's critic): a core eased over a
    // smoothstep as wide as the texel kept its full strength out to half a
    // texel past its width, so on coarse texels a line painted at full
    // darkness several times its own width - the jaw's 0.6 mm core 3.6 mm
    // wide. Averaged over the texel, a line's ink, its mask summed across
    // it, is the same however coarse the texel, and where the texel is wider
    // than the core its peak falls instead.
    let point = |x: f32| Point {
        at: Vec3::new(x, 0.0, 0.0),
        side: Vec3::Y,
        normal: Vec3::Z,
        weight: 1.0,
    };
    for kind in Kind::ALL {
        let lines = Lines::of(&[Guide {
            kind,
            points: (-4..=4).map(|step| point(step as f32 * 0.0025)).collect(),
        }]);
        let on_a_part = kind == Kind::Ear;
        let (_, reach) = Lines::reach(kind);
        let across = |wide: f32| {
            let step = 0.000_01;
            let (mut ink, mut peak) = (0.0f32, 0.0f32);
            let mut offset = -reach;
            while offset <= reach {
                let mask = lines.mask(Vec3::new(0.0, offset, 0.0), Vec3::Z, on_a_part, |_| wide);
                ink += mask * step;
                peak = peak.max(mask);
                offset += step;
            }
            (ink, peak)
        };
        let (fine, fine_peak) = across(0.000_1);
        let (coarse, coarse_peak) = across(0.003);
        println!(
            "{kind:?}: ink {:.3} mm fine, {:.3} mm coarse; peak {fine_peak:.3}, {coarse_peak:.3}",
            fine * 1000.0,
            coarse * 1000.0
        );
        assert!(
            (coarse - fine).abs() < 0.02 * fine,
            "{kind:?}: ink {fine} on a fine texel, {coarse} on a coarse one"
        );
        assert!(
            coarse_peak < 0.8 * fine_peak,
            "{kind:?}: peak {fine_peak} on a fine texel, {coarse_peak} on a coarse one"
        );
    }
}

#[test]
fn an_ears_texels_are_read_at_their_own_width() {
    // **The defect it guards** (#502's critic): the bake measures no
    // footprint on an attached part, and the widest step to a neighbour, read
    // instead, crossed the ear's chart edges, 4.5 to 15 mm at the median, so
    // every ear texel averaged its fold over the widest window the lines
    // allow (3 mm). The nearer neighbour along each axis is the ear's own
    // step.
    let record = person();
    let (avatar, lines) = built(&record);
    let parts = &avatar.parts;
    let placed = placed(&avatar);
    let borrowed: Vec<(&PolyMesh, Zone, &[f32])> = placed
        .iter()
        .map(|(mesh, zone, mouth)| (mesh, *zone, mouth.as_slice()))
        .collect();
    let (geometry, footprints, _) = bake_measured(
        &parts.body,
        &parts.unwrap,
        &borrowed,
        &[],
        AvatarConfig::default().atlas,
    );
    let ears: Vec<([Vec3; 2], Vec3)> = lines
        .segments()
        .filter(|segment| segment.3 == Kind::Ear)
        .map(|(ends, side, ..)| (ends, side[0].lerp(side[1], 0.5).normalize()))
        .collect();
    let mut widths = Vec::new();
    for (index, texel) in geometry.texels.iter().enumerate() {
        let Some(texel) = texel else { continue };
        if !footprints.on_a_part(index) {
            continue;
        }
        let nearest = ears
            .iter()
            .map(|&(ends, side)| (distance(ends, texel.position), side))
            .min_by(|one, other| one.0.total_cmp(&other.0));
        if let Some((_, across)) = nearest.filter(|&(near, _)| near < 0.003) {
            widths.push(width_across(&geometry, index, texel.position, across));
        }
    }
    widths.sort_by(f32::total_cmp);
    let median = widths[widths.len() / 2];
    println!(
        "{} ear texels near the fold: width across it {:.2} mm at the median, {:.2} at the 90th \
         percentile",
        widths.len(),
        median * 1000.0,
        widths[widths.len() * 9 / 10] * 1000.0
    );
    assert!(widths.len() > 50, "only {} ear texels", widths.len());
    assert!(median < 0.003, "an ear's texels read {median} m wide");
}

#[test]
fn a_real_lines_skirt_falls_on_its_occluded_side() {
    // On the default person: just past each segment's core, the occluded side
    // takes more of the segment's own line than the open side does. **Each
    // kind read alone**, every segment judged: where two curves meet, the
    // nostril's faded tail and the fold that starts at the wing, the open side
    // of one lies in the other's stroke, which says nothing about the side
    // either one's skirt falls on.
    let (_, lines) = built(&person());
    let alone = Kind::ALL.map(|kind| lines.alone(kind));
    let segments: Vec<_> = lines.segments().collect();
    let mut shaded_more = 0usize;
    let mut open_bare = [0usize; Kind::ALL.len()];
    for &(ends, side, normal, kind) in &segments {
        let slot = Kind::ALL.iter().position(|&each| each == kind).unwrap();
        let (width, _) = Lines::reach(kind);
        let at = ends[0].lerp(ends[1], 0.5);
        let side = side[0].lerp(side[1], 0.5).normalize();
        let normal = normal[0].lerp(normal[1], 0.5).normalize();
        let offset = width + 0.0006;
        let mask = |at: Vec3| alone[slot].mask(at, normal, kind == Kind::Ear, |_| 0.0002);
        let (shaded, open) = (mask(at + side * offset), mask(at - side * offset));
        shaded_more += usize::from(shaded > open);
        if shaded <= open {
            println!("{kind:?} at {at}: shaded {shaded:.4}, open {open:.4}");
        }
        open_bare[slot] += usize::from(open == 0.0);
    }
    println!(
        "of {} segments, {shaded_more} shade more on the occluded side; open side bare by kind \
         {open_bare:?} of {:?}",
        segments.len(),
        lines.counts()
    );
    assert_eq!(shaded_more, segments.len(), "a skirt on the open side");
}

#[test]
fn a_curve_never_turns_its_skin_or_its_side_over_between_two_points() {
    // **The defect it guards** (#502): the nostril's points were cast at the
    // wing's crease from in front, and a ray there met the wing's flank or
    // the cheek's wall of the groove a tenth of a millimetre either way, so
    // two neighbouring points faced up to 150 degrees apart and the side the
    // skirt falls on flipped with them. Along every curve, two neighbouring
    // points face within a right angle of each other, and so do their sides.
    let (_, lines) = built(&person());
    let mut least = [(1.0f32, 1.0f32); Kind::ALL.len()];
    for (_, side, normal, kind) in lines.segments() {
        let slot = Kind::ALL.iter().position(|&each| each == kind).unwrap();
        let (facing, sided) = (normal[0].dot(normal[1]), side[0].dot(side[1]));
        least[slot] = (least[slot].0.min(facing), least[slot].1.min(sided));
    }
    println!(
        "the least agreement of two neighbouring normals and sides by kind {least:.2?} of {:?}",
        Kind::ALL
    );
    for (kind, (facing, sided)) in Kind::ALL.iter().zip(least) {
        assert!(
            facing > 0.0 && sided > 0.0,
            "{kind:?}: normals {facing}, sides {sided}"
        );
    }
}

#[test]
fn mirrored_curves_paint_mirrored_lines() {
    // **Left and right are one curve and its mirror**, so a point and its
    // mirror image take the same line. The two curves that cross the middle,
    // the parting and the crease under the lip, are found across it rather
    // than mirrored, on a mesh whose quads are cut along one diagonal, so
    // their halves differ at the tenth of a millimetre: about 1e-3 of a mask
    // at the widths of the sweep, under a byte of any channel at K_LINE.
    let (_, lines) = built(&person());
    let middle = middle(&lines);
    let segments: Vec<_> = lines.segments().collect();
    for &(ends, side, _, kind) in segments.iter().filter(|segment| paired(segment.3)) {
        let twin = segments.iter().any(|&(other, other_side, _, other_kind)| {
            other_kind == kind
                && [0, 1].into_iter().all(|end| {
                    other[end].distance(mirrored(ends[end], middle)) < 1e-5
                        && other_side[end].distance(flipped(side[end])) < 1e-5
                })
        });
        assert!(twin, "{kind:?} at {ends:?} has no mirror image");
    }
    let mut worst = [0.0f32; Kind::ALL.len()];
    let mut drawn = 0usize;
    for &(ends, side, normal, kind) in &segments {
        let slot = Kind::ALL.iter().position(|&each| each == kind).unwrap();
        let on_a_part = kind == Kind::Ear;
        let (at, side, normal) = (
            ends[0].lerp(ends[1], 0.5),
            side[0].lerp(side[1], 0.5),
            normal[0].lerp(normal[1], 0.5).normalize(),
        );
        for offset in [-0.0008, 0.0, 0.0005, 0.0015, 0.004] {
            let here = at + side * offset;
            let mask = lines.mask(here, normal, on_a_part, |_| 0.0002);
            let twin = lines.mask(mirrored(here, middle), flipped(normal), on_a_part, |_| {
                0.0002
            });
            worst[slot] = worst[slot].max((mask - twin).abs());
            drawn += usize::from(mask > 0.0);
        }
    }
    println!(
        "{drawn} points drawn; the worst mirror difference by kind {worst:.5?} of {:?}",
        Kind::ALL
    );
    assert!(drawn > segments.len(), "only {drawn} points drawn");
    for (kind, worst) in Kind::ALL.into_iter().zip(worst) {
        let bound = match kind {
            // The crease under the lip runs over the top of the chin's pad
            // (#515), whose fall bends the quads it is found across, and one
            // diagonal a quad makes that bend a difference between the halves:
            // 6.6e-3, 15 mm off the middle, where it read 1.5e-3 before the
            // pad. The pass moves both halves alike, to a micrometre. At the
            // bound that is under 0.6 of a byte of any skin's channel, 0.48 at
            // the reading. Fitted to the agreed shape (#523), which reads the
            // same 6.63e-3: the halves differ by the mesh's diagonals, not by
            // the geometry, so this holds the pad's reading and no more.
            Kind::Sulcus => 8e-3,
            _ if paired(kind) => 1e-3,
            _ => 3e-3,
        };
        assert!(
            worst < bound,
            "{kind:?}: a point and its mirror differ by {worst}"
        );
    }
}

#[test]
fn the_lids_crease_stays_over_its_eye() {
    // **The defect it guards**: medial rays of the lid's search passed the
    // socket and landed on the bridge of the nose, and the bisection closed
    // on that jump, drawing an arc from lid to lid between the brows. A
    // crease is on the socket's skin over its own eye: every point of it
    // stays on its own side of the face, well clear of the middle.
    let (_, lines) = built(&person());
    let middle = middle(&lines);
    let lid: Vec<Vec3> = lines
        .segments()
        .filter(|segment| segment.3 == Kind::Lid)
        .flat_map(|(ends, ..)| ends)
        .collect();
    let (near, far) = lid.iter().fold((f32::MAX, 0.0f32), |(near, far), at| {
        let off = (at.x - middle).abs();
        (near.min(off), far.max(off))
    });
    let (low, high) = lid.iter().fold((f32::MAX, f32::MIN), |(low, high), at| {
        (low.min(at.y), high.max(at.y))
    });
    println!(
        "the lid's crease spans {:.1} to {:.1} mm off the middle, {:.1} mm high",
        near * 1000.0,
        far * 1000.0,
        (high - low) * 1000.0
    );
    assert!(
        near > 0.3 * far,
        "a lid's crease reaches the middle: {near} of {far}"
    );
    assert!(
        high - low < 0.5 * far,
        "a lid's crease rises {} m",
        high - low
    );
}

/// The attached parts of `avatar`, placed in body space as its build bakes
/// them.
fn placed(avatar: &Avatar) -> Vec<(PolyMesh, Zone, Vec<f32>)> {
    let parts = &avatar.parts;
    crate::avatar::attached_in_body(
        &avatar.rig,
        &parts.features,
        &parts.extremities,
        &parts.eyes,
        &parts.beast,
        &parts.wings,
    )
}

#[test]
fn the_lines_darken_the_albedo_roughen_the_skin_and_take_nothing_under_the_floor() {
    // **The ORM map's occlusion and the normal map are the same bytes with
    // the lines or without them**, the roughness only rises (#504), and the
    // albedo only darkens, never into the floor: a channel the lines touch
    // stays at sRGB 30 or above, and no texel gains a channel under it. A texel that changes is never
    // inside the mouth, and one an attached part drew is an ear's, near its
    // fold: never a lid. On the lightest complexion and on the deepest, whose
    // skin has the least headroom over the floor.
    for melanin in [0.0, 1.0] {
        let mut record = person();
        record.skin.melanin = melanin;
        lines_darken_and_roughen(&record);
    }
}

/// [`the_lines_darken_the_albedo_roughen_the_skin_and_take_nothing_under_the_floor`],
/// on one record.
fn lines_darken_and_roughen(record: &AvatarRecord) {
    let (avatar, lines) = built(record);
    let parts = &avatar.parts;
    let placed = placed(&avatar);
    let borrowed: Vec<(&PolyMesh, Zone, &[f32])> = placed
        .iter()
        .map(|(mesh, zone, mouth)| (mesh, *zone, mouth.as_slice()))
        .collect();
    let atlas = AvatarConfig::default().atlas;
    let (geometry, footprints, occlusion) =
        bake_measured(&parts.body, &parts.unwrap, &borrowed, &[], atlas);
    let paint = |lines: Option<&Lines>| {
        paint_skin_measured(
            &geometry,
            &Measured {
                footprints: Some(&footprints),
                occlusion: Some(&occlusion),
                lines,
                shine: None,
            },
            &avatar.rig,
            &record.skin,
            &Condition::of(&record.composites),
            None,
        )
    };
    let (with, without) = (paint(Some(&lines)), paint(None));
    assert_eq!(with.normal, without.normal, "the normal map moved");
    // The ORM map's red, blue and alpha hold; its green, the roughness, only
    // rises under a line (`skin::CREASE_ROUGH`), never inside the mouth.
    let mut roughened = 0usize;
    for (index, (lined, bare)) in with
        .roughness
        .as_chunks::<4>()
        .0
        .iter()
        .zip(without.roughness.as_chunks::<4>().0)
        .enumerate()
    {
        assert_eq!(
            [lined[0], lined[2], lined[3]],
            [bare[0], bare[2], bare[3]],
            "texel {index}: the ORM map's occlusion, blue or alpha moved"
        );
        assert!(
            lined[1] >= bare[1],
            "texel {index}: a line smoothed the skin from {} to {}",
            bare[1],
            lined[1]
        );
        if lined[1] != bare[1] {
            roughened += 1;
            let texel = geometry.texels[index].as_ref().expect("a painted texel");
            assert!(
                texel.mouth <= 0.05,
                "texel {index} inside the mouth roughened"
            );
        }
    }
    assert!(roughened > 1000, "only {roughened} texels roughened");

    let ears: Vec<[Vec3; 2]> = lines
        .segments()
        .filter(|segment| segment.3 == Kind::Ear)
        .map(|segment| segment.0)
        .collect();
    let (_, ear_reach) = Lines::reach(Kind::Ear);
    let floor = 30u8;
    let (mut changed, mut on_parts, mut off_head) = (0usize, 0usize, 0usize);
    let (mut under_with, mut under_without) = (0usize, 0usize);
    for (index, (lined, bare)) in with
        .albedo
        .as_chunks::<4>()
        .0
        .iter()
        .zip(without.albedo.as_chunks::<4>().0)
        .enumerate()
    {
        if geometry.texels[index].is_none() {
            assert_eq!(lined, bare, "texel {index}: an empty texel moved");
            continue;
        }
        under_with += usize::from(lined[..3].iter().any(|&channel| channel < floor));
        under_without += usize::from(bare[..3].iter().any(|&channel| channel < floor));
        if lined == bare {
            continue;
        }
        changed += 1;
        for channel in 0..3 {
            assert!(
                lined[channel] <= bare[channel],
                "texel {index}: channel {channel} rose from {} to {}",
                bare[channel],
                lined[channel]
            );
            assert!(
                lined[channel] == bare[channel] || lined[channel] >= floor,
                "texel {index}: channel {channel} taken from {} to {}",
                bare[channel],
                lined[channel]
            );
        }
        let texel = geometry.texels[index].as_ref().expect("a painted texel");
        assert!(texel.mouth <= 0.05, "texel {index} inside the mouth lined");
        if footprints.on_a_part(index) {
            on_parts += 1;
            let near = ears
                .iter()
                .map(|&ends| distance(ends, texel.position))
                .fold(f32::MAX, f32::min);
            assert!(
                near <= ear_reach,
                "texel {index} on a part {near} m from every ear's fold"
            );
        }
        off_head += usize::from(texel.zone != Zone::Head);
    }
    println!(
        "{changed} texels darkened, {on_parts} of them on an ear, {off_head} off the head; \
         {under_without} covered texels with a channel under {floor} before, {under_with} after"
    );
    assert!(changed > 1000, "only {changed} texels lined");
    assert!(on_parts > 0, "no ear's fold drawn");
    assert_eq!(
        under_with, under_without,
        "the lines took texels under the floor"
    );
}

#[test]
fn beasts_draw_no_lines() {
    // **Persons only**: a beast's and a winged body's faces are not built
    // from the person's landmarks, so nothing is drawn on them and their
    // skin paints as it did.
    for archetype in [
        Archetype::Quadruped(QuadrupedParams::default()),
        Archetype::Winged(WingedParams::default()),
    ] {
        let _ = lines::last();
        let record = AvatarRecord::new("Beast", archetype);
        Avatar::build(&record).expect("a beast builds");
        assert!(lines::last().is_none(), "a beast drew lines");
    }
}
