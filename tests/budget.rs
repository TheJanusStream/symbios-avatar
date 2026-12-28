//! What one avatar is allowed to cost.
//!
//! The first consuming application is wasm32 on WebGL2, where each skinned mesh
//! is a draw call of its own. That makes the budget a property of the engine:
//! a body that costs too much cannot be made cheaper by whoever renders it.
//!
//! Every sweep prints its dearest body, so the figure a change is argued from
//! is never a stale one: `cargo test --release --test integration budget:: --
//! --nocapture`.

use symbios_avatar::dress::{OVERS, SHOES, TOPS, TROUSERS};
use symbios_avatar::hair::{
    BrowStyle, ChinStyle, Cut, FlankStyle, HairRecord, MoustacheStyle, ScalpStyle, Tress,
};
use symbios_avatar::{Archetype, Avatar, AvatarConfig, AvatarRecord, MeshKind};

/// Triangles a person may draw, whatever they are made of and wear.
const TRIANGLES: usize = 25_450;

/// Triangles a beast may draw: its fur is cards by the thousand, and its body,
/// head and four feet are meshed for a face and hooves rather than a figure's.
const BEAST_TRIANGLES: usize = 29_800;

/// Triangles an animal of the families may draw, and one with several heads or
/// tails: its skin, its eyes and its mouth. Its standing hair comes on top, as
/// much of it as whoever draws it asks for.
const ANIMAL_TRIANGLES: usize = 17_000;
/// One born with a mane, horns or wings.
const DRESSED_TRIANGLES: usize = 23_000;
const MANY_HEADED_TRIANGLES: usize = 55_000;

/// Draw calls: skin, hair, cloth and eyes.
const DRAWS: usize = 4;

/// Draw calls more for what else a person may wear: machines and horns, and
/// what light passes through.
const EXTRA_DRAWS: usize = 2;

/// The values every style's own axis is costed at.
const AXES: [f32; 3] = [0.0, 0.5, 1.0];

/// The cut every style is costed at: long, thick and dense, with the droop the
/// caller picks.
fn greedy(droop: f32) -> Cut {
    Cut {
        length: 1.0,
        thickness: 1.0,
        density: 1.0,
        droop,
    }
}

/// Every scalp style a record may ask for, costed one at a time.
pub(crate) fn scalp_catalogue() -> Vec<(String, ScalpStyle)> {
    let mut all = vec![("crop".to_string(), ScalpStyle::Crop)];
    for axis in AXES {
        all.push((format!("bob {axis}"), ScalpStyle::Bob { fringe: axis }));
        all.push((format!("long {axis}"), ScalpStyle::Long { weight: axis }));
        all.push((format!("tied {axis}"), ScalpStyle::TiedBack { tail: axis }));
        all.push((format!("curly {axis}"), ScalpStyle::Curly { curl: axis }));
        all.push((format!("cap {axis}"), ScalpStyle::Cap { fringe: axis }));
        all.push((
            format!("slick {axis}"),
            ScalpStyle::SlickBack { volume: axis },
        ));
        all.push((format!("bell {axis}"), ScalpStyle::Bell { length: axis }));
        all.push((format!("bun {axis}"), ScalpStyle::Bun { height: axis }));
        all.push((format!("crest {axis}"), ScalpStyle::Crest { height: axis }));
        all.push((format!("afro {axis}"), ScalpStyle::Afro { size: axis }));
        all.push((format!("braids {axis}"), ScalpStyle::Braids { rows: axis }));
    }
    all
}

/// Likewise the brows, which carry no axis of their own.
fn brow_catalogue() -> Vec<(String, BrowStyle)> {
    vec![
        ("natural".to_string(), BrowStyle::Natural),
        ("thick".to_string(), BrowStyle::Thick),
        ("sculpted".to_string(), BrowStyle::Sculpted),
    ]
}

/// Likewise the upper lip.
fn moustache_catalogue() -> Vec<(String, MoustacheStyle)> {
    let mut all = vec![("chevron".to_string(), MoustacheStyle::Chevron)];
    for axis in AXES {
        all.push((
            format!("handlebar {axis}"),
            MoustacheStyle::Handlebar { sweep: axis },
        ));
        all.push((
            format!("pencil {axis}"),
            MoustacheStyle::Pencil { ride: axis },
        ));
        all.push((
            format!("sculpted {axis}"),
            MoustacheStyle::Sculpted { flare: axis },
        ));
    }
    all
}

/// Likewise the chin.
fn chin_catalogue() -> Vec<(String, ChinStyle)> {
    let mut all = vec![("full".to_string(), ChinStyle::Full)];
    for axis in AXES {
        all.push((format!("goatee {axis}"), ChinStyle::Goatee { point: axis }));
        all.push((
            format!("braided {axis}"),
            ChinStyle::Braided { twist: axis },
        ));
        all.push((
            format!("sculpted {axis}"),
            ChinStyle::Sculpted { length: axis },
        ));
    }
    all
}

/// Likewise the jaw's flanks.
fn flank_catalogue() -> Vec<(String, FlankStyle)> {
    let mut all = Vec::new();
    for axis in AXES {
        all.push((
            format!("sideburns {axis}"),
            FlankStyle::Sideburns { drop: axis },
        ));
        all.push((
            format!("full-connect {axis}"),
            FlankStyle::FullConnect { reach: axis },
        ));
    }
    all.push(("sculpted".to_string(), FlankStyle::Sculpted));
    all
}

/// `each` of `items`, shared out over a few threads and handed back in the order
/// the items were given.
fn shared<I: Sync, T: Send>(items: &[I], each: impl Fn(&I) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    let mut out: Vec<(usize, T)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|share| {
                let each = &each;
                scope.spawn(move || {
                    items
                        .iter()
                        .enumerate()
                        .skip(share)
                        .step_by(threads)
                        .map(|(index, item)| (index, each(item)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("a costing thread panicked"))
            .collect()
    });
    out.sort_by_key(|(index, _)| *index);
    out.into_iter().map(|(_, cost)| cost).collect()
}

/// Bodies as they come and at the ends of what a record may ask for: rolled
/// ones, then every pairing of a frame, a build, a stature and a head.
fn bodies() -> Vec<(String, AvatarRecord)> {
    let mut all: Vec<(String, AvatarRecord)> = (0..24)
        .map(|seed| {
            let record = AvatarRecord::rolled("Budget", Archetype::default(), seed);
            (format!("seed {seed}"), record)
        })
        .collect();
    let (lean, fat) = symbios_avatar::plan::BODY_FAT_RANGE;
    for frame in [-2.0f32, 0.0, 2.0] {
        for (build, mass, body_fat) in [("lean", -2.0f32, lean), ("heavy", 3.0, fat)] {
            for height in [1.2f32, 2.2] {
                for (head, size) in [("a small head", -1.0f32), ("a long broad head", 1.0)] {
                    let mut record = AvatarRecord::rolled("Budget", Archetype::default(), 2);
                    record.composites.femininity = frame;
                    record.composites.mass = mass;
                    record.composites.body_fat = body_fat;
                    if let Archetype::Humanoid(params) = &mut record.archetype {
                        params.height = height;
                        params.head_size = size;
                        params.head_breadth = size;
                        params.face_length = size;
                    }
                    record.sanitize();
                    all.push((
                        format!("{build} at frame {frame:+} and {height} m, {head}"),
                        record,
                    ));
                }
            }
        }
    }
    all
}

/// One head of hair to cost: what it changes about the record's own.
type Try = Box<dyn Fn(&mut HairRecord) + Sync>;

/// The hair in `record` that draws the most triangles, each region's style
/// found on its own on that body.
fn dearest_hair(record: &AvatarRecord) -> (HairRecord, usize) {
    fn tress<S: Default>(style: S, droop: f32) -> Tress<S> {
        Tress {
            style,
            cut: greedy(droop),
            ..Tress::default()
        }
    }
    let config = AvatarConfig {
        atlas: 32,
        ..AvatarConfig::default()
    };
    let cost = |hair: &HairRecord| {
        let mut record = record.clone();
        record.hair = hair.clone();
        let avatar = Avatar::build_with(&record, &config).expect("a person builds");
        avatar
            .meshes
            .iter()
            .filter(|mesh| mesh.kind == MeshKind::Hair)
            .map(|mesh| mesh.mesh.triangulated().len())
            .sum::<usize>()
    };
    let mut best = HairRecord::bald();
    let mut tries: Vec<Try> = Vec::new();
    let mut dearest = |tries: &mut Vec<Try>| {
        let costs = shared(&tries[..], |edit| {
            let mut hair = best.clone();
            edit(&mut hair);
            cost(&hair)
        });
        let most = (0..costs.len()).max_by_key(|&at| costs[at]);
        tries[most.expect("a catalogue")](&mut best);
        tries.clear();
    };
    for droop in AXES {
        for (_, style) in scalp_catalogue() {
            tries.push(Box::new(move |hair| hair.scalp = tress(style, droop)));
        }
    }
    dearest(&mut tries);
    for droop in AXES {
        for (_, style) in brow_catalogue() {
            tries.push(Box::new(move |hair| hair.brows = tress(style, droop)));
        }
    }
    dearest(&mut tries);
    for droop in AXES {
        for (_, style) in moustache_catalogue() {
            tries.push(Box::new(move |hair| hair.moustache = tress(style, droop)));
        }
    }
    dearest(&mut tries);
    for droop in AXES {
        for (_, style) in chin_catalogue() {
            tries.push(Box::new(move |hair| hair.chin = tress(style, droop)));
        }
    }
    dearest(&mut tries);
    for droop in AXES {
        for (_, style) in flank_catalogue() {
            tries.push(Box::new(move |hair| hair.flanks = tress(style, droop)));
        }
    }
    dearest(&mut tries);
    let most = cost(&best);
    (best, most)
}

/// Builds every record and returns the dearest one's triangles, having held
/// each to its draws.
fn dearest(bodies: &[(String, AvatarRecord)]) -> (String, usize) {
    let costs = shared(bodies, |(who, record)| {
        let avatar =
            Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{who} does not build"));
        (avatar.budget.tris, avatar.budget.meshes)
    });
    for ((who, record), (_, draws)) in bodies.iter().zip(&costs) {
        let most = DRAWS + EXTRA_DRAWS.min(2 * record.extras.len());
        assert!(*draws <= most, "{who} costs {draws} draws");
    }
    let most = (0..costs.len()).max_by_key(|&at| costs[at].0);
    let most = most.expect("bodies to build");
    (bodies[most].0.clone(), costs[most].0)
}

#[test]
fn a_person_fits_the_budget_whatever_their_body() {
    let (who, most) = dearest(&bodies());
    println!("the dearest person: {most} triangles, {who}");
    assert!(most <= TRIANGLES, "{who} costs {most} triangles");
}

#[test]
fn a_person_fits_the_budget_in_the_dearest_hair_and_clothes() {
    // A body is not the most of its parts: a record off the network may ask for
    // the dearest hair and the dearest clothes together, on any body.
    let base = AvatarRecord::new("Greedy", Archetype::default());
    let (hair, locks) = dearest_hair(&base);
    println!(
        "the dearest hair: {locks} triangles, {:?}, {:?}, {:?}, {:?}, {:?}",
        hair.scalp.style,
        hair.brows.style,
        hair.moustache.style,
        hair.chin.style,
        hair.flanks.style
    );
    // Every outfit whole: a piece worn over another hides some of it.
    let mut outfits = Vec::new();
    for top in TOPS {
        for over in OVERS {
            for trousers in TROUSERS {
                for shoes in SHOES {
                    let styles = [top, over, trousers, shoes];
                    let mut record = base.clone();
                    wear(&mut record, styles);
                    outfits.push((styles, record));
                }
            }
        }
    }
    let costs = shared(&outfits, |(_, record)| {
        Avatar::build_for_shape(record)
            .expect("a person builds")
            .budget
            .tris
    });
    let most = (0..costs.len()).max_by_key(|&at| costs[at]);
    let dressed = outfits[most.expect("an outfit")].0;
    println!("the dearest clothes: {dressed:?}");
    let mut worn = bodies();
    for (_, record) in &mut worn {
        record.hair = hair.clone();
        wear(record, dressed);
        record.sanitize();
    }
    let (who, most) = dearest(&worn);
    println!("the dearest person in them: {most} triangles, {who}");
    assert!(most <= TRIANGLES, "{who} costs {most} triangles");
}

/// Dresses `record` in a top, what is over it, trousers and shoes, each at its
/// full length.
fn wear(record: &mut AvatarRecord, styles: [&str; 4]) {
    let outfit = &mut record.outfit;
    for (garment, style) in [
        &mut outfit.top,
        &mut outfit.over,
        &mut outfit.trousers,
        &mut outfit.shoes,
    ]
    .into_iter()
    .zip(styles)
    {
        style.clone_into(&mut garment.style);
        garment.length = 1.0;
    }
}

#[test]
fn every_quadruped_roll_fits_the_webgl2_budget() {
    // The rolls a seed makes and the corners of the plan's own axes: the default
    // beast alone says nothing about either.
    use symbios_avatar::QuadrupedParams;
    let mut bodies: Vec<(String, AvatarRecord)> = (1..=24)
        .map(|seed| {
            let mut record =
                AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
            record.reroll(seed);
            (format!("seed {seed}"), record)
        })
        .collect();
    // Every axis to one end of its envelope at once - sanitize clamps a value
    // past the end onto it - at the shortest and the tallest back the plan
    // takes: what a record can ask for and a timid roll does not draw. Per
    // family, with its own parts, the head's axes and a horn too, and every
    // zone of fur at its end at BOTH ends (#369): fur is a length, and a low
    // body with long fur was the dearest corner the sweep never built - a
    // horse with every axis low at 4.24 m and full fur, 26,540 against the
    // 24,618 the high corners reached.
    use symbios_avatar::{Feet, Fur, Nose, OrnamentKind, Ornaments, Pupil};
    // All six kinds at their dearest, a most-curled line on each and an antler's
    // most tines: what a piece costs depends on nothing else (#402).
    let every_ornament = || {
        let mut worn = Ornaments::default();
        for kind in OrnamentKind::ALL {
            worn.wear(kind, true);
            if let Some(piece) = worn.get_mut(kind) {
                piece.curve = symbios_avatar::plan::CURVE_RANGE.1;
            }
        }
        if let Some(antlers) = &mut worn.antlers {
            antlers.points = symbios_avatar::plan::POINTS_RANGE.1;
        }
        worn
    };
    let (short, tall) = QuadrupedParams::height_envelope();
    for family in symbios_avatar::Family::ALL {
        for (name, end) in [("low", -10.0f32), ("high", 10.0)] {
            for height in [short, tall] {
                let mut record = AvatarRecord::new(
                    "Beast",
                    Archetype::Quadruped(QuadrupedParams {
                        family,
                        feet: Feet::of(family),
                        nose: Nose::of(family),
                        pupil: Pupil::of(family),
                        ornaments: every_ornament(),
                        height,
                        body_length: end,
                        leg_length: end,
                        neck_length: end,
                        head_size: end,
                        tail_length: end,
                        muzzle_length: end,
                        stance: end,
                        neck_carriage: end,
                        tail_carriage: end,
                        chest_depth: end,
                        appeal: end,
                        muzzle_breadth: end,
                        stop: end,
                        eye_set: end,
                        ear_size: end,
                        ear_point: end,
                        ear_carriage: end,
                        whiskers: end,
                        fur: Fur {
                            mane: 10.0,
                            ruff: 10.0,
                            tail: 10.0,
                            feathering: 10.0,
                            tufts: 10.0,
                            ..Fur::default()
                        },
                        ..Default::default()
                    }),
                );
                // And the composites a beast reads to the same end (#178): the
                // girth `build` and `muscle` carried before they retired.
                record.composites.mass = end;
                record.composites.body_fat = end;
                record.composites.age = if end > 0.0 { 80 } else { 18 };
                record.sanitize();
                bodies.push((
                    format!("{} every axis {name} at {height:.2} m", family.name()),
                    record,
                ));
            }
        }
    }
    let mut worst = (String::new(), 0);
    // And each body bald (#369): the fur's ceiling is what that leaves, and
    // re-measured here rather than trusted - a ceiling read off a docstring
    // goes stale the day the body's own cost moves.
    let mut bald = (String::new(), 0);
    for (at, record) in &bodies {
        let avatar =
            Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{at} does not build"));
        if avatar.budget.tris > worst.1 {
            worst = (at.clone(), avatar.budget.tris);
        }
        assert!(
            avatar.budget.meshes <= DRAWS,
            "{at} costs {} draws",
            avatar.budget.meshes
        );
        let mut shorn = record.clone();
        if let Archetype::Quadruped(params) = &mut shorn.archetype {
            params.fur = symbios_avatar::Fur::default();
            // A unicorn's horn: past it, what a body wears comes out of the fur's
            // own ceiling (#402), so this much of a body is what that is left of.
            params.ornaments = Ornaments {
                horn: Some(symbios_avatar::Ornament::UNICORN),
                ..Ornaments::default()
            };
        }
        let shorn =
            Avatar::build_for_shape(&shorn).unwrap_or_else(|| panic!("{at} bald does not build"));
        if shorn.budget.tris > bald.1 {
            bald = (at.clone(), shorn.budget.tris);
        }
    }
    println!("dearest quadruped: {} at {}", worst.1, worst.0);
    println!("dearest bald quadruped: {} at {}", bald.1, bald.0);
    assert!(
        worst.1 <= BEAST_TRIANGLES,
        "{} costs {} triangles",
        worst.0,
        worst.1
    );
    assert!(
        bald.1 + symbios_avatar::hair::fur::MAX_TRIANGLES <= BEAST_TRIANGLES,
        "{} bald costs {} triangles, and fur's ceiling of {} on it is past the target",
        bald.0,
        bald.1,
        symbios_avatar::hair::fur::MAX_TRIANGLES
    );
}

#[test]
fn every_animal_fits_the_webgl2_budget() {
    use symbios_avatar::AnimalParams;
    use symbios_avatar::animal::{HEADS, TAILS_MOST, species};
    let cost = |params: AnimalParams| {
        let record = AvatarRecord::new("Beast", Archetype::Animal(params));
        let avatar = Avatar::build_with(&record, &AvatarConfig::default()).expect("it builds");
        let (tris, draws) = (avatar.budget.tris, avatar.budget.meshes);
        assert!(draws <= DRAWS, "{draws} draws");
        assert!(avatar.rig.joints.len() <= 256, "a joint is a byte");
        tris
    };
    for kind in species::ALL {
        let own = cost(AnimalParams::of(&kind));
        println!("{}: {own} triangles", kind.name);
        let most = if kind.heads > 1 || kind.tails > 1 {
            MANY_HEADED_TRIANGLES
        } else if !kind.born.is_empty() {
            DRESSED_TRIANGLES
        } else {
            ANIMAL_TRIANGLES
        };
        assert!(own <= most, "{} costs {own} triangles", kind.name);
    }
    let mut params = AnimalParams::of(&species::ALL[0]);
    (params.heads, params.tails) = (HEADS, TAILS_MOST);
    let most = cost(params);
    println!("as many heads and tails as there can be: {most} triangles");
    assert!(most <= MANY_HEADED_TRIANGLES, "it costs {most} triangles");
}
