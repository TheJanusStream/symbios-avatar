//! What one avatar is allowed to cost.
//!
//! The first consuming application is wasm32 on WebGL2, where each skinned mesh
//! is a draw call of its own. That makes the budget a property of the engine:
//! a body that costs too much cannot be made cheaper by whoever renders it.
//!
//! Every sweep prints its dearest body, so the figure a change is argued from
//! is never a stale one: `cargo test --release --test integration budget:: --
//! --nocapture`.

use symbios_avatar::dress::{HANDS, HEADS, NECKS, NONE, OVERS, SHOES, TOPS, TROUSERS};
use symbios_avatar::hair::{
    BrowStyle, ChinStyle, Cut, FlankStyle, HairRecord, MoustacheStyle, ScalpStyle, Tress,
};
use symbios_avatar::{Archetype, Avatar, AvatarConfig, AvatarRecord, MeshKind};

/// Triangles a person may draw, whatever they are made of and wear.
const TRIANGLES: usize = 25_450;

/// Triangles an animal of the families may draw, and one with several heads or
/// tails: its skin, its eyes and its mouth. Its standing hair comes on top, as
/// much of it as whoever draws it asks for.
const ANIMAL_TRIANGLES: usize = 17_000;
/// One born with a mane, horns or wings, a bird with all its feathers, and
/// one with scales with its teeth, claws and spines.
const DRESSED_TRIANGLES: usize = 27_000;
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

/// Every point of every mesh says which way it faces. Whoever draws a mesh that does
/// not works it out alone, and may leave a triangle of a few millimetres without:
/// an insect's eyes were drawn as grey discs for it.
fn faces_out(who: &str, avatar: &Avatar) {
    for part in avatar.drawn(0.0) {
        let (points, normals) = (part.mesh.positions.len(), &part.mesh.normals);
        assert_eq!(points, normals.len(), "{who}: {:?}", part.kind);
        let unsaid = normals
            .iter()
            .filter(|normal| !(0.9..1.1).contains(&normal.length()))
            .count();
        assert!(
            unsaid == 0,
            "{who}: {unsaid} of {points} points of {:?} face nowhere",
            part.kind
        );
    }
}

/// Builds every record and returns the dearest one's triangles, having held
/// each to its draws.
fn dearest(bodies: &[(String, AvatarRecord)]) -> (String, usize) {
    let costs = shared(bodies, |(who, record)| {
        let avatar =
            Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{who} does not build"));
        faces_out(who, &avatar);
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
    let costed = |styles: &[Styles]| {
        shared(styles, |styles| {
            let mut record = base.clone();
            wear(&mut record, *styles);
            Avatar::build_for_shape(&record)
                .expect("a person builds")
                .budget
                .tris
        })
    };
    // Every outfit whole: a piece worn over another hides some of it. Trousers
    // are over the one shoe and in the other, which is as much as the two have
    // to do with each other, so the rest of the shoes are tried on the dearest
    // outfits and not on every one: all of them on all would be a hundred and
    // forty thousand people.
    let mut outfits: Vec<Styles> = Vec::new();
    for top in TOPS {
        for over in OVERS {
            for trousers in TROUSERS {
                outfits.push([top, over, trousers, "sandals", NONE, NONE, NONE]);
            }
        }
    }
    let shod: Vec<Styles> = most_dear(&outfits, &costed(&outfits), 250)
        .into_iter()
        .flat_map(|[top, over, trousers, ..]| {
            SHOES.map(|shoes| [top, over, trousers, shoes, NONE, NONE, NONE])
        })
        .collect();
    // What is worn on the hands and round the neck hides hardly any of the
    // rest either.
    let whole: Vec<Styles> = most_dear(&shod, &costed(&shod), 40)
        .into_iter()
        .flat_map(|[top, over, trousers, shoes, ..]| {
            HANDS.into_iter().flat_map(move |hands| {
                NECKS.map(|neck| [top, over, trousers, shoes, hands, neck, NONE])
            })
        })
        .collect();
    let bare = most_dear(&whole, &costed(&whole), 1)[0];
    // A hat hides some of the hair, and of one head of hair more than of
    // another: each is tried on every one, and on the dearest of all.
    let hats: Vec<(&str, HairRecord)> = HEADS
        .iter()
        .flat_map(|hat| {
            let every = scalp_catalogue().into_iter().map(|(_, style)| {
                let mut hair = hair.clone();
                hair.scalp.style = style;
                (*hat, hair)
            });
            every.chain([(*hat, hair.clone())]).collect::<Vec<_>>()
        })
        .collect();
    let costs = shared(&hats, |(hat, hair)| {
        let mut record = base.clone();
        record.hair = hair.clone();
        let [top, over, trousers, shoes, hands, neck, _] = bare;
        wear(&mut record, [top, over, trousers, shoes, hands, neck, hat]);
        Avatar::build_for_shape(&record)
            .expect("a person builds")
            .budget
            .tris
    });
    let most = (0..costs.len()).max_by_key(|&at| costs[at]);
    let (hat, hair) = &hats[most.expect("a hat")];
    let [top, over, trousers, shoes, hands, neck, _] = bare;
    let dressed = [top, over, trousers, shoes, hands, neck, hat];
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

/// A top, what is over it, trousers, shoes, and what is on the hands, round the
/// neck and on the head.
type Styles = [&'static str; 7];

/// The `count` dearest of `all`, the dearest first.
fn most_dear(all: &[Styles], costs: &[usize], count: usize) -> Vec<Styles> {
    let mut order: Vec<usize> = (0..costs.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(costs[at]));
    order.into_iter().take(count).map(|at| all[at]).collect()
}

/// Dresses `record` in a top, what is over it, trousers, shoes, and what is on
/// the hands, round the neck and on the head, each at its full length.
fn wear(record: &mut AvatarRecord, styles: [&str; 7]) {
    let outfit = &mut record.outfit;
    for (garment, style) in [
        &mut outfit.top,
        &mut outfit.over,
        &mut outfit.trousers,
        &mut outfit.shoes,
        &mut outfit.hands,
        &mut outfit.neck,
        &mut outfit.head,
    ]
    .into_iter()
    .zip(styles)
    {
        style.clone_into(&mut garment.style);
        garment.length = 1.0;
    }
}

#[test]
fn every_animal_fits_the_webgl2_budget() {
    use symbios_avatar::AnimalParams;
    use symbios_avatar::animal::{HEADS, TAILS_MOST, species};
    let cost = |params: AnimalParams| {
        let who = params.species.clone();
        let record = AvatarRecord::new("Beast", Archetype::Animal(params));
        let avatar = Avatar::build_with(&record, &AvatarConfig::default()).expect("it builds");
        faces_out(&who, &avatar);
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
        } else if !kind.born.is_empty() || kind.family.flies() || kind.scaled.is_some() {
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

/// Whoever draws a body holds its joints in one uniform of 256, and keeps the
/// number of a joint in a byte. A griffin has wings to pay for as well, so it
/// grows fewer tails than a fox does.
#[test]
fn no_animal_has_more_joints_than_can_be_drawn() {
    use symbios_avatar::AnimalParams;
    use symbios_avatar::animal::{HEADS, JOINTS_MOST, TAILS_MOST, species};
    use symbios_avatar::extras::Extra;
    let mut most = (0, "");
    let mut points_most = 0;
    let mut seen = Vec::new();
    for kind in species::ALL {
        // One of each family, and whatever is born with more than it has.
        let new = !seen.contains(&kind.family);
        if !new && kind.born.is_empty() {
            continue;
        }
        seen.push(kind.family);
        let mut params = AnimalParams::of(&kind);
        (params.heads, params.tails) = (HEADS, TAILS_MOST);
        let mut record = AvatarRecord::new("Beast", Archetype::Animal(params));
        for (piece, style) in [("wings", "hawk"), ("trunk", ""), ("halo", "")] {
            if kind.born.iter().all(|born| born.kind != piece) {
                record.extras.push(Extra::new(piece, style));
            }
        }
        let avatar = Avatar::build_with(&record, &AvatarConfig::default()).expect("it builds");
        let joints = avatar.rig.joints.len();
        println!("{}: {joints} joints", kind.name);
        assert!(joints <= JOINTS_MOST, "{} has {joints} joints", kind.name);
        // The further heads are sewn on by the numbers of the skin's points, two
        // bytes each and the last of them for none.
        let points = avatar.parts.body.positions.len();
        assert!(points < 65_535, "{} has {points} points", kind.name);
        points_most = points_most.max(points);
        if joints > most.0 {
            most = (joints, kind.name);
        }
    }
    println!("most joints: {} of a {}", most.0, most.1);
    println!("most points: {points_most}");
}
