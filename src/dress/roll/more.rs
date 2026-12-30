//! What the second wardrobe adds to a rolled outfit: some of the pieces drawn
//! by the first are left on their hooks for others that are worn the same way.
//!
//! Each choice has a stream of its own. Whoever is not given one of these
//! wears to the thread what they would have worn before there were any, and a
//! wardrobe that grows again can do the same after this.

use super::{Look, drawn};
use crate::dress::params::NONE;
use crate::hair::ScalpStyle;
use crate::plan::Rolls;

/// How often a feast is one of these instead of one of the first wardrobe's.
const NEW_FEAST: f64 = 0.52;

/// How often somebody wears a hat on a day like any other, and how much
/// oftener in the cold.
const HATTED: [f64; 2] = [0.075, 0.26];

/// What a rolled look wears once the second wardrobe is open: a top, what goes
/// over it, trousers and shoes.
pub(super) fn swapped(
    rolls: &Rolls,
    look: Look,
    frame: f32,
    first: [&'static str; 4],
) -> [&'static str; 4] {
    match look {
        Look::Everyday => everyday(rolls, first),
        Look::Feast => feast(rolls, frame, first),
        Look::Wanderer => {
            let [top, over, trousers, shoes] = first;
            let plated = rolls.chance("outfit.more.plate", 0.45);
            let legs = rolls.chance("outfit.more.cuisses", 0.70);
            let old = rolls.chance("outfit.more.breeches", 0.18);
            match over {
                // A whole harness, or the breast alone.
                "breastplate" if plated && legs => [top, "plate", "cuisses", "greaves"],
                "breastplate" if plated => [top, "plate", trousers, shoes],
                _ if old && top != "dress" && shoes != "greaves" => [top, over, "breeches", shoes],
                _ => first,
            }
        }
        Look::Mage => {
            let wide = rolls.chance("outfit.more.caftan", 0.16);
            if wide {
                ["caftan", NONE, "slims", first[3]]
            } else {
                first
            }
        }
        Look::Traveller => first,
    }
}

fn everyday(rolls: &Rolls, [top, over, trousers, shoes]: [&'static str; 4]) -> [&'static str; 4] {
    let chance = |axis: &str, often: f64| rolls.chance(&format!("outfit.more.{axis}"), often);
    let jersey = chance("jersey", 0.12);
    let bomber = chance("bomber", 0.26);
    let rain = chance("rain", 0.42);
    let work = drawn(
        rolls,
        "outfit.more.work",
        &[(NONE, 95.0), ("apron", 2.6), ("labcoat", 2.4)],
    );
    let soft = chance("joggers", 0.15);
    let close = chance("leggings", 0.24);
    let overall = chance("jumpsuit", 0.38);
    let high = chance("hightops", 0.24);
    let flat = chance("flats", 0.40);
    let rubber = chance("rainboots", 0.70);
    let wooden = chance("clogs", 0.40);

    let top = if top == "tee" && jersey && matches!(over, NONE | "hoodie" | "denim" | "puffer") {
        "jersey"
    } else {
        top
    };
    let dressed = matches!(top, "dress" | "sundress");
    let over = match over {
        "denim" | "jacket" if bomber => "bomber",
        "trench" | "parka" if rain => "raincoat",
        // What people work in goes over anything plain.
        NONE if matches!(top, "tee" | "top" | "polo" | "sweater" | "turtleneck")
            && !matches!(trousers, "dungarees" | "longskirt" | "pleated" | "skirt") =>
        {
            work
        }
        over => over,
    };
    let trousers = match trousers {
        "jeans" | "cargo"
            if soft
                && !dressed
                && !matches!(over, "blazer" | "waistcoat" | "trench" | "labcoat") =>
        {
            "joggers"
        }
        "slims" if close && !matches!(over, "blazer" | "waistcoat" | "labcoat") => "leggings",
        "dungarees" if overall && top != "sweater" => "jumpsuit",
        trousers => trousers,
    };
    let shoes = match shoes {
        "boots" | "sneakers" | "sandals" | "loafers" if over == "raincoat" && rubber => "rainboots",
        // Whoever stands all day at work.
        _ if matches!(over, "apron" | "labcoat") && wooden => "clogs",
        "sneakers" if high => "hightops",
        "loafers" | "heels" if flat && over != "blazer" => "flats",
        // Nothing soft goes into a heel.
        "heels" | "loafers" | "cowboy" if trousers == "joggers" => "sneakers",
        shoes => shoes,
    };
    [top, over, trousers, shoes]
}

fn feast(rolls: &Rolls, frame: f32, first: [&'static str; 4]) -> [&'static str; 4] {
    let new = rolls.chance("outfit.more.feast", NEW_FEAST);
    let which = drawn(
        rolls,
        "outfit.more.feast.which",
        &[
            ("hanbok", 9.0 + 7.0 * frame),
            ("cheongsam", 9.0 + 9.0 * frame),
            ("caftan", 11.0),
            ("toga", 9.0),
            ("hakama", 11.0 - 3.0 * frame),
            ("tutu", 6.0 + 6.0 * frame),
            ("harem", 9.0 + 3.0 * frame),
            ("breeches", 11.0 - 5.0 * frame),
        ],
    );
    let one = |axis: &str, table: &[&'static str]| {
        table[rolls.pick(
            &format!("outfit.more.feast.{axis}"),
            &vec![1.0; table.len()],
        )]
    };
    if !new {
        let [top, over, trousers, shoes] = first;
        return match over {
            "kimono" | "gi" => [top, over, trousers, one("wood", &[shoes, "geta"])],
            _ => first,
        };
    }
    match which {
        "hanbok" => ["hanbok", NONE, "slims", "flats"],
        "cheongsam" => [
            "cheongsam",
            NONE,
            "slims",
            one("shoes", &["heels", "flats"]),
        ],
        "caftan" => [
            "caftan",
            NONE,
            "slims",
            one("shoes", &["sandals", "loafers"]),
        ],
        "toga" => ["tunic", "toga", "slims", "sandals"],
        "hakama" => ["top", one("over", &["gi", "gi", NONE]), "hakama", "geta"],
        "tutu" => [one("top", &["top", "tank"]), NONE, "tutu", "flats"],
        "harem" => [
            one("top", &["top", "tank", "blouse"]),
            one("over", &[NONE, NONE, "waistcoat"]),
            "harem",
            one("shoes", &["flats", "sandals"]),
        ],
        _ => [
            one("top", &["pirate", "blouse", "pirate"]),
            one("over", &["tailcoat", "waistcoat", NONE]),
            "breeches",
            one("shoes", &["tallboots", "loafers", "tallboots", "clogs"]),
        ],
    }
}

/// What is on the hands and round the neck of whoever has the first
/// wardrobe's `hands` and `neck`.
pub(super) fn smalls(
    rolls: &Rolls,
    look: Look,
    [top, over, trousers, _]: [&'static str; 4],
    [hands, neck]: [&'static str; 2],
) -> [&'static str; 2] {
    let chance = |axis: &str, often: f64| rolls.chance(&format!("outfit.more.{axis}"), often);
    let cut = chance("fingerless", 0.34);
    let satin = chance("evening", 0.45);
    let steel = chance("gauntlets", 0.85);
    let tied = chance("bandana", 0.045);
    let instead = chance("bandana.scarf", 0.22);
    let starched = chance("ruff", 0.40);
    let flowers = chance("garland", 0.35);
    let hands = match hands {
        _ if over == "plate" && steel => "gauntlets",
        "gloves" | "mittens" if cut && look == Look::Everyday => "fingerless",
        NONE if satin && matches!(top, "gown" | "cheongsam") => "evening",
        hands => hands,
    };
    let neck = match neck {
        "scarf" if instead && over != "parka" => "bandana",
        NONE if look == Look::Everyday
            && tied
            && matches!(top, "tee" | "top" | "tank")
            && matches!(over, NONE | "denim" | "biker" | "shirt" | "apron") =>
        {
            "bandana"
        }
        NONE if starched && trousers == "breeches" && over != "tailcoat" => "ruff",
        NONE if flowers && (top == "sundress" || trousers == "tutu") => "garland",
        neck => neck,
    };
    [hands, neck]
}

/// Whether a hat does a head of hair no harm: what stands high or is put up
/// on the crown is there to be seen.
fn takes_a_hat(hair: &ScalpStyle) -> bool {
    !matches!(
        hair,
        ScalpStyle::Afro { .. }
            | ScalpStyle::Crest { .. }
            | ScalpStyle::Bun { .. }
            | ScalpStyle::TopKnot
            | ScalpStyle::Coily
    )
}

/// What is on the head: mostly nothing. `crowned` is somebody who has
/// something up there already, horns or ears or a crown.
pub(super) fn hat(
    rolls: &Rolls,
    look: Look,
    [top, over, trousers, shoes]: [&'static str; 4],
    hair: &ScalpStyle,
    crowned: bool,
) -> &'static str {
    let cold = matches!(over, "coat" | "overcoat" | "parka" | "puffer" | "raincoat")
        || top == "sweater" && over == NONE;
    let wears = rolls.chance("outfit.hat", HATTED[usize::from(cold)]);
    let dressed = rolls.range("outfit.hat.dressed", 0.0, 1.0);
    let plain = drawn(
        rolls,
        "outfit.hat.everyday",
        &[
            ("cap", 28.0),
            ("beret", 14.0),
            ("bucket", 14.0),
            ("straw", 13.0),
            ("felt", 13.0),
            ("beanie", 10.0),
            ("headscarf", 8.0),
        ],
    );
    let warm = drawn(
        rolls,
        "outfit.hat.warm",
        &[
            ("beanie", 52.0),
            ("furhat", 14.0),
            ("beret", 13.0),
            ("felt", 11.0),
            ("headscarf", 10.0),
        ],
    );
    let below = |often: f32| dressed < often;
    // A helmet goes with armour whatever is under it.
    if matches!(over, "plate" | "breastplate" | "mail") {
        let often = if over == "plate" { 0.70 } else { 0.35 };
        return if below(often) && !crowned {
            "helm"
        } else {
            NONE
        };
    }
    if crowned || !takes_a_hat(hair) {
        return NONE;
    }
    match look {
        Look::Everyday => match over {
            _ if !wears => NONE,
            // Its own hood and a hat's brim would meet.
            "hoodie" | "parka" | "raincoat" => "beanie",
            _ if cold => warm,
            // Straw is for a warm day, and a cap not for a dress.
            _ if matches!(top, "dress" | "sundress") => {
                ["straw", "straw", "beret", "headscarf"][rolls.pick("outfit.hat.summer", &[1.0; 4])]
            }
            _ => plain,
        },
        Look::Mage if top == "caftan" && below(0.55) => "turban",
        Look::Mage if over == "robe" && below(0.42) => "wizard",
        Look::Feast => match (top, over, trousers) {
            (_, "tailcoat", _) if below(0.50) => "tophat",
            ("caftan", ..) | (_, _, "harem") if below(0.45) => "turban",
            (_, "poncho", _) if below(0.45) => ["straw", "felt"][usize::from(dressed < 0.22)],
            (_, _, "hakama") if below(0.40) => {
                ["sedge", "sedge", "kabuto"][rolls.pick("outfit.hat.east", &[1.0; 3])]
            }
            (_, "gi" | "kimono", _) if below(0.22) => "sedge",
            ("pirate", _, _) if shoes == "tallboots" && below(0.55) => "tricorne",
            (_, _, "breeches") if below(0.45) => "tricorne",
            _ => NONE,
        },
        _ => NONE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extras::Extra;
    use crate::{Archetype, AvatarRecord};

    #[test]
    fn a_few_people_wear_a_hat_and_nobody_one_their_hair_would_suffer_under() {
        let people: Vec<AvatarRecord> = (0..1500)
            .map(|seed| AvatarRecord::rolled("Hatted", Archetype::default(), seed))
            .collect();
        let hatted: Vec<&AvatarRecord> = people
            .iter()
            .filter(|person| person.outfit.head.style != NONE)
            .collect();
        let share = hatted.len() as f32 / people.len() as f32;
        assert!((0.05..0.18).contains(&share), "{share} wear a hat");
        for person in hatted {
            let hat = person.outfit.head.style.as_str();
            // Under a helmet nobody asks after the hair.
            assert!(
                hat == "helm" || takes_a_hat(&person.hair.scalp.style),
                "{hat} on {:?}",
                person.hair.scalp.style
            );
            assert!(
                !person.extras.iter().any(Extra::on_the_head),
                "{hat} on a crown that is taken"
            );
        }
    }

    #[test]
    fn everyday_people_mostly_wear_everyday_things() {
        use crate::dress::{OutfitParams, is_everyday};
        let odd = |outfit: &OutfitParams| {
            [&outfit.top, &outfit.over, &outfit.trousers, &outfit.shoes]
                .iter()
                .any(|piece| !is_everyday(&piece.style))
        };
        let count = (0..1000)
            .filter(|&seed| {
                odd(&AvatarRecord::rolled("Everyday", Archetype::default(), seed).outfit)
            })
            .count();
        assert!((60..260).contains(&count), "{count} in a thousand");
    }
}
