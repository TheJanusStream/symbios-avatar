//! What every insect and spider has to be, whichever page it is read off.

use std::collections::BTreeMap;

use glam::Vec3;

use crate::animal::species::{Species, bugs};
use crate::animal::{Animal, Traits, coats};
use crate::avatar::{Avatar, AvatarConfig};
use crate::extras::{Extra, animal_kinds};
use crate::{AnimalParams, Archetype, AvatarRecord};

fn small() -> AvatarConfig {
    AvatarConfig {
        atlas: 16,
        ..AvatarConfig::default()
    }
}

fn own(species: &Species) -> Animal {
    Animal::of(species, &species.coats[0])
}

fn named(name: &str) -> &'static Species {
    bugs()
        .find(|species| species.name == name)
        .expect("a species of that name")
}

fn built(animal: &Animal) -> Avatar {
    animal.build(&small()).expect("it builds")
}

/// Whether a body is whole: every number one, every triangle three corners, every
/// point held, and its feet on the ground.
fn whole(avatar: &Avatar, what: &str) {
    let mesh = &avatar.meshes[0].mesh;
    assert!(mesh.positions.iter().all(|at| at.is_finite()), "{what}");
    assert!(mesh.normals.iter().all(|at| at.is_finite()), "{what}");
    let three = |t: &[u32; 3]| t[0] != t[1] && t[1] != t[2] && t[2] != t[0];
    assert!(mesh.triangulated().iter().all(three), "{what}");
    let on = |uv: &glam::Vec2| (0.0..=1.0).contains(&uv.x) && (0.0..=1.0).contains(&uv.y);
    assert!(mesh.uvs.iter().all(on), "{what} is off its sheet");
    let tall = avatar.rig.crawl.as_ref().expect("it crawls").tall;
    let low = mesh.positions.iter().map(|at| at.y).fold(9.0, f32::min);
    assert!(
        low.abs() < 0.05 * tall,
        "{what} of {tall} m stands at {low}"
    );
    for own in &avatar.parts.weights.vertices {
        let sum: f32 = own.iter().map(|by| by.weight).sum();
        assert!((sum - 1.0).abs() < 1e-3, "{what}: a point is held by {sum}");
    }
    assert!(
        avatar.budget.tris <= 17_000,
        "{what}: {}",
        avatar.budget.tris
    );
    assert!(
        avatar.rig.len() <= 80,
        "{what}: {} joints",
        avatar.rig.len()
    );
}

#[test]
fn every_one_stands_whole_and_the_same_on_both_sides() {
    for species in bugs() {
        let avatar = built(&own(species));
        whole(&avatar, species.name);
        let crawl = avatar.rig.crawl.as_ref().expect("it crawls");
        let eight = species.name.contains("spider")
            || ["tarantula", "black widow", "scorpion"].contains(&species.name);
        // A mantis goes on four of its six, and holds the two others before it.
        let grasps = species.name == "praying mantis";
        let pairs = if eight { 4 } else { 3 } - usize::from(grasps);
        assert_eq!(crawl.legs.len(), pairs, "{}", species.name);
        for [left, right] in crawl.legs.iter().chain(&crawl.arms) {
            for (a, b) in left.joints.iter().zip(&right.joints) {
                let (a, b) = (
                    avatar.rig.joints[*a].position,
                    avatar.rig.joints[*b].position,
                );
                assert!(a.x > 0.0, "{}: a left leg at {a}", species.name);
                let off = a.distance(b * Vec3::new(-1.0, 1.0, 1.0));
                assert!(off < 1e-5, "{}: {a} and {b}", species.name);
            }
        }
    }
}

#[test]
fn every_coat_is_worn_and_every_one_has_two() {
    let worn: Vec<_> = bugs()
        .flat_map(|own| own.coats)
        .map(|coat| coat.name)
        .collect();
    let first = bugs().next().expect("somebody");
    let listed: Vec<_> = coats::fitting(first).iter().map(|own| own.name).collect();
    assert_eq!(worn, listed, "the coats, in the order of the species");
    for species in bugs() {
        assert!(species.coats.len() > 1, "{} has one coat", species.name);
        assert!(species.family.is_shelled(), "{}", species.name);
        assert!(species.often > 0.0, "{} is never rolled", species.name);
    }
}

#[test]
fn every_stroke_of_a_coat_shows_on_the_one_that_wears_it() {
    let sheet = |animal: &Animal| {
        let config = AvatarConfig {
            atlas: 128,
            ..AvatarConfig::default()
        };
        let skin = animal.build(&config).expect("it builds").skin;
        [skin.albedo, skin.roughness]
    };
    for species in bugs() {
        for coat in species.coats {
            let shown = sheet(&Animal::of(species, coat));
            for k in 0..coat.strokes.len() {
                let mut less = *coat;
                let mut strokes = coat.strokes.to_vec();
                strokes.remove(k);
                less.strokes = Box::leak(strokes.into_boxed_slice());
                let without = sheet(&Animal::of(species, &less));
                assert!(
                    shown != without,
                    "{} in {}: nobody sees its stroke {k}, {:?}",
                    species.name,
                    coat.name,
                    coat.strokes[k].place
                );
            }
        }
    }
}

#[test]
fn every_one_stands_whole_at_the_ends_of_its_sliders() {
    for species in bugs() {
        for turn in 0..32u32 {
            let mut traits = Traits {
                young: (turn % 3) as f32 * 0.5,
                ..Traits::default()
            };
            for (i, slider) in traits.sliders().into_iter().enumerate() {
                let end = turn.wrapping_mul(0x9e37_79b9).rotate_left(i as u32 * 3 + 5) & 1;
                *slider = if end == 0 { -1.0 } else { 1.0 };
            }
            let avatar = built(&own(species).bent(&traits));
            whole(&avatar, &format!("{} {traits:?}", species.name));
        }
    }
}

#[test]
fn a_family_crosses_and_what_it_cannot_share_is_one_of_twos() {
    for a in bugs() {
        for b in bugs().filter(|b| b.family == a.family && b.name != a.name) {
            for share in [0.3, 0.5, 0.7] {
                let cross = own(a).crossed(&own(b), share);
                whole(&built(&cross), &format!("{} x {} {share}", a.name, b.name));
            }
            let none = own(a).crossed(&own(b), 0.0);
            assert_eq!(
                none.bug,
                own(a).bug,
                "{} with nothing of {}",
                a.name,
                b.name
            );
        }
    }
    // An ant has no wings, and a wasp has: whoever has the more of it decides.
    let (ant, wasp) = (own(named("ant")), own(named("wasp")));
    assert_eq!(ant.crossed(&wasp, 0.4).flier(&[]), None);
    assert!(ant.crossed(&wasp, 0.6).flier(&[]).is_some());
}

#[test]
fn what_it_flies_as_is_known_before_it_is_built() {
    let mut fly = vec![];
    for species in bugs() {
        let animal = own(species);
        let rig = built(&animal).rig;
        assert_eq!(rig.flier(), animal.flier(&[]), "{}", species.name);
        let record = AvatarRecord::new("It", Archetype::Animal(AnimalParams::of(species)));
        assert_eq!(rig.flier(), record.flier(), "{}", species.name);
        assert_eq!(rig.wingbeat(), record.wingbeat(), "{}", species.name);
        if rig.flier().is_some() {
            fly.push(species.name);
        }
        let crawl = rig.crawl.as_ref().expect("it crawls");
        assert_eq!(crawl.wings.is_empty(), rig.flier().is_none());
    }
    assert!(!fly.contains(&"tarantula") && !fly.contains(&"ant"));
    assert_eq!(fly.len(), 12, "{fly:?}");
}

#[test]
fn what_was_made_for_a_beast_or_a_person_does_not_show_on_it() {
    let mut record =
        AvatarRecord::new("It", Archetype::Animal(AnimalParams::of(named("ladybird"))));
    let bare = Avatar::build_with(&record, &small()).expect("it builds");
    record.extras = animal_kinds()
        .map(|kind| Extra::new(kind.name, kind.styles[0].name))
        .take(crate::extras::MOST)
        .collect();
    assert!(!record.extras.is_empty());
    let Archetype::Animal(params) = &mut record.archetype else {
        unreachable!("it is one");
    };
    (params.heads, params.tails) = (3, 4);
    record.sanitize();
    let more = Avatar::build_with(&record, &small()).expect("it builds");
    assert_eq!(bare.budget.tris, more.budget.tris);
    assert_eq!(bare.rig.len(), more.rig.len());
}

#[test]
fn two_of_one_coat_wear_their_marks_elsewhere() {
    let sheet = |marks: u16| {
        let animal = Animal {
            marks,
            ..Animal::of(named("moth"), &super::coats::TIGER_MOTH)
        };
        let config = AvatarConfig {
            atlas: 128,
            ..AvatarConfig::default()
        };
        animal.build(&config).expect("a moth").skin.albedo
    };
    let (shown, again, other) = (sheet(0), sheet(0), sheet(4711));
    assert_eq!(shown, again, "one animal is painted one way");
    let differs = shown
        .iter()
        .zip(&other)
        .filter(|(a, b)| a.abs_diff(**b) > 40);
    assert!(differs.count() > shown.len() / 100);
}

/// Every piece shows its outer side: a renderer draws the other one not at all.
#[test]
fn every_piece_is_right_side_out() {
    for species in bugs() {
        let avatar = built(&own(species));
        let crawl = avatar.rig.crawl.as_ref().expect("it crawls");
        // A wing is two sheets and holds nothing.
        let sails: Vec<usize> = crawl
            .wings
            .iter()
            .flat_map(|pair| pair.joints.concat())
            .collect();
        let body = &avatar.parts.body;
        let held = |point: u32| avatar.parts.weights.vertices[point as usize][0].joint;
        // What hangs together.
        let mut above: Vec<usize> = (0..body.positions.len()).collect();
        fn top(above: &mut [usize], mut at: usize) -> usize {
            while above[at] != at {
                above[at] = above[above[at]];
                at = above[at];
            }
            at
        }
        for face in &body.faces {
            for &corner in &face[1..] {
                let a = top(&mut above, face[0] as usize);
                let b = top(&mut above, corner as usize);
                above[a] = b;
            }
        }
        let mut parts: BTreeMap<usize, (f32, f32, Vec3)> = BTreeMap::new();
        for t in body.triangulated() {
            if sails.contains(&usize::from(held(t[0]))) {
                continue;
            }
            let part = top(&mut above, t[0] as usize);
            let [a, b, c] = t.map(|corner| body.positions[corner as usize]);
            let own = parts.entry(part).or_insert((0.0, 0.0, a));
            let from = own.2;
            own.0 += (a - from).dot((b - from).cross(c - from)) / 6.0;
            own.1 += (b - a).cross(c - a).length() * 0.5;
        }
        assert!(parts.len() > 12, "{}: {} pieces", species.name, parts.len());
        for (volume, area, at) in parts.values() {
            assert!(
                *volume > 0.0,
                "{}: a piece of {area} square metres at {at} is inside out",
                species.name
            );
        }
    }
}

#[test]
fn whatever_is_worn_sits_on_the_shell() {
    use crate::rig::Socket;
    for species in bugs() {
        let avatar = built(&own(species));
        let (rig, name) = (&avatar.rig, species.name);
        let skin = &avatar.meshes[0].mesh.positions;
        for socket in Socket::ALL {
            let joint = socket.joint(rig).expect("a joint");
            assert!(joint < rig.len(), "{name} {socket:?}");
            let anchor = socket.anchor(rig).expect("a place");
            assert!((anchor.direction.length() - 1.0).abs() < 1e-3);
            assert!(anchor.radius > 0.0, "{name} {socket:?}");
            assert!(socket.seat(rig, &avatar.parts.surface, 0.0).is_some());
        }
        let crawl = rig.crawl.as_ref().expect("it crawls");
        let seats = crawl.seats;
        // A folded wing lies over the end of the body and gives way.
        let sails: Vec<usize> = crawl
            .wings
            .iter()
            .flat_map(|pair| pair.joints.concat())
            .collect();
        let held = &avatar.meshes[0].mesh.skin;
        let shell: Vec<Vec3> = skin
            .iter()
            .zip(held)
            .filter(|(_, held)| !sails.contains(&usize::from(held[0].joint)))
            .map(|(at, _)| *at)
            .collect();
        for (socket, seat) in Socket::ALL.iter().zip(seats) {
            let near = |at: Vec3| shell.iter().map(|own| own.distance(at)).fold(9.0, f32::min);
            let most = 0.03 + 0.4 * seat.across[0].max(seat.across[1]);
            let off = near(seat.skin);
            assert!(off < most, "{name} {socket:?}: {off} m off the shell");
            // And what is set down there stands on it, not in it. A ring lies in a
            // crease with the shell higher on both sides, and before the face and
            // the breast are the jaws and the first legs.
            if matches!(socket, Socket::Crown | Socket::Back | Socket::Tail) {
                let out = near(seat.skin + seat.out * most);
                assert!(
                    out > 0.4 * most,
                    "{name} {socket:?}: {out} of {most} m free"
                );
            }
        }
        let [crown, face, .., back, _, _, tail] = seats;
        assert!(
            face.skin.z > back.skin.z && back.skin.z > tail.skin.z,
            "{name}"
        );
        assert!(
            crown.skin.distance(back.skin) > 0.1 * species.tall,
            "{name}"
        );
    }
}

/// Whoever sizes a body for the ground asks its record and builds nothing.
#[test]
fn a_record_knows_how_its_body_goes() {
    for species in bugs() {
        let mut params = crate::AnimalParams::of(species);
        params.traits.legs = 0.7;
        params.traits.heft = -0.4;
        let record = crate::AvatarRecord::new("One", crate::Archetype::Animal(params));
        let avatar = crate::Avatar::build(&record).expect("it builds");
        let asked = record.crawl().expect("it crawls");
        assert_eq!(avatar.rig.crawl.as_ref(), Some(&asked), "{}", species.name);

        let [back, fore] = asked.ends;
        let trunk: Vec<Vec3> = asked.seats.iter().map(|seat| seat.skin).collect();
        for at in &trunk {
            assert!(
                (back - 0.35 * asked.tall..=fore + 0.35 * asked.tall).contains(&at.z),
                "{}: {at} is not between {back} and {fore}",
                species.name
            );
        }
        assert!(asked.wide > 0.05 * asked.tall && asked.wide < fore - back);
        // Its speeds count to its own legs.
        let walk = crate::anim::Speed::from_froude(0.25).metres_per_second(&avatar.rig);
        let own = (0.25 * 9.81 * asked.reach).sqrt();
        assert!((walk / own - 1.0).abs() < 0.01, "{}: {walk}", species.name);
    }
    let person = crate::AvatarRecord::new("One", crate::Archetype::default());
    assert_eq!(person.crawl(), None);
}

#[test]
fn a_slider_with_a_word_does_something_and_one_without_does_nothing() {
    for species in bugs() {
        let bug = species.bug.expect("a bug");
        let words = bug.words();
        let with = |set: fn(&mut Traits)| {
            let mut traits = Traits::default();
            set(&mut traits);
            own(species).bent(&traits).bug != own(species).bent(&Traits::default()).bug
        };
        let does = [
            (with(|own| own.neck = 1.0), Some(words.neck)),
            (with(|own| own.muzzle = 1.0), words.muzzle),
            (with(|own| own.ears = 1.0), words.ears),
            (with(|own| own.tail = 1.0), Some(words.tail)),
            (with(|own| own.fur = 1.0), words.fur),
        ];
        for (does, word) in does {
            assert_eq!(does, word.is_some(), "{}: {word:?}", species.name);
        }
    }
}

/// Whatever its sliders make of its head, its eyes and its feelers are on it.
#[test]
fn eyes_and_feelers_stay_on_the_head() {
    let ends = [-1.0f32, 1.0];
    for species in bugs() {
        for (young, head, heft) in [0.0f32, 1.0]
            .into_iter()
            .flat_map(|a| ends.map(|b| (a, b)))
            .flat_map(|(a, b)| ends.map(|c| (a, b, c)))
        {
            for muzzle in ends {
                let traits = Traits {
                    young,
                    head,
                    heft,
                    muzzle,
                    ..Traits::default()
                };
                let what = format!("{} {traits:?}", species.name);
                let bug = own(species).bent(&traits).bug.expect("a bug");
                let page = &bug.page;
                let on = page.head.unwrap_or(page.chest);
                for eye in page.eyes.iter() {
                    // How far its middle is out of the skin, against its own size.
                    let clear = on.clear(Vec3::from(eye.at));
                    let size = eye.size.into_iter().fold(f32::MAX, f32::min);
                    assert!(
                        clear < 1.1 * size,
                        "{what}: an eye of {size} is {clear} off its head"
                    );
                }
                if let Some(feeler) = &page.feeler {
                    let out = on.sees(Vec3::from(feeler.at[0])).out(on.square);
                    assert!(out < 0.95, "{what}: a feeler is {out} out of its head");
                }
            }
        }
    }
}
