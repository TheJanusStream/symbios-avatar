//! An animal, built: its bones, its skin with everything on it, its eyes and
//! its painted coat, as every body of this crate is handed over.

use glam::{Vec2, Vec3};

use super::Fitted;
use super::bird::{self, Bird};
use super::bones::{self, skeleton};
use super::bug::{self, Bug};
use super::coat::{Chart, Coat, Hair, Spot};
use super::face::{Face, gaze};
use super::hide::{Corner, Hide, JAW, LIDS, NEUTRAL};
use super::mane;
use super::more;
use super::mouth::mouth;
use super::page::{Page, TAIL};
use super::parts::{self, EarSeat, Foot, Nose, OF_HEAD, Part, Piece};
use super::pelt::{self, Pelt};
use super::scaled::{self, Scaly};
use super::sculpt::{HeadFrame, mouth_at};
use super::skin::Skin;
use super::species::{Born, Family, Species};
use super::trunk::{self, Asked, Shape, TRUNK};
use super::{beak, pinions, quills, tusks, webs, whiskers};
use crate::anim::{Flier, Manner, way_of};
use crate::avatar::{Avatar, AvatarConfig, AvatarMesh, Budget, MeshKind, Parts};
use crate::det::Rot;
use crate::extras::{Extra, Kind};
use crate::face::eye::{EyeParams, Eyes, Iris};
use crate::human::extras::Piece as Worn;
use crate::human::extras::beast::{self, Beast};
use crate::mesh::PolyMesh;
use crate::plan::{Anatomy, Legs, Pupil, WingedFamily};
use crate::rig::skin::{Influence, SkinWeights};
use crate::rig::{Moving, Outline, Rig, Role, Surface};
use crate::skeleton::Skeleton;
use crate::uv::UvUnwrap;

/// The joints of both ears after the jaw's and the tongue's: root and tip of
/// the left one, then of the right.
const EARS: [[usize; 2]; 2] = [[JAW + 2, JAW + 3], [JAW + 4, JAW + 5]];

/// The first joint after those: a trunk's, if there is one.
const AFTER_EARS: usize = JAW + 6;

/// How far the lids of the hide swing shut, upper and lower, in radians.
pub const SWING: [f32; 2] = [0.92, 0.46];

/// The neutral animal with the feet of a kind, behind and before: what every
/// coat is painted on.
pub(super) fn neutral(feet: [Foot; 2], trunk: bool) -> Skin {
    let pieces = parts::feet(&NEUTRAL, feet)
        .chain(parts::ears(&NEUTRAL, EARS))
        .chain(behind_and_before(
            &NEUTRAL,
            0.0,
            trunk.then(|| Shape::of(&NEUTRAL, Asked::NEUTRAL)).as_ref(),
        ));
    Skin::of(&Hide::get().points, pieces)
}

/// The tail, `paddle` a beaver's, and the trunk, which has a share of the tail's
/// part of the sheet.
fn behind_and_before(page: &Page, paddle: f32, trunk: Option<&Shape>) -> Vec<Piece> {
    let Some(shape) = trunk else {
        return vec![parts::tail(page, parts::TAIL_BOX, paddle)];
    };
    let joints: Vec<usize> = (0..=trunk::LINKS).map(|link| AFTER_EARS + link).collect();
    vec![
        parts::tail(page, trunk::TAIL_BESIDE, paddle),
        trunk::piece(shape, &joints),
    ]
}

/// One animal, every choice about it made.
#[derive(Clone, Copy, Debug)]
pub struct Animal {
    /// What kind of animal it is, which it moves as.
    pub family: Family,
    /// Its measures.
    pub page: Page,
    /// Its height at the withers, in metres.
    pub tall: f32,
    /// What it stands on.
    pub foot: Foot,
    /// What its fore legs stand on, if that is something else.
    pub fore: Option<Foot>,
    /// What its nose is.
    pub nose: Nose,
    /// Its iris at the pupil and at its edge, in sRGB.
    pub iris: [[f32; 3]; 2],
    /// Its pupil.
    pub pupil: Pupil,
    /// How long its hair is.
    pub hair: Hair,
    /// What it wears.
    pub coat: Coat,
    /// Where its coat's marks lie: two of one coat with other numbers carry their
    /// patches, spots and stripes elsewhere. Nought is the coat as it is shown.
    pub marks: u16,
    /// How many heads it has, up to [`super::HEADS`].
    pub heads: u8,
    /// How many tails it has, up to [`super::TAILS_MOST`].
    pub tails: u8,
    /// The horns, the wings or whatever else its kind is born with.
    pub born: &'static [Born],
    /// How young it is, nought to one: what it is born with grows with it.
    pub young: f32,
    /// What it is if it is a bird: its page then says nothing.
    pub bird: Option<Bird>,
    /// What it is besides if it has scales, and a skin of its own.
    pub scaled: Option<Scaly>,
    /// What it is if it has its bones outside: its page then says nothing.
    pub bug: Option<Bug>,
}

impl Animal {
    /// What its hind legs stand on, and what its fore ones do.
    #[must_use]
    pub fn feet(&self) -> [Foot; 2] {
        [self.foot, self.fore.unwrap_or(self.foot)]
    }

    /// Builds it.
    #[must_use]
    pub fn build(&self, config: &AvatarConfig) -> Option<Avatar> {
        self.build_with(&[], config)
    }

    /// Builds it with horns, wings and whatever else of [`crate::extras`] fits
    /// an animal. A piece of a kind it is born with stands in for its own.
    #[must_use]
    pub fn build_with(&self, extras: &[Extra], config: &AvatarConfig) -> Option<Avatar> {
        if let Some(own) = &self.bird {
            return bird::stand(self, own, config);
        }
        if let Some(own) = &self.bug {
            return bug::stand(self, own, config);
        }
        let worn = self.wears(extras);
        let mut avatar = match &self.scaled {
            Some(scaly) => scaled::stand(&self.stood(), scaly, &worn, config),
            None => stand(&self.stood(), &worn, config),
        }?;
        crate::anim::winged::borne::fledge(&mut avatar);
        Some(avatar)
    }

    /// What it is born with and what it was given.
    fn wears(&self, extras: &[Extra]) -> Vec<Extra> {
        self.born
            .iter()
            .filter(|own| extras.iter().all(|extra| extra.kind != own.kind))
            .filter_map(|own| own.grown(self.young))
            .chain(extras.iter().cloned())
            .collect()
    }

    /// How it flies with `extras` on it, if it does: [`crate::Rig::flier`] before
    /// anything is built.
    #[must_use]
    pub fn flier(&self, extras: &[Extra]) -> Option<Flier> {
        if let Some(bug) = &self.bug {
            return bug.beats().map(|_| Flier::Insect);
        }
        if self.bird.is_some() {
            return Some(Flier::Bird);
        }
        let beats = self.wears(extras).iter().any(pinions::beats);
        // A glider that was given wings besides beats those.
        if let Some(family) = self.family.webbed()
            && !(beats && family == WingedFamily::Glider)
        {
            return Some(Flier::of(family));
        }
        let own = self.scaled.and_then(|own| own.dino);
        if beats || own.is_some_and(|own| own.wing.is_some()) {
            return Some(Flier::Beast);
        }
        self.winds().then_some(Flier::Winding)
    }

    /// Whether it goes as a snake does, and swims through the air without wings: a
    /// dragon with a back three times as long as it is high.
    pub(super) fn winds(&self) -> bool {
        let trunk = &self.page.trunk;
        let long = trunk[trunk.len() - 1][0] - trunk[0][0];
        self.scaled.is_some() && self.family == Family::Dragons && long > 3.0
    }

    /// Whether it walks on its hind legs and carries its arms, as a tyrannosaurus.
    pub(super) fn on_two(&self) -> bool {
        let dino = self.scaled.and_then(|own| own.dino);
        dino.is_some_and(|own| own.hands.is_some() || own.wing.is_some())
    }

    /// The animal with its origin on the ground under the middle of its trunk,
    /// half way from its hips to its shoulders, where a page has it under the
    /// withers: what a body turns about, and what carries it, lies there. The
    /// last thing done to a page, whose sliders count from the withers.
    #[must_use]
    pub fn stood(mut self) -> Self {
        let [_, hips, _] = self.page.hind[0];
        let [_, shoulders, _] = self.page.fore[1];
        // One on its hind legs turns about them.
        let [_, feet, _] = self.page.hind[3];
        let other = if self.on_two() { feet } else { shoulders };
        self.page.shift(-(hips + other) * 0.5);
        self
    }

    /// What its parts are.
    #[must_use]
    pub fn anatomy(&self) -> Anatomy {
        match (self.bird, self.bug) {
            (Some(_), _) => bird::ANATOMY,
            (_, Some(_)) => bug::ANATOMY,
            _ => Anatomy {
                couches: self.foot.couches(),
                legs: Some(if self.on_two() { Legs::HIND } else { Legs::ALL }),
                ..bones::anatomy(self.foot.hoofed())
            },
        }
    }

    /// The bones it is built on.
    #[must_use]
    pub fn skeleton(&self) -> Skeleton {
        match (&self.bird, &self.bug) {
            (Some(own), _) => bird::skeleton(self, own),
            (_, Some(own)) => bug::skeleton(self, own),
            _ => {
                let stood = self.stood();
                let mut bones = skeleton(&stood.page, stood.tall, stood.foot.hoofed());
                bones.anatomy = self.anatomy();
                bones
            }
        }
    }

    /// An animal of a species, in one of its coats or in another's.
    #[must_use]
    pub fn of(species: &Species, coat: &Coat) -> Self {
        Self {
            family: species.family,
            page: *species.page,
            tall: species.tall,
            foot: species.foot,
            fore: species.fore,
            nose: species.nose,
            iris: coat.eyes().unwrap_or(species.iris),
            pupil: species.pupil,
            hair: species.hair,
            coat: *coat,
            heads: species.heads,
            marks: 0,
            tails: species.tails,
            born: species.born,
            young: 0.0,
            bird: species.bird.copied(),
            scaled: species.scaled.copied(),
            bug: species.bug.copied(),
        }
    }
}

/// Builds an animal of a species in a coat.
#[must_use]
pub fn build(species: &Species, coat: &Coat, config: &AvatarConfig) -> Option<Avatar> {
    Animal::of(species, coat).build(config)
}

/// Whose way of going an animal has: its family's, but a broad one near the
/// ground, a badger among the martens or a beaver among the rodents, bustles;
/// and where there is no room under the belly the back stays straighter.
pub(super) fn manner(animal: &Animal) -> Manner {
    let broad = || animal.page.trunk.iter().any(|row| row[3] > 0.34);
    let belly = animal.page.trunk.iter().map(|row| row[2]);
    let belly = belly.fold(f32::MAX, f32::min);
    match animal.family {
        Family::Martens | Family::Rodents if broad() && belly < 0.135 => Manner::Trundle,
        Family::Martens | Family::Rodents if broad() => Manner::Badger,
        Family::Martens | Family::Rodents if belly < 0.24 => Manner::Scamper,
        Family::Dogs => Manner::Dog,
        Family::Cats => Manner::Cat,
        Family::Bears => Manner::Bear,
        Family::Horses => Manner::Horse,
        Family::Deer => Manner::Deer,
        Family::Cattle => Manner::Cattle,
        Family::Pigs => Manner::Pig,
        // A bird goes on two legs and a bat on its wrists: nothing here moves them.
        Family::Raptors
        | Family::Owls
        | Family::Waterfowl
        | Family::Waders
        | Family::Crows
        | Family::Songbirds
        | Family::Parrots
        | Family::Fowl
        | Family::Penguins
        | Family::Bats
        | Family::Gliders
        // And what has its bones outside crawls.
        | Family::Beetles
        | Family::Bees
        | Family::Mantises
        | Family::Grasshoppers
        | Family::Butterflies
        | Family::Dragonflies
        | Family::Spiders
        | Family::Scorpions => Manner::Dog,
        Family::Lizards | Family::Salamanders => Manner::Lizard,
        Family::Crocodiles => Manner::Crocodile,
        Family::Tortoises => Manner::Tortoise,
        Family::Dragons => Manner::Dragon,
        Family::Hares => Manner::Hare,
        Family::Rodents => Manner::Squirrel,
        Family::Martens => Manner::Weasel,
        Family::Raccoons => Manner::Bear,
        Family::Hedgehogs => Manner::Trundle,
        Family::Elephants => Manner::Elephant,
        Family::Rhinoceroses => Manner::Rhino,
        Family::Hippopotamuses => Manner::Hippo,
        Family::Camels => Manner::Camel,
        Family::Giraffes => Manner::Giraffe,
        Family::Horned => Manner::Rhino,
        Family::Armoured => Manner::Hippo,
        Family::LongNecks => Manner::Elephant,
        Family::Hunters | Family::Duckbills if animal.tall > 1.2 => Manner::Strider,
        Family::Hunters | Family::Duckbills => Manner::Runner,
        Family::FlyingReptiles => Manner::Dragon,
    }
}

/// How high over its sole the leg's own skin ends in a round foot, in half
/// widths of the foot.
const IN_A_FOOT: f32 = 0.1;

fn stand(animal: &Animal, extras: &[Extra], config: &AvatarConfig) -> Option<Avatar> {
    let Animal {
        page, tall, foot, ..
    } = animal;
    let (tall, hoofed) = (*tall, foot.hoofed());
    let mut rig = Rig::from_skeleton(&skeleton(page, tall, hoofed)).ok()?;
    rig.anatomy.couches = foot.couches();
    let head = HeadFrame::of(page);
    let mut eyes = eyes(animal, &rig, &head, None);
    eyes.rig(&mut rig);
    debug_assert_eq!(eyes.left.upper_joint, Some(LIDS));
    hang(&mut rig, page, &head, tall)?;

    let trunk = asked(extras, &TRUNK).map(|piece| Shape::of(page, Asked::of(&piece)));
    if let Some(shape) = &trunk {
        let joints = trunk::hang(&mut rig, shape, OF_HEAD, tall)?;
        debug_assert_eq!(joints[0], AFTER_EARS);
    }
    fan(&mut rig, page);

    let fitted = Fitted::of(page, hoofed);
    let feet = animal.feet();
    let end = asked(extras, &tusks::TAIL_END);
    let pieces = parts::feet(page, feet)
        .chain(parts::ears(page, EARS))
        .chain(behind_and_before(
            page,
            tusks::paddle(end.as_ref()),
            trunk.as_ref(),
        ));
    let mut skin = Skin::of(&fitted.points, pieces);
    let face = Face::of(page);
    open(&mut skin, page, &face);
    super::still::round_the_eyes(&mut skin, &face);
    super::still::the_flanks(&mut skin, page, animal.family);
    let model = neutral(feet, trunk.is_some());
    let chart = Chart::new(&animal.hair, animal.nose, 0);
    let spot = |point: usize| {
        let (part, on) = model.at[point];
        Spot {
            part,
            on,
            at: model.points[point],
            out: model.normals[point],
        }
    };
    let long: Vec<f32> = (0..model.points.len())
        .map(|point| {
            let long = chart.length(&animal.hair, &chart.see(spot(point)));
            // No hair grows into the ground the animal stands on.
            let (above, down) = (skin.points[point].y, -skin.normals[point].y);
            if down > 0.0 {
                long.min(above.max(0.0) / down)
            } else {
                long
            }
        })
        .collect();
    // A round foot is short and stands under a leg as thick as itself, whose own
    // end came out 18 mm under a rhinoceros's sole.
    let floor = if feet.contains(&Foot::Round) {
        IN_A_FOOT * page.foot * tall
    } else {
        f32::NEG_INFINITY
    };
    for (((at, out), long), (part, _)) in skin
        .points
        .iter_mut()
        .zip(&skin.normals)
        .zip(&long)
        .zip(&skin.at)
    {
        // What is drawn is the fur's body, not the skin under it.
        *at = (*at + *out * *long * UNDER) * tall;
        if *part == Part::Hide {
            at.y = at.y.max(floor);
        }
    }
    skin.shade();
    let lies: Vec<Vec3> = (0..model.points.len())
        .map(|point| chart.lie(&spot(point)))
        .collect();
    let lies = pelt::carried(&model, &skin, &lies);
    let of = |corner: &Corner| usize::from(corner.point);
    let finer = pelt::finer(&long, tall);
    let pelt = Pelt {
        long: skin
            .corners
            .iter()
            .map(|own| long[of(own)] * (1.0 - UNDER) * tall)
            .collect(),
        lie: skin.corners.iter().map(|own| lies[of(own)]).collect(),
        strand: skin
            .corners
            .iter()
            .map(|own| strand(page, model.at[of(own)], own.uv) * tall * finer)
            .collect(),
        net: Vec::new(),
    };

    webs::free(animal, &mut skin, &rig);
    let body = skin.shape();
    let weights = SkinWeights {
        vertices: skin.holds.clone(),
    };
    rig.outline = Some(Outline::measure(&body, &weights));
    // One with skin between its limbs goes as `anim::winged` has it go.
    if animal.family.webbed().is_none() {
        rig.way = Some(way_of(&mut rig, manner(animal), &body, &weights));
    }
    let surface = Surface::measure(&body, &rig);
    let zones = weights.zone_map(&body, &rig);
    let painted = super::paint::paint(animal, &model, config.atlas.max(1));
    let beast = Beast {
        points: &skin.points,
        normals: &skin.normals,
        tall,
        head: page.head[3] * tall,
        tone: crate::texture::shade::srgb(animal.coat.inks[0].into()),
        nets: None,
    };
    let wings = pinions::asked(extras);
    let others: Vec<Extra> = extras
        .iter()
        .filter(|extra| wings.is_none() || extra.kind != "wings")
        .cloned()
        .collect();
    let mut worn = beast::grow(&others, &beast, &mut rig);
    if let Some(piece) = &wings {
        rig.folds = pinions::grow(piece, &body, &zones, &mut rig, &mut worn)?;
    }
    webs::grow(animal, &body, &weights, &mut rig, &mut worn)?;
    if let Some(piece) = asked(extras, &beak::BEAK) {
        beak::grow(&piece, page, tall, &mut worn);
    }
    if let Some(piece) = asked(extras, &tusks::TUSKS) {
        tusks::grow(&piece, page, tall, &mut worn);
    }
    if let Some(piece) = asked(extras, &tusks::NOSE_HORN) {
        tusks::on_the_nose(&piece, page, tall, &mut worn);
    }
    if let Some(piece) = end {
        tusks::on_the_tail(&piece, page, tall, &mut worn);
    }
    if let Some(piece) = asked(extras, &quills::QUILLS) {
        let ink = |ink: usize| Vec3::from(animal.coat.inks[ink]);
        quills::grow(&piece, &skin, tall, [ink(1), ink(2)], &mut worn);
    }
    rig.moving.extend_from_slice(&worn.moving);
    let (more, finish) = worn.drawn();
    let mut meshes = vec![AvatarMesh {
        kind: MeshKind::Skin,
        mesh: skin.drawn(),
    }];
    meshes.extend(more);
    meshes.extend(hair(extras, &beast, animal, &mut rig));
    let mut beside = mouth(page, *foot, tall);
    if let Some(piece) = asked(extras, &whiskers::WHISKERS) {
        beside.append(&whiskers::grow(&piece, page, hoofed, tall));
    }
    let mut avatar = Avatar {
        rig,
        meshes,
        skin: painted,
        cloth: None,
        finish,
        budget: Budget::default(),
        far_hair: None,
        far_body: None,
        pelt: Some(pelt),
        parts: Parts {
            body,
            weights,
            zones,
            unwrap: UvUnwrap::default(),
            surface,
            eyes: Some(eyes),
            beside: Some(beside),
        },
    };
    if animal.heads > 1 || animal.tails > 1 {
        several(&mut avatar, &mut skin, animal);
    }
    if let Some(pelt) = &mut avatar.pelt {
        pelt.net = skin.coarse;
    }
    avatar.budget = avatar.measure();
    Some(avatar)
}

/// What of `extras` is of a kind an animal has one of at most: the last.
pub(super) fn asked<'a>(extras: &'a [Extra], kind: &Kind) -> Option<Worn<'a>> {
    let last = extras.iter().rev().find(|extra| extra.kind == kind.name);
    last.and_then(|extra| Worn::of(extra, kind))
}

/// Its mane and the hair of its tail, if it has any.
pub(super) fn hair(
    extras: &[Extra],
    beast: &Beast,
    animal: &Animal,
    rig: &mut Rig,
) -> Option<AvatarMesh> {
    let mut mesh = PolyMesh::new();
    for kind in [&mane::MANE, &mane::BRUSH] {
        let Some(piece) = asked(extras, kind) else {
            continue;
        };
        let hide = beast.hide();
        let bearer = mane::Bearer {
            body: beast.body(&hide, rig),
            page: &animal.page,
            tall: animal.tall,
            ink: animal.coat.inks[1].into(),
        };
        mesh.append(&mane::grow(&piece, &bearer));
    }
    (!mesh.is_empty()).then_some(AvatarMesh {
        kind: MeshKind::Hair,
        mesh,
    })
}

/// Puts further heads and tails on an animal that is done but for them.
pub(super) fn several(avatar: &mut Avatar, skin: &mut Skin, animal: &Animal) {
    let many = [
        animal.heads.clamp(1, super::HEADS),
        animal.tails.clamp(1, super::TAILS_MOST),
    ];
    let eyes = avatar.eyes_at(0.0);
    let eyes = eyes.first().map(|drawn| &drawn.mesh);
    let worn = &mut avatar.meshes[1..];
    let more::Put {
        copied,
        turned,
        beside: others,
        stays,
    } = more::put_on(&mut avatar.rig, skin, many, animal.tall, eyes, worn);
    avatar.meshes[0].mesh = skin.drawn();
    if let Some(pelt) = &mut avatar.pelt {
        for (corner, turn, size) in copied {
            pelt.long.push(pelt.long[corner] * size);
            pelt.lie.push(turn * pelt.lie[corner]);
            pelt.strand.push(pelt.strand[corner]);
        }
        for (corner, turn) in turned {
            pelt.lie[corner] = turn * pelt.lie[corner];
        }
    }
    if !stays {
        avatar.parts.beside = None;
        if let Some(eyes) = &mut avatar.parts.eyes {
            eyes.left.globe = PolyMesh::new();
            eyes.right.globe = PolyMesh::new();
        }
    }
    avatar
        .parts
        .beside
        .get_or_insert_with(PolyMesh::new)
        .append(&others);
}

/// How far off the middle of its globe a lid's skin and its inside have to stay
/// while they close, in radii: less, and the eyeball shows through them.
const OVER: [f32; 2] = [1.045, 1.025];

/// Opens the lids as far as the page has them, and lifts what would sink into
/// the globe when they shut: skin that is held by a lid in part goes straight
/// where the lid goes round.
fn open(skin: &mut Skin, page: &Page, face: &Face) {
    let raised = [-page.lids[1], page.lids[2]].map(f32::to_radians);
    let shuts = [0, 1].map(|lid| swing(page, lid) * [1.0, -1.0][lid]);
    for ((at, hold), (part, on)) in skin.points.iter_mut().zip(&skin.holds).zip(&skin.at) {
        let lid = |own: &&Influence| (LIDS..LIDS + 4).contains(&usize::from(own.joint));
        let Some(own) = hold.iter().filter(|own| own.weight > 0.0).find(lid) else {
            continue;
        };
        debug_assert_eq!(*part, Part::Hide);
        let lid = (usize::from(own.joint) - LIDS) % 2;
        let side = at.x.signum();
        let seen = Rot::x(raised[lid] * own.weight) * face.from_eye(*at);
        let shut = seen.lerp(Rot::x(shuts[lid]) * seen, own.weight);
        let least = OVER[usize::from(on.x < 0.0)];
        let near = shut.length().min(seen.length());
        let to = face.to_eye(seen * (least / near).max(1.0));
        *at = Vec3::new(to.x * side, to.y, to.z);
    }
}

/// How far a lid of a page swings to shut, in radians.
fn swing(page: &Page, lid: usize) -> f32 {
    SWING[lid] + page.lids[lid + 1].to_radians()
}

/// Where the jaw turns.
fn hinge(page: &Page, head: &HeadFrame) -> Vec3 {
    head.at(0.0, mouth_at(page, 0.24) + 0.10, 0.24)
}

/// How far out in the hair the painted skin lies: a share of its length.
pub const UNDER: f32 = 0.45;

/// Where a corner lies on an endless fur, in shares of the withers' height.
fn strand(page: &Page, (part, on): (Part, Vec3), uv: Vec2) -> Vec2 {
    match part {
        // The hide's own charts are as large on the sheet as on the animal.
        Part::Hide | Part::Foot => uv * HIDE,
        Part::Ear => {
            let [_, _, _, long, wide, ..] = page.ears;
            Vec2::new(on.y * wide, on.x * long) * page.head[3]
        }
        Part::Trunk => Vec2::new((uv.x - 0.92) * 6.4 * 0.5, on.x * page.head[0]),
        Part::Tail => {
            let ends = page.tail.windows(2);
            let long: f32 = ends
                .map(|pair| Vec2::new(pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]).length())
                .sum();
            let round = page.tail[TAIL / 2][2] * std::f32::consts::TAU;
            Vec2::new((uv.x - 0.75) * 4.0 * round, on.x * long)
        }
    }
}

/// How many withers' heights the whole sheet is wide on the hide.
const HIDE: f32 = 1024.0 / 408.0;

/// Its eyes, whose lids swing as far as the page has them open, or as far as
/// lids of another make do.
pub(super) fn eyes(animal: &Animal, rig: &Rig, head: &HeadFrame, swings: Option<[f32; 2]>) -> Eyes {
    let page = &animal.page;
    let [along, _, up, radius, _] = page.eye;
    let size = page.head[3] * animal.tall;
    let origin = rig.joints[OF_HEAD].position;
    let at = head.at(page.eye_out(), up, along) * animal.tall;
    let [inner, outer] = animal.iris;
    let params = EyeParams {
        inner,
        outer,
        ring: outer.map(|channel| channel * 0.25),
        ..EyeParams::default()
    };
    let mirrored = Vec3::new(-at.x, at.y, at.z);
    Eyes::turned(
        OF_HEAD,
        [at - origin, mirrored - origin],
        [1.0, -1.0].map(|side| gaze(page, head, side)),
        radius * size,
        swings.unwrap_or_else(|| [0, 1].map(|lid| swing(page, lid))),
        Iris::animal(animal.pupil),
        &params,
    )
}

/// Lets ears that are as large as fans go slowly to and fro.
fn fan(rig: &mut Rig, page: &Page) {
    let [_, _, _, long, wide, ..] = page.ears;
    if long * wide < 0.30 {
        return;
    }
    for ([root, _], side) in EARS.into_iter().zip([1.0, -1.0]) {
        rig.moving
            .push(Moving::swinging(root, Vec3::Y * side, 0.23, 0.13, 0.0));
    }
}

/// Hangs the jaw with the tongue in it on the head, and the ears.
pub(super) fn hang(rig: &mut Rig, page: &Page, head: &HeadFrame, tall: f32) -> Option<()> {
    let jaw = rig.attach(OF_HEAD, hinge(page, head) * tall, Role::Facial)?;
    debug_assert_eq!(jaw, JAW);
    let tongue = head.at(0.0, mouth_at(page, 0.62), 0.62) * tall;
    rig.attach(jaw, tongue, Role::Facial)?;
    let ear = EarSeat::of(page);
    for (own, side) in EARS.into_iter().zip([1.0, -1.0]) {
        let place = |t: f32| ear.middle(t) * Vec3::new(side, 1.0, 1.0) * tall;
        let root = rig.attach(OF_HEAD, place(0.0), Role::Helper)?;
        let tip = rig.attach(root, place(1.0), Role::Spring)?;
        debug_assert_eq!([root, tip], own);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::Pose;
    use crate::animal::species::beasts;
    use crate::animal::{Sculpt, Traits};

    fn small() -> AvatarConfig {
        AvatarConfig {
            atlas: 16,
            ..AvatarConfig::default()
        }
    }

    /// The triangles of the skin round the eye on the side x is above nought on,
    /// seen from its middle in radii of its globe, the lids this far shut.
    fn round_the_eye(avatar: &Avatar, face: &Face, tall: f32, shut: f32) -> Vec<[Vec3; 3]> {
        let mut pose = Pose::rest(&avatar.rig);
        let eyes = avatar.parts.eyes.as_ref().expect("eyes");
        eyes.blink(&mut pose, shut);
        let moved = pose
            .forward(&avatar.rig)
            .deform_mesh(&avatar.rig, &avatar.meshes[0].mesh);
        let seen: Vec<Vec3> = moved
            .positions
            .iter()
            .map(|at| face.from_eye(*at / tall))
            .collect();
        moved
            .triangulated()
            .into_iter()
            .filter(|t| t.iter().all(|&k| moved.positions[k as usize].x > 0.0))
            .map(|t| t.map(|k| seen[k as usize]))
            .filter(|t| t.iter().all(|p| p.length() < 3.0 && p.z > -0.25))
            .collect()
    }

    /// Whether a way from the eye's middle meets one of the triangles.
    fn covered(way: Vec3, by: &[[Vec3; 3]]) -> bool {
        by.iter().any(|&[a, b, c]| {
            let sides = [(a, b), (b, c), (c, a)].map(|(a, b)| a.cross(b).dot(way));
            let ahead = (a + b + c).dot(way) > 0.0;
            ahead && (sides.iter().all(|&s| s >= -1e-6) || sides.iter().all(|&s| s <= 1e-6))
        })
    }

    #[test]
    fn an_eyeball_shows_between_its_lids_and_nowhere_else() {
        let mut wrong = std::collections::BTreeSet::new();
        for species in beasts() {
            for by in Traits::ends_of_the_face() {
                let animal = Animal::of(species, &species.coats[0]).bent(&by);
                let one = Animal {
                    heads: 1,
                    tails: 1,
                    ..animal
                };
                let avatar = one.build(&small()).expect("an animal");
                let face = Face::of(&one.stood().page);
                let what = format!("{} with {by:?}", species.name);
                for shut in [0.0, 0.5, 1.0] {
                    let skin = round_the_eye(&avatar, &face, one.tall, shut);
                    for t in &skin {
                        let middle = (t[0] + t[1] + t[2]) / 3.0;
                        for at in [middle, t[0], (t[0] + t[1]) * 0.5, (t[1] + t[2]) * 0.5] {
                            if at.length() <= 0.995 {
                                wrong.insert(format!("{what}, {shut} shut: skin in the globe"));
                            }
                        }
                    }
                    if shut == 0.0 && covered(Vec3::Z, &skin) {
                        wrong.insert(format!("{what}: the eye is covered"));
                    }
                    if shut < 1.0 {
                        continue;
                    }
                    for i in 0..=20 {
                        for k in 0..=12 {
                            let [upper, lower] =
                                [true, false].map(|upper| Face::lid(i as f32 / 10.0 - 1.0, upper));
                            let way = lower.lerp(upper, k as f32 / 12.0);
                            if !covered(way, &skin) {
                                wrong.insert(format!("{what}: a shut eye shows its ball"));
                            }
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn closed_lips_hide_the_teeth() {
        for species in beasts() {
            for by in Traits::ends_of_the_face() {
                let animal = Animal::of(species, &species.coats[0]).bent(&by);
                let inside = mouth(&animal.page, animal.foot, 1.0);
                let sculpt = Sculpt::of(&animal.page, animal.foot.hoofed());
                for (k, at) in inside.positions.iter().enumerate() {
                    let off = sculpt.distance(*at) / animal.page.head[3];
                    assert!(
                        off < -0.006,
                        "{} with {by:?}: {k} of {} at {:.3} stands {off} out",
                        species.name,
                        inside.positions.len(),
                        sculpt.face.head.local(*at)
                    );
                }
            }
        }
    }
}
