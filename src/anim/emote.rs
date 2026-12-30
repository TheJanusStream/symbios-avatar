//! A beast's roster (#370): what a dog, a cat or a horse does with itself that
//! a person's gestures cannot say - sit on its haunches, lie down, bow to
//! play, shake itself dry, wag, flick its ears, cock its head, yawn, pant,
//! sniff the ground.
//!
//! Written in the same goal-space [`Clip`]s as a person's roster, with the
//! parts a beast moves: [`Target::Pitch`] and [`Target::Roll`] for its trunk,
//! [`Target::Tail`], [`Target::Ears`] and [`Target::Jaw`], each doing nothing
//! on a body without the part, and [`Target::Cant`], which any head can make.
//!
//! **A person is never offered one.** [`super::gesture::for_body`] answers
//! these names only on four legs - and not on a winged body's, a bat's or a
//! glider's, which has its own roster ([`super::winged`], #424) - and the
//! [`super::Driver`] asks it, because
//! the parts of an emote any body has - where it looks, how low it sits,
//! where its feet go - move a person as readily as a beast: a sit asked of a
//! person folded their legs under them and laid their feet flat.
//!
//! **Two kinds, as the person's roster has.** [`sit`] and [`lie_down`] end in
//! the pose they are for, which a caller holds and [`getting_up`] rises
//! from, each at the pace [`seconds`] gives it; every other one starts and
//! ends at rest. [`super::gesture::returns_to_rest`] tells them apart.
//!
//! **And a way back up** (#377): [`GET_UP`], which the [`super::Driver`]
//! reads as getting a beast up out of whichever state it is in, without the
//! body going anywhere. Asked by name like every other, so whatever already
//! carries a beast's roster to it - a picker listing [`ROSTER`], a name sent
//! to a peer - carries it too; as a clip it does nothing, because a body that
//! is up has nothing to get up from.

use glam::Vec3;

use crate::det::DetMath;

use super::clip::{Clip, Key, Target, Track};
use crate::plan::{FootKind, Limb, Zone};
use crate::rig::Rig;

/// Every beast's emote this module can build, by name.
pub const ROSTER: &[&str] = &[
    "Sit",
    "Lie Down",
    GET_UP,
    "Play Bow",
    "Shake",
    "Wag",
    "Ear Flick",
    "Head Tilt",
    "Yawn",
    "Pant",
    "Sniff",
];

/// The name that gets a beast up out of a sit or a lying down where it is
/// (#377): see the module's notes. Played as a clip it does nothing.
pub const GET_UP: &str = "Get Up";

/// How much of its own time a beast takes to get up when it has to - when
/// the body is moved, leaves the ground or swims while it sits or lies
/// (#377) - as a share of [`getting_up`]'s, or of the way down it is coming
/// back up: scaled with the body as those are.
/// Provenance: **chosen** (#377), after the research's ratio (09, 2.1.2):
/// a trained quick sit takes 0.4 to 0.6 s where a relaxed one takes 0.8 to
/// 1.5, about two fifths (rules of thumb, the only quick figure it has);
/// a fit animal can spring to its feet all at once (2.1.3). A dog with a
/// half-metre leg is up from its sit in 0.44 s and from lying in 0.8.
pub const HURRY: f32 = 0.4;

/// The emote called `name`, if this roster has one.
#[must_use]
pub fn by_name(name: &str) -> Option<Clip> {
    match name {
        "Sit" => Some(sit()),
        "Lie Down" => Some(lie_down()),
        GET_UP => Some(Clip::new(Vec::new())),
        "Play Bow" => Some(play_bow()),
        "Shake" => Some(shake()),
        "Wag" => Some(wag()),
        "Ear Flick" => Some(ear_flick()),
        "Head Tilt" => Some(head_tilt()),
        "Yawn" => Some(yawn()),
        "Pant" => Some(pant()),
        "Sniff" => Some(sniff()),
        _ => None,
    }
}

/// The emote called `name` as `rig` makes it: a bow no deeper than its legs
/// are long.
#[must_use]
pub fn on(rig: &Rig, name: &str) -> Option<Clip> {
    if rig.strides()
        && let Some(clip) = strider(name)
    {
        return Some(clip);
    }
    let long = rig.way.is_some_and(|way| way.manner.is_long());
    let stout = rig.way.is_some_and(|way| way.manner.is_stout());
    match name {
        "Play Bow" if long => Some(held_up(rig, |up| {
            let (pitch, reach) = bow_of(rig);
            bowing_to(
                (pitch * (1.0 - 0.85 * up), 0.6 * reach),
                0.3 + 0.4 * up,
                false,
            )
        })),
        // On its feet and not on its forearms, which would lie in the ground.
        "Play Bow" if stout => {
            let (pitch, reach) = bow_of(rig);
            Some(bowing_to((0.6 * pitch, 0.8 * reach), 0.3, false))
        }
        "Play Bow" => Some(bowing(bow_of(rig))),
        "Sniff" if long => Some(held_up(rig, |up| sniffing(0.7 * (1.0 - up)))),
        "Shake" if long => Some(held_up(rig, |up| shaking(1.0 - 0.7 * up, 0.35 * up))),
        _ => by_name(name),
    }
}

/// What one that stands on two legs under a level trunk does otherwise: it has no
/// fore feet to stand on, and bends and roars with the whole of its length.
fn strider(name: &str) -> Option<Clip> {
    let hinds = [Limb::HindLeft, Limb::HindRight];
    let mut tracks = match name {
        "Play Bow" => {
            let (down, up) = (0.25, 0.75);
            let mut tail = sway(0.1, 0.9, 4, WAG, Vec3::X);
            for key in tail
                .iter_mut()
                .filter(|key| key.time > 0.0 && key.time < 1.0)
            {
                key.offset.y = 0.12 * (key.time * std::f32::consts::PI).det_sin();
            }
            vec![
                held(Target::Root, Vec3::NEG_Y * 0.18, down, up, 1.0),
                held(Target::Pitch, Vec3::NEG_Z * 0.24, down, up, 1.0),
                held(Target::Gaze, Vec3::Y * 0.3, down, up, 1.0),
                Track::new(Target::Tail, tail),
            ]
        }
        "Shake" => return Some(shaking_on(&hinds, 0.8, 0.0)),
        // It draws its neck back, throws the head forward and roars.
        "Yawn" => vec![
            Track::new(
                Target::Pitch,
                [
                    Key::new(0.0, Vec3::ZERO),
                    Key::new(0.22, Vec3::Z * 0.07),
                    Key::new(0.42, Vec3::NEG_Z * 0.05),
                    Key::new(0.70, Vec3::NEG_Z * 0.03),
                    Key::new(1.0, Vec3::ZERO),
                ],
            ),
            Track::new(
                Target::Jaw,
                [
                    Key::new(0.0, Vec3::ZERO),
                    Key::new(0.24, Vec3::Y * 0.25),
                    Key::new(0.42, Vec3::Y * 1.0),
                    Key::new(0.50, Vec3::Y * 0.90),
                    Key::new(0.58, Vec3::Y * 1.0),
                    Key::new(0.70, Vec3::Y * 0.92),
                    Key::new(0.90, Vec3::ZERO),
                ],
            ),
            held(Target::Gaze, Vec3::Y * 0.22, 0.42, 0.70, 0.95),
            Track::new(Target::Cant, sway(0.40, 0.75, 3, 0.05, Vec3::Z)),
            held(Target::Tail, Vec3::Y * 0.12, 0.42, 0.70, 1.0),
        ],
        // Down to the ground with the whole beam, for its neck is short.
        "Sniff" => {
            let mut clip = sniffing(0.55);
            // Down before it tips, which draws its arms off the ground it is over then.
            clip.tracks
                .push(held(Target::Root, Vec3::NEG_Y * 0.10, 0.3, 0.75, 1.0));
            clip.tracks
                .push(held(Target::Pitch, Vec3::NEG_Z * 0.26, 0.3, 0.75, 1.0));
            clip.tracks
        }
        _ => return None,
    };
    tracks.extend(planted(&hinds));
    Some(Clip::new(tracks))
}

/// The first of the clips `made` from nought to one that keeps head and tail of
/// `rig` off the ground: a dragon's head is a neck's length before its feet, and a
/// lizard's tail lies all but on the ground as it stands.
fn held_up(rig: &Rig, made: impl Fn(f32) -> Clip) -> Clip {
    const TRIES: u8 = 6;
    let elbows = [Limb::ForeLeft, Limb::ForeRight]
        .into_iter()
        .filter_map(|limb| rig.limb_chain(limb))
        .map(|[_, elbow, _]| elbow);
    let elbows: Vec<usize> = elbows.collect();
    let ends: Vec<usize> = rig
        .in_zone(Zone::Head)
        .into_iter()
        .chain(rig.tail())
        .chain(elbows.iter().copied())
        .collect();
    let clear = |clip: &Clip| {
        (1..12u8).all(|k| {
            let posed = clip
                .pose(rig, f32::from(k) / 12.0)
                .forward_to(rig, &ends)
                .positions;
            ends.iter().all(|&joint| {
                let own = &rig.joints[joint];
                // A tail that is an oar stands higher than its joint says.
                let stands = own.position.y - own.radius;
                // A head is deeper than its joints are thick, with its jaw, and an
                // elbow has its point.
                let thick = if elbows.contains(&joint) { 1.9 } else { 1.3 };
                posed[joint].y - own.radius * thick >= stands.min(0.0)
            })
        })
    };
    (0..TRIES)
        .map(|k| made(f32::from(k) / f32::from(TRIES)))
        .find(clear)
        .unwrap_or_else(|| made(1.0))
}

/// How far a bowing beast's trunk turns nose down about its hips, in quarter
/// turns, and how far its fore feet stretch out ahead, in the leg's reach.
/// Provenance: **tuned by render** (#370).
const BOW_PITCH: f32 = 0.22;
const BOW_REACH: f32 = 0.5;

/// How far the chest and the elbows of a bowing beast stay off the ground, in
/// its hind leg's reach - the skin of a chest hangs down between two forelegs
/// going out - and the furthest its fore feet go out for that.
const BOW_CHEST: f32 = 0.25;
const BOW_CLEAR: f32 = 0.02;
const BOW_FURTHEST: f32 = 1.2;

/// How far down and how far out `rig` bows, as [`BOW_PITCH`] and [`BOW_REACH`]
/// are written: those, or no deeper than brings its chest to the ground and its
/// fore feet as far out as keeps its elbows off it. A corgi has a third of a
/// wolf's way to go down, and its elbows went a fifth of its height into the
/// ground (#577).
fn bow_of(rig: &Rig) -> (f32, f32) {
    let (Some([hip, ..]), Some([_, elbow, _]), Some(leg)) = (
        rig.limb_chain(Limb::HindLeft),
        rig.limb_chain(Limb::ForeLeft),
        rig.limb_reach(Limb::HindLeft),
    ) else {
        return (BOW_PITCH, BOW_REACH);
    };
    // The point of a stout elbow reaches further down than its joint says.
    let stout = rig.way.is_some_and(|way| way.manner.is_stout());
    let thick = if stout { 1.7 } else { 1.0 };
    let hips = rig.joints[hip].position;
    let mut pitch = rig
        .in_zone(Zone::Chest)
        .into_iter()
        .map(|joint| &rig.joints[joint])
        .filter(|joint| joint.position.z > hips.z)
        .map(|joint| {
            // Turned nose down by `t` about the hips it stands at
            // `hips.y + up cos t - ahead sin t`.
            let (up, ahead) = (joint.position.y - hips.y, joint.position.z - hips.z);
            let least = joint.radius + BOW_CHEST * leg - hips.y;
            let arm = (up * up + ahead * ahead).sqrt();
            let turn = up.det_atan2(ahead) - (least / arm).clamp(-1.0, 1.0).det_asin();
            turn / std::f32::consts::FRAC_PI_2
        })
        .fold(BOW_PITCH, f32::min)
        .max(0.0);
    let clears = |pitch: f32, reach: f32| {
        let pose = bowing((pitch, reach)).pose(rig, 0.5);
        let at = pose.forward_to(rig, &[elbow]).positions[elbow];
        at.y >= rig.joints[elbow].radius * thick + BOW_CLEAR * leg
    };
    for _ in 0..4 {
        if clears(pitch, BOW_REACH) {
            break;
        }
        if clears(pitch, BOW_FURTHEST) {
            let (mut near, mut far) = (BOW_REACH, BOW_FURTHEST);
            for _ in 0..4 {
                let middle = (near + far) * 0.5;
                if clears(pitch, middle) {
                    far = middle;
                } else {
                    near = middle;
                }
            }
            return (pitch, far);
        }
        pitch *= 0.75;
    }
    (pitch, BOW_REACH)
}

/// How far a shaking beast braces down, in its standing leg's reach.
/// Provenance: **measured** (#370), by `examples/gestureaudit --quadruped`:
/// the least that keeps every audited body's paws on the ground through the
/// roll - the default dog needs 0.05, a horse 0.15.
const SHAKE_BRACE: f32 = 0.15;

/// How far a tail swings either way as it wags, in quarter turns.
/// Provenance: **tuned by render** (#370).
const WAG: f32 = 0.3;

/// The keys of a sway between `from` and `to`, `swings` times each way
/// about nothing, `size` at its widest: eased in and out so it starts and
/// ends at rest, and laid out as `along` is.
fn sway(from: f32, to: f32, swings: usize, size: f32, along: Vec3) -> Vec<Key> {
    // Two keys a swing, and the rest at both ends.
    let steps = swings * 2;
    #[expect(clippy::cast_precision_loss, reason = "a handful of keys")]
    let keys = (0..=steps).map(|step| {
        let share = step as f32 / steps as f32;
        let side = if step % 2 == 0 { -1.0 } else { 1.0 };
        let ease = (share * std::f32::consts::PI).det_sin();
        let size = if step == 0 || step == steps {
            0.0
        } else {
            size * ease
        };
        Key::new(from + (to - from) * share, along * (side * size))
    });
    std::iter::once(Key::new(0.0, Vec3::ZERO))
        .chain(keys)
        .chain(std::iter::once(Key::new(1.0, Vec3::ZERO)))
        .collect()
}

/// A track that eases in to `toward` by `arrive`, holds it until `leave`,
/// and eases back out by `gone`.
fn held(target: Target, toward: Vec3, arrive: f32, leave: f32, gone: f32) -> Track {
    Track::new(
        target,
        [
            Key::new(0.0, Vec3::ZERO),
            Key::new(arrive, toward),
            Key::new(leave, toward),
            Key::new(gone, Vec3::ZERO),
        ],
    )
}

/// A track that eases in to `toward` by `arrive` and stays.
fn settled(target: Target, toward: Vec3, arrive: f32) -> Track {
    Track::new(
        target,
        [
            Key::new(0.0, Vec3::ZERO),
            Key::new(arrive, toward),
            Key::new(1.0, toward),
        ],
    )
}

/// Every foot held where it stands, in the world, while the body moves over
/// it.
fn planted(limbs: &[Limb]) -> Vec<Track> {
    limbs
        .iter()
        .map(|&limb| {
            Track::new(Target::Just(limb), [Key::new(0.0, Vec3::ZERO)])
                .in_world()
                .standing()
        })
        .collect()
}

/// Sitting on its haunches (#377): the hind paws come forward under the
/// body and the hindquarters settle onto the ground in one braked descent,
/// the haunches, the flat metatarsi and the forepaws on the ground and
/// nothing else, the head level. A horse's is the dog-sit a rising horse
/// passes through, held: forelegs planted ahead of the chest, hind legs
/// folded under. Posed from where the body meets the ground: see
/// [`Target::Sit`]. **A state**: it ends sitting, and [`getting_up`] gets up
/// from it.
#[must_use]
pub fn sit() -> Clip {
    Clip::new([
        settled(Target::Sit, Vec3::Z, 1.0),
        Track::new(Target::Gaze, [Key::new(0.0, Vec3::ZERO)]).in_world(),
    ])
}

/// Lying down (#377): a dog or a cat through a sit, the forepaws walking out
/// as the chest comes down between them, into the sphinx - sternum, belly,
/// forearms and folded hind legs on the ground, head up; a horse gathering
/// its feet, dropping onto its knees and folding its hindquarters after
/// onto a hip, its forelegs tucked under. See [`Target::Lie`]. **A state**:
/// it ends lying, and [`getting_up`] gets up from it.
#[must_use]
pub fn lie_down() -> Clip {
    Clip::new([
        settled(Target::Lie, Vec3::Z, 1.0),
        Track::new(Target::Gaze, [Key::new(0.0, Vec3::ZERO)]).in_world(),
    ])
}

/// Getting up out of the state `name` leaves a body in, and how long that
/// takes on `rig`, in seconds; `None` for an emote that ends at rest, a
/// name the roster does not have, or a body that does not stand on four
/// legs (#377).
///
/// **Not the way down played backward**: an animal rises in its own order.
/// A sitting dog unfolds hip, stifle and hock in turn; a lying one puts its
/// forelegs out first and then rises as from a sit; a horse puts its
/// forelegs out ahead of its chest one and then the other, passes through
/// its dog-sit and heaves up.
///
/// **On a winged body, its own rests** (#424): [`super::winged::rests::getting_up`].
#[must_use]
pub fn getting_up(rig: &Rig, name: &str) -> Option<(Clip, f32)> {
    if rig.wings.is_some() {
        return super::winged::rests::getting_up(rig, name);
    }
    if rig.crawl.is_some() {
        return None;
    }
    let target = match name {
        "Sit" => Target::Sit,
        "Lie Down" => Target::Lie,
        _ => return None,
    };
    let clip = Clip::new([
        Track::new(target, [Key::new(0.0, Vec3::Z), Key::new(1.0, Vec3::ZERO)]),
        Track::new(Target::Gaze, [Key::new(0.0, Vec3::ZERO)]).in_world(),
    ]);
    let seconds = timing(rig, name)?.1;
    Some((clip, seconds))
}

/// How long the emote `name` takes on `rig`, in seconds, where it keeps its
/// own time - the states, which an animal goes into at its own pace - and
/// `None` for one that takes whatever its caller gives a gesture, a name
/// the roster does not have, or a body that does not stand on four legs
/// (#377).
///
/// **On a winged body, its own rests** (#424): [`super::winged::rests::seconds`].
#[must_use]
pub fn seconds(rig: &Rig, name: &str) -> Option<f32> {
    if rig.crawl.is_some() {
        return super::crawl::seconds(name);
    }
    if rig.wings.is_some() {
        return super::winged::rests::seconds(rig, name);
    }
    Some(timing(rig, name)?.0)
}

/// How long a dog with a leg of [`STRIDE_LEG`] takes to sit down and to get
/// up again, in seconds, and to lie down and to get up from lying; and a
/// horse's, whose lying down and rising are slower and whose sit is its
/// rising's dog-sit.
/// Provenance: **the research's** (09): a greyhound rises from a sit in
/// 1.14 s (Ellis2018, measured), a dog sits in 0.8 to 1.5 (rule of thumb);
/// lies through the sit in one to two more and rises from it in 1 to 1.5; a
/// horse gathers and drops in 2 to 6 and rises in 2 to 5 (rules of thumb).
const PAWS: [f32; 4] = [1.0, 1.1, 2.4, 2.0];
const HOOVES: [f32; 4] = [1.5, 1.4, 3.0, 3.0];

/// The leg a dog's times are stated for, hip to hock, in metres: they scale
/// with the square root of a body's own (09, note 12: dynamic similarity).
const STRIDE_LEG: f32 = 0.5;

/// How long the state `name` takes to go into and to get up from on `rig`.
fn timing(rig: &Rig, name: &str) -> Option<(f32, f32)> {
    if !rig.stands_as_beast() {
        return None;
    }
    let times = if rig.anatomy.feet == FootKind::Hooves {
        HOOVES
    } else {
        PAWS
    };
    let scale = (super::speed::leg_of(rig) / STRIDE_LEG).max(0.0).sqrt();
    match name {
        "Sit" => Some((times[0] * scale, times[1] * scale)),
        "Lie Down" => Some((times[2] * scale, times[3] * scale)),
        _ => None,
    }
}

/// The bow a dog asks another to play with: its forehand down onto its
/// elbows, fores stretched out ahead, rump up and tail wagging high, looking
/// up at whoever it is asking.
#[must_use]
pub fn play_bow() -> Clip {
    bowing((BOW_PITCH, BOW_REACH))
}

/// [`play_bow`], its trunk going down by `pitch` and its fore feet out by
/// `reach`.
fn bowing(bow: (f32, f32)) -> Clip {
    bowing_to(bow, 0.3, true)
}

/// [`bowing`], the head raised by `gaze` quarter turns to look ahead, on forearms
/// `laid` along the ground or on its feet: a forearm as thick as a dragon's would
/// lie in it.
fn bowing_to((pitch, reach): (f32, f32), gaze: f32, laid: bool) -> Clip {
    let (down, up, gone) = (0.25, 0.75, 1.0);
    let mut tracks = vec![held(Target::Pitch, Vec3::NEG_Z * pitch, down, up, gone)];
    for limb in [Limb::ForeLeft, Limb::ForeRight] {
        let fore = held(Target::Just(limb), Vec3::Z * reach, down, up, gone).in_world();
        tracks.push(if laid { fore.laid() } else { fore.standing() });
    }
    tracks.extend(planted(&[Limb::HindLeft, Limb::HindRight]));
    tracks.push(held(Target::Gaze, Vec3::Y * gaze, down, up, gone));
    let mut tail = sway(0.1, 0.9, 4, WAG, Vec3::X);
    for key in tail
        .iter_mut()
        .filter(|key| key.time > 0.0 && key.time < 1.0)
    {
        // High while it wags.
        key.offset.y = 0.25 * (key.time * std::f32::consts::PI).det_sin();
    }
    tracks.push(Track::new(Target::Tail, tail));
    Clip::new(tracks)
}

/// Shaking itself dry: braced a little lower, the trunk rolls back and forth
/// about its length, the head first and the tail last, with every foot held
/// where it stands. The brace is what leaves a leg under the shoulder the
/// roll lifts something to reach with: standing tall, a fore came up 17 mm
/// short of the ground at the roll's height.
#[must_use]
pub fn shake() -> Clip {
    shaking(1.0, 0.0)
}

/// [`shake`], `much` of it and the tail raised by `up`.
fn shaking(much: f32, up: f32) -> Clip {
    shaking_on(&Limb::ALL, much, up)
}

/// [`shaking`] on the feet it stands on.
fn shaking_on(feet: &[Limb], much: f32, up: f32) -> Clip {
    let mut tail = sway(0.15, 0.95, 4, WAG * much, Vec3::X);
    if up > 0.0 {
        for key in tail
            .iter_mut()
            .filter(|key| key.time > 0.0 && key.time < 1.0)
        {
            key.offset.y = up * (key.time * std::f32::consts::PI).det_sin();
        }
    }
    let mut tracks = vec![
        held(
            Target::Root,
            Vec3::NEG_Y * SHAKE_BRACE * much,
            0.1,
            0.85,
            0.95,
        ),
        Track::new(Target::Cant, sway(0.05, 0.75, 4, 0.25 * much, Vec3::Z)),
        Track::new(Target::Roll, sway(0.1, 0.85, 4, 0.12 * much, Vec3::Z)),
        Track::new(Target::Tail, tail),
    ];
    tracks.extend(planted(feet));
    Clip::new(tracks)
}

/// A wag, the tail a little raised.
#[must_use]
pub fn wag() -> Clip {
    let mut keys = sway(0.05, 0.95, 5, WAG, Vec3::X);
    for key in keys
        .iter_mut()
        .filter(|key| key.time > 0.0 && key.time < 1.0)
    {
        key.offset.y = 0.1 * (key.time * std::f32::consts::PI).det_sin();
    }
    Clip::new([Track::new(Target::Tail, keys)])
}

/// Both ears flicked back and forward again.
#[must_use]
pub fn ear_flick() -> Clip {
    Clip::new([Track::new(
        Target::Ears,
        [
            Key::new(0.0, Vec3::ZERO),
            Key::new(0.12, Vec3::Z * 0.3),
            Key::new(0.28, Vec3::Z * -0.05),
            Key::new(0.45, Vec3::ZERO),
        ],
    )])
}

/// A questioning tilt of the head, the ears perked forward.
#[must_use]
pub fn head_tilt() -> Clip {
    Clip::new([
        held(Target::Cant, Vec3::Z * 0.17, 0.3, 0.7, 1.0),
        held(Target::Ears, Vec3::Z * -0.08, 0.3, 0.7, 1.0),
    ])
}

/// A yawn: the jaw wide, the head up, the ears back.
#[must_use]
pub fn yawn() -> Clip {
    Clip::new([
        held(Target::Jaw, Vec3::Y, 0.45, 0.6, 0.85),
        held(Target::Gaze, Vec3::Y * 0.3, 0.45, 0.6, 0.9),
        held(Target::Ears, Vec3::Z * 0.2, 0.45, 0.6, 0.9),
    ])
}

/// Panting: the mouth open and the tongue out, the jaw working with each
/// breath.
#[must_use]
pub fn pant() -> Clip {
    let mut jaw = sway(0.1, 0.9, 5, 0.08, Vec3::Y);
    for key in &mut jaw {
        let open = if key.time <= 0.0 || key.time >= 1.0 {
            0.0
        } else {
            0.35 * (key.time * std::f32::consts::PI).det_sin().sqrt()
        };
        key.offset.y += open;
        key.offset.z = open * 2.5;
    }
    Clip::new([Track::new(Target::Jaw, jaw)])
}

/// Nose to the ground ahead, in short quick sniffs.
#[must_use]
pub fn sniff() -> Clip {
    sniffing(0.7)
}

/// [`sniff`], the nose going down this far.
fn sniffing(down: f32) -> Clip {
    let mut keys = sway(0.25, 0.8, 4, 0.06, Vec3::Y);
    for key in &mut keys {
        if key.time > 0.0 && key.time < 1.0 {
            key.offset.y -= down * (key.time * std::f32::consts::PI).det_sin().sqrt();
        }
    }
    Clip::new([Track::new(Target::Gaze, keys).in_world()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::Pose;
    use crate::anim::gesture::returns_to_rest;
    use crate::plan::{BodyPlan, Composites, HumanoidParams, Zone};
    use crate::rig::Rig;

    fn beast() -> Rig {
        Rig::from_skeleton(&crate::animal::named("wolf").skeleton(&Composites::default()))
            .expect("rigs")
    }

    /// How far each named joint has moved from rest with `clip` held at
    /// `time`: the hips, the withers, and the four paws, in metres.
    fn moved(rig: &Rig, clip: &Clip, time: f32) -> (Vec3, Vec3, Vec<Vec3>) {
        let mut pose = Pose::rest(rig);
        clip.apply(rig, &mut pose, time);
        let posed = pose.forward(rig).positions;
        let joint = |zone: Zone| *rig.in_zone(zone).first().expect("a beast's joint");
        let from = |joint: usize| posed[joint] - rig.joints[joint].position;
        let paws = Limb::ALL
            .into_iter()
            .map(|limb| from(joint(Zone::Extremity(limb))))
            .collect();
        // The withers are the girdle the neck and the fores hang from: the
        // chest's first joint has been the middle of the ribcage since the
        // trunk became six rings (#375).
        let withers = rig.joints[joint(Zone::Neck)].parent.expect("a girdle");
        (from(joint(Zone::Pelvis)), from(withers), paws)
    }

    #[test]
    fn a_sitting_beast_lowers_its_hindquarters_over_straight_fores() {
        // A built dog, its rig carrying the outline of its skin a sit rests
        // on the ground (#377).
        let (rig, _) = crate::anim::rest::tests::built("wolf");
        let (hips, withers, paws) = moved(&rig, &sit(), 1.0);
        assert!(hips.y < -0.15, "the hips sank {:.0} mm", -hips.y * 1000.0);
        // Sitting back over its forelegs, the chest above them settles a
        // little; the hindquarters go all the way down.
        assert!(
            withers.y > hips.y * 0.4,
            "the withers sank {:.0} mm against the hips' {:.0}",
            -withers.y * 1000.0,
            -hips.y * 1000.0
        );
        for (limb, paw) in Limb::ALL.into_iter().zip(&paws) {
            if limb.is_fore() {
                // 4.0 mm on the default dog (#377).
                assert!(
                    paw.length() < 0.005,
                    "{limb:?} moved {:.1} mm",
                    paw.length() * 1000.0
                );
            } else {
                // Stepped forward under the haunches.
                assert!(
                    paw.z > 0.03,
                    "{limb:?} came {:.0} mm forward",
                    paw.z * 1000.0
                );
            }
        }
    }

    #[test]
    fn a_pitch_alone_leaves_the_feet_under_the_staying_end_where_they_stood() {
        // Nose up turns about the shoulders and nose down about the hips, and
        // the legs there keep pointing where they did, so with nothing
        // holding them their feet do not move.
        let rig = beast();
        for (pitch, fores) in [(0.3, true), (-0.2, false)] {
            let clip = Clip::new([Track::new(Target::Pitch, [Key::new(0.0, Vec3::Z * pitch)])]);
            let (_, _, paws) = moved(&rig, &clip, 0.5);
            for (limb, paw) in Limb::ALL.into_iter().zip(&paws) {
                if limb.is_fore() == fores {
                    assert!(
                        paw.length() < 1.0e-3,
                        "pitched {pitch}, {limb:?} moved {:.1} mm",
                        paw.length() * 1000.0
                    );
                }
            }
        }
    }

    #[test]
    fn a_lying_beast_sinks_with_its_fores_out_and_its_feet_on_the_ground() {
        let (rig, _) = crate::anim::rest::tests::built("wolf");
        let (hips, withers, paws) = moved(&rig, &lie_down(), 1.0);
        assert!(
            hips.y < -0.2 && withers.y < -0.2,
            "sank {hips:?} and {withers:?}"
        );
        for (limb, paw) in Limb::ALL.into_iter().zip(&paws) {
            // Laid flat on the skin of its pads, which the ground holds, not
            // on the joint: a forepaw's joint stands 17.7 mm above where it
            // stood, a hind paw's 9.3, as far as the skin over the wrist and
            // the elbow lifts it (#377). The skin itself is held to the
            // ground in `tests/rest.rs`.
            assert!(
                paw.y.abs() < 0.018,
                "{limb:?} left the ground by {:.1} mm",
                paw.y * 1000.0
            );
            if limb.is_fore() {
                assert!(paw.z > 0.1, "{limb:?} reached {:.0} mm out", paw.z * 1000.0);
            }
        }
    }

    #[test]
    fn a_bowing_beast_lowers_its_forehand_and_keeps_its_rump_up() {
        let rig = beast();
        let (hips, withers, paws) = moved(&rig, &play_bow(), 0.5);
        assert!(
            withers.y < -0.1,
            "the withers sank {:.0} mm",
            -withers.y * 1000.0
        );
        assert!(hips.y > -0.03, "the hips sank {:.0} mm", -hips.y * 1000.0);
        for (limb, paw) in Limb::ALL.into_iter().zip(&paws) {
            assert!(
                paw.y.abs() < 0.01,
                "{limb:?} left the ground by {:.0} mm",
                paw.y * 1000.0
            );
            if !limb.is_fore() {
                assert!(
                    paw.length() < 0.005,
                    "{limb:?} moved {:.0} mm",
                    paw.length() * 1000.0
                );
            }
        }
        // And it ends standing.
        let (hips, withers, _) = moved(&rig, &play_bow(), 1.0);
        assert!(hips.length() < 1.0e-3 && withers.length() < 1.0e-3);
    }

    #[test]
    fn a_shaking_beast_rolls_its_back_and_keeps_its_feet() {
        let rig = beast();
        let loin = *rig.in_zone(Zone::Abdomen).first().expect("a loin");
        let rolled = (0..=40)
            .map(|step| {
                let mut pose = Pose::rest(&rig);
                shake().apply(&rig, &mut pose, step as f32 / 40.0);
                let (_, _, paws) = moved(&rig, &shake(), step as f32 / 40.0);
                let slid = paws.iter().map(|paw| paw.length()).fold(0.0f32, f32::max);
                // Within what the contact solve itself calls reached: a foot
                // the forehand's roll swings out is put back to the solve's
                // own verdict, not to the millimetre.
                assert!(slid < 0.007, "a foot slid {:.1} mm", slid * 1000.0);
                pose.rotations[loin].to_axis_angle().1
            })
            .fold(0.0f32, f32::max);
        assert!(rolled > 0.12, "the loin turned {rolled:.2} rad at most");
    }

    #[test]
    fn every_name_builds_and_only_the_states_stay_put() {
        for name in ROSTER {
            let clip = by_name(name).unwrap_or_else(|| panic!("{name} is in the roster"));
            let state = matches!(*name, "Sit" | "Lie Down");
            assert_eq!(
                returns_to_rest(&clip),
                !state,
                "{name} {} at rest",
                if state { "must not end" } else { "must end" }
            );
        }
    }

    #[test]
    fn a_person_asked_for_a_beasts_parts_does_nothing() {
        // The refusal: a person has no tail, no beast's ears or jaw, and no
        // trunk that lies along the ground to pitch or roll.
        let rig = Rig::from_skeleton(&HumanoidParams::default().skeleton(&Composites::default()))
            .expect("rigs");
        let rest = Pose::rest(&rig);
        let only = |target: Target| {
            Clip::new([Track::new(
                target,
                [Key::new(0.0, Vec3::ZERO), Key::new(1.0, Vec3::ONE * 0.3)],
            )])
        };
        let beasts = [
            ("Wag", wag()),
            ("Ear Flick", ear_flick()),
            ("Jaw", only(Target::Jaw)),
            ("Pant", pant()),
            ("Pitch", only(Target::Pitch)),
            ("Roll", only(Target::Roll)),
        ];
        for (name, clip) in beasts {
            for step in 0..=10 {
                let mut pose = Pose::rest(&rig);
                clip.apply(&rig, &mut pose, step as f32 / 10.0);
                let (a, b) = (rest.forward(&rig).positions, pose.forward(&rig).positions);
                let moved = a
                    .iter()
                    .zip(&b)
                    .map(|(a, b)| a.distance(*b))
                    .fold(0.0f32, f32::max);
                assert!(moved < 2.0e-3, "{name} moved a person {moved} m");
            }
        }
    }
}
