//! The throat-to-trunk junction: the collar, the nape, the trapezius and the
//! throat's landmarks.
//!
//! **Guards fitted AFTER the geometry was agreed by render, not before** —
//! milestone #10's standing method (#300). #301 removed a turtleneck collar
//! whose maker was none of the three candidates the research named, and
//! #302 built a trapezius across four passes, each one judged on the throat
//! close-up and two of them on defects the owner found that the instruments
//! of the time could not see. Every bound here was fitted to that agreed
//! tree and checked against the tree before it: the pre-throat body reads a
//! 3.6 mm collar rim at femininity −1.5, a 34° bend in the back line on the
//! heavy masculine body, and a 12.5° shoulder slope at −1 — and each of those
//! is outside the bound that guards it.
//!
//! Every figure is a silhouette, bisected against the surface, read down a
//! height ladder from the column into the shoulder: the same line the renders
//! were judged on, so a guard here can disagree with the render on the
//! render's own terms. `examples/neckaudit` prints the same readings.
//!
//! **Fitted again after milestone #25** (#524), once the owner had agreed the
//! tilted root, the trapezius and the neck's girth by render, and checked
//! against the tree before that milestone (c98467f) the same way.

use symbios_avatar::face::{HeadTraits, Skull};
use symbios_avatar::{Archetype, Avatar, AvatarRecord, Limb, Vec3, Zone};

/// The frame axis's four stations, and the body that caught the nape.
///
/// The first four are the stations every throat render was judged at; the
/// fifth is the heavy masculine body on which the owner found the nape's hump
/// after the first four read clean (#302), which is why a guard on this
/// junction reads more than the axis.
const JUNCTIONS: [(f32, f32); 5] = [
    (-1.5, 0.0),
    (-1.0, 0.0),
    (0.0, 0.0),
    (1.0, 0.0),
    (-1.5, 2.0),
];

/// Builds every station and reads its junction.
fn junctions() -> Vec<(f32, f32, Junction)> {
    JUNCTIONS
        .iter()
        .map(|&(femininity, mass)| {
            let mut record = AvatarRecord::new("Junction", Archetype::default());
            record.composites.femininity = femininity;
            record.composites.mass = mass;
            record.composites.sanitize();
            record.sanitize();
            let avatar = Avatar::build(&record).expect("a biped builds");
            let read = Junction::measure(&avatar).expect("the junction measures");
            (femininity, mass, read)
        })
        .collect()
}

#[test]
fn the_collar_is_not_a_rim() {
    // #301. The masculine collar was `HeadTraits::jaw_breadth` held at full
    // strength down to the head's floor: a 10 mm step in half-width at the
    // head/neck boundary, which the silhouette reads as the body being wider
    // just above the shoulder line than just below it. The pre-throat tree
    // reads 3.6 mm of that at −1.5; the agreed tree reads 1.2 at worst and
    // negative on most bodies, because a shoulder only widens going down.
    for (femininity, mass, read) in junctions() {
        assert!(
            read.collar < 0.0025,
            "femininity {femininity:+.1}, mass {mass:+.1}: the body is {:.1} mm wider above the \
             shoulder line than 10 mm below it — a collar rim. #301's maker was jaw_breadth \
             reaching the head's floor; #302's first fill folded along the vertex normals.",
            read.collar * 1000.0
        );
    }
}

#[test]
fn the_nape_has_no_ledge() {
    // #302. The back of the neck went through three shapes: two lumps flanking
    // the spine (an outward direction that flipped sign at the midline), a
    // slab with a ledge under it (the fill at full strength over the upper
    // back), and a hump above a step on the heavy masculine body (the fill's
    // backward push overshooting the upper back line). #302's agreed tree had
    // no fill on the nape at all - the hull's ring there was faired - and read
    // at most 1.1 mm of overhang and a 13° bend; the pre-throat tree bends 34°
    // on the heavy body, at the ring. #518 slopes the upper back out under C7
    // again, never past the body's own back, and reads at most 0.1 mm and
    // 9.3°.
    //
    // **3 mm and 16° -> 1.5 mm and 12°, fitted to the agreed shape** (#524).
    // The stations read -0.5, -0.3, 0.1, -0.2 and -1.8 mm of overhang and
    // bends of 9.3°, 6.1°, 8.3°, 5.5° and 4.1°, where the tree before the
    // milestone (c98467f) read -0.1, 0.9, 1.1, 0.5 and -1.5 mm and 9.5°,
    // 13.0°, 11.4°, 3.8° and 10.8°: the tilted root took the ring out of the
    // back line. The bend's bound fails that tree at femininity -1; its
    // overhang, which #302 judged clean, passes.
    let read = junctions();
    let listed = read
        .iter()
        .map(|(femininity, mass, read)| {
            format!(
                "{femininity:+.1}/{mass:+.1}: {:.1} mm, {:.1}°",
                read.nape * 1000.0,
                read.turn
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    println!("nape overhang and bend: {listed}");
    for (femininity, mass, read) in &read {
        assert!(
            read.nape < 0.0015,
            "femininity {femininity:+.1}, mass {mass:+.1}: the back reaches {:.1} mm further \
             behind at some height than 10 mm below it - a ledge or a hump on the nape \
             ({listed})",
            read.nape * 1000.0
        );
        assert!(
            read.turn < 12.0,
            "femininity {femininity:+.1}, mass {mass:+.1}: the back line bends {:.1}° between \
             successive 10 mm segments - the hull's ring at the column's foot, unfaired \
             ({listed})",
            read.turn
        );
    }
}

#[test]
fn the_back_of_the_neck_leans_into_the_upper_back() {
    // #518 (review 512, finding 3). The column ended in a level ring a few
    // millimetres over the shoulder line, and the nape ran 6° off plumb into
    // the back, some 65 to 85 mm too long. Read from 60 mm over the girdle's
    // crown down 80 mm, the tree before #518 leaned about 7° on the neutral
    // body and 4° at femininity +1 (a probe on 606bbfb, at 10 mm). With the
    // column ending at C7 and the upper back sloping out under it, the
    // stations read 16.3°, 17.2°, 14.7°, 10.2° and 21.1°. #519 raises C7 with
    // mass, so on the fifth, at mass 2, C7 stands over the reading's top and
    // the 80 mm read the upper back below it, where it turns plumb: 14.4°.
    // The four at mass 0 do not move. #520's girth takes the fifth to 15.8°,
    // and the agreed shape reads 16.3°, 17.2°, 14.7°, 10.2° and 15.8°; the
    // floor, fitted at #518, stays (#524).
    //
    // **A floor, and under the reference on purpose.** The reference sweeps
    // back 34 mm over the 80 mm under C7, 23°. How far back the upper back
    // goes is capped at the body's own back (`face::neck`'s `BACK_DEPTH`), so
    // a torso that stands no deeper than its column keeps its own line: the
    // slim body leans about 5°, and roll 0, whose neck is broader than its
    // girdle, leans forward. Those are the cage's proportions, not a level
    // ring, and neither is a station here.
    let read = junctions();
    let listed = read
        .iter()
        .map(|(femininity, mass, read)| format!("{femininity:+.1}/{mass:+.1}: {:.1}°", read.lean))
        .collect::<Vec<_>>()
        .join("; ");
    println!("back line's lean: {listed}");
    for (femininity, mass, read) in &read {
        assert!(
            read.lean > 9.0,
            "femininity {femininity:+.1}, mass {mass:+.1}: the back line leans {:.1}° off plumb \
             over the 80 mm under the ladder's top, against a floor of 9° - the column running \
             straight down into the trunk past C7 ({listed})",
            read.lean
        );
    }
}

#[test]
fn the_shoulders_slope_like_a_trapezius() {
    // #302. The shoulder line ran nearly horizontal and met the column at a
    // crease: 12.5° at femininity −1 on the pre-throat tree. The CC0 references
    // read 18.6° (male) and 20.1° (female) by `examples/reference`'s shoulder
    // table - measured to the top of the surface over the shoulder joint,
    // after three wrong acromions - and #302's agreed tree read 20.7, 19.0,
    // 19.0, 14.9 and 21.3 across the five stations.
    //
    // **#518's tilted root reads 25.6, 25.7, 26.5, 30.8 and 20.0, and the
    // ceiling is 33°, from 28°.** #519's C7, grown with mass, and its heroic
    // trapezius take the fifth, at mass 2, to 21.8, and #520's girth to 22.6;
    // the four at mass 0 do not move. The column now ends at
    // C7 about level with the chin, and the slope hangs from there, so the
    // silhouette leaves the column higher and falls further to the acromion.
    // The feminine end, shallowest under #302, is now the steepest: its
    // acromion stands 143 mm out against the neutral body's 164. Our C7 to
    // acromion chord is about 28° where ANSUR II reads 20.2 in men and 18.3
    // in women, because our acromion stands further under the chin than
    // theirs; the owner agreed it by render (#518, #519). The
    // floor is 12° at the feminine end and 16° from neutral to masculine,
    // where the pre-throat tree read 12.5° and 12.7°.
    //
    // **The ceiling fitted to the agreed shape, as it stands** (#524). The
    // stations read 25.6, 25.7, 26.5, 30.8 and 22.5, so 33° is 2.2° over the
    // steepest, and the tree before the milestone read 20.7, 19.0, 19.0, 14.9
    // and 21.3 (c98467f), inside the band: the floors guard #302's level
    // shoulder, and `the_back_of_the_neck_leans_into_the_upper_back` holds the
    // tilted root. The ceiling bounds the stations and no more: off them,
    // #519 read the slim body (frame 0, mass -1) at 33.1°.
    //
    // **The pre-throat tree reads 21.8° at −1.5 and this guard passes it
    // there, on purpose.** That body's collar rim stands proud of the column
    // and the silhouette "leaves the column" at the rim's own height, so the
    // rim reads as a steep shoulder. It is `the_collar_is_not_a_rim`'s body,
    // and a slope guard that tried to own it would be a second ruler reading
    // the same defect under another name.
    let read = junctions();
    let listed = read
        .iter()
        .map(|(femininity, mass, read)| format!("{femininity:+.1}/{mass:+.1}: {:.1}°", read.slope))
        .collect::<Vec<_>>()
        .join("; ");
    println!("shoulder slope: {listed}");
    for (femininity, mass, read) in &read {
        let floor = if *femininity <= 0.0 { 16.0 } else { 12.0 };
        assert!(
            (floor..33.0).contains(&read.slope),
            "femininity {femininity:+.1}, mass {mass:+.1}: the shoulder line slopes {:.1}° from \
             where the silhouette leaves the column to the acromion, against a floor of \
             {floor}°; the references read 18.6° and 20.1° ({listed})",
            read.slope
        );
    }
}

/// The junction's five readings, as `examples/neckaudit` prints them.
///
/// **Duplicated from the instrument on purpose**, as `the_neck_is_the_length_of_a_neck`
/// is duplicated by `neckaudit`'s `visible_neck`: the test is the contract and
/// the example is the instrument, and the day they disagree the instrument is
/// the one that is wrong — which is only checkable if the numbers can be held
/// side by side. The instrument also prints a waist-over-skull ratio this
/// file does not assert: on a short masculine neck the chin-to-crown run is
/// fifty millimetres and the column's narrowest genuinely sits low, so a
/// ruler confined to the upper half reads the jaw and nothing more.
struct Junction {
    collar: f32,
    nape: f32,
    turn: f32,
    lean: f32,
    slope: f32,
}

impl Junction {
    fn measure(avatar: &Avatar) -> Option<Self> {
        let (mesh, rig) = (&avatar.parts.body, &avatar.rig);
        let head = *rig.in_zone(Zone::Head).first()?;
        let neck = rig.joints[head].parent?;
        let girdle = rig.joints[neck].parent?;
        let axis = rig.joints[neck].position;
        let crown = rig.joints[girdle].position.y + rig.joints[girdle].radius;
        // The acromion: the girdle's lateral child.
        let (reach, acromion) = rig
            .joints
            .iter()
            .enumerate()
            .filter(|(index, joint)| *index != neck && joint.parent == Some(girdle))
            .map(|(_, joint)| (joint.position.x.abs(), joint.position.y + joint.radius))
            .filter(|(reach, _)| *reach > rig.joints[girdle].radius * 0.5)
            .max_by(|a, b| a.0.total_cmp(&b.0))?;

        // Outward from a point on the column's axis, bisected against the
        // surface. `None` when the axis point is already outside.
        let out = |from: Vec3, along: Vec3| -> Option<f32> {
            if !mesh.contains(from) {
                return None;
            }
            let (mut near, mut far) = (0.0f32, 0.45f32);
            if mesh.contains(from + along * far) {
                return None;
            }
            for _ in 0..30 {
                let middle = (near + far) * 0.5;
                if mesh.contains(from + along * middle) {
                    near = middle;
                } else {
                    far = middle;
                }
            }
            Some(near)
        };
        // The widest chord of the section at `y`, swept over its own depth —
        // the silhouette an eye reads, not a ray from an axis the section
        // does not sit on.
        let wide = |y: f32| -> Option<f32> {
            let from = Vec3::new(axis.x, y, axis.z);
            let (ahead, behind) = (out(from, Vec3::Z)?, out(from, -Vec3::Z)?);
            (0..=16)
                .filter_map(|slice| {
                    let z = axis.z - behind + (ahead + behind) * slice as f32 / 16.0;
                    out(Vec3::new(axis.x, y, z), Vec3::X)
                })
                .reduce(f32::max)
        };
        // How far the back reaches behind the column's axis at `y`.
        let back = |y: f32| -> Option<f32> { out(Vec3::new(axis.x, y, axis.z), -Vec3::Z) };

        // The ladder: 2 mm steps from 60 mm above the crown to the acromion.
        const STEP: f32 = 0.002;
        const LOOK: usize = 5; // 10 mm, in steps
        let top = crown + 0.06;
        let mut widths = Vec::new();
        let mut backs = Vec::new();
        let mut y = top;
        while y > acromion - 0.02 {
            widths.push(wide(y));
            backs.push(back(y));
            y -= STEP;
        }
        let overhang = |ladder: &[Option<f32>]| -> f32 {
            ladder
                .iter()
                .enumerate()
                .filter_map(|(i, above)| {
                    let above = (*above)?;
                    let below = ladder.get(i + LOOK).copied().flatten()?;
                    Some(above - below)
                })
                .fold(f32::MIN, f32::max)
        };
        let collar = overhang(&widths);
        let nape = overhang(&backs);

        // The back line's sharpest bend: successive 10 mm segments as vectors
        // in the sagittal plane, the angle between them.
        let mut turn = 0.0f32;
        for i in 0..backs.len().saturating_sub(2 * LOOK) {
            let (Some(a), Some(b), Some(c)) = (backs[i], backs[i + LOOK], backs[i + 2 * LOOK])
            else {
                continue;
            };
            let rise = STEP * LOOK as f32;
            let first = glam::Vec2::new(b - a, -rise);
            let second = glam::Vec2::new(c - b, -rise);
            turn = turn.max(first.angle_to(second).abs().to_degrees());
        }

        // The back line's lean off plumb over the 80 mm under the ladder's
        // top: where the column ends at C7, the back leaves it there (#518).
        const LEAN: usize = 40; // 80 mm, in steps
        let (high, low) = (
            backs.first().copied().flatten()?,
            backs.get(LEAN).copied().flatten()?,
        );
        let lean = ((low - high) / (STEP * LEAN as f32)).atan().to_degrees();

        // The slope: from where the silhouette first stands 10 mm wider than
        // the column's foot, down to the acromion's top at its reach.
        let foot = wide(crown + 0.03)?;
        let leave = widths
            .iter()
            .enumerate()
            .find_map(|(i, w)| (w.is_some_and(|w| w > foot + 0.01)).then_some(i))?;
        let (leave_y, leave_x) = (top - STEP * leave as f32, widths[leave]?);
        let slope = ((leave_y - acromion) / (reach - leave_x).max(1e-3))
            .atan()
            .to_degrees();

        Some(Self {
            collar,
            nape,
            turn,
            lean,
            slope,
        })
    }
}

// ------------------------------------------------------------------------
// Body fat on the jaw, under the chin and on the neck (#526).
// ------------------------------------------------------------------------

/// A body at `mass` and `body_fat`, every other composite the default's.
fn of_build(mass: f32, body_fat: f32) -> Avatar {
    let mut record = AvatarRecord::new("Fat", Archetype::default());
    record.composites.mass = mass;
    record.composites.body_fat = body_fat;
    record.composites.sanitize();
    record.sanitize();
    Avatar::build_for_shape(&record).expect("a biped builds")
}

/// How far a ray from `from` along `along` runs inside the body, up to 0.4 m.
fn run_inside(avatar: &Avatar, from: Vec3, along: Vec3) -> f32 {
    let (mut inside, mut outside) = (0.0f32, 0.40f32);
    for _ in 0..18 {
        let middle = 0.5 * (inside + outside);
        if avatar.parts.body.contains(from + along * middle) {
            inside = middle;
        } else {
            outside = middle;
        }
    }
    inside
}

/// The perimeter of the convex hull of `points` (Andrew's monotone chain).
fn hull_perimeter(mut points: Vec<(f32, f32)>) -> f32 {
    points.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let cross = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut hull: Vec<(f32, f32)> = Vec::new();
    for pass in [false, true] {
        let start = hull.len();
        let ordered: Vec<(f32, f32)> = if pass {
            points.iter().rev().copied().collect()
        } else {
            points.clone()
        };
        for p in ordered {
            while hull.len() >= start + 2
                && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
            {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    let n = hull.len();
    (0..n)
        .map(|i| {
            let (a, b) = (hull[i], hull[(i + 1) % n]);
            ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
        })
        .sum()
}

/// Review 512's ruler, as the plan's `NECK_FOLLOW` names it: the neck's
/// narrowest girth, the convex hull of a level cut from the chin down to the
/// girdle's crown, over twice the arm joint's reach plus its radius. Returns
/// the girth and the ratio.
fn neck_over_shoulders(avatar: &Avatar) -> (f32, f32) {
    let (body, rig) = (&avatar.parts.body, &avatar.rig);
    let skull = Skull::measure(body, rig).expect("a skull");
    let head = *rig.in_zone(Zone::Head).first().expect("a head");
    let at = rig.joints[head].position;
    let neck = *rig.in_zone(Zone::Neck).first().expect("a neck");
    let girdle = rig.joints[neck].parent.expect("a girdle");
    let bottom = rig.joints[girdle].position.y + rig.joints[girdle].radius;
    let mut narrowest = f32::MAX;
    let mut y = at.y + skull.chin();
    while y > bottom {
        let axis = Vec3::new(at.x, y, at.z);
        let (ahead, behind) = (
            run_inside(avatar, axis, Vec3::Z),
            run_inside(avatar, axis, -Vec3::Z),
        );
        let centre = Vec3::new(at.x, y, at.z + 0.5 * (ahead - behind));
        let rim = (0..96)
            .map(|k| {
                let angle = k as f32 * std::f32::consts::TAU / 96.0;
                let dir = Vec3::new(angle.sin(), 0.0, angle.cos());
                let r = run_inside(avatar, centre, dir);
                (centre.x + dir.x * r, centre.z + dir.z * r)
            })
            .collect();
        narrowest = narrowest.min(hull_perimeter(rim));
        y -= 0.0025;
    }
    let arm = &rig.joints[rig.limb_chain(Limb::ForeLeft).expect("an arm")[0]];
    let shoulders = 2.0 * ((arm.position.x - at.x).abs() + arm.radius);
    (narrowest, narrowest / shoulders)
}

/// How far ahead of the head joint the midline's skin stands, at each of
/// `below` under the chin.
fn under_chin(avatar: &Avatar, below: &[f32]) -> Vec<f32> {
    let (body, rig) = (&avatar.parts.body, &avatar.rig);
    let skull = Skull::measure(body, rig).expect("a skull");
    let head = *rig.in_zone(Zone::Head).first().expect("a head");
    let at = rig.joints[head].position;
    below
        .iter()
        .map(|below| {
            let from = Vec3::new(at.x, at.y + skull.chin() - below, at.z);
            run_inside(avatar, from, Vec3::Z)
        })
        .collect()
}

#[test]
fn a_body_no_fatter_than_the_default_carries_no_padding() {
    // #526's contract: the fat the head and the neck read is nothing on a body
    // no fatter than the default, at any mass, so every such body builds as it
    // did before, and something on every fatter body.
    for mass in [-1.0f32, 0.0, 1.0, 2.0, 3.0] {
        for femininity in [-1.5f32, 0.0, 1.5] {
            for (body_fat, fatter) in [
                (None, false),
                (Some(0.02f32), false),
                (Some(0.08), false),
                (Some(0.30), true),
                (Some(0.60), true),
            ] {
                let mut record = AvatarRecord::new("Padding", Archetype::default());
                record.composites.mass = mass;
                record.composites.femininity = femininity;
                if let Some(body_fat) = body_fat {
                    record.composites.body_fat = body_fat;
                }
                record.composites.sanitize();
                let padding = HeadTraits::of(&record.composites).padding;
                let named = format!(
                    "mass {mass:+.1}, femininity {femininity:+.1}, body fat {:.2}",
                    record.composites.body_fat
                );
                if fatter {
                    assert!(
                        padding > 0.0,
                        "{named}: no padding on a body fatter than the default"
                    );
                } else {
                    assert!(
                        padding == 0.0,
                        "{named}: {padding} of padding on a body no fatter than the default"
                    );
                }
            }
        }
    }
}

#[test]
fn the_plan_hands_on_the_neck_before_the_fat_grew_it() {
    // #544. The face's refinement chooses its cells on the body built on the
    // neck before the fat grew it, so the plan hands that node on wherever the
    // fat grew the neck and nowhere else: a body no fatter than the default
    // hands on none and builds exactly as it did. Where there is one, it is
    // the neck's own node, thinner and swept back less, and nothing else.
    let mut handed_on = 0;
    for mass in [-1.0f32, 0.0, 1.0, 2.0, 3.0] {
        for femininity in [-1.5f32, 0.0, 1.5] {
            for body_fat in [None, Some(0.08f32), Some(0.30), Some(0.60)] {
                let mut record = AvatarRecord::new("Lean neck", Archetype::default());
                record.composites.mass = mass;
                record.composites.femininity = femininity;
                if let Some(body_fat) = body_fat {
                    record.composites.body_fat = body_fat;
                }
                record.composites.sanitize();
                let padding = HeadTraits::of(&record.composites).padding;
                let named = format!(
                    "mass {mass:+.1}, femininity {femininity:+.1}, body fat {:.2}",
                    record.composites.body_fat
                );
                let skeleton = record.skeleton();
                let Some(lean) = skeleton.neck_before_fat else {
                    continue;
                };
                assert!(
                    padding > 0.0,
                    "{named}: a lean neck handed on by a body no fatter than the default"
                );
                let neck = skeleton
                    .nodes
                    .iter()
                    .find(|node| node.zone == Zone::Neck)
                    .expect("a neck");
                assert!(
                    lean.radius < neck.radius,
                    "{named}: the lean neck is {:.4} m against the grown {:.4}",
                    lean.radius,
                    neck.radius
                );
                assert!(
                    lean.offset.y > neck.offset.y,
                    "{named}: the lean neck is swept back {:.4} m against the grown {:.4}",
                    -lean.offset.y,
                    -neck.offset.y
                );
                let mut grown = lean;
                grown.radius = neck.radius;
                grown.offset = neck.offset;
                assert_eq!(
                    grown, *neck,
                    "{named}: the lean neck differs in more than its radius and its sweep"
                );
                handed_on += 1;
            }
        }
    }
    assert!(
        handed_on >= 20,
        "only {handed_on} of the sweep's bodies hand on a lean neck"
    );
}

#[test]
fn fat_keeps_the_neck_its_share_of_the_shoulders() {
    // #526. Review 512 reads ANSUR II's men at 0.77 to 0.78 of neck girth over
    // shoulder breadth in every build group, and #520 grew the neck with the
    // girdle, whose factor is a quarter fat. Past the default body fat the
    // shoulders went on growing and the neck did not, so from 22% fat to 40%
    // the ratio fell at every mass, 0.741 to 0.732 at mass 0, 0.697 to 0.654
    // at mass 1 and 0.682 to 0.598 at mass 2, where the fatter neck was the
    // thinner one, 500 mm round against 530. With the neck's own fat
    // (`NECK_FAT` in the plan) the 40%-fat bodies read 0.786, 0.764 and 0.726,
    // 427, 514 and 607 mm round.
    //
    // A floor only: the neck's share may not fall as fat rises. A ceiling
    // waits for the shape the owner agrees, as #524 fitted the milestone's.
    for mass in [0.0f32, 1.0, 2.0] {
        let (girth, ratio) = neck_over_shoulders(&of_build(mass, 0.22));
        let (fat_girth, fat_ratio) = neck_over_shoulders(&of_build(mass, 0.40));
        let read = format!(
            "22% fat {:.0} mm round, {ratio:.3} of the shoulders; 40% fat {:.0} mm, {fat_ratio:.3}",
            girth * 1000.0,
            fat_girth * 1000.0
        );
        println!("mass {mass:+.0}: {read}");
        assert!(
            fat_ratio >= ratio,
            "mass {mass:+.0}: the neck's share of the shoulders falls with fat ({read}): the \
             shoulders carry fat the neck does not"
        );
    }
}

#[test]
fn the_heavy_and_the_lean_muscular_builds_part_under_the_chin() {
    // #526 (review 512, the critic): the heavy and the lean muscular builds
    // shared one line under the chin. The shelf is cut in the head's own
    // terms and the head does not grow with fat, so at 8% and 40% fat the
    // midline's skin stood within 1.3 to 2.6 mm of the same place 20 to 50 mm
    // under the chin at mass 1, and 1.7 to 3.9 at mass 2. With the fat under
    // the chin (`SUBMENTAL_PAD` in `face::skull`) the heavy body stands 11.3,
    // 10.6, 7.3 and 4.1 mm forward of the lean one at mass 1, and 15.2, 14.2,
    // 10.5 and 6.7 at mass 2.
    //
    // Bound at 20 and 30 mm, where the shelf turns into the throat: 6 mm,
    // over twice the most the shared line read and under the least the pad
    // gives there.
    let below = [0.02f32, 0.03, 0.04, 0.05];
    for mass in [1.0f32, 2.0] {
        let lean = under_chin(&of_build(mass, 0.08), &below);
        let heavy = under_chin(&of_build(mass, 0.40), &below);
        let gaps: Vec<f32> = heavy.iter().zip(&lean).map(|(h, l)| h - l).collect();
        let read = gaps
            .iter()
            .map(|gap| format!("{:.1}", gap * 1000.0))
            .collect::<Vec<_>>()
            .join(" / ");
        println!("mass {mass:+.0}: the 40%-fat body stands {read} mm ahead of the 8%-fat one");
        for (gap, below) in gaps.iter().zip(below).take(2) {
            assert!(
                *gap > 0.006,
                "mass {mass:+.0}: {:.0} mm under the chin the 40%-fat body stands only {:.1} mm \
                 ahead of the 8%-fat one ({read} mm at 20, 30, 40 and 50 mm): the heavy and the \
                 lean muscular builds share one line under the chin",
                below * 1000.0,
                gap * 1000.0
            );
        }
    }
}

// ------------------------------------------------------------------------
// The throat's landmarks: the notch, the clavicles and the
// sternocleidomastoids (#527).
// ------------------------------------------------------------------------

/// The bodies the landmarks were judged on by render (#527), as femininity,
/// mass and body fat: the frame axis's stations, mass −1 and the lean muscular
/// mass-2 body. `None` keeps the default body fat.
const LANDMARKED: [(f32, f32, Option<f32>); 7] = [
    (-1.5, 0.0, None),
    (-1.0, 0.0, None),
    (0.0, 0.0, None),
    (1.0, 0.0, None),
    (1.5, 0.0, None),
    (0.0, -1.0, None),
    (0.0, 2.0, Some(0.08)),
];

/// A body at `femininity`, `mass` and `body_fat`, every other composite the
/// default's.
fn of_frame(femininity: f32, mass: f32, body_fat: Option<f32>) -> Avatar {
    let mut record = AvatarRecord::new("Landmarks", Archetype::default());
    record.composites.femininity = femininity;
    record.composites.mass = mass;
    if let Some(body_fat) = body_fat {
        record.composites.body_fat = body_fat;
    }
    record.composites.sanitize();
    record.sanitize();
    Avatar::build_for_shape(&record).expect("a biped builds")
}

/// The neck's axis, the girdle's crown, and the head joint and its radius:
/// the frame the landmarks are drawn in.
fn landmark_frame(avatar: &Avatar) -> (Vec3, f32, Vec3, f32) {
    let rig = &avatar.rig;
    let head = *rig.in_zone(Zone::Head).first().expect("a head");
    let neck = *rig.in_zone(Zone::Neck).first().expect("a neck");
    let girdle = rig.joints[neck].parent.expect("a girdle");
    let crown = rig.joints[girdle].position.y + rig.joints[girdle].radius;
    (
        rig.joints[neck].position,
        crown,
        rig.joints[head].position,
        rig.joints[head].radius,
    )
}

/// How far the throat's midline stands ahead of the skin 0.15 head radii
/// either side of it at the girdle's crown, in metres: the mean over 5 mm
/// above the crown, at it and 5 mm under it. Negative is a hollow.
fn notch_across(avatar: &Avatar) -> f32 {
    let (axis, crown, _, radius) = landmark_frame(avatar);
    let front = |x: f32, y: f32| run_inside(avatar, Vec3::new(x, y, axis.z), Vec3::Z);
    let side = 0.15 * radius;
    let readings: Vec<f32> = [0.005f32, 0.0, -0.005]
        .iter()
        .map(|&rise| {
            let y = crown + rise;
            front(axis.x, y) - 0.5 * (front(axis.x - side, y) + front(axis.x + side, y))
        })
        .collect();
    readings.iter().sum::<f32>() / readings.len() as f32
}

/// How far each sternocleidomastoid stands out of a level ring 0.35 of the
/// way down its run, in metres, right side first: the ring's reach from the
/// neck's axis at the muscle's azimuth less the mean of its reach one width
/// either side.
///
/// The muscle's run as the render agreed it (#527, `face::neck`'s `SCM_*`):
/// from 0.55 head radii under the head joint, 105 degrees round from dead
/// ahead, to the crown, 14 round, 18 degrees wide at the top and four-tenths
/// narrower at the crown as the square of the way down. 0.35 of the way down it
/// stands 73 degrees round and 17 wide.
fn muscle_proud(avatar: &Avatar) -> [f32; 2] {
    let (axis, crown, head, radius) = landmark_frame(avatar);
    let origin = head.y - 0.55 * radius;
    let down = 0.35f32;
    let y = origin + (crown - origin) * down;
    let round = 105.0 + (14.0 - 105.0) * down;
    let wide = 18.0 * (1.0 - 0.4 * down * down);
    let reach = |degrees: f32| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        run_inside(
            avatar,
            Vec3::new(axis.x, y, axis.z),
            Vec3::new(sin, 0.0, cos),
        )
    };
    [1.0f32, -1.0].map(|side| {
        let at = side * round;
        reach(at) - 0.5 * (reach(at - wide) + reach(at + wide))
    })
}

#[test]
fn the_throat_has_a_notch_at_the_crown() {
    // #527 (review 512): the throat ran into the chest with no suprasternal
    // notch. Read ACROSS the midline, because in profile the throat already
    // turns into the chest at the crown and the notch only deepens the turn:
    // the midline's dip under its chord from 0.3 head radii over the crown to
    // 0.25 under it read 1.5 to 11.3 mm on these bodies before the notch and
    // 4.3 to 14.4 after, ranges no bound parts. Across, the front was convex
    // on every one of them, the midline 1.6 to 3.2 mm ahead of the skin either
    // side, and it is hollow now, 1.2 to 2.5 mm behind it. Bound at 0.5 mm
    // behind.
    //
    // Not on the heavy masculine body (femininity −1.5, mass 2), whose cells
    // at the root of the neck are coarser than the notch: it takes 1.8 mm off
    // a convexity of 3.7 there, and renders as a hollow.
    for &(femininity, mass, body_fat) in &LANDMARKED {
        let across = notch_across(&of_frame(femininity, mass, body_fat));
        let named = format!("femininity {femininity:+.1}, mass {mass:+.1}, body fat {body_fat:?}");
        println!(
            "{named}: the midline stands {:.1} mm ahead of the skin either side",
            across * 1000.0
        );
        assert!(
            across < -0.0005,
            "{named}: the midline stands {:.1} mm ahead of the skin either side of it at the \
             girdle's crown: no suprasternal notch",
            across * 1000.0
        );
    }
}

#[test]
fn the_sternocleidomastoids_stand_out_of_the_neck() {
    // #527 (review 512): no sternocleidomastoid. Before the muscle, every
    // body judged read 0.5 to 1.5 mm LESS at its azimuth than the mean one
    // width either side, a neck rounding into its sides; with it, 0.7 to 3.8
    // mm more, on both sides of the neck. Bound at 0.25 mm more. On the heavy
    // masculine body too, where the muscle is at its fullest.
    //
    // A third of the way down, not halfway: further down the column's own
    // shape varies more than the muscle stands, and halfway down two of these
    // bodies read more at its azimuth before it was drawn.
    for &(femininity, mass, body_fat) in LANDMARKED.iter().chain(&[(-1.5, 2.0, None)]) {
        let proud = muscle_proud(&of_frame(femininity, mass, body_fat));
        let named = format!("femininity {femininity:+.1}, mass {mass:+.1}, body fat {body_fat:?}");
        println!(
            "{named}: the ring reads {:.1} / {:.1} mm more at the muscle",
            proud[0] * 1000.0,
            proud[1] * 1000.0
        );
        for (proud, side) in proud.iter().zip(["right", "left"]) {
            assert!(
                *proud > 0.00025,
                "{named}: on the {side}, the ring a third of the way down the muscle's run reads \
                 {:.1} mm more at its azimuth than one width either side: no \
                 sternocleidomastoid",
                proud * 1000.0
            );
        }
    }
}

#[test]
fn fat_buries_the_throat_s_landmarks() {
    // #527: padding fades the landmarks and takes them away at 0.45
    // (`LANDMARK_FAT` in `face::neck`), and mass 2 at 60% fat is well past
    // it. There the ring reads 2.4 mm less at the muscle's azimuth than either
    // side, as before the landmarks; drawn whole, the muscle would add over
    // 4 mm to that. The notch has no guard here: at 60% fat the throat's own
    // front is barely convex across the crown, landmarks or none.
    let proud = muscle_proud(&of_frame(0.0, 2.0, Some(0.60)));
    println!(
        "mass +2, 60% fat: the ring reads {:.1} / {:.1} mm more at the muscle",
        proud[0] * 1000.0,
        proud[1] * 1000.0
    );
    for (proud, side) in proud.iter().zip(["right", "left"]) {
        assert!(
            *proud < 0.0,
            "mass +2, 60% fat: on the {side}, the ring reads {:.1} mm more at the muscle's \
             azimuth than either side: the sternocleidomastoid stands out of a body fat buries it in",
            proud * 1000.0
        );
    }
}
