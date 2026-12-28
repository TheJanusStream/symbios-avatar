//! From a record to something a renderer can draw.
//!
//! Every other module here builds one thing well: a cage, a rig, a coat, a
//! pair of wings. [`Avatar::build`] is the recipe that puts them in the right
//! order and hands back geometry, a texture, a skeleton and a bill. A person is
//! built by `human` instead, from a measured figure, and handed back the same way.
//!
//! ## What comes out
//!
//! Merged, skinned [`AvatarMesh`]es, grouped by the material they need, because
//! the WebGL2 budget is one draw per skinned mesh and a body made of ninety
//! separate clumps of hair is ninety draws. Merging costs nothing in fidelity —
//! [`PolyMesh::colours`] carries what used to be a colour per draw.
//!
//! One thing comes out beside them rather than among them: the far hair tier,
//! [`Avatar::far_hair`], when [`AvatarConfig::far_hair`] asks for it (#350). A
//! renderer that swaps hair by distance draws it with the hair's own material
//! and skin; one that does not know about tiers never sees it, so
//! `budget.meshes` and [`Avatar::drawn`] still describe what is drawn at once.
//!
//! ```rust
//! use symbios_avatar::{Avatar, AvatarRecord};
//!
//! let avatar = Avatar::build(&AvatarRecord::default()).expect("a default body builds");
//! assert!(avatar.budget.tris > 0);
//! assert_eq!(avatar.budget.joints, avatar.rig.len());
//! // Everything drawn is skinned to the rig and mapped into the atlas.
//! for drawn in avatar.drawn(0.0) {
//!     assert!(drawn.mesh.channels_are_consistent());
//!     assert_eq!(drawn.mesh.skin.len(), drawn.mesh.vertex_count());
//! }
//! ```
//!
//! ## One atlas, whole avatar
//!
//! A person's figure comes with its own charts. A beast's or a bird's body is
//! unwrapped here, and its attached parts — an ear, a jaw, a lid, a toe — are not
//! part of that mesh. They are given regions of the **same** atlas: their sizes
//! are requested before the body is unwrapped, packed alongside its charts, and
//! rasterised into the same geometry buffer. By the time the painter runs there
//! is no difference between an ear and the skull beside it, which is what lets
//! one coat (#368) cover an avatar.

use glam::{Mat4, Vec2, Vec3};
use symbios_texture::generator::TextureMap;

use crate::anim::Pose;
use crate::cage::CageConfig;
use crate::extremity::Attached;
use crate::face::{self, Eyes};
use crate::hair::HairRecord;
use crate::mesh::PolyMesh;
use crate::plan::{Archetype, HumanoidParams, Zone};
use crate::record::AvatarRecord;
use crate::rig::{Rig, SkinConfig, SkinWeights, Surface, skin};
use crate::texture;
use crate::texture::SkinParams;
use crate::uv::{BeastCharts, Rect, UvConfig, UvUnwrap, unwrap_framed};

/// Which material a merged mesh needs.
///
/// The grouping *is* the draw-call budget: one entry per kind, and adding a kind
/// costs every avatar in the scene a draw.
///
/// **Under `serde-avatar`, a kind this build does not know reads as
/// [`MeshKind::Skin`]** (#419), from a body a newer build sent: skin in the
/// widest sense, opaque and lit as the body is, which is the nearest thing to
/// whatever finish a newer body adds - a membrane, a plumage. Every other kind
/// draws it worse: hair would cut it into strands through the strand mask and
/// take the near hair's place beside its far tier, an eye would make it glass,
/// and cloth would paint it from an atlas it was never charted into. A reader
/// that looks a kind up takes the first mesh of it, and the body's own skin
/// comes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize))]
pub enum MeshKind {
    /// Skin, in the widest sense: the body and everything made of it.
    Skin,
    /// Hair, which needs its own anisotropic shading.
    Hair,
    /// Cloth.
    Cloth,
    /// Eyeballs, which are the one glossy thing on a body.
    Eye,
    /// What a person wears that no body grows (#573): horns, wings, machines.
    /// Vertex colours are the colour, and its texture coordinates name a
    /// swatch of [`Avatar::finish`]: how rough, how metallic, how bright.
    /// Drawn from both sides.
    Extra,
    /// The same, where light passes through: a fairy's wing, a visor. Drawn
    /// blended over what stands behind it, at [`VEIL_COVER`].
    Veil,
}

/// How much of what lies behind it a [`MeshKind::Veil`] covers.
pub const VEIL_COVER: f32 = 0.55;

crate::tolerant::tolerant_unit!(
    #[cfg(feature = "serde-avatar")]
    MeshKind, "a kind of mesh", fallback Skin, {
        Skin => "Skin",
        Hair => "Hair",
        Cloth => "Cloth",
        Eye => "Eye",
        Extra => "Extra",
        Veil => "Veil",
    }
);

impl MeshKind {
    /// A short name, for reports.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Skin => "skin",
            Self::Hair => "hair",
            Self::Cloth => "cloth",
            Self::Eye => "eye",
            Self::Extra => "extra",
            Self::Veil => "veil",
        }
    }
}

/// One merged, skinned, render-ready mesh.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct AvatarMesh {
    /// The material it needs.
    pub kind: MeshKind,
    /// Its geometry, in body space, carrying every channel a renderer wants.
    pub mesh: PolyMesh,
}

/// What one avatar costs.
///
/// Measured rather than asserted. The targets it is judged against — four
/// skinned meshes and 30,000 triangles on a WebGL2 tier — live in
/// `tests/budget.rs`, not here, because a budget that enforces its own limits
/// cannot be used to find out how far over them something is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Budget {
    /// Triangles across every mesh drawn.
    pub tris: usize,
    /// How many draws a renderer needs for one avatar.
    pub meshes: usize,
    /// Joints in the rig, which sets the size of the skinning uniform.
    pub joints: usize,
    /// Bytes of texture the avatar carries.
    pub texture_bytes: usize,
}

/// How a body is built, for the tools that need to vary it.
#[derive(Clone, Debug, PartialEq)]
pub struct AvatarConfig {
    /// How the control cage is swept.
    pub cage: CageConfig,
    /// How many times that cage is subdivided.
    pub subdivisions: usize,
    /// How the mesh is bound to the rig.
    pub skin: SkinConfig,
    /// How the body is unwrapped.
    pub uv: UvConfig,
    /// Side of the square skin atlas, in texels.
    pub atlas: u32,
    /// Hair parameters replacing the record's, for walking the axes by eye.
    pub hair: Option<HairRecord>,
    /// Complexion replacing the record's, for the same reason. Named apart from
    /// `skin` above, which is how the mesh is bound rather than what colour it
    /// is. A complexion is judged by looking at it under light, not by reading a
    /// triple of numbers, and a body is the only place to do that.
    pub complexion: Option<SkinParams>,
    /// Whether the body wears the outfit its record asks for.
    ///
    /// **The only way to see a body undressed, and it has to be asked for at
    /// BUILD time.** A dressed body does not emit the skin under its
    /// clothes, so dropping the cloth draw afterwards does not undress it — it
    /// opens a hole where the clothes were, a torso with its middle missing.
    /// That is the cost of suppression stated as plainly as it can be: what a
    /// garment covers stops existing, and only a body built without the
    /// garment has it.
    pub dressed: bool,
    /// Whether the build also grows the hair a head twelve metres off draws,
    /// handed back as [`Avatar::far_hair`] (#350).
    ///
    /// **A build setting and not a record field**: what tier a peer is drawn at
    /// is the viewer's business, and a default on a published record field
    /// moves nothing an owner sees. Off, the build does no extra work and is
    /// what it always was; on, the near tier is the same bytes either way.
    pub far_hair: bool,
    /// A hat the record knows nothing of, worn on the finished body: a person's
    /// hair is grown to lie flat under it.
    pub hat: Option<crate::Hat>,
}

impl Default for AvatarConfig {
    fn default() -> Self {
        Self {
            cage: CageConfig::default(),
            subdivisions: crate::BODY_SUBDIVISIONS,
            skin: SkinConfig::default(),
            uv: UvConfig::default(),
            atlas: 1024,
            hair: None,
            complexion: None,
            dressed: true,
            far_hair: false,
            hat: None,
        }
    }
}

/// The structure the merge throws away.
///
/// Merging is for drawing. Everything that wants to *measure* a body — frame a
/// close-up on its head, check a hem, ask how thick an arm came out — needs the
/// parts as parts, so they are kept.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Parts {
    /// The body's surface, closed and un-split, before it was charted.
    ///
    /// Not carried across a `serde-avatar` round trip — see the feature's
    /// note in `Cargo.toml`: a sent avatar is drawable, not rebuildable.
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub body: PolyMesh,
    /// What holds each body vertex.
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub weights: SkinWeights,
    /// Which part of the body each body vertex belongs to.
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub zones: Vec<Zone>,
    /// How the body was charted into the atlas.
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub unwrap: UvUnwrap,
    /// The body as measured, which is what every attached part is fitted to.
    pub surface: Surface,
    /// Its eyes, if it has a head.
    pub eyes: Option<Eyes>,
    /// What a beast's head wears (#367): its ears, its jaw and its tongue,
    /// on the head its plan declared.
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub beast: Option<face::beast::BeastFace>,
    /// A beast's whiskers and what it wears (#367, #402), if any. Kept apart from
    /// [`Self::beast`] because the eyes' draw they go in is built per call,
    /// wherever the body is drawn, so unlike the rest of a head they have to
    /// survive a worker boundary (#385).
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub adornments: Option<face::beast::Adornments>,
    /// What else is drawn with the eyes, whole, coloured and held by its own
    /// joints: an animal's teeth and tongue, and the eyes of its further heads.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub beside: Option<PolyMesh>,
    /// A colour over the atlas at each body vertex, or empty for none: a
    /// beast's palate, which its shut jaw hides (#367).
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub tint: Vec<Vec3>,
    /// Its fur, if it is a beast that grows any (#369): in body space, drawn
    /// in the hair's draw.
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub fur: Option<crate::hair::fur::FurGrowth>,
    /// A winged body's drawn toes (#422), a part a foot.
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub feet: Vec<Attached>,
    /// A winged body's wings (#421): its membranes and a bat's digits, drawn
    /// with the skin, and its flight feathers and tail fan, drawn with the
    /// hair, at the fold. What spreads them is on the rig
    /// ([`Rig::wings`]), which crosses a worker boundary; these are the parts
    /// the merge was made from, and do not.
    #[cfg_attr(feature = "serde-avatar", serde(skip))]
    pub wings: Option<crate::wing::WingParts>,
}

/// How far round a winged body's wing parts its cards keep clear (#423), as
/// shares of its back's height: none within the first, fewer out to the
/// second. A bird's folded feathers lie up to 0.07 of a trunk off its flank,
/// a bat's cape a centimetre; a card is about a sixth of the back's height
/// long, and one rooted inside the first reach would lie under the wing or
/// through the membrane. Provenance: **chosen by render** (#423).
const CLEAR_FEATHERS: (f32, f32) = (0.03, 0.06);
/// See [`CLEAR_FEATHERS`].
const CLEAR_MEMBRANE: (f32, f32) = (0.04, 0.08);

/// How a bird's flank is feathered under its folded wing (#424): the share
/// of a card's weight it keeps there, and of its length - and out to
/// `hair::fur::clear::SHORT_REACH` times as far, since a card rooted beside
/// the fold reaches under it. Cleared (#423), a spread wing bared painted
/// skin: 25 of the default bird's 575 trunk vertices had no card rooted within
/// 0.06 of its back's height, and 77 of 876 on seed 113; kept whole and
/// shortened to two fifths, 12 and 38. **The weight is kept whole** because a
/// lighter one measured worse: the cards are scattered at random, so fewer
/// leave more gaps (at 0.6, 15 and 89), and what cleared the flank was as
/// much the long cards beside it left out for crossing the fold as the
/// weight under it. Provenance: **chosen by measure and render**.
const UNDER_WING: (f32, f32) = (1.0, 0.4);

/// The spreads, besides the rest, at which no card of a bat's or a glider's
/// fur may pass through its membrane (#423): a ruff on the fore limb rides
/// the arm out through the propatagium as the wing opens, which the rest
/// alone does not show. Halfway and whole, against the critic's measure: 0
/// crossings at rest, 18 at a half and 25 whole on the default bat.
const SPREAD_CLEAR: [f32; 2] = [0.5, 1.0];

/// How near an eye's globe a winged body's card may come, as a share of the
/// globe's radius (#423): a few millimetres on a bat's, so no card lies across
/// the eye or in its socket.
const EYE_MARGIN: f32 = 0.15;

/// A beast's fur ready to draw (#369): in body space already, and shaded by its own
/// faces as the hair's draw is, unless it has a mane, whose solid carries the
/// normals it is shaded by (#407). The near tier's and the far tier's alike.
///
/// **Decided on the mane, not on the normals**: every card is lofted with normals of
/// its own, so fur with no mane carries a whole set too, and a draw that kept them
/// shaded every maneless beast's fur apart from the faces it had always been shaded
/// by.
fn placed_fur(fur: &crate::hair::fur::FurGrowth) -> AvatarMesh {
    let mut mesh = fur.mesh.clone();
    if fur.solid() == 0 {
        mesh.set_normals(mesh.vertex_normals());
    }
    AvatarMesh {
        kind: MeshKind::Hair,
        mesh,
    }
}

/// A record, built.
///
/// Deliberately not `Clone`, `Debug` or `PartialEq`: it owns several megabytes
/// of texture, and none of those three operations is one anybody should get by
/// accident on something that size. Compare [`Avatar::meshes`] and
/// [`Avatar::budget`], which are the parts worth comparing.
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Avatar {
    /// The posable hierarchy everything is skinned to.
    pub rig: Rig,
    /// Merged geometry that does not change with expression.
    ///
    /// The eye globes are not here: they want a glossy material and a pivot of
    /// their own. [`Avatar::drawn`] appends them and returns the whole list.
    pub meshes: Vec<AvatarMesh>,
    /// The painted skin atlas.
    #[cfg_attr(feature = "serde-avatar", serde(with = "crate::texture::atlas_serde"))]
    pub skin: TextureMap,
    /// The painted cloth atlas, if the outfit wears a texture (#357).
    ///
    /// The [`MeshKind::Cloth`] mesh carries its coordinates, and its vertex
    /// colours are white: this carries every garment's colour, relief and
    /// finish. A renderer binds it to the cloth material the way it binds the
    /// skin atlas to the skin's. Of its own size, no larger than the skin's.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, with = "crate::texture::atlas_serde::optional")
    )]
    pub cloth: Option<TextureMap>,
    /// The finishes [`MeshKind::Extra`] and [`MeshKind::Veil`] read by their
    /// texture coordinates: a small sheet of flat swatches, white in colour,
    /// with roughness, metal and the light each gives off. `None` on a body
    /// that wears neither.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(
            default,
            with = "crate::texture::atlas_serde::optional",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub finish: Option<TextureMap>,
    /// What it all costs.
    ///
    /// The NEAR tier: what [`Self::drawn`] hands back, which is what is drawn
    /// at any one time. [`Self::far_hair`] is costed on its own ledger line.
    pub budget: Budget,
    /// The hair a head twelve metres off draws in place of the [`MeshKind::Hair`]
    /// entry of [`Self::meshes`], if the build asked for it (#350).
    ///
    /// **Beside the meshes and never among them.** A consumer draws every entry
    /// of `meshes`, so a far tier there is drawn ON TOP of the near one by every
    /// consumer that does not know about tiers, and counts as a fifth draw.
    /// Here, a consumer that knows spawns it with the hair material it already
    /// has and swaps the two by distance; one that does not draws exactly what
    /// it always drew. Placed and bound as the near hair is, and never dearer
    /// than the hair it replaces (`tests/budget.rs` holds it).
    ///
    /// **A beast's is its whole fur** (#407), which is the whole of its hair's
    /// draw: every zone's cards as the near tier grows them, and the mane's solid on
    /// a coarser grid, bound and placed as the near fur is.
    #[cfg_attr(feature = "serde-avatar", serde(default))]
    pub far_hair: Option<AvatarMesh>,
    /// The fur that stands on the [`MeshKind::Skin`] entry of [`Self::meshes`],
    /// a vertex of it each, if this is an animal with any: what a renderer
    /// draws over the painted coat where the body is near
    /// ([`crate::animal::Pelt::shells`]).
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub pelt: Option<crate::animal::Pelt>,
    /// The parts the merge was made from.
    pub parts: Parts,
}

impl Avatar {
    /// Builds an avatar from a record, with the default settings.
    ///
    /// Returns `None` if the record describes a body that cannot be meshed or
    /// rigged — a plan whose limbs overlap at a joint, most often.
    #[must_use]
    pub fn build(record: &AvatarRecord) -> Option<Self> {
        Self::build_with(record, &AvatarConfig::default())
    }

    /// Builds an avatar for a reader of its shape rather than its colours: its
    /// meshes, rig and parts are [`Self::build`]'s, painted on the smallest atlas worth
    /// having. Its budget differs only in `texture_bytes`, which counts that atlas.
    ///
    /// **Most of a beast's build is painting**: 535 ms on the default atlas against 70
    /// here, measured, and the suite's slowest tests sweep beasts for their fur's
    /// shape and never look at a texel. So is a person's, 225 ms against 48.
    #[must_use]
    pub fn build_for_shape(record: &AvatarRecord) -> Option<Self> {
        Self::build_with(
            record,
            &AvatarConfig {
                atlas: 64,
                ..AvatarConfig::default()
            },
        )
    }

    /// Builds an avatar from a record.
    ///
    /// A person is built from a measured figure, posed and shaped by the record's sliders;
    /// a record whose plan this build does not know gets a person too, as the
    /// honest stand-in. Every other body is grown from the cage its plan declares,
    /// and there the order is the whole point: the body is shaped before
    /// anything is bound, charted or fitted to it, because everything after that
    /// measures the surface rather than the plan; and the parts are grown before
    /// they are merged, because merging is what loses the ability to ask a part
    /// a question.
    ///
    /// # Errors
    ///
    /// Returns `None` rather than an error type because every failure here is
    /// the same one — this record does not describe a body — and the plan that
    /// produced it is the thing to look at.
    #[must_use]
    pub fn build_with(record: &AvatarRecord, config: &AvatarConfig) -> Option<Self> {
        match &record.archetype {
            Archetype::Humanoid(params) => return crate::human::build(record, params, config),
            Archetype::Unknown { .. } => {
                return crate::human::build(record, &HumanoidParams::default(), config);
            }
            Archetype::Animal(params) => {
                return params.animal().build_with(&record.extras, config);
            }
            Archetype::Quadruped(_) | Archetype::Winged(_) => {}
        }
        let skeleton = record.skeleton();
        let body = crate::build_body(&skeleton, &config.cage, config.subdivisions).ok()?;
        let mut rig = Rig::from_skeleton(&skeleton).ok()?;

        // The eyes, the ears and the jaw are seated on the head the plan
        // declared (#367), framed on the cranium's joint.
        let crown = skeleton
            .beast_head
            .as_ref()
            .and_then(|head| Some((head, cranium(&rig, head)?)));
        let mut eyes = crown.map(|(head, joint)| Eyes::seat(&rig, joint, head, &record.eyes));
        // A bird's eyes barely turn and its head does the looking (#424): an
        // owl's least, by its disc, and a cross's by its bird share. A bat's
        // and a glider's are a beast's, and carry none.
        if let (Some(eyes), Archetype::Winged(params)) = (&mut eyes, &record.archetype) {
            let bird = crate::wing::Kinship::of(params).bird;
            if bird > 0.0 {
                let disc = (1.0 + params.facial_disc).clamp(0.0, 1.0);
                eyes.range = Some(face::eye::winged_range(bird, disc));
            }
        }
        let mut beast =
            crown.map(|(head, joint)| face::beast::BeastFace::build(&rig, joint, head, &body));

        let weights = skin::bind(&body, &rig, &config.skin);
        // Where the skin reaches, for a body whose rests put it on the
        // ground (#377): the joints alone miss it by centimetres.
        if rig.four_legged() {
            rig.outline = Some(crate::rig::Outline::measure(&body, &weights));
        }
        let zones = weights.zone_map(&body, &rig);
        let surface = Surface::measure(&body, &rig);

        // The lids get joints, which is what makes a blink a pose rather than
        // a rebuild (#118).
        //
        // **Here and not earlier**: `skin::bind` above has already run, and a
        // joint inside the skull offered to its falloff would take cheek and
        // brow vertices with it every time the eye shut (#136). `Surface` is
        // measured above for the same reason from the other side — it asks what
        // lies under a point, and a lid joint stands for no surface at all.
        if let Some(eyes) = &mut eyes {
            eyes.rig(&mut rig);
        }
        // And the ears and the jaw theirs, for the same reason (#367).
        if let Some(beast) = &mut beast {
            beast.rig(&mut rig);
        }
        // And a winged body's wings theirs (#421): its digits, its feathers'
        // joints and its tail fan's, and what folds and spreads them. After
        // the binding, which their joints must not take skin from, and
        // before the unwrap, which reserves a membrane its region of the
        // atlas.
        let mut wings = match &record.archetype {
            Archetype::Winged(params) => crate::wing::grow(&mut rig, &body, &weights, params),
            _ => None,
        };
        // And a winged body's drawn toes theirs (#422): a bird's and a bat's,
        // in the hind leg's extremity zone - the foot - and after the wings,
        // whose joints keep the numbers they had. Before the unwrap, which
        // reserves each foot its region of the atlas.
        let mut feet = skeleton.beast_feet.as_ref().map_or_else(Vec::new, |feet| {
            crate::extremity::toes::grow(&mut rig, feet)
        });

        // The attached parts exist BEFORE the body is unwrapped, so the packer
        // can reserve them regions of the same atlas rather than being asked
        // afterwards for whatever the body did not want.
        let wanted: Vec<Vec2> = attached_meshes(&feet, &eyes, &beast, &wings)
            .map(|(mesh, zone)| chart_request(mesh, zone, &config.uv))
            .collect();
        let charted = skeleton
            .beast_head
            .as_ref()
            .map(|head| face::beast::chart_zones(&body, head, &zones));
        let (charts, reserved) = unwrap_framed(
            &body,
            &rig,
            charted.as_deref().unwrap_or(&zones),
            &config.uv,
            &wanted,
            skeleton.beast_head.as_ref().map(BeastCharts::of).as_ref(),
        );
        place_charts(&mut feet, &mut eyes, &mut beast, &mut wings, &reserved);

        // Baked in body space, which is where a painter wants them: a part is
        // then painted by the same arithmetic as the body beside it.
        let placed = attached_in_body(&rig, &feet, &eyes, &beast, &wings);
        let borrowed: Vec<(&PolyMesh, Zone, &[f32])> = placed
            .iter()
            .map(|(mesh, zone, mouth)| (mesh, *zone, mouth.as_slice()))
            .collect();
        let geometry = texture::bake::bake(&body, &charts, &borrowed, config.atlas);
        // A beast's palate (#367): the head's skin its shut jaw covers, which
        // an open one shows, tinted as the inside of a mouth. **By vertex,
        // not in the atlas**: the palate shares its chart with the cheek and
        // the throat, and a colour painted there leaks across the chart's
        // seams into skin that shows. The head's own skin only - the throat
        // behind the jaw is not refined, and a tint on a facet that large
        // spreads out from under the jaw. The nose's leather, the claws and
        // the hooves are the coat's own business, painted from its loci (#368).
        let tint = match (&beast, &skeleton.beast_head) {
            (Some(beast), Some(head)) => beast
                .jaw
                .covers(&rig, &body, head.radius)
                .into_iter()
                .zip(&zones)
                .map(|(covered, &zone)| {
                    // An owl's ruff is its plumage's own colour now, painted
                    // in the atlas rather than shaded here (#423).
                    if covered && zone == Zone::Head {
                        face::beast::jaw::INSIDE
                    } else {
                        Vec3::ONE
                    }
                })
                .collect(),
            _ => Vec::new(),
        };
        // The body its coat and its fur read (#368, #369).
        let mut anatomy = texture::coat::CoatBody::of(
            &rig,
            skeleton.beast_head.as_ref(),
            skeleton.beast_feet.as_ref(),
        );
        // A winged body's families' marks and its membrane's region of
        // the atlas (#423), which the painter and its fur both read.
        if let Archetype::Winged(params) = &record.archetype {
            anatomy.winged = Some(texture::coat::WingedCoat {
                marks: params.marks(),
                membrane: wings
                    .as_ref()
                    .filter(|wings| !wings.membrane.is_empty())
                    .and_then(|wings| {
                        texture::coat::MembraneChart::of(
                            &wings.membrane.uvs,
                            params.naked_membrane(),
                            config.uv.gutter,
                        )
                    }),
            });
        }
        let painted = match &record.archetype {
            Archetype::Quadruped(params) => {
                let mane = crate::hair::fur::mane_roots(
                    &crate::hair::fur::Bed {
                        body: &body,
                        zones: &zones,
                        rig: &rig,
                        weights: &weights,
                        anatomy: &anatomy,
                        coat: &params.coat,
                        ears: None,
                        worn: 0,
                        clear: None,
                    },
                    &params.fur,
                );
                texture::coat::paint_coat(&geometry, &rig, &params.coat, &anatomy, mane.as_ref())
            }
            // A winged body's surface (#423): a bird-led body's plumage, its
            // bare toes in a bird's leather, and a bat's or a glider's coat.
            Archetype::Winged(params) if params.feathered() => {
                let plumage = texture::coat::PlumageSampler::new(params.plumage, &anatomy);
                texture::coat::paint_plumage(&geometry, &rig, &plumage, &params.coat(), &anatomy)
            }
            Archetype::Winged(params) => {
                texture::coat::paint_coat(&geometry, &rig, &params.coat(), &anatomy, None)
            }
            Archetype::Humanoid(_) | Archetype::Animal(_) | Archetype::Unknown { .. } => {
                return None;
            }
        };

        // **A beast's fur** (#369): the hair system's grown layer on the
        // body's own zones, coloured from its coat and bound as its skin is,
        // under a ceiling of its own.
        let (fur, far_fur) = match &record.archetype {
            Archetype::Quadruped(params) if params.fur.any() => {
                let bed = crate::hair::fur::Bed {
                    body: &body,
                    zones: &zones,
                    rig: &rig,
                    weights: &weights,
                    anatomy: &anatomy,
                    coat: &params.coat,
                    ears: beast.as_ref().map(|beast| &beast.ears),
                    worn: beast
                        .as_ref()
                        .map_or(0, |beast| beast.adornments.triangles_past_a_unicorn()),
                    clear: None,
                };
                // And its far tier, asked for (#407): the whole of the hair's
                // draw a far tier stands in for.
                let (near, far) =
                    crate::hair::fur::grow(&bed, &params.fur, record.seed, config.far_hair);
                (Some(near), far)
            }
            _ => (None, None),
        };
        let fur = fur.filter(|fur| fur.mesh.face_count() > 0);
        // The far tier's fur is drawn as it is placed: nothing else reads it,
        // so the parts do not keep it.
        let far_hair = far_fur
            .filter(|far| fur.is_some() && far.mesh.face_count() > 0)
            .as_ref()
            .map(placed_fur);

        let adornments = beast
            .as_ref()
            .map(|beast| beast.adornments.clone())
            .filter(|worn| !worn.is_empty());
        let mut avatar = Self {
            meshes: Vec::new(),
            budget: Budget::default(),
            finish: None,
            far_hair,
            pelt: None,
            skin: painted,
            cloth: None,
            rig,
            parts: Parts {
                fur,
                beast,
                adornments,
                beside: None,
                tint,
                feet,
                eyes,
                weights,
                zones,
                surface,
                unwrap: charts,
                body,
                wings,
            },
        };
        avatar.meshes = avatar.merge();
        avatar.budget = avatar.measure();
        if let Archetype::Winged(params) = &record.archetype {
            avatar.grow_winged_cards(params, &anatomy, record.seed);
        }
        Some(avatar)
    }

    /// **A winged body's cards** (#423): a bird-led body's contour feathers,
    /// or a bat's or a glider's fur ([`crate::WingedParams`]'s derived fur),
    /// grown once every other draw is built and measured, and **fitted to what
    /// those leave of [`crate::wing::MAX_TRIANGLES`]**, as a beast's fur gives
    /// up what its head wears (#402). Clear of the wing parts as they lie at
    /// rest (`hair::fur::Clear`), so no card roots under a folded wing, and
    /// with every card left out that passes through a folded feather or a
    /// membrane - the membrane at rest and spread ([`SPREAD_CLEAR`]) - or
    /// comes near an eye ([`EYE_MARGIN`]); drawn in the hair's draw a bird's
    /// flight feathers already make, so a winged body makes the draws it did.
    fn grow_winged_cards(
        &mut self,
        params: &crate::plan::WingedParams,
        anatomy: &texture::coat::CoatBody,
        seed: i64,
    ) {
        use crate::hair::fur::{self, Bed, Clear};
        let left = crate::wing::MAX_TRIANGLES.saturating_sub(self.budget.tris);
        let feathered = params.feathered();
        let fur = params.fur();
        if left == 0 || !(feathered || fur.any()) {
            return;
        }
        // The wing parts at rest: a bird's folded feathers, a membrane.
        let wings: Vec<Vec3> = self.parts.wings.as_ref().map_or_else(Vec::new, |wings| {
            wings
                .feathers
                .positions
                .iter()
                .chain(&wings.membrane.positions)
                .copied()
                .collect()
        });
        let (near, far) = if feathered {
            CLEAR_FEATHERS
        } else {
            CLEAR_MEMBRANE
        };
        let clear = Clear::around(&wings, near * anatomy.height, far * anatomy.height);
        // A bird's flank under its folded wing is feathered with short cards,
        // not cleared (#424): spread, a wing bared painted skin under it.
        let clear = if feathered {
            clear.thinned_to(UNDER_WING.0, UNDER_WING.1)
        } else {
            clear
        };
        let coat = params.coat();
        // What no card may pass through: the wing parts at rest - a bird's
        // folded feathers, whose vertices alone are sparse along a long
        // feather, and a membrane - and a membrane as the wings spread it, each
        // card moved by its own skin as the pose moves the arm under it.
        let mut rest = Vec::new();
        let mut spread = Vec::new();
        if let Some(wings) = &self.parts.wings {
            for part in [&wings.feathers, &wings.membrane] {
                if !part.is_empty() {
                    rest.push(fur::Sheet::of(part));
                }
            }
            if !wings.membrane.is_empty() {
                for extension in SPREAD_CLEAR {
                    let mut pose = Pose::rest(&self.rig);
                    self.rig.spread_wings(&mut pose, extension, extension);
                    let posed = pose.forward(&self.rig);
                    let sheet = fur::Sheet::of(&posed.deform_mesh(&self.rig, &wings.membrane));
                    spread.push((posed, sheet));
                }
            }
        }
        // And no card on an eye: the globes in body space, each the ball
        // about the pivot it turns on.
        let globes: Vec<(Vec3, f32)> = self.parts.eyes.as_ref().map_or_else(Vec::new, |eyes| {
            let head = self.rig.joints[eyes.head].position;
            [&eyes.left, &eyes.right]
                .into_iter()
                .map(|eye| {
                    let radius = eye
                        .globe
                        .positions
                        .iter()
                        .map(|point| point.distance(eye.pivot))
                        .fold(0.0, f32::max);
                    (head + eye.pivot, radius)
                })
                .collect()
        });
        let grow = |ceiling: usize| {
            let bed = Bed {
                body: &self.parts.body,
                zones: &self.parts.zones,
                rig: &self.rig,
                weights: &self.parts.weights,
                anatomy,
                coat: &coat,
                ears: self.parts.beast.as_ref().map(|beast| &beast.ears),
                worn: fur::MAX_TRIANGLES.saturating_sub(ceiling),
                clear: Some(&clear),
            };
            let mut grown = if feathered {
                // **The plumage's one call** (#423): the colour at a card's
                // root, the bird's plumage's (`PlumageSampler`), so a card is
                // the colour of the skin it grows from.
                let plumage = texture::coat::PlumageSampler::new(params.plumage, anatomy);
                fur::contour::grow(
                    &bed,
                    &|at, normal, zone| plumage.colour(at, normal, zone),
                    seed,
                    ceiling,
                )
            } else {
                fur::grow(&bed, &fur, seed, false).0
            };
            // A card rooted clear of a wing part may still reach across it,
            // or across an eye, so the whole card is left out.
            let mesh = &grown.mesh;
            let mut out = vec![false; mesh.vertex_count()];
            for sheet in &rest {
                sheet.mark_crossing(&mesh.faces, &mesh.positions, &mut out);
            }
            for (posed, sheet) in &spread {
                let moved = posed.deform_mesh(&self.rig, mesh);
                sheet.mark_crossing(&mesh.faces, &moved.positions, &mut out);
            }
            fur::mark_near(&mesh.faces, &mesh.positions, &globes, EYE_MARGIN, &mut out);
            let left_out = fur::leave_out(&mut grown, &out);
            (grown, left_out)
        };
        // What the cards left out gave back, asked for once more: thinned to
        // the ceiling and then cut, the cards fell short of it.
        let (mut grown, left_out) = grow(left);
        if left_out > 0 && grown.tris() < left {
            let (again, _) = grow(left + (left - grown.tris()));
            if again.tris() <= left && again.tris() > grown.tris() {
                grown = again;
            }
        }
        // A body already at its ceiling grows none, rather than the one card a
        // zone keeps however thin it is thinned.
        if grown.mesh.face_count() == 0 || grown.tris() > left {
            return;
        }
        self.parts.fur = Some(grown);
        self.meshes = self.merge();
        self.budget = self.measure();
    }

    /// The image this body's hair is drawn through: the strand mask every hair
    /// card's texture coordinates index (#340), and for a person, whose locks
    /// are solid, one that cuts nothing out and draws the single hairs along
    /// them. A consumer uploads each the first time a body names it.
    ///
    /// **Beside [`Self::skin`] rather than a field beside it.** One image serves
    /// every body - see [`crate::hair::mask`] - so it is the process's and not
    /// this avatar's: it adds nothing to what crosses the worker boundary, and a
    /// consumer binds the same one to every hair material it builds.
    #[must_use]
    pub fn strand_mask(&self) -> &'static crate::hair::StrandMask {
        if self.rig.build.is_some() || self.pelt.is_some() {
            crate::human::hair::strands::strands()
        } else {
            crate::hair::strand_mask()
        }
    }

    /// Everything to draw: the merged skinned meshes and the eye globes.
    ///
    /// `closure` runs `0` for open to `1` for shut, and is passed through to
    /// [`Self::eyes_at`] — which ignores it, because a blink is a pose the lid
    /// joints carry rather than geometry. See that method for why the parameter
    /// is kept.
    #[must_use]
    pub fn drawn(&self, closure: f32) -> Vec<AvatarMesh> {
        let mut drawn = self.meshes.clone();
        drawn.extend(self.eyes_at(closure));
        drawn
    }

    /// The eye globes.
    ///
    /// **The lids are not here.** A lid swings about its eye's pivot, but it
    /// is driven by four lid joints on the rig and rides in the skin's own
    /// draw, so a blink is [`Eyes::blink`] writing a pose and this
    /// returns the same geometry whatever it is passed.
    ///
    /// `closure` is kept in the signature and ignored, so that a caller which
    /// hands over a blink phase still compiles and still gets the right picture
    /// — and so that the one thing that still varies with closure, should
    /// anything ever be added back, has somewhere to arrive.
    #[must_use]
    pub fn eyes_at(&self, closure: f32) -> Vec<AvatarMesh> {
        let Some(eyes) = &self.parts.eyes else {
            return Vec::new();
        };
        let to_body = Mat4::from_translation(self.rig.joints[eyes.head].position);

        let _ = closure;
        let mut globes = PolyMesh::new();
        for eye in [&eyes.left, &eyes.right] {
            // Baked per vertex rather than evaluated per pixel: an iris is a
            // property of the geometry here, and carrying it as colour is what
            // lets both eyes be one draw. The globe's latitude rings are placed
            // to straddle the angles this thresholds at, so the boundaries land
            // between adjacent rings rather than across them (#81).
            let mut globe = eye.globe.clone();
            globe.set_colours(
                globe
                    .positions
                    .iter()
                    .map(|&point| eye.colour_at(point - eye.pivot, &eyes.params))
                    .collect(),
            );
            // **Bound to its OWN joint, before the append** (#235). Both globes
            // used to bind rigidly to the head, which is what welded the baked
            // iris to the skull: a body could not glance without turning its
            // whole face. Each globe binds to the joint hung on its own pivot,
            // so `Eyes::look` turns it and the baked colour rides along —
            // exactly as the lids' geometry rides their joints.
            //
            // Per globe rather than once over the pair, because after this they
            // are two different bindings inside one mesh, and `bind_rigidly`
            // assigns every vertex it is given.
            globe.bind_rigidly(eye.globe_joint.unwrap_or(eyes.head) as u16);
            globes.append(&globe);
        }

        // A beast's whiskers and what it wears (#367, #402), in the draw that can
        // colour them on any coat - see `face::beast::adorn` - and held by the
        // head, or by the jaw if they are to open with the mouth.
        if let Some(adornments) = &self.parts.adornments {
            let mut worn = adornments.assembled();
            worn.bind_rigidly(eyes.head as u16);
            globes.append(&worn);
            if !adornments.on_jaw.is_empty() {
                let mut jawed = adornments.on_jaw.clone();
                jawed.bind_rigidly(adornments.jaw_joint.unwrap_or(eyes.head) as u16);
                globes.append(&jawed);
            }
        }

        let mut drawn = if globes.faces.is_empty() {
            PolyMesh::new()
        } else {
            globes.set_normals(globes.vertex_normals());
            globes.transformed(to_body).split_uv_seams()
        };
        if let Some(beside) = &self.parts.beside {
            drawn.append(beside);
        }
        if drawn.faces.is_empty() {
            return Vec::new();
        }
        vec![AvatarMesh {
            kind: MeshKind::Eye,
            mesh: drawn,
        }]
    }

    /// The body posed, with every mesh deformed to match.
    ///
    /// The one call an integration needs per frame once the geometry is up.
    ///
    /// **`closure` reaches the lids through the POSE**, not through a rebuild
    /// of their geometry. The blink is written onto a copy of
    /// what the caller handed over, so a caller's own pose is not edited behind
    /// its back and a pose that already carries a walk keeps it — the four lid
    /// joints are the only ones touched.
    #[must_use]
    pub fn posed(&self, pose: &Pose, closure: f32) -> Vec<AvatarMesh> {
        let mut own = pose.clone();
        if let Some(eyes) = &self.parts.eyes {
            eyes.blink(&mut own, closure);
        }
        self.rig.follow(&mut own);
        self.rig.drape(&mut own);
        let posed = own.forward(&self.rig);
        self.drawn(closure)
            .into_iter()
            .map(|drawn| AvatarMesh {
                kind: drawn.kind,
                mesh: posed.deform_mesh(&self.rig, &drawn.mesh),
            })
            .collect()
    }

    /// Merges every static part into one mesh per material.
    fn merge(&self) -> Vec<AvatarMesh> {
        let mut skin = self.charted_body();
        // A winged body's toes (#422): skinned to their own joints, and grown
        // off a foot the body's surface carries on under them.
        for part in &self.parts.feet {
            let mut mesh = part.mesh.clone();
            mesh.set_normals(mesh.vertex_normals());
            mesh.paint(Vec3::ONE);
            let placed =
                mesh.transformed(Mat4::from_translation(self.rig.joints[part.joint].position));
            skin.append(&placed.split_uv_seams());
        }

        if let Some(eyes) = &self.parts.eyes {
            // The lids, into the same draw as the face they sit in — which is
            // the whole of #118's first numeric win. Bound rigidly to their own
            // joints rather than to the head's, so a blink is those four joints
            // rotating and nothing else moves.
            let to_body = Mat4::from_translation(self.rig.joints[eyes.head].position);
            for (lid, joint) in eyes.lids() {
                let mut mesh = lid.clone();
                mesh.set_normals(mesh.vertex_normals());
                mesh.paint(Vec3::ONE);
                let mut placed = mesh.transformed(to_body);
                placed.bind_rigidly(joint as u16);
                skin.append(&placed.split_uv_seams());
            }
        }

        // A beast's parts, each whole on its own joint (#367): drawn with
        // the skin they grow from. A part that carries colours of its own -
        // the inside of a jaw, a tongue - keeps them over the skin.
        if let Some(beast) = &self.parts.beast {
            for (part, joint) in beast.parts() {
                let mut mesh = part.clone();
                mesh.set_normals(mesh.vertex_normals());
                if mesh.colours.is_empty() {
                    mesh.paint(Vec3::ONE);
                }
                let mut placed =
                    mesh.transformed(Mat4::from_translation(self.rig.joints[joint].position));
                placed.bind_rigidly(joint as u16);
                skin.append(&placed.split_uv_seams());
            }
        }

        // A winged body's membranes and digits (#421), already in body space
        // and skinned to the joints they were grown on.
        if let Some(wings) = &self.parts.wings
            && !wings.membrane.is_empty()
        {
            // Its normals are its own: each carried back from the spread
            // wing with its vertex, so a spread membrane shades as the taut
            // sheet it is, whatever its fold did to them.
            let mut mesh = wings.membrane.clone();
            if mesh.normals.is_empty() {
                mesh.set_normals(mesh.vertex_normals());
            }
            mesh.paint(Vec3::ONE);
            skin.append(&mesh.split_uv_seams());
        }

        let mut merged = vec![AvatarMesh {
            kind: MeshKind::Skin,
            mesh: skin,
        }];

        // A beast's fur (#369), in the same draw: one alpha-tested draw
        // whatever grows in it.
        if let Some(fur) = self
            .parts
            .fur
            .as_ref()
            .filter(|fur| fur.mesh.face_count() > 0)
        {
            merged.push(placed_fur(fur));
        }

        // A bird's flight feathers and tail fan (#421), in the same draw: cards
        // cut from the strand mask as fur is, coloured per vertex.
        if let Some(wings) = &self.parts.wings
            && !wings.feathers.is_empty()
        {
            let mut mesh = wings.feathers.clone();
            mesh.set_normals(mesh.vertex_normals());
            match merged.iter_mut().find(|drawn| drawn.kind == MeshKind::Hair) {
                Some(hair) => hair.mesh.append(&mesh),
                None => merged.push(AvatarMesh {
                    kind: MeshKind::Hair,
                    mesh,
                }),
            }
        }

        merged
    }

    /// The body, unwrapped into the atlas and ready to draw.
    fn charted_body(&self) -> PolyMesh {
        let charts = &self.parts.unwrap;
        // Normals over the body's own topology, then gathered through the
        // unwrap. Derived from the unwrapped copy they would split every seam.
        let normals = self.parts.body.vertex_normals();
        let mut mesh = PolyMesh {
            positions: charts.gather(&self.parts.body.positions),
            faces: charts.faces.clone(),
            ..Default::default()
        };
        mesh.set_uvs(charts.uvs.clone());
        mesh.set_normals(charts.gather(&normals));
        mesh.set_skin(charts.gather(&self.parts.weights.vertices));
        if self.parts.tint.len() == self.parts.body.vertex_count() {
            mesh.set_colours(charts.gather(&self.parts.tint));
        } else {
            mesh.paint(Vec3::ONE);
        }
        mesh
    }

    /// Counts what the built avatar costs.
    pub(crate) fn measure(&self) -> Budget {
        let drawn = self.drawn(0.0);
        Budget {
            tris: drawn
                .iter()
                .map(|mesh| mesh.mesh.triangulated().len())
                .sum(),
            meshes: drawn.len(),
            joints: self.rig.len(),
            texture_bytes: [Some(&self.skin), self.cloth.as_ref(), self.finish.as_ref()]
                .into_iter()
                .flatten()
                .map(|map| {
                    map.albedo.len()
                        + map.normal.len()
                        + map.roughness.len()
                        + map.emissive.as_ref().map_or(0, Vec::len)
                })
                .sum(),
        }
    }
}

/// Every attached part's mesh and the zone it belongs to, in one fixed order.
///
/// One walk, used three times — to size the regions, to hand them out, and to
/// bake them. Two hand-written lists in the same order would agree until the
/// first time somebody added a feature to one of them.
fn attached_meshes<'a>(
    feet: &'a [Attached],
    eyes: &'a Option<Eyes>,
    beast: &'a Option<face::beast::BeastFace>,
    wings: &'a Option<crate::wing::WingParts>,
) -> impl Iterator<Item = (&'a PolyMesh, Zone)> {
    feet.iter()
        .map(|part| (&part.mesh, Zone::Extremity(part.limb)))
        .chain(
            eyes.iter()
                .flat_map(|eyes| eyes.lids().map(|(mesh, _)| (mesh, Zone::Head))),
        )
        .chain(
            beast
                .iter()
                .flat_map(|beast| beast.parts().map(|(mesh, _)| (mesh, Zone::Head))),
        )
        .chain(
            wings
                .iter()
                .filter(|wings| !wings.membrane.is_empty())
                .map(|wings| (&wings.membrane, Zone::Chest)),
        )
}

/// How much atlas a part asks for, in the units the body's charts are sized in.
///
/// Its two largest sides, so a long thin ear asks for a long thin region rather
/// than a square one, weighted by the same density the zone earns elsewhere.
fn chart_request(mesh: &PolyMesh, zone: Zone, config: &UvConfig) -> Vec2 {
    let (lo, hi) = mesh.bounds();
    let mut sides = (hi - lo).to_array();
    sides.sort_by(f32::total_cmp);
    let density = match zone {
        Zone::Head => config.head_density,
        Zone::Extremity(_) => config.extremity_density,
        _ => 1.0,
    };
    Vec2::new(sides[2], sides[1]).max(Vec2::splat(1e-4)) * density.sqrt()
}

/// Moves each part's own coordinates into the region reserved for it.
fn place_charts(
    feet: &mut [Attached],
    eyes: &mut Option<Eyes>,
    beast: &mut Option<face::beast::BeastFace>,
    wings: &mut Option<crate::wing::WingParts>,
    reserved: &[Rect],
) {
    let meshes = feet
        .iter_mut()
        .map(|part| &mut part.mesh)
        .chain(eyes.iter_mut().flat_map(Eyes::lids_mut))
        .chain(
            beast
                .iter_mut()
                .flat_map(face::beast::BeastFace::meshes_mut),
        )
        .chain(
            wings
                .iter_mut()
                .filter(|wings| !wings.membrane.is_empty())
                .map(|wings| &mut wings.membrane),
        );
    for (mesh, rect) in meshes.zip(reserved) {
        *mesh = mesh.uvs_within(rect.min, rect.size());
    }
}

/// Every attached part, moved into body space so a painter can reach it,
/// with its mouth channel: empty but for a beast's jaw and tongue (#368).
///
/// The parts are built in their joint's local space, which is what lets a
/// renderer parent them; a texel, though, has to say where on the *body* it
/// sits, because that is what the complexion is a function of.
pub(crate) fn attached_in_body(
    rig: &Rig,
    feet: &[Attached],
    eyes: &Option<Eyes>,
    beast: &Option<face::beast::BeastFace>,
    wings: &Option<crate::wing::WingParts>,
) -> Vec<(PolyMesh, Zone, Vec<f32>)> {
    let mut placed = Vec::new();
    if let Some(eyes) = eyes {
        // Head-local, like a feature and unlike an extremity, so the head's own
        // joint is what carries them into body space. The lid JOINT is not the
        // right transform here: a texel has to say where on the body it sits,
        // and at rest a lid joint and the head agree about that anyway.
        let to_body = Mat4::from_translation(rig.joints[eyes.head].position);
        for (mesh, _) in eyes.lids() {
            placed.push((mesh.transformed(to_body), Zone::Head, Vec::new()));
        }
    }
    for part in feet {
        let to_body = Mat4::from_translation(rig.joints[part.joint].position);
        placed.push((
            part.mesh.transformed(to_body),
            Zone::Extremity(part.limb),
            Vec::new(),
        ));
    }
    // A beast's parts about their own joints (#367), the jaw and the tongue
    // with the inside of the mouth marked (#368).
    if let Some(beast) = beast {
        for ((mesh, joint), mouth) in beast.parts().zip(beast.mouths()) {
            let to_body = Mat4::from_translation(rig.joints[joint].position);
            placed.push((mesh.transformed(to_body), Zone::Head, mouth));
        }
    }
    // A winged body's membranes, in body space already (#421).
    if let Some(wings) = wings
        && !wings.membrane.is_empty()
    {
        placed.push((wings.membrane.clone(), Zone::Chest, Vec::new()));
    }
    placed
}

/// The joint a beast's declared head is framed on: the head joint standing
/// where the declaration's origin is, the cranium's (#367).
fn cranium(rig: &Rig, head: &crate::plan::BeastHead) -> Option<usize> {
    rig.in_zone(Zone::Head).into_iter().min_by(|&a, &b| {
        let off = |joint: usize| rig.joints[joint].position.distance(head.origin);
        off(a).total_cmp(&off(b))
    })
}

/// A default humanoid, for tools with nothing better to show.
#[must_use]
pub fn demo() -> Option<Avatar> {
    Avatar::build(&AvatarRecord::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Archetype, QuadrupedParams};

    fn biped(seed: i64) -> Avatar {
        let mut record = AvatarRecord::new("Built", Archetype::default());
        record.reroll(seed);
        Avatar::build(&record).expect("a biped builds")
    }

    fn quadruped() -> Avatar {
        let record = AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
        Avatar::build(&record).expect("a quadruped builds")
    }

    #[test]
    fn a_mouth_is_shut_at_rest_and_parts_when_the_jaw_opens() {
        // The lips are two edges that meet, not one sheet. How far an open jaw
        // takes each is `human::tests`' to hold.
        use glam::Quat;

        let lips = &crate::human::template::Template::get().lips.met;
        for seed in [1i64, 3, 7, 21, 33] {
            let avatar = biped(seed);
            let body = &avatar.parts.body.positions;
            let mut pose = Pose::rest(&avatar.rig);
            pose.rotations[crate::human::JAW] = Quat::from_rotation_x(20f32.to_radians());
            let open = pose
                .forward(&avatar.rig)
                .deform(&avatar.rig, body, &avatar.parts.weights);
            let widest = |points: &[Vec3]| {
                lips.iter()
                    .map(|&(upper, lower, _)| {
                        points[upper as usize].distance(points[lower as usize])
                    })
                    .fold(0.0f32, f32::max)
            };
            let (shut, parted) = (widest(body), widest(&open));
            assert!(
                shut < 0.004,
                "seed {seed}: the lips stand {shut} m apart at rest"
            );
            assert!(
                parted > 0.02,
                "seed {seed}: an open jaw parts the lips by {parted} m"
            );
        }
    }

    #[test]
    fn every_drawn_mesh_is_skinned_mapped_and_consistent() {
        // The whole point of the type: what comes out is drawable without the
        // caller having to assemble anything.
        for avatar in [biped(1), quadruped()] {
            let drawn = avatar.drawn(0.0);
            assert!(!drawn.is_empty());
            for part in &drawn {
                let mesh = &part.mesh;
                assert!(mesh.channels_are_consistent(), "{:?}", part.kind);
                assert_eq!(mesh.skin.len(), mesh.vertex_count(), "{:?}", part.kind);
                assert_eq!(mesh.uvs.len(), mesh.vertex_count(), "{:?}", part.kind);
                assert_eq!(mesh.normals.len(), mesh.vertex_count(), "{:?}", part.kind);
                assert_eq!(mesh.colours.len(), mesh.vertex_count(), "{:?}", part.kind);
                for influences in &mesh.skin {
                    assert!(
                        influences
                            .iter()
                            .all(|i| (i.joint as usize) < avatar.rig.len()),
                        "{:?} names a joint that does not exist",
                        part.kind
                    );
                    let total: f32 = influences.iter().map(|i| i.weight).sum();
                    assert!(
                        (total - 1.0).abs() < 1e-3,
                        "{:?} is unnormalised",
                        part.kind
                    );
                }
            }
        }
    }

    #[test]
    fn a_quadruped_is_bare_and_a_biped_is_dressed() {
        // A body wears what its plan's anatomy is built for (#365).
        let beast = quadruped();
        assert!(beast.cloth.is_none(), "a quadruped got dressed");
        assert!(
            !beast.meshes.iter().any(|m| m.kind != MeshKind::Skin),
            "a quadruped should be skin and eyes only"
        );

        let person = biped(1);
        assert!(person.cloth.is_some());
        for kind in [MeshKind::Skin, MeshKind::Cloth, MeshKind::Hair] {
            assert!(
                person.meshes.iter().any(|m| m.kind == kind),
                "a person has no {}",
                kind.name()
            );
        }
    }

    #[test]
    fn nothing_human_is_worn_by_or_painted_on_a_beast() {
        // #365: a beast is the same whatever hair and clothes its record asks for.
        let record = AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
        let mut person = AvatarRecord::new("Person", Archetype::default());
        person.reroll(3);
        let mut hairy = record.clone();
        hairy.hair = person.hair.clone();
        hairy.outfit = person.outfit.clone();
        let plain = Avatar::build(&record).expect("builds");
        let asked = Avatar::build(&hairy).expect("builds");
        assert_eq!(plain.meshes, asked.meshes);
        assert!(
            plain.skin.albedo == asked.skin.albedo,
            "a scalp's hair was painted on a beast"
        );
        // The person it came from does carry it, or this proved nothing.
        let painted = Avatar::build(&person).expect("builds");
        let bald = Avatar::build_with(
            &person,
            &AvatarConfig {
                hair: Some(HairRecord::bald()),
                ..AvatarConfig::default()
            },
        )
        .expect("builds");
        assert!(painted.skin.albedo != bald.skin.albedo);
    }

    /// The faces of the skin's draw.
    fn skin_faces(avatar: &Avatar) -> std::collections::HashSet<Vec<[u32; 3]>> {
        // By where their corners lie on the chart, and on which side of the body:
        // a body numbers only the points it draws, and what is strapped on
        // presses into bare skin where a sleeve would take it.
        let skin = avatar
            .meshes
            .iter()
            .find(|mesh| mesh.kind == MeshKind::Skin)
            .expect("a body draws skin");
        let mesh = &skin.mesh;
        let place = |&at: &u32| {
            let (at, uv) = (mesh.positions[at as usize], mesh.uvs[at as usize]);
            [uv.x.to_bits(), uv.y.to_bits(), u32::from(at.x > 1.0e-4)]
        };
        mesh.faces
            .iter()
            .map(|face| face.iter().map(place).collect())
            .collect()
    }

    #[test]
    fn a_dressed_body_does_not_draw_the_skin_under_its_clothes() {
        // #46: clothes take skin away and add none, and the more they cover the
        // more they take.
        for seed in [1i64, 7, 42] {
            let mut record = AvatarRecord::new("Built", Archetype::default());
            record.reroll(seed);
            record.outfit.top.style = "tee".to_owned();
            record.outfit.trousers.style = "jeans".to_owned();
            record.outfit.over.style = crate::dress::NONE.to_owned();
            record.outfit.trousers.length = 1.0;
            let build = |sleeve: f32, dressed: bool| {
                let mut record = record.clone();
                record.outfit.top.length = sleeve;
                let config = AvatarConfig {
                    dressed,
                    atlas: 64,
                    ..AvatarConfig::default()
                };
                skin_faces(&Avatar::build_with(&record, &config).expect("a biped builds"))
            };
            let (long, short, bare) = (build(1.0, true), build(0.0, true), build(1.0, false));
            assert!(
                short.is_subset(&bare),
                "seed {seed}: clothes drew skin of their own"
            );
            assert!(
                long.is_subset(&short),
                "seed {seed}: a longer sleeve bared skin"
            );
            let (sleeves, clothes) = (short.len() - long.len(), bare.len() - short.len());
            println!("seed {seed}: sleeves hide {sleeves} faces, the rest {clothes}");
            assert!(
                sleeves > 200,
                "seed {seed}: the sleeves hide {sleeves} faces"
            );
            assert!(
                clothes > 1_000,
                "seed {seed}: the clothes hide {clothes} faces"
            );
        }
    }

    #[test]
    fn a_body_built_undressed_keeps_every_face_of_its_skin() {
        // What `AvatarConfig::dressed` is for: a dressed body does not draw the
        // skin under its clothes, so dropping the cloth draw does not undress
        // it, it holes it.
        let mut record = AvatarRecord::new("Built", Archetype::default());
        record.reroll(4);
        let undressed = Avatar::build_with(
            &record,
            &AvatarConfig {
                dressed: false,
                ..Default::default()
            },
        )
        .expect("a biped builds");
        assert!(undressed.cloth.is_none());
        assert!(!undressed.meshes.iter().any(|m| m.kind == MeshKind::Cloth));
        assert_eq!(
            skin_faces(&undressed).len(),
            undressed.parts.body.face_count(),
            "an undressed body misses some of its skin"
        );
    }

    #[test]
    fn suppressing_the_covered_skin_leaves_no_vertex_behind() {
        // A dropped face leaves its corners in the list, each with a position, a
        // chart coordinate, a normal and four influences that nothing draws.
        let avatar = biped(7);
        let skin = &avatar.meshes[0].mesh;
        assert!(skin.channels_are_consistent());
        let mut used = vec![false; skin.vertex_count()];
        for &corner in skin.faces.iter().flatten() {
            used[corner as usize] = true;
        }
        assert!(
            used.iter().all(|&used| used),
            "{} of {} skin vertices are used by no face",
            used.iter().filter(|&&used| !used).count(),
            used.len()
        );
    }

    #[test]
    fn materials_are_merged_to_one_mesh_each() {
        let avatar = biped(7);
        let mut kinds: Vec<MeshKind> = avatar.drawn(0.0).iter().map(|m| m.kind).collect();
        let all = kinds.len();
        kinds.sort_unstable();
        kinds.dedup();
        // One draw per material, with no exception.
        assert_eq!(all, kinds.len(), "{kinds:?} out of {all} draws");
        assert!(kinds.contains(&MeshKind::Hair));
        assert!(kinds.contains(&MeshKind::Cloth));
        assert!(kinds.contains(&MeshKind::Eye));
    }

    #[test]
    fn hair_runs_from_its_roots_colour_to_its_tips() {
        // A head of hair in one colour reads as a helmet.
        let mut record = AvatarRecord::new("Built", Archetype::default());
        record.reroll(3);
        record.hair.scalp.style = crate::hair::ScalpStyle::Crop;
        (record.hair.scalp.roots, record.hair.scalp.tips) = ([0.10; 3], [0.60; 3]);
        let avatar = Avatar::build(&record).expect("a biped builds");
        let hair = avatar.meshes.iter().find(|m| m.kind == MeshKind::Hair);
        let shades: Vec<f32> = hair
            .expect("a biped has hair")
            .mesh
            .colours
            .iter()
            .map(|colour| colour.y)
            .collect();
        let low = shades.iter().copied().fold(f32::MAX, f32::min);
        let high = shades.iter().copied().fold(f32::MIN, f32::max);
        println!("shades {low}..{high}");
        assert!(high - low > 0.3, "the locks span only {low}..{high}");
    }

    #[test]
    fn the_budget_counts_what_is_actually_drawn() {
        let avatar = biped(11);
        let drawn = avatar.drawn(0.0);
        assert_eq!(avatar.budget.meshes, drawn.len());
        assert_eq!(
            avatar.budget.tris,
            drawn
                .iter()
                .map(|m| m.mesh.triangulated().len())
                .sum::<usize>()
        );
        assert_eq!(avatar.budget.joints, avatar.rig.len());
        // Three RGBA8 maps for the skin, at the configured size, for the cloth,
        // no larger, and for the finishes of what else is worn, and the glow of
        // whichever of them has one. A map may carry its smaller copies, which
        // are a third more.
        let side = AvatarConfig::default().atlas;
        let cloth = avatar.cloth.as_ref().expect("a dressed biped");
        assert!(cloth.width <= side && cloth.height <= side);
        assert_eq!((avatar.skin.width, avatar.skin.height), (side, side));
        let bytes = [Some(&avatar.skin), Some(cloth), avatar.finish.as_ref()]
            .into_iter()
            .flatten()
            .map(|map| {
                let glow = map.emissive.as_ref().map_or(0, Vec::len);
                (map.width * map.height) as usize * 4 * 3 + glow
            })
            .sum::<usize>();
        let counted = avatar.budget.texture_bytes;
        assert!(
            (bytes..=bytes * 4 / 3 + 64).contains(&counted),
            "{counted} bytes of texture against {bytes}"
        );
    }

    #[test]
    fn a_blink_moves_the_lids_and_leaves_the_globes_alone() {
        // Through `posed` rather than `eyes_at`, because a blink is a POSE now
        // (#118) and `eyes_at` returns the globes whatever it is passed. The
        // lids are inside the skin's own draw, so the mesh this reads for them
        // is the one the face is in.
        let avatar = biped(5);
        let at = |closure: f32| {
            let pose = Pose::rest(&avatar.rig);
            avatar
                .posed(&pose, closure)
                .into_iter()
                .map(|m| (m.kind, m.mesh))
                .collect::<Vec<_>>()
        };
        let open = at(0.0);
        let shut = at(1.0);
        assert_eq!(open.len(), 4, "the lids are still a draw of their own");
        let globes = open.iter().position(|(kind, _)| *kind == MeshKind::Eye);
        let globes = globes.expect("a biped has eye globes");
        assert_eq!(
            open[globes].1, shut[globes].1,
            "the globes moved during a blink"
        );
        let skin = open
            .iter()
            .position(|(kind, _)| *kind == MeshKind::Skin)
            .expect("a body has skin");
        assert_ne!(open[skin].1, shut[skin].1, "the lids did not move");
    }

    #[test]
    fn a_glance_moves_the_globes_and_leaves_the_head_alone() {
        // **The integration half of #235.** `Eyes::look` writing a rotation
        // onto a joint proves nothing on its own: the globes must be BOUND to
        // those joints for the pose to reach the drawn mesh, and before this
        // both were bound rigidly to the head. Each globe is bound before the
        // pair is appended into one mesh, so the binding has to survive that
        // append — which is precisely the step a single `bind_rigidly` over the
        // finished pair would have flattened.
        let avatar = biped(7);
        let eyes = avatar.parts.eyes.as_ref().expect("a biped has eyes");
        let head = avatar.rig.joints[eyes.head].position;

        let globes_of = |target: Vec3| {
            let mut pose = Pose::rest(&avatar.rig);
            eyes.look(&avatar.rig, &mut pose, target);
            avatar
                .posed(&pose, 0.0)
                .into_iter()
                .find(|m| m.kind == MeshKind::Eye)
                .expect("a biped draws its globes")
                .mesh
        };
        let ahead = globes_of(head + Vec3::new(0.0, 0.0, 3.0));
        let aside = globes_of(head + Vec3::new(1.2, 0.0, 3.0));

        let moved = ahead
            .positions
            .iter()
            .zip(&aside.positions)
            .map(|(a, b)| a.distance(*b))
            .fold(0.0f32, f32::max);
        println!("a glance moved a globe vertex {:.2} mm", moved * 1000.0);
        assert!(
            moved > 0.001,
            "a glance moved the globes {:.3} mm — the pose is not reaching the mesh, so the \
             baked iris is still welded to the skull",
            moved * 1000.0
        );

        // And it is the GLOBES that moved rather than the whole head: the skin
        // is untouched by a glance, which is the difference between looking and
        // turning to look.
        let skin_of = |target: Vec3| {
            let mut pose = Pose::rest(&avatar.rig);
            eyes.look(&avatar.rig, &mut pose, target);
            avatar
                .posed(&pose, 0.0)
                .into_iter()
                .find(|m| m.kind == MeshKind::Skin)
                .expect("a body has skin")
                .mesh
        };
        assert_eq!(
            skin_of(head + Vec3::new(0.0, 0.0, 3.0)).positions,
            skin_of(head + Vec3::new(1.2, 0.0, 3.0)).positions,
            "a glance moved the face as well as the eyes"
        );
    }

    #[test]
    fn a_posed_lid_lands_where_the_rebuilt_one_did() {
        // **The equivalence #118's lid slice rests on.** A joint sitting exactly
        // on its eye's pivot skins by `T(p) · R · T(−p)`, which is what
        // `Eye::lid_transform` computes — so binding a shell to that joint and
        // rotating it by `Eye::lid_rotation` has to reproduce, vertex for
        // vertex, the geometry the old rebuild handed over. If that ever stops
        // being true the lids will still draw and will simply be in the wrong
        // place, which is exactly the kind of defect a render flatters.
        //
        // Asserted against the transform rather than against remembered
        // positions: the shells' own shape is free to change.
        let avatar = biped(5);
        let eyes = avatar.parts.eyes.as_ref().expect("a biped has eyes");
        let origin = avatar.rig.joints[eyes.head].position;
        for closure in [0.0, 0.35, 1.0] {
            let mut pose = Pose::rest(&avatar.rig);
            eyes.blink(&mut pose, closure);
            let posed = pose.forward(&avatar.rig);
            for (eye, upper) in [
                (&eyes.left, true),
                (&eyes.left, false),
                (&eyes.right, true),
                (&eyes.right, false),
            ] {
                let (lid, joint) = if upper {
                    (&eye.upper_lid, eye.upper_joint)
                } else {
                    (&eye.lower_lid, eye.lower_joint)
                };
                let joint = joint.expect("a built pair is rigged");
                let rebuilt = lid.transformed(eye.lid_transform(closure, upper));
                let skinning =
                    Mat4::from_rotation_translation(posed.rotations[joint], posed.positions[joint])
                        * Mat4::from_translation(-avatar.rig.joints[joint].position);
                for (source, expected) in lid.positions.iter().zip(&rebuilt.positions) {
                    let drawn = skinning.transform_point3(*source + origin);
                    assert!(
                        (drawn - (*expected + origin)).length() < 1e-5,
                        "at closure {closure} a posed lid vertex landed {:.4} mm from the \
                         rebuilt one",
                        (drawn - (*expected + origin)).length() * 1000.0
                    );
                }
            }
        }
    }

    #[test]
    fn a_lid_joint_is_a_marker_and_holds_its_own_lid_alone() {
        // #136: a lid joint is a hinge inside the head, so nothing asking what
        // lies under a point may find one, and it holds the skin of its lid and
        // none of the cheek.
        let avatar = biped(5);
        let eyes = avatar.parts.eyes.as_ref().expect("a biped has eyes");
        let head = avatar.rig.joints[eyes.head].position;
        let mut held = 0;
        for eye in [&eyes.left, &eyes.right] {
            let pivot = head + eye.pivot;
            for joint in [eye.upper_joint, eye.lower_joint] {
                let joint = joint.expect("a built pair is rigged");
                assert!(avatar.rig.joints[joint].marker, "lid {joint} is no marker");
                assert!(!avatar.rig.surfaced().any(|surfaced| surfaced == joint));
                let vertices = &avatar.parts.weights.vertices;
                for (at, influences) in avatar.parts.body.positions.iter().zip(vertices) {
                    if influences
                        .iter()
                        .any(|held| held.joint as usize == joint && held.weight > 0.0)
                    {
                        held += 1;
                        let far = at.distance(pivot);
                        assert!(far < 0.035, "lid {joint} holds skin {far} m from its eye");
                    }
                }
            }
        }
        assert!(held > 40, "the lids hold {held} vertices");
    }

    #[test]
    fn posing_moves_every_mesh_together() {
        use glam::Quat;

        let avatar = biped(13);
        let mut pose = Pose::rest(&avatar.rig);
        pose.translation = Vec3::new(0.0, 0.5, 0.0);
        pose.rotations.fill(Quat::IDENTITY);

        for (rest, moved) in avatar.drawn(0.0).iter().zip(avatar.posed(&pose, 0.0)) {
            assert_eq!(rest.kind, moved.kind);
            for (before, after) in rest.mesh.positions.iter().zip(&moved.mesh.positions) {
                assert!(
                    (*after - *before - Vec3::new(0.0, 0.5, 0.0)).length() < 1e-3,
                    "{:?} did not travel with the body",
                    rest.kind
                );
            }
        }
    }

    /// A body whose every region is styled `None`: the record's way of saying
    /// bald.
    fn bald() -> Avatar {
        let record = AvatarRecord::new("Bald", Archetype::default());
        Avatar::build_with(
            &record,
            &AvatarConfig {
                hair: Some(HairRecord::bald()),
                ..Default::default()
            },
        )
        .expect("builds")
    }

    #[test]
    fn a_hair_override_replaces_the_record_and_nothing_else() {
        let mut record = AvatarRecord::new("Built", Archetype::default());
        record.reroll(6);
        let mut asked = record.clone();
        asked.hair = AvatarRecord::default().hair;
        asked.hair.scalp.style = crate::hair::ScalpStyle::Braids { rows: 0.5 };
        assert_ne!(asked.hair, record.hair);
        let config = AvatarConfig {
            hair: Some(asked.hair.clone()),
            ..AvatarConfig::default()
        };
        let own = Avatar::build(&record).expect("builds");
        let overridden = Avatar::build_with(&record, &config).expect("builds");
        let written = Avatar::build(&asked).expect("builds");
        assert_eq!(overridden.meshes, written.meshes);
        assert!(overridden.skin.albedo == written.skin.albedo);
        assert_eq!(overridden.rig, own.rig);
        for (new, old) in overridden.meshes.iter().zip(&own.meshes) {
            assert_eq!(new.kind, old.kind);
            assert_eq!(new.mesh == old.mesh, new.kind != MeshKind::Hair);
        }
    }

    #[test]
    fn a_record_that_asks_for_no_hair_grows_none() {
        // "No hair" is a style rather than a length (#202): a length of zero is
        // short hair, and none is none.
        let bald = bald();
        let drawn: Vec<MeshKind> = bald.drawn(0.0).iter().map(|item| item.kind).collect();
        assert!(
            !drawn.contains(&MeshKind::Hair),
            "no hair was grown and one was still drawn: {drawn:?}"
        );

        let mut haired = AvatarRecord::new("Haired", Archetype::default());
        haired.hair.scalp.style = crate::hair::ScalpStyle::Crop;
        let haired = Avatar::build(&haired).expect("builds");
        assert!(
            bald.budget.meshes < haired.budget.meshes,
            "a bald body costs {} draws against a haired body's {}, so the hair's \
             draw call did not go with it",
            bald.budget.meshes,
            haired.budget.meshes
        );
        assert!(
            bald.budget.tris < haired.budget.tris,
            "a bald body costs {} triangles against a haired body's {}",
            bald.budget.tris,
            haired.budget.tris
        );
    }

    #[test]
    fn building_is_reproducible() {
        let mut record = AvatarRecord::new("Built", Archetype::default());
        record.reroll(23);
        let once = Avatar::build(&record).expect("builds");
        let twice = Avatar::build(&record).expect("builds");
        assert_eq!(once.meshes, twice.meshes);
        assert_eq!(once.budget, twice.budget);
    }

    /// Everything a renderer reads survives a worker boundary, and the
    /// intermediates deliberately do not.
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn a_built_avatar_crosses_a_worker_boundary_drawable() {
        let mut record = AvatarRecord::new("Sent", Archetype::default());
        record.reroll(23);
        let built = Avatar::build_with(
            &record,
            &AvatarConfig {
                atlas: 64,
                ..AvatarConfig::default()
            },
        )
        .expect("builds");

        // Round-tripped through JSON: the worker's own msgpack is proved on
        // the tolerant decodes, `a_body_from_a_newer_build_decodes_and_moves`,
        // where the two codecs can differ.
        let wire = serde_json::to_string(&built).expect("serialises");
        let back: Avatar = serde_json::from_str(&wire).expect("deserialises");

        // What a renderer draws.
        assert_eq!(back.meshes, built.meshes, "geometry must survive");
        assert_eq!(back.rig, built.rig, "the rig must survive");
        assert_eq!(back.budget, built.budget);
        assert_eq!(back.skin.width, built.skin.width);
        assert_eq!(
            back.skin.albedo, built.skin.albedo,
            "the atlas must survive"
        );
        assert_eq!(back.skin.mip_level_count, built.skin.mip_level_count);
        // What it queries: eyes blink, and every attachment is fitted to the
        // measured surface.
        assert_eq!(back.parts.eyes, built.parts.eyes, "eyes must survive");
        assert_eq!(
            back.parts.surface, built.parts.surface,
            "the measured surface must survive"
        );

        // And what it does not: the merge's own inputs are dropped, which is
        // the whole reason the payload is affordable.
        assert!(
            back.parts.body.positions.is_empty(),
            "the un-charted body mesh rode along and doubled the payload"
        );
        assert!(back.parts.zones.is_empty());
    }

    #[test]
    fn a_shape_build_is_the_same_body_on_a_smaller_atlas() {
        // What lets a test read shape from `build_for_shape`: everything but the
        // atlas is `build`'s, for a person and a beast.
        let mut person = AvatarRecord::new("Built", Archetype::default());
        person.reroll(7);
        let beast =
            AvatarRecord::rolled("Beast", Archetype::Quadruped(QuadrupedParams::default()), 7);
        for record in [person, beast] {
            let full = Avatar::build(&record).expect("builds");
            let shape = Avatar::build_for_shape(&record).expect("builds");
            assert_eq!(full.rig, shape.rig);
            assert_eq!(full.meshes, shape.meshes);
            assert_eq!(full.far_hair, shape.far_hair);
            assert_eq!(full.parts, shape.parts);
            assert_eq!(
                Budget {
                    texture_bytes: 0,
                    ..full.budget
                },
                Budget {
                    texture_bytes: 0,
                    ..shape.budget
                }
            );
        }
    }

    /// #419: a kind of mesh a newer build added draws as skin, bare or carrying
    /// content, through both codecs a sent body crosses by.
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn every_kind_of_mesh_reads_back_and_one_this_build_does_not_know_is_skin() {
        use crate::tolerant::{round_trips, through_both, unknowns};
        round_trips(&[
            MeshKind::Skin,
            MeshKind::Hair,
            MeshKind::Cloth,
            MeshKind::Eye,
        ]);
        for unknown in unknowns() {
            assert_eq!(
                through_both::<MeshKind>(&unknown),
                MeshKind::Skin,
                "{unknown}"
            );
        }
    }

    /// A body a newer build sent, carrying names this build has never heard of,
    /// still crosses a worker boundary and is posed on this side (#419).
    ///
    /// A main thread and its worker can be different releases, so the release
    /// that adds a kind of head, foot or trunk, a zone, a role or a draw is read
    /// by builds that predate it. Each name reads as its type's documented
    /// fallback, through JSON and through the worker's own msgpack
    /// (`to_vec_named`), whether the name comes bare or carrying content, and a
    /// key this build has no field for is passed over. What it declares it
    /// stands on survives, so a newer body's drooping wing is never a leg here.
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn a_body_from_a_newer_build_decodes_and_moves() {
        use crate::anim::{Driver, Inputs, level_ground};
        let config = AvatarConfig {
            atlas: 64,
            ..AvatarConfig::default()
        };
        let beast =
            AvatarRecord::rolled("Sent", Archetype::Quadruped(QuadrupedParams::default()), 5);
        let built = Avatar::build_with(&beast, &config).expect("builds");
        let mut wire = serde_json::to_value(&built).expect("serialises");
        let tail = built.rig.in_zone(Zone::Tail);
        assert!(tail.len() >= 3, "the premise: a tail to retag");
        {
            let rig = &mut wire["rig"];
            rig["anatomy"]["head"] = serde_json::json!("beak");
            rig["anatomy"]["trunk"] = serde_json::json!({ "keel": 2 });
            rig["anatomy"]["feet"] = serde_json::json!("talons");
            rig["anatomy"]["wings"] = serde_json::json!(3);
            rig["joints"][tail[0]]["zone"] = serde_json::json!("wing");
            rig["joints"][tail[1]]["zone"] = serde_json::json!({ "pinion": "foreLeft" });
            rig["joints"][tail[2]]["zone"] = serde_json::json!({ "extremity": "wingLeft" });
            rig["joints"][tail[2]]["role"] = serde_json::json!("Feather");
            rig["flight"] = serde_json::json!({ "span": 1.5 });
        }
        let mut membrane = wire["meshes"][0].clone();
        membrane["kind"] = serde_json::json!("Membrane");
        wire["meshes"]
            .as_array_mut()
            .expect("a list of meshes")
            .push(membrane);

        let json: Avatar = serde_json::from_str(&wire.to_string()).expect("JSON reads it");
        let packed = rmp_serde::to_vec_named(&wire).expect("msgpack writes it");
        let msgpack: Avatar = rmp_serde::from_slice(&packed).expect("msgpack reads it");
        assert_eq!(json.rig, msgpack.rig);
        assert_eq!(json.meshes, msgpack.meshes);

        let rig = &msgpack.rig;
        assert_eq!(rig.anatomy.head, crate::HeadKind::Beast);
        assert_eq!(rig.anatomy.trunk, crate::TrunkKind::Beast);
        assert_eq!(rig.anatomy.feet, crate::FootKind::Beast);
        assert_eq!(rig.anatomy.legs, built.rig.anatomy.legs);
        for &joint in &tail[..3] {
            assert_eq!(rig.joints[joint].zone, Zone::FALLBACK);
        }
        assert_eq!(rig.joints[tail[2]].role, crate::Role::Deform);
        assert_eq!(rig.ground_contacts(), built.rig.ground_contacts());
        assert_eq!(msgpack.meshes.len(), built.meshes.len() + 1);
        assert_eq!(
            msgpack.meshes.last().map(|mesh| mesh.kind),
            Some(MeshKind::Skin)
        );
        assert_eq!(msgpack.meshes[..built.meshes.len()], built.meshes[..]);

        // And it moves: a few seconds of walking off, every frame posed.
        let mut driver = Driver::seeded(7);
        let step = 1.0 / 60.0;
        for frame in 0..180 {
            let speed = if frame < 60 { 0.0 } else { 1.2 };
            let driven = driver
                .drive(
                    rig,
                    &Inputs {
                        delta: step,
                        velocity: glam::Vec3::Z * speed,
                        at: glam::Vec3::Z * speed * step * frame as f32,
                        ..Inputs::default()
                    },
                    level_ground,
                )
                .expect("an unheld body is posed every frame");
            let posed = driven.pose.forward(rig);
            assert!(
                posed.positions.iter().all(|at| at.is_finite()),
                "frame {frame} posed a joint nowhere"
            );
        }

        // **A winged body's motion facts cross too** (#424): its kinship, its
        // gaits and how low its folded wing hangs, through msgpack as they
        // were built, a key a newer build adds to them passed over; and a rig
        // sent from before them, which has none, decodes with none, reads its
        // family off its stance, and is still driven.
        let mut params = crate::WingedParams::default();
        (params.beak_length, params.beak_hook, params.facial_disc) = (1.0, -1.0, -1.0);
        let crow = Avatar::build_with(
            &AvatarRecord::new("Crow", Archetype::Winged(params)),
            &config,
        )
        .expect("builds");
        let wings = crow.rig.wings.as_ref().expect("wings");
        let (kinship, gaits, low) = (wings.kinship, wings.gaits, wings.low);
        assert_eq!(
            kinship,
            Some(crate::Kinship::pure(crate::WingedFamily::Bird))
        );
        assert!(gaits.bob > 0.0 && gaits.hops_from.is_some() && low.is_some());
        let mut wire = serde_json::to_value(&crow).expect("serialises");
        wire["rig"]["wings"]["gaits"]["flaps"] = serde_json::json!(2);
        wire["rig"]["wings"]["kinship"]["perches"] = serde_json::json!(true);
        let packed = rmp_serde::to_vec_named(&wire).expect("msgpack writes it");
        let sent: Avatar = rmp_serde::from_slice(&packed).expect("msgpack reads it");
        let wings = sent.rig.wings.as_ref().expect("wings");
        assert_eq!(
            (wings.kinship, wings.gaits, wings.low),
            (kinship, gaits, low)
        );
        for key in ["kinship", "gaits", "low"] {
            wire["rig"]["wings"]
                .as_object_mut()
                .expect("wings are a map")
                .remove(key);
        }
        let packed = rmp_serde::to_vec_named(&wire).expect("msgpack writes it");
        let older: Avatar = rmp_serde::from_slice(&packed).expect("msgpack reads it");
        let rig = &older.rig;
        let wings = rig.wings.as_ref().expect("wings");
        assert_eq!(
            (wings.kinship, wings.gaits, wings.low),
            (None, crate::wing::Gaits::default(), None)
        );
        assert_eq!(
            wings.kinship(rig),
            crate::Kinship::pure(crate::WingedFamily::Bird)
        );
        let mut driver = Driver::seeded(7);
        let mut moved = 0.0f32;
        for frame in 0..180 {
            let speed = if frame < 60 { 0.0 } else { 0.8 };
            let driven = driver
                .drive(
                    rig,
                    &Inputs {
                        delta: step,
                        velocity: glam::Vec3::Z * speed,
                        at: glam::Vec3::Z * speed * step * frame as f32,
                        ..Inputs::default()
                    },
                    level_ground,
                )
                .expect("an unheld body is posed every frame");
            let posed = driven.pose.forward(rig);
            assert!(
                posed.positions.iter().all(|at| at.is_finite()),
                "a crow from before W5, frame {frame}, posed a joint nowhere"
            );
            for (at, joint) in posed.positions.iter().zip(&rig.joints) {
                moved = moved.max(at.distance(joint.position));
            }
        }
        assert!(moved > 0.01, "a crow from before W5 never moved: {moved}");
    }

    /// A beast's whiskers and what it wears are drawn on the far side of a worker
    /// boundary too (#385, #402). The eyes' draw is built per call, so it reads them
    /// where the body is drawn, and they had stayed behind in `parts.beast`:
    /// every browser drew a cat with no whiskers and a unicorn with no horn. Every
    /// kind crosses, and what rides the jaw goes on riding it over there, where the
    /// jaw's own part is not. A person carries none and writes no such key.
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn a_sent_beast_keeps_its_whiskers_and_its_horn() {
        let mut params = crate::QuadrupedParams::default();
        params.set_kind(crate::Family::Horse, None, 0.0);
        params.whiskers = 1.0;
        params.ornaments.horn = Some(crate::Ornament::UNICORN);
        let config = AvatarConfig {
            atlas: 64,
            ..AvatarConfig::default()
        };
        let beast = AvatarRecord::new("Sent", Archetype::Quadruped(params));
        let built = Avatar::build_with(&beast, &config).expect("builds");
        let bare_faces = built.parts.eyes.as_ref().map_or(0, |eyes| {
            eyes.left.globe.face_count() + eyes.right.globe.face_count()
        });
        let here = built.eyes_at(0.0);
        assert!(
            here[0].mesh.face_count() > bare_faces,
            "the premise: this beast wears something in the eyes' draw"
        );
        let wire = serde_json::to_string(&built).expect("serialises");
        let back: Avatar = serde_json::from_str(&wire).expect("deserialises");
        assert_eq!(back.eyes_at(0.0), here, "the far side draws them too");
        assert!(
            back.parts.beast.is_none(),
            "the premise: the jaw stayed behind"
        );

        // Every kind, one at a time, drawn the same on the far side, shut and with
        // its mouth open on the joint that came over with it.
        for kind in crate::OrnamentKind::ALL {
            let mut params = params;
            params.whiskers = -1.0;
            params.ornaments = crate::Ornaments::default();
            params.ornaments.wear(kind, true);
            let beast = AvatarRecord::new("Sent", Archetype::Quadruped(params));
            let built = Avatar::build_with(&beast, &config).expect("builds");
            let here = built.eyes_at(0.0);
            assert!(
                here[0].mesh.face_count() > bare_faces,
                "{kind:?} drew nothing"
            );
            let wire = serde_json::to_string(&built).expect("serialises");
            let back: Avatar = serde_json::from_str(&wire).expect("deserialises");
            assert_eq!(back.eyes_at(0.0), here, "{kind:?} stayed behind");
            let mut open = crate::anim::Pose::rest(&built.rig);
            built
                .parts
                .beast
                .as_ref()
                .expect("a beast")
                .jaw
                .pose(&mut open, 1.0, 0.0);
            let eyes = |avatar: &Avatar| {
                avatar
                    .posed(&open, 0.0)
                    .into_iter()
                    .find(|mesh| mesh.kind == MeshKind::Eye)
                    .expect("an eyes' draw")
                    .mesh
                    .positions
            };
            assert_eq!(
                eyes(&back),
                eyes(&built),
                "{kind:?} opens differently there"
            );
            if kind.rides_the_jaw() {
                assert_ne!(
                    back.parts
                        .adornments
                        .as_ref()
                        .and_then(|worn| worn.jaw_joint),
                    None,
                    "{kind:?} lost its joint"
                );
            }
        }

        let person = AvatarRecord::new("Sent", Archetype::default());
        let built = Avatar::build_with(&person, &config).expect("builds");
        let wire = serde_json::to_string(&built).expect("serialises");
        assert!(!wire.contains("adornments"), "a person's payload grew");
        let back: Avatar = serde_json::from_str(&wire).expect("deserialises");
        assert_eq!(back.eyes_at(0.0), built.eyes_at(0.0));
    }

    /// A picked colour reaches the far side of a worker boundary (#401): it is
    /// painted into the atlas and into the fur's vertices, both of which travel,
    /// and read from nothing that stays behind.
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn a_sent_beast_keeps_its_picked_colours() {
        let (mane, tail) = ([0.15, 0.95, 0.95], [0.60, 0.10, 0.95]);
        let mut params = crate::QuadrupedParams::default();
        params.set_kind(crate::Family::Horse, None, 0.0);
        params.fur.mane = 0.8;
        params.fur.tail = 0.8;
        params.coat.colours.mane = Some(mane);
        params.coat.colours.tail = Some(tail);
        params.coat.colours.horn = Some([0.9, 0.1, 0.1]);
        let config = AvatarConfig {
            atlas: 64,
            ..AvatarConfig::default()
        };
        let record = AvatarRecord::new("Sent", Archetype::Quadruped(params));
        let built = Avatar::build_with(&record, &config).expect("builds");
        let wire = serde_json::to_string(&built).expect("serialises");
        let back: Avatar = serde_json::from_str(&wire).expect("deserialises");
        // The draws, as a browser receives them, wear what was picked.
        let fur = back.meshes.iter().find(|drawn| {
            drawn
                .mesh
                .colours
                .iter()
                .any(|colour| colour.distance(glam::Vec3::from_array(mane)) < 1.0e-3)
        });
        let fur = fur.expect("the mane's colour crossed").mesh.clone();
        assert!(
            fur.colours
                .iter()
                .any(|colour| colour.distance(glam::Vec3::from_array(tail)) < 0.1),
            "the tail's colour crossed"
        );
        assert!(
            back.skin.albedo == built.skin.albedo,
            "the atlas crossed whole"
        );
        assert_eq!(back.meshes, built.meshes);
        // And the atlas it crossed with carries them, which is not the unpicked one.
        let plain = AvatarRecord::new(
            "Sent",
            Archetype::Quadruped({
                let mut plain = params;
                plain.coat.colours = crate::CoatColours::default();
                plain
            }),
        );
        let plain = Avatar::build_with(&plain, &config).expect("builds");
        assert!(
            plain.skin.albedo != back.skin.albedo,
            "the colours were painted"
        );
    }

    /// A beast with no mane draws its fur as it did before the mane was a solid
    /// (#407): shaded by its own faces where it is drawn, and with no far tier. Its
    /// lofted cards carry normals of their own, and a draw that kept them, because
    /// the mesh had one for every vertex, moved every maneless beast's fur while its
    /// parts held.
    ///
    /// **Read against its own faces, not a hash** (#411). It held every channel to
    /// hashes written on this machine, which CI could not reproduce: a beast's build
    /// calls the platform's `acosf`, `atan2f`, `sinf` and more, its fur roots on
    /// that body, and glibc 2.43 rounds them correctly where CI's 2.39 does not.
    /// Both sides of this comparison are computed in one process, so they agree on
    /// any libm. Every channel against a release is the `nomane` row of
    /// `scripts/compare-published.sh`, which builds both on one machine.
    #[test]
    fn a_beast_with_no_mane_is_shaded_by_its_own_faces() {
        let config = AvatarConfig {
            atlas: 64,
            far_hair: true,
            ..AvatarConfig::default()
        };
        for (seed, every_zone) in [(0, true), (2, false), (5, true)] {
            let mut record =
                AvatarRecord::new("Maneless", Archetype::Quadruped(Default::default()));
            record.reroll(seed);
            let Archetype::Quadruped(params) = &mut record.archetype else {
                unreachable!("a beast")
            };
            params.fur.mane = 0.0;
            if every_zone {
                params.fur.ruff = 0.7;
                params.fur.tail = 0.7;
                params.fur.feathering = 0.7;
                params.fur.tufts = 0.7;
            }
            let built = Avatar::build_with(&record, &config).expect("builds");
            assert!(built.far_hair.is_none(), "seed {seed}: a far tier");
            let drawn = &built
                .meshes
                .iter()
                .find(|drawn| drawn.kind == MeshKind::Hair)
                .expect("the premise: fur")
                .mesh;
            assert!(
                drawn.normals == drawn.vertex_normals(),
                "seed {seed}: shaded by its cards' own normals"
            );
        }
    }

    /// A maned beast's far tier reaches the far side of a worker boundary (#407), as
    /// a person's does: it is placed into [`Avatar::far_hair`] where the body is
    /// built, from fur the parts do not keep, so nothing on the far side rebuilds it
    /// from what stayed behind. The near draw comes over with the normals its mane is
    /// shaded by, and the far one with the mane's solid on its far grid.
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn a_sent_beast_keeps_its_far_tier() {
        let mut params = crate::QuadrupedParams::default();
        params.set_kind(crate::Family::Horse, None, 0.0);
        params.fur.mane = 0.8;
        let config = AvatarConfig {
            atlas: 64,
            far_hair: true,
            ..AvatarConfig::default()
        };
        let record = AvatarRecord::new("Sent", Archetype::Quadruped(params));
        let built = Avatar::build_with(&record, &config).expect("builds");
        let far = built.far_hair.as_ref().expect("the premise: a far tier");
        let wire = serde_json::to_string(&built).expect("serialises");
        let back: Avatar = serde_json::from_str(&wire).expect("deserialises");
        assert!(
            back.parts.fur.is_none(),
            "the premise: the fur stayed behind"
        );
        assert_eq!(back.far_hair.as_ref(), Some(far), "the far tier crossed");
        let near = |avatar: &Avatar| {
            avatar
                .meshes
                .iter()
                .find(|drawn| drawn.kind == MeshKind::Hair)
                .expect("a hair draw")
                .clone()
        };
        assert_eq!(near(&back), near(&built), "the near draw crossed");
        for drawn in [near(&back), back.far_hair.clone().expect("crossed")] {
            assert_eq!(drawn.mesh.normals.len(), drawn.mesh.positions.len());
            assert_eq!(drawn.mesh.skin.len(), drawn.mesh.positions.len());
        }
        assert!(
            far.mesh.face_count() < near(&back).mesh.face_count(),
            "the far tier is the near one"
        );
    }

    /// A beast's rig carries the outline its rests read across a worker
    /// boundary, as one blob, and rests on the far side exactly as it did
    /// where it was built; a person's has none and is written as it always
    /// was (#377).
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn a_sent_beast_rests_as_it_was_built_and_a_sent_person_is_unchanged() {
        let mut params = crate::QuadrupedParams::default();
        params.set_kind(crate::Family::Horse, None, 0.0);
        let record = AvatarRecord::new("Sent", Archetype::Quadruped(params));
        let config = AvatarConfig {
            atlas: 64,
            ..AvatarConfig::default()
        };
        let built = Avatar::build_with(&record, &config).expect("builds");
        let wire = serde_json::to_string(&built.rig).expect("serialises");
        let back: Rig = serde_json::from_str(&wire).expect("deserialises");
        assert_eq!(back, built.rig, "the rig must survive, outline and all");
        // One blob of bytes, 36 a point, where a field-by-field encoding
        // named every point's every field: 337 KB of a rig whose joints are
        // 8 (#377).
        let sent: serde_json::Value = serde_json::from_str(&wire).expect("parses");
        let blob = sent["outline"]["points"]
            .as_array()
            .expect("the outline travels as one blob");
        assert!(
            !blob.is_empty()
                && blob.len().is_multiple_of(36)
                && blob.iter().all(serde_json::Value::is_u64),
            "the outline travelled as {} values",
            blob.len()
        );
        for name in ["Sit", "Lie Down"] {
            let clip = crate::anim::gesture::for_body(&back, name).expect("a beast's state");
            assert_eq!(
                clip.pose(&back, 1.0),
                clip.pose(&built.rig, 1.0),
                "a sent beast's {name} rests otherwise than the one built"
            );
        }
        let mut person = AvatarRecord::new("Sent", Archetype::default());
        person.reroll(3);
        let person = Avatar::build_with(&person, &config).expect("builds");
        let wire = serde_json::to_string(&person.rig).expect("serialises");
        assert!(
            !wire.contains("outline"),
            "a person's rig gained an outline field"
        );
    }

    /// A truncated atlas is refused where it can still be reported, rather
    /// than uploaded to a GPU that reads past the end of it.
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn a_short_atlas_buffer_is_refused() {
        let mut record = AvatarRecord::new("Short", Archetype::default());
        record.reroll(1);
        let built = Avatar::build_with(
            &record,
            &AvatarConfig {
                atlas: 64,
                ..AvatarConfig::default()
            },
        )
        .expect("builds");
        let mut wire: serde_json::Value = serde_json::to_value(&built).expect("serialises");
        wire["skin"]["albedo"] = serde_json::json!([0u8, 1, 2, 3]);
        // Matched rather than `expect_err`: `Avatar` withholds `Debug` on
        // purpose, and the Ok arm here is the failure being tested for.
        match serde_json::from_value::<Avatar>(wire) {
            Ok(_) => panic!("a short atlas buffer was accepted"),
            Err(error) => assert!(
                error.to_string().contains("albedo"),
                "the refusal should name the buffer: {error}"
            ),
        }
    }
}
