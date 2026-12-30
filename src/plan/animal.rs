//! The animal of a species, a beast or a bird: a name, and how this one differs.
//!
//! What an animal looks like is in [`crate::animal`]: a species is a page of
//! measures and its coats. A record names one and says how this animal differs
//! from it, so a species drawn better later is drawn better for everybody.
//!
//! **A name this build does not know is kept as it was written**, and the first
//! species stands in for it: a newer build's animal comes through an older one
//! whole.

use serde::{Deserialize, Serialize};

use super::{
    Anatomy, BodyPlan, Category, CompositePriors, Composites, PlanDecodeError, Rolls,
    sanitize_axis, scaled, take_byte,
};
use crate::Skeleton;
use crate::animal::coat::Coat;
use crate::animal::species::{self, Family, Species};
use crate::animal::{Animal, HEADS, TAILS_MOST, Traits, coats};
use crate::texture::shade::linear;

/// The tag of an animal in a share code.
pub(crate) const ANIMAL_TAG: u8 = 4;

/// The longest name kept, in characters.
const LONGEST: usize = 48;

/// How much of the other species is in a cross, and which it is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Cross {
    /// The other species, of the same family.
    pub with: String,
    /// How far this one goes toward it, nought to one.
    #[serde(with = "scaled")]
    pub share: f32,
}

/// Colours of its own over a coat's, in sRGB; none is the coat's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OwnColours {
    /// What most of the coat is.
    #[serde(with = "scaled::chosen", skip_serializing_if = "Option::is_none")]
    pub ground: Option<[f32; 3]>,
    /// Its shade: a saddle, a mask, a stripe.
    #[serde(with = "scaled::chosen", skip_serializing_if = "Option::is_none")]
    pub dark: Option<[f32; 3]>,
    /// Its light: a belly, a cheek, a bib.
    #[serde(with = "scaled::chosen", skip_serializing_if = "Option::is_none")]
    pub light: Option<[f32; 3]>,
    /// Its second colour: patches, a warm tone.
    #[serde(with = "scaled::chosen", skip_serializing_if = "Option::is_none")]
    pub warm: Option<[f32; 3]>,
    /// The nose, the lips and the rims of the eyes.
    #[serde(with = "scaled::chosen", skip_serializing_if = "Option::is_none")]
    pub leather: Option<[f32; 3]>,
    /// The iris.
    #[serde(with = "scaled::chosen", skip_serializing_if = "Option::is_none")]
    pub iris: Option<[f32; 3]>,
}

impl OwnColours {
    /// Every one: the coat's in the order of its inks, then the iris.
    fn each(&mut self) -> [&mut Option<[f32; 3]>; 6] {
        [
            &mut self.ground,
            &mut self.dark,
            &mut self.light,
            &mut self.warm,
            &mut self.leather,
            &mut self.iris,
        ]
    }

    /// Whether every colour is the coat's.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// One animal of a species.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AnimalParams {
    /// The name of its species: see [`species::ALL`].
    pub species: String,
    /// What it is crossed with, if anything.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cross: Option<Cross>,
    /// How it differs from its species.
    pub traits: Traits,
    /// The name of its coat: see [`coats::ALL`]. Any species can wear any, and
    /// nothing is the species' commonest.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub coat: String,
    /// Its own colours over the coat's.
    #[serde(skip_serializing_if = "OwnColours::is_empty")]
    pub colours: OwnColours,
    /// Where its coat's marks lie: two of one coat with other numbers carry their
    /// patches, spots and stripes elsewhere. Nought is the coat as it is shown.
    #[serde(skip_serializing_if = "unmarked")]
    pub marks: u16,
    /// How many heads it has; nought is as many as its species.
    #[serde(skip_serializing_if = "none")]
    pub heads: u8,
    /// How many tails it has; nought is as many as its species.
    #[serde(skip_serializing_if = "none")]
    pub tails: u8,
}

// serde hands a field by reference, whatever its size.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn none(count: &u8) -> bool {
    *count == 0
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn unmarked(marks: &u16) -> bool {
    *marks == 0
}

impl Default for AnimalParams {
    fn default() -> Self {
        Self::of(&species::GREY_WOLF)
    }
}

impl AnimalParams {
    /// A plain animal of a species.
    #[must_use]
    pub fn of(species: &Species) -> Self {
        Self {
            species: species.name.into(),
            cross: None,
            traits: Traits::default(),
            coat: String::new(),
            colours: OwnColours::default(),
            marks: 0,
            heads: 0,
            tails: 0,
        }
    }

    /// Makes this one of another species: as large, as young and as stout
    /// against it as it was against its own, in that species' commonest coat
    /// and with as many heads and tails as that has. Colours of its own stay,
    /// and a cross goes on only while both are of one family.
    pub fn become_species(&mut self, species: &Species) {
        self.species = species.name.into();
        self.coat.clear();
        self.heads = 0;
        self.tails = 0;
        if self.crossed().is_none() {
            self.cross = None;
        }
    }

    /// Whether this build knows the species.
    #[must_use]
    pub fn is_understood(&self) -> bool {
        species::named(&self.species).is_some()
    }

    /// Its species, or the first one for a name this build does not know.
    #[must_use]
    pub fn kind(&self) -> &'static Species {
        species::named(&self.species).unwrap_or(&species::ALL[0])
    }

    /// The other species of a cross and how far it goes, if it is one this
    /// build can cross.
    #[must_use]
    pub fn crossed(&self) -> Option<(&'static Species, f32)> {
        let cross = self.cross.as_ref()?;
        let (own, other) = (self.kind(), species::named(&cross.with)?);
        (own.family == other.family && own.name != other.name && cross.share > 0.0)
            .then_some((other, cross.share))
    }

    /// Its coat, in its own colours.
    #[must_use]
    pub fn dressed(&self) -> Coat {
        let mut coat = *coats::named(&self.coat).unwrap_or(&self.kind().coats[0]);
        let mut colours = self.colours;
        for (ink, own) in coat.inks.iter_mut().zip(colours.each()) {
            if let Some(own) = own {
                *ink = linear((*own).into()).into();
            }
        }
        coat
    }

    /// The animal this describes, ready to build.
    #[must_use]
    pub fn animal(&self) -> Animal {
        let coat = self.dressed();
        let mut animal = Animal::of(self.kind(), &coat);
        if let Some((other, share)) = self.crossed() {
            animal = animal.crossed(&Animal::of(other, &coat), share);
        }
        animal = animal.bent(&self.traits);
        if let Some(iris) = self.colours.iris {
            animal.iris = [iris, iris.map(|channel| channel * 0.66)];
        } else if let Some(iris) = coat.eyes() {
            animal.iris = iris;
        }
        animal.marks = self.marks;
        if self.heads > 0 {
            animal.heads = self.heads;
        }
        if self.tails > 0 {
            animal.tails = self.tails;
        }
        animal
    }

    /// Reads where its marks lie, which a share code says after the rest.
    ///
    /// # Errors
    ///
    /// [`PlanDecodeError`] when the code ends before both bytes.
    pub(crate) fn take_marks(&mut self, bytes: &mut &[u8]) -> Result<(), PlanDecodeError> {
        self.marks = u16::from_le_bytes([take_byte(bytes)?, take_byte(bytes)?]);
        Ok(())
    }

    /// Draws which species it is and whether it is a cross, out of one family
    /// or out of all of them.
    ///
    /// The family is drawn first and the species inside it, each from a stream
    /// of its own, so a species more in one family leaves the others' seeds
    /// alone. One in hair stays in hair, one that flies by birth
    /// ([`Family::flies`]) stays among the birds, the bats and the gliders, one
    /// with scales keeps them, and an insect or a spider becomes another of
    /// those: they are drawn out of lists of their own, so a family more of the
    /// one kind moves no seed of another.
    pub fn reroll_kind(&mut self, rolls: &Rolls, among: Option<Family>) {
        let family = among.unwrap_or_else(|| {
            let sort = |own: Family| {
                (
                    own.flies(),
                    own.is_scaled(),
                    own.is_dinosaur(),
                    own.is_shelled(),
                )
            };
            let like = sort(self.kind().family);
            let mut all = Family::all();
            all.retain(|&own| sort(own) == like);
            all[rolls.pick("animal.family", &vec![1.0; all.len()])]
        });
        let kin: Vec<&Species> = family.species().collect();
        let often: Vec<f32> = kin.iter().map(|species| species.often).collect();
        let own = rolls.pick("animal.species", &often);
        self.species = kin[own].name.into();
        self.heads = 0;
        self.tails = 0;
        self.cross = (kin.len() > 1 && rolls.chance("animal.cross", 1.0 / 8.0)).then(|| {
            // Any but itself.
            let mut others = often;
            others[own] = 0.0;
            Cross {
                with: kin[rolls.pick("animal.cross.with", &others)].name.into(),
                share: scaled::quantize(rolls.range("animal.cross.share", 0.3, 0.7)),
            }
        });
    }
}

/// The two bytes a name is in a share code: a hash of it, so that a code reads
/// the same whatever species come between. No two known names share one, which
/// `no_two_names_share_a_mark` looks after.
fn mark(name: &str) -> [u8; 2] {
    let mut hash = 0x811c_9dc5u32;
    for byte in name.bytes() {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    ((hash >> 16) as u16 ^ hash as u16).to_le_bytes()
}

fn tidy(name: &mut String) {
    if name.chars().count() > LONGEST {
        *name = name.chars().take(LONGEST).collect();
    }
}

impl BodyPlan for AnimalParams {
    fn sanitize(&mut self) {
        tidy(&mut self.species);
        tidy(&mut self.coat);
        if let Some(cross) = &mut self.cross {
            tidy(&mut cross.with);
            cross.share = sanitize_axis(cross.share, 0.0, (0.0, 1.0));
        }
        self.traits.young = sanitize_axis(self.traits.young, 0.0, (0.0, 1.0));
        for slider in self.traits.sliders() {
            *slider = sanitize_axis(*slider, 0.0, (-1.0, 1.0));
        }
        for channel in self.colours.each().into_iter().flatten().flatten() {
            *channel = sanitize_axis(*channel, 0.0, (0.0, 1.0));
        }
        self.heads = self.heads.min(HEADS);
        self.tails = self.tails.min(TAILS_MOST);
    }

    fn anatomy(&self) -> Anatomy {
        self.animal().anatomy()
    }

    fn composite_priors(&self) -> CompositePriors {
        // Nothing of an animal reads them.
        CompositePriors {
            frame: false,
            ..CompositePriors::PERSON
        }
    }

    fn iris(&self, _shade: f32) -> [f32; 3] {
        self.animal().iris[0]
    }

    fn skeleton(&self, _composites: &Composites) -> Skeleton {
        self.animal().skeleton()
    }

    fn reroll(&mut self, category: Category, rolls: &Rolls, _composites: &Composites) {
        let near = |axis: &str, sigma: f32| rolls.shape(axis, 0.0, sigma, (-1.0, 1.0));
        let traits = &mut self.traits;
        match category {
            Category::Stature => traits.size = near("animal.size", 0.20),
            Category::Build => traits.heft = near("animal.heft", 0.24),
            Category::Proportions => {
                traits.long = near("animal.long", 0.16);
                traits.legs = near("animal.legs", 0.16);
                traits.neck = near("animal.neck", 0.16);
                traits.tail = near("animal.tail", 0.22);
            }
            Category::Head => {
                traits.head = near("animal.head", 0.14);
                traits.muzzle = near("animal.muzzle", 0.18);
                traits.eyes = near("animal.eyes", 0.16);
                traits.ears = near("animal.ears", 0.20);
            }
            Category::Hair => traits.fur = near("animal.fur", 0.24),
            Category::Age => {
                // Most are grown, and one in four is a cub or on the way from it.
                traits.young = if rolls.chance("animal.cub", 0.25) {
                    rolls.range("animal.young", 0.35, 1.0)
                } else {
                    0.0
                };
            }
            Category::Colouring => {
                let own = self.kind().coats;
                let coat = if rolls.chance("animal.stray", 1.0 / 16.0) {
                    let all = coats::fitting(self.kind());
                    all[rolls.pick("animal.coat.any", &vec![1.0; all.len()])]
                } else {
                    // Each half as common as the one before it.
                    let often: Vec<f32> = (0..own.len()).map(|i| 2.0 / (i + 2) as f32).collect();
                    &own[rolls.pick("animal.coat", &often)]
                };
                self.coat = coat.name.into();
                self.colours = OwnColours::default();
                self.marks = rolls.range("animal.marks", 1.0, 65536.0) as u16;
            }
            Category::Frame | Category::Outfit | Category::Extras => {}
        }
        self.sanitize();
    }

    fn encode(&self, out: &mut Vec<u8>) {
        use super::put_unit;

        let mut own = self.clone();
        out.extend(mark(&own.species));
        out.extend(mark(&own.coat));
        out.push(own.heads << 4 | own.tails);
        let colours = own.colours.each();
        let mut there = u8::from(own.cross.is_some()) << 6;
        for (i, colour) in colours.iter().enumerate() {
            there |= u8::from(colour.is_some()) << i;
        }
        out.push(there);
        for channel in colours.into_iter().flatten().flatten() {
            put_unit(out, *channel);
        }
        if let Some(cross) = &own.cross {
            out.extend(mark(&cross.with));
            put_unit(out, cross.share);
        }
        put_unit(out, own.traits.young);
        for slider in own.traits.sliders() {
            // Nought has a byte of its own: an animal like its species stays one.
            out.push(((*slider).clamp(-1.0, 1.0) * 127.0).round() as i8 as u8);
        }
    }

    fn decode(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        use super::take_unit;

        let kind = |bytes: &mut &[u8]| {
            let own = [take_byte(bytes)?, take_byte(bytes)?];
            Ok(species::ALL.iter().find(|kind| mark(kind.name) == own))
        };
        let species = kind(bytes)?.unwrap_or(&species::ALL[0]);
        let mut params = Self::of(species);
        let coat = [take_byte(bytes)?, take_byte(bytes)?];
        if let Some(coat) = coats::ALL.iter().find(|own| mark(own.name) == coat) {
            params.coat = coat.name.into();
        }
        let many = take_byte(bytes)?;
        (params.heads, params.tails) = (many >> 4, many & 15);
        let there = take_byte(bytes)?;
        for (i, colour) in params.colours.each().into_iter().enumerate() {
            if there >> i & 1 == 1 {
                *colour = Some([take_unit(bytes)?, take_unit(bytes)?, take_unit(bytes)?]);
            }
        }
        if there >> 6 & 1 == 1 {
            let with = kind(bytes)?;
            let share = take_unit(bytes)?;
            params.cross = with.map(|with| Cross {
                with: with.name.into(),
                share,
            });
        }
        params.traits.young = take_unit(bytes)?;
        for slider in params.traits.sliders() {
            *slider = f32::from(take_byte(bytes)?.cast_signed()) / 127.0;
        }
        params.sanitize();
        Ok(params)
    }

    // No code older than the animals names one.
    fn decode_pre_families(_: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        Err(PlanDecodeError::UnknownArchetype(ANIMAL_TAG))
    }

    fn decode_pre_distribution(_: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        Err(PlanDecodeError::UnknownArchetype(ANIMAL_TAG))
    }

    fn decode_pre_chest(_: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        Err(PlanDecodeError::UnknownArchetype(ANIMAL_TAG))
    }

    fn decode_legacy(_: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        Err(PlanDecodeError::UnknownArchetype(ANIMAL_TAG))
    }

    fn decode_reserved(_: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        Err(PlanDecodeError::UnknownArchetype(ANIMAL_TAG))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::Limb;
    use crate::{Archetype, Avatar, AvatarRecord, LockSet, Rig};

    fn rolled(seed: i64) -> AvatarRecord {
        AvatarRecord::rolled("Roll", Archetype::Animal(AnimalParams::default()), seed)
    }

    fn animal(record: &AvatarRecord) -> &AnimalParams {
        match &record.archetype {
            Archetype::Animal(params) => params,
            other => panic!("a {} is no animal", other.name()),
        }
    }

    #[test]
    fn no_two_names_share_a_mark() {
        let species = species::ALL.iter().map(|own| own.name);
        let coats = coats::ALL.iter().map(|own| own.name);
        for names in [species.collect::<Vec<_>>(), coats.collect()] {
            for (i, a) in names.iter().enumerate() {
                for b in &names[..i] {
                    assert!(a != b && mark(a) != mark(b), "{a} and {b}");
                }
            }
        }
    }

    #[test]
    fn an_animal_stands_over_the_middle_of_its_trunk() {
        for seed in 0..40 {
            let record = rolled(seed);
            let bones = animal(&record).skeleton(&Composites::default());
            let rig = Rig::from_skeleton(&bones).expect("rigs");
            let top = |limb| {
                let [top, _, _] = rig.limb_chain(limb).expect("a leg");
                rig.joints[top].position.z
            };
            let (hips, shoulders) = (top(Limb::HindLeft), top(Limb::ForeLeft));
            assert!((hips + shoulders).abs() < 1e-5, "{hips} and {shoulders}");
        }
    }

    #[test]
    fn a_rolled_animal_comes_back_from_its_record_and_its_code() {
        for seed in 0..200 {
            let mut record = rolled(seed);
            if let Archetype::Animal(params) = &mut record.archetype
                && seed % 3 == 0
            {
                params.colours.dark = Some([0.2, 0.4, 0.6]);
                params.colours.iris = Some([0.0, 1.0, 0.0]);
                params.heads = 3;
            }
            let text = serde_json::to_string(&record).expect("writes");
            let read: AvatarRecord = serde_json::from_str(&text).expect("reads");
            assert_eq!(read, record);

            let code = record.share_code();
            let back = AvatarRecord::from_share_code("Back", &code).expect("decodes");
            let (own, back) = (animal(&record), animal(&back));
            assert_eq!(own.species, back.species, "{code}");
            assert_eq!(own.coat, back.coat);
            assert_eq!((own.heads, own.tails), (back.heads, back.tails));
            assert_eq!(own.cross.is_some(), back.cross.is_some());
            let (mut own, mut back) = (own.traits, back.traits);
            assert!((own.young - back.young).abs() < 0.005);
            for (a, b) in own.sliders().into_iter().zip(back.sliders()) {
                assert!((*a - *b).abs() < 0.005, "{a} against {b}");
            }
        }
    }

    #[test]
    fn an_animal_like_its_species_stays_one_in_a_code() {
        for species in &species::ALL {
            let archetype = Archetype::Animal(AnimalParams::of(species));
            let code = AvatarRecord::new("Plain", archetype.clone()).share_code();
            let back = AvatarRecord::from_share_code("Back", &code).expect("decodes");
            assert_eq!(back.archetype, archetype);
        }
    }

    #[test]
    fn a_species_of_a_newer_build_comes_through_whole() {
        let json = r#"{"$type":"network.symbios.avatar.defs#animal","species":"moon calf",
            "coat":"moss","traits":{"young":400}}"#;
        let mut archetype: Archetype = serde_json::from_str(json).expect("reads");
        archetype.sanitize();
        assert!(!archetype.is_understood());
        let written = serde_json::to_value(&archetype).expect("writes");
        assert_eq!(written["species"], "moon calf");
        assert_eq!(written["coat"], "moss");
        assert!(Avatar::build_for_shape(&AvatarRecord::new("Later", archetype)).is_some());
    }

    #[test]
    fn an_animal_becomes_another_species() {
        let mut own = AnimalParams {
            cross: Some(Cross {
                with: species::RED_FOX.name.into(),
                share: 0.4,
            }),
            coat: coats::HUSKY.name.into(),
            heads: 2,
            tails: 3,
            ..AnimalParams::of(&species::GREY_WOLF)
        };
        own.traits.legs = -0.5;
        own.colours.ground = Some([0.2, 0.4, 0.6]);
        let was = own.clone();

        own.become_species(&species::CORGI);
        assert_eq!(own.kind().name, species::CORGI.name);
        assert_eq!((own.traits, own.colours), (was.traits, was.colours));
        assert_eq!((own.coat.as_str(), own.heads, own.tails), ("", 0, 0));
        assert_eq!(own.cross, was.cross, "a corgi crosses with a fox");

        own.become_species(&species::RED_FOX);
        assert_eq!(own.cross, None, "a fox does not cross with itself");
    }

    #[test]
    fn a_lock_keeps_what_it_names() {
        let mut record = rolled(3);
        let before = animal(&record).clone();
        record.locks = LockSet::NONE
            .with(Category::Frame)
            .with(Category::Colouring);
        record.reroll(4);
        let after = animal(&record);
        assert_eq!(before.species, after.species);
        assert_eq!(before.cross, after.cross);
        assert_eq!(before.coat, after.coat);
        assert_ne!(before.traits, after.traits);
    }

    #[test]
    fn rolls_reach_every_species_and_mostly_grown_animals() {
        let all: Vec<AnimalParams> = (0..4000)
            .map(|seed| animal(&rolled(seed)).clone())
            .collect();
        for species in species::beasts() {
            let there = all.iter().any(|own| own.species == species.name);
            assert!(there, "no {}", species.name);
        }
        for family in species::beasts().map(|own| own.family) {
            let often = all.iter().filter(|own| own.kind().family == family);
            assert!(often.count() > 40, "{family:?} is rare");
        }
        // Neither one that flies by birth nor a dragon comes out of the draw of one
        // in hair.
        let hairy = |own: &AnimalParams| !own.kind().family.flies() && own.kind().scaled.is_none();
        assert!(all.iter().all(hairy));
        let crosses = all.iter().filter(|own| own.crossed().is_some()).count();
        assert!((200..900).contains(&crosses), "{crosses} crosses");
        let grown = all.iter().filter(|own| own.traits.young == 0.0).count();
        assert!((2500..3500).contains(&grown), "{grown} grown");
    }

    #[test]
    fn a_dragon_rolls_one_with_scales() {
        let mut stray = 0;
        let all: Vec<AnimalParams> = (0..400)
            .map(|seed| {
                let dragon = AnimalParams::of(species::named("dragon").expect("a dragon"));
                animal(&AvatarRecord::rolled(
                    "Roll",
                    Archetype::Animal(dragon),
                    seed,
                ))
                .clone()
            })
            .collect();
        for species in species::scaled().filter(|own| !own.family.is_dinosaur()) {
            assert!(all.iter().any(|own| own.species == species.name));
        }
        for own in &all {
            assert!(own.kind().scaled.is_some(), "a {}", own.species);
            assert!(!own.kind().family.is_dinosaur(), "a {}", own.species);
            let coat = own.dressed().name;
            assert!(coats::fitting(own.kind()).iter().any(|a| a.name == coat));
            stray += usize::from(own.kind().coats.iter().all(|a| a.name != coat));
        }
        assert!((8..60).contains(&stray), "{stray} in another's coat");
        let crosses = all.iter().filter(|own| own.crossed().is_some()).count();
        assert!((20..90).contains(&crosses), "{crosses} crosses");
    }

    #[test]
    fn a_dinosaur_rolls_another() {
        let all: Vec<AnimalParams> = (0..300)
            .map(|seed| {
                let own = AnimalParams::of(species::named("triceratops").expect("a triceratops"));
                let rolled = AvatarRecord::rolled("Roll", Archetype::Animal(own), seed);
                animal(&rolled).clone()
            })
            .collect();
        for species in species::ALL.iter().filter(|own| own.family.is_dinosaur()) {
            assert!(all.iter().any(|own| own.species == species.name));
        }
        for own in &all {
            assert!(own.kind().family.is_dinosaur(), "a {}", own.species);
            let coat = own.dressed().name;
            assert!(coats::fitting(own.kind()).iter().any(|a| a.name == coat));
        }
    }

    #[test]
    fn an_insect_or_a_spider_rolls_another() {
        let all: Vec<AnimalParams> = (0..400)
            .map(|seed| {
                let own = AnimalParams::of(species::named("tarantula").expect("a tarantula"));
                let rolled = AvatarRecord::rolled("Roll", Archetype::Animal(own), seed);
                assert!(rolled.extras.is_empty(), "{seed}: {:?}", rolled.extras);
                animal(&rolled).clone()
            })
            .collect();
        for species in species::bugs() {
            assert!(all.iter().any(|own| own.species == species.name));
        }
        for own in &all {
            assert!(own.kind().family.is_shelled(), "a {}", own.species);
            let coat = own.dressed().name;
            assert!(coats::fitting(own.kind()).iter().any(|a| a.name == coat));
        }
        let crosses = all.iter().filter(|own| own.crossed().is_some()).count();
        assert!((20..90).contains(&crosses), "{crosses} crosses");
    }

    #[test]
    fn one_that_flies_rolls_another_in_a_coat_that_fits_it() {
        let mut stray = 0;
        let all: Vec<AnimalParams> = (0..400)
            .map(|seed| {
                let bird = AnimalParams::of(species::named("raven").expect("a raven"));
                let rolled = AvatarRecord::rolled("Roll", Archetype::Animal(bird), seed);
                assert!(rolled.extras.is_empty(), "{seed}: {:?}", rolled.extras);
                animal(&rolled).clone()
            })
            .collect();
        for species in species::birds().chain(species::webbed()) {
            assert!(all.iter().any(|own| own.species == species.name));
        }
        for own in &all {
            assert!(own.kind().family.flies(), "a {}", own.species);
            let coat = own.dressed().name;
            assert!(coats::fitting(own.kind()).iter().any(|a| a.name == coat));
            stray += usize::from(own.kind().coats.iter().all(|a| a.name != coat));
        }
        assert!((8..60).contains(&stray), "{stray} in another's coat");
        let crosses = all.iter().filter(|own| own.crossed().is_some()).count();
        assert!((20..90).contains(&crosses), "{crosses} crosses");
    }

    #[test]
    fn every_corner_of_the_sliders_builds_a_whole_animal() {
        // A bird's sliders are asked in its own tests.
        let beasts: Vec<_> = species::beasts().collect();
        for seed in 0..48u32 {
            let mut params = AnimalParams::of(beasts[seed as usize % beasts.len()]);
            params.traits.young = (seed % 3) as f32 * 0.5;
            // Each slider at one end or the other, every pair in all four ways.
            for (i, slider) in params.traits.sliders().into_iter().enumerate() {
                let end = seed.wrapping_mul(0x9e37_79b9).rotate_left(i as u32 * 3 + 5) & 1;
                *slider = if end == 0 { -1.0 } else { 1.0 };
            }
            let what = format!("{} {:?}", params.species, params.traits);
            let tall = params.animal().tall;
            let record = AvatarRecord::new("Corner", Archetype::Animal(params));
            let avatar = Avatar::build_for_shape(&record).unwrap_or_else(|| panic!("{what}"));
            let mesh = &avatar.meshes[0].mesh;
            assert!(mesh.positions.iter().all(|at| at.is_finite()), "{what}");
            let low = mesh
                .positions
                .iter()
                .map(|at| at.y)
                .fold(f32::MAX, f32::min)
                / tall;
            assert!(
                (-0.022..0.018).contains(&low),
                "{what}: the lowest point is at {low} of its height"
            );
        }
    }
}
