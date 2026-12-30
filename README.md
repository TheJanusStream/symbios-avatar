# symbios-avatar

Parametric humanoid and creature bodies from records of a few kilobytes. The
engine-agnostic half of the pair; [`bevy_symbios_avatar`] binds it to Bevy.

An animal is a page of numbers. What goes on four legs in fur wears one hide of
ours, `assets/hide.bin`, stretched over its page; a bird and whatever has scales
is woven by code from its own. People grow from one human figure
the crate carries, `assets/human.bin`: half a megabyte of shape data derived
from Google's free scan model, and some seventy directions that move it from as
real as a scan to a cartoon. `assets/wear.bin` holds the cut of 103 garments,
sculpted for that figure by a tool of ours and fitted to every body it can take.
Hair, eyes, paint, dyes, weaves and ornaments are generated.

The fourth asset is motion: `assets/clips.bin` holds twelve animations
retargeted from a CC0 reference library. It is a development reference rather
than a runtime motion source — runtime motion is procedural — and it is behind
an off-by-default feature. See [`docs/clips.md`](docs/clips.md) for which clip
came from where.

```text
person   Record  ──►  Skeleton  ──►  measured figure, moved by the sliders  ──►  render mesh

animal   Record  ──►  a species' page, bent by the sliders  ──►  skeleton and shape  ──►  the hide laid over it,
                                                                                         or a skin woven from it
```

```rust
use symbios_avatar::{Avatar, AvatarRecord};

// An avatar is a small parametric record, not a mesh.
let mut record = AvatarRecord::default();
record.reroll(42);

// One call from record to something drawable: merged skinned meshes grouped by
// material, a painted skin atlas, the rig they are bound to, and the bill.
let avatar = Avatar::build(&record).expect("a default body builds");
println!("{} tris across {} meshes", avatar.budget.tris, avatar.budget.meshes);

// Merged skinned meshes plus the eye globes, ready to hand to a renderer.
for drawn in avatar.drawn(0.0) {
    assert_eq!(drawn.mesh.skin.len(), drawn.mesh.vertex_count());
}
```

`Avatar::build` is the one recipe, and it is what the examples consume. The mesher
the creatures of before were built with is public still, stage by stage:
`build_cage`, `catmull_clark`, `skin::bind`, `unwrap` and `texture::bake` make a
body of any skeleton. No avatar uses them now.

## What it does

- **An animal is a species of a family, and a species is a page of numbers.** `Archetype::Animal` names it - 129
  in 47 families, from the hare to the elephant, the songbird to the phoenix, the gecko to the dragon, the velociraptor
  to the brachiosaurus and the ladybird to the scorpion, with a unicorn, a griffin and a three-headed hound among them -
  and bends it by twelve sliders, from the real animal to a
  cub or a caricature. Species of one family cross, coats and colours are free, the marks of a coat lie elsewhere on
  every animal, and up to five heads and nine tails move with the first. Horns, wings, a mane or a beak are extras,
  on whatever goes on four legs. Hair is a `Pelt`: how long it is and which way it lies at every point, for a renderer
  to stand up in layers.

- **A bird folds its wings.** Its feathers lie closed on its flank and each has a turn that takes it to its place in
  the open wing, so one body walks, perches, preens, sleeps with its head on its back, takes off and flies. A griffin,
  a winged horse and a dragon fly by the same `Inputs::flight`, an eastern dragon does without wings, and a person
  flies on whatever pair they wear, an angel's or a dragonfly's.

- **An insect or a spider wears its bones outside.** Each hard piece of it, from the wing cases to the last part of a
  leg, is held by one joint, and none of it bends. Its six or eight legs step one by one, each when its own reach ends,
  over whatever ground there is. Bees, beetles, butterflies and dragonflies fly; a beetle opens its cases first.

- **A body is a record, not a mesh.** Fourteen plan axes for a person
  (twelve sliders for an animal, with its species, its coat and what it is crossed with) plus four
  composites — femininity, mass, body fat, age — with eyes,
  face, skin, hair, outfit and extras in blocks of their own, a few kilobytes of
  JSON all told. Geometry is derived on demand, so the avatar belongs to the
  identity rather than to whichever app rendered it.
- **Every point of the space is a body.** Procedural character systems classically
  fail when sliders reach shapes that cannot be built. The constraints live in the
  body plans, and a sweep over random bodies of every plan plus every axis
  extreme holds them honest.
- **People and animals on one rig.** Whoever the skin came from, the skeleton is
  a graph its plan declares, and every solver, gait and clip reads that.
- **Deterministic.** The same record always yields the same vertex layout, so
  geometry caches stay valid and a look reproduces exactly.
- **Honest failures.** When a joint is too crowded to mesh, the error names the
  limbs and the distance shortfall, because the fix is nearly always to widen a
  joint or lengthen a bone rather than to retune the mesher.

## Records

Avatars live in the owner's AT Protocol repository under
`network.symbios.avatar.*`, with the published schemas in [`lexicons/`](lexicons).
Each avatar is its own record — a wardrobe, not a single pinned identity — and
`network.symbios.avatar.profile` names the default.

Three things shape the record and are worth knowing before adding fields:

- **There is no float type.** The data model omits floating point so records have
  one canonical encoding, so axes are stored as thousandths and lengths as
  millimetres. Sanitising quantises to match, which is what makes a record equal
  itself after a round trip.
- **Records only ever grow.** `#[serde(default)]` goes on the *container*, not
  on the field: a field-level default yields the field type's zero rather than
  the struct's default, so one specified axis dragged every sibling to zero.
  Unknown fields are kept rather than ignored, so an older client rewriting a
  newer client's record cannot delete what it did not understand, and an
  unrecognised `$type` or token degrades to a stand-in instead of failing the
  whole avatar. Hair style names do this since 0.9.0; see [Hair](#hair).
- **A seed reproduces a look.** Each axis draws from its own stream keyed on its
  name, so adding an axis cannot shift the others, and `generator` records which
  generation of the draw produced the parameters.

Re-rolling draws each category — stature, build, frame, proportions, head,
colouring, hair, age, outfit — from its own seed stream, so locking one category
never reshuffles another. A person is drawn as a population of people: the
frame as two bells on the measured male and female references, stature at the
measured means for each, facial hair rare on a feminine body, and the amounts a
body grows clustered round typical values, with a rare draw reaching the
extremes. A look also renders as a short share code:

```text
0W0Y2-1BBFX-V812W-CH1YC-A5G7P-7BPH6-R0K0
```

Codes are deliberately lossy — quantised to a byte per axis (a length gets
two), checksummed, and written in Crockford base32, whose alphabet drops
`I`, `L`, `O` and `U` so a code survives being read aloud or copied by hand.
The record remains the source of truth.

## How joints work

This is `build_cage`, the mesher that makes a body of any skeleton.

Joints are the hard part of skeleton-to-mesh conversion, and the construction
here follows B-Mesh (Ji, Liu & Wang, 2010): each limb gets a *socket ring* near
the joint, the sockets are hulled, and the facets that *are* sockets are deleted
to leave openings the limb tubes plug into. The rings are shared between hull
and tube, so the surface is watertight by construction rather than by stitching.

Two degeneracies have to be handled rather than wished away:

- **Flat socket fans.** A pelvis whose spine and legs all lie in the sagittal
  plane has no hull at all. The joint's own ball supplies the missing thickness
  as two apex points, which also read correctly as the joint's depth.
- **Buried sockets.** A socket is only a hull facet if its *plane* supports every
  other point in the joint. Angular reasoning fails here — a socket can subtend a
  comfortable 34° inside an 86° gap and still be buried, because a fat sibling
  ring's corner pokes past its plane sideways. Sockets are therefore slid along
  their own limb until the exact plane condition holds, which also thins them
  where the limb tapers.

## Debug tooling

```text
cargo run --example dump               # demo skeletons, and what two records build
cargo run --example dump -- humanoid   # just one
cargo run --example dump -- --rolls 8  # eight rerolled avatar records
```

Writes OBJ files to `target/dump` (override with `SYMBIOS_AVATAR_DUMP_DIR`) and
prints a topology audit per body:

```text
humanoid     cage       264 verts    279 faces   78.9% quads  1.44x1.63x0.26 m  closed
humanoid     smooth    1084 verts   1082 faces  100.0% quads  1.44x1.63x0.24 m  closed
```

Open the `.obj` in any DCC tool to read the edge flow. `PolyMesh::manifold_report`
is the same audit as a value, and every test asserts against it: a hole means a
joint failed to weld to a limb, a winding conflict means a face was emitted
backwards, and both are silent in a renderer but fatal to normals, skinning, and
glTF export.

## Rigging and dressing

A meshed body is also a posable one. `Rig` roots the capsule graph into a
hierarchy ordered parent-before-child — the order glTF wants joints
written in. A person's figure, an animal's hide and a woven skin bring their
weights along. `rig::skin::bind` attaches a meshed cage: its weights are derived
analytically rather than solved for, because the same code generated both the
skeleton and the surface, then smoothed across the surface so a torso does not
crease where two bones' influence meets.

Every node carries a **zone** saying what part of the body it is, which is what
lets the rest of the system address a body without knowing which plan built it:

```rust
use symbios_avatar::{AvatarRecord, Landmark, Limb, Rig, Zone};

let rig = Rig::from_skeleton(&AvatarRecord::default().skeleton()).expect("a default body rigs");

// Semantic queries instead of bone names — the same call works on a quadruped.
// A hind extremity is a graph of its own — heel, the stub that closes it, ball
// and toe — so this finds every joint of both feet, four apiece.
let feet = rig.query(|zone| matches!(zone, Zone::Extremity(limb) if !limb.is_fore()));
assert_eq!(feet.len(), 8);

// Named anchors for fitting hats, garments, and other attachments.
let marks = rig.landmarks();
let hat = marks.get(Landmark::Crown).expect("every body has a crown");
let shoulders = marks.span(
    Landmark::LimbRoot(Limb::ForeLeft),
    Landmark::LimbRoot(Limb::ForeRight),
);
```

A person wears a top, something over it, trousers and shoes, and may wear gloves
and something round the neck: each a style of its own, an sRGB colour, an accent, a
length, a fit and optionally a texture. `dress::TOPS` and its neighbours name the
styles: a tee, a blouse, a tunic or a ball gown; a denim jacket, a hoodie, a kimono,
a poncho, a tailcoat, ring mail or a space suit; jeans, dungarees, a kilt or a pleated
skirt; sneakers, heels or greaves; mittens or gauntlets; a scarf, a tie or a bow; and
`none`. `dress::is_everyday` tells what is worn every day from what is for feasts,
other times and other places. A length is a share of the limb: `0` its root, `0.5` the
elbow or knee, `1` the wrist or ankle. A fit runs from `-1`, skin-tight, by `0`, as it
was sewn, to `1`, far too large. The skin a garment hides is not drawn. What hangs
free, a skirt, a robe, a coat's tails, a poncho or a cloak, has joints of its own
(`Rig::drapes`) that a driver turns with the legs, lays in the lap of whoever sits and
on the legs of whoever lies; a body posed by hand calls `Rig::drape` last. A texture is one of `symbios-texture`'s tileable
surfaces, multiplied by the garment's colour and painted with the rest of the
outfit into one cloth atlas, so an outfit draws in one call:

```rust
use symbios_avatar::{Avatar, AvatarRecord, GarmentTexture, SurfaceConfig};

let mut record = AvatarRecord::default();
record.outfit.top.colour = [0.8, 0.2, 0.15];
record.outfit.top.length = 0.3;
record.outfit.trousers.texture =
    SurfaceConfig::named("Fabric").map(GarmentTexture::new);
record.sanitize();

let avatar = Avatar::build(&record).expect("a default body builds");
assert!(avatar.cloth.is_some(), "a textured outfit paints a cloth atlas");
```

## Texture atlas

One atlas covers the whole avatar. A person's figure comes with its charts, and
its two sides share their texels, so what a record paints is painted on both. An
animal's skin comes with its places too: a bird's or a lizard's two sides share
them, and in fur each side has its own, so a patch over one eye stays over one eye.

A meshed cage unwraps into charts that follow its own zones, so a chart is *named*: a
painter addresses "the chest" rather than "island 7". The seam runs out of sight,
and chart area is weighted by importance, so a face gets more texels than an equal
area of flank. Its attached parts - ears, jaw, lids, toes - are given regions of
the same atlas.

Unwrapping duplicates vertices at chart boundaries and seams, so `UvUnwrap`
carries its own vertex list plus a `source` index back into the mesh — `gather`
pulls positions, normals, and skin weights through it. `to_obj` writes the
unwrapped body with texture coordinates, which is the only real way to judge
whether a chart reads as the body part it covers. A zone can be genuinely
disconnected, so key on `Chart::zone` and expect more than one chart per zone.

## Painting

Painting a body needs the inverse of rendering: for each texel, *where on the
body is this?* A person's texels know their place on the figure, whoever wears it,
so a lip or a brow is painted where it lies on everybody. An animal's know theirs
on the animal as it stood when its hide was cut, so a stripe goes round a leg
however long the leg is, and a bird is painted feather by feather. For a meshed
cage, `texture::bake` answers it by rasterising the charts into a buffer of
position, normal and zone per texel.

The output is a `symbios_texture::generator::TextureMap` — the same container
every other symbios generator produces — so an avatar's skin travels through the
ecosystem's existing image-conversion and upload path unchanged.

Two rules the painters follow, both learned the hard way:

- **Sample in body space, never atlas space.** Atlas space is discontinuous
  across chart boundaries, so a freckle field sampled there breaks at every seam.
  Body space is continuous by construction.
- **Shade from smooth geometry, not from zones.** A per-zone weight steps
  abruptly where two zones meet, drawing a visible line across a jaw or a wrist.
  Zones stay for masking discrete things, where a step is invisible.

`cargo run --example dump` writes the albedo, normal, and ORM atlases as PNGs
alongside the OBJs, which is the only real way to judge whether skin reads as
skin.

## Hair

A person's hair is five regions of the head - scalp, brows, moustache, chin, and
the flanks of the jaw - in two layers: hair painted into the skin, and locks
standing off it. The brows are painted alone.

Each region wears a style from its own catalogue, with a cut (length, thickness,
density, droop) and a root-to-tip sRGB pair faded along the lock as vertex
colour, so grey and dyed hair cost no texture and no draw. A cut is a drawing of
some tens of tapering locks, laid on this person's own skull: long ones run down
over the shoulders and whatever is worn there, none hangs before the eyes, and
all of them make room for a crown or a pair of horns. A length runs from cropped
to below the hips. On a person a re-roll leans the style gently with the frame,
every style possible on either, and the editor reaches all of them.

A build can also grow a **far tier** (`AvatarConfig::far_hair`): the hair a
renderer swaps in past about twelve metres, handed back as `Avatar::far_hair`
beside the meshes rather than among them. It costs less than the near tier it
replaces, and the near tier is the same bytes whether or not it is asked for.

An animal's hair is no locks but its `Pelt`, and a bird's feathers are part of its
skin.

Style names are additive on the wire. A reader that does not know a name draws
nothing in that region and writes the name back unchanged; **clients before
0.9.0 refuse the whole record instead**, so an avatar wearing any helmet or
sculpted style does not load on a 0.8 client.

## Extras

What nobody is born with, for people who want to be more than human: horns,
antlers, crowns, halos, wings, tails, fangs, claws, hooves and talons, capes, hair
of fire, spells round the hands, small companions, machines - and what is painted
into the skin, such as scales, stone, lava, stripes and glowing marks.

```rust
use symbios_avatar::{Avatar, AvatarRecord, Extra, extras};

let mut record = AvatarRecord::default();
let mut horns = Extra::new("horns", "ram");
horns.size = 1.0;
record.extras.push(horns);
record.extras.push(Extra::new("wings", "raven"));

// The catalogue is data, so an editor can offer all of it without knowing any.
for kind in extras::kinds() {
    println!("{}: {} styles", kind.name, kind.styles.len());
}
assert!(Avatar::build(&record).is_some());
```

A record holds up to twelve pieces, each a kind, a style, nine sliders, two
colours and a glow. Some move by themselves: `Rig::stir` beats a wing and swings a
tail, and the `Driver` does it for a driven body. However many pieces a person
wears, there is an end to what is drawn.

## Motion

Motion is described by **goals** rather than joint angles, because a joint angle
bakes in the skeleton it was authored on and a body's proportions come from its
record. A goal — this foot is on the ground here, this hand is on that handle —
survives being replayed on a body that did not exist when it was written.

```rust
use symbios_avatar::{AvatarRecord, Ground, Rig, Vec3, anim::{Pose, plant_feet}, FootingConfig};

let rig = Rig::from_skeleton(&AvatarRecord::default().skeleton()).expect("a default body rigs");
let mut pose = Pose::rest(&rig);

// Stand the body on whatever is beneath it. The closure is the only thing that
// knows about the world, so the same code works against a physics engine, a
// heightmap, or a flat plane.
let footing = plant_feet(
    &rig,
    &mut pose,
    |foot| Some(Ground::level(Vec3::new(foot.x, foot.x * 0.2, foot.z))),
    &FootingConfig::default(),
);
assert!(footing.is_settled());
```

- `anim::ik::two_bone` solves a limb analytically; `anim::ik::fabrik` iterates a
  spine or a tail. Both preserve bone lengths and the twist a limb was holding.
- `plant_feet` probes beneath each contact, drops the pelvis by the largest
  downward correction so the most stretched leg can still reach, then solves each
  leg to its own ground. Skipping the pelvis drop is the classic mistake: legs
  hyperextend and the body hovers on tiptoe.
- `Inertializer` transitions between poses by decaying the *offset* between them
  rather than crossfading, so a limb that was moving keeps moving. Only the
  incoming pose is ever evaluated, and it composes with anything — a clip, a
  solver, a gait.
- `anim::gait` walks a body with two numbers: a phase offset per contact and a
  duty factor. A biped's walk, a horse's trot, and a wave gait rippling down a
  centipede all fall out of those, which is what no library of authored walk
  cycles can do. Stride length scales with the legs' own reach, and the body
  sinks exactly as far as it must for its feet to stay within it — a leg standing
  straight has no slack to step with.
- `anim::clip` describes authored motion the same way: a **semantic query**
  naming which parts it moves — every ground contact, every grasper — and goals
  measured in fractions of the limb's own reach. "Raise both graspers" waves a
  biped's arms and does nothing to a quadruped, which has none free, and neither
  case needs a special path.
- `look_at` turns a body toward something, sharing the rotation down the chain
  from the torso outward. A body that swivels only its skull reads as a doll.

Which limbs carry a body is read off the rig rather than declared: a biped stands
on two of its four, a quadruped on all four. What the body's parts *are* is the
other way round — declared by its plan as an `Anatomy` (a human head or a
beast's, hands or none, a human trunk or a barrel) and never guessed from how
many feet it stands on (#365). A plan with more than four limbs would need
`Limb` to name them first.

**On four legs** (#370) the speed picks a `Pattern` as an animal does, by
Froude number: a lateral-sequence walk, a trot, a canter and a gallop -
transverse on hooves, rotary on paws - changing down later than it changed up,
and leading with the inside legs on a curve. Instead of leaning into its pace
the trunk rocks onto whichever end bears it and, galloping, folds its back
under its gathered legs and stretches it as they push off, the head held
steady over all of it and the tail streaming out behind; the ears follow on
springs. `anim::emote` is a beast's roster - sit, lie down, play bow, shake,
wag, ear flick, head tilt, yawn, pant, sniff - in the same goal-space clips,
with targets for a beast's own parts (the trunk's pitch and roll, the tail, the
ears, the jaw) and the head's cant; `gesture::for_body` offers it to a body on
four legs and never to a person. Its sit and its lying down rest the drawn
skin on the ground and move into it in the animal's order (#377): a built
beast's `Rig::outline` keeps the points of its skin that can be its lowest,
`emote::seconds` says how long each takes on a body and `emote::getting_up`
gets up from it as the animal rises. The `Driver` holds the state until
something gets the beast up - being moved, leaving the ground or swimming
(in a hurry, `emote::HURRY`), another gesture (played once it is up), or
`emote::GET_UP`, the name in the roster that stands it up where it is;
`Driver::seat` puts it at a point of a state in one step, and `Driver::stirred`
says whether a frame would get it up. Driven, a state rests on whatever ground
the `Driver` is given, turned onto the plane under the body with each foot on
the ground under itself (#381); a clip applied on its own rests on level
ground. A beast paddles rather than crawls, steps its
feet home one at a time after it stops, and flicks an ear and wags while it
stands.

**A beast on two legs** - a tyrannosaurus, a velociraptor, a pteranodon on the ground - answers `Rig::strides`. It goes
by the same patterns as far as two legs have them, its trunk balanced over its feet by its tail, and has the beasts'
roster in its own way: it yawns with a roar.

**On six or eight legs** a body has no gait. `Rig::crawl` says what of it moves, and `anim::crawl` sets each foot down on
the ground it is given and leaves it there until the leg's own reach ends, while the legs beside it stand. The same
module has its wings, its feelers, its rests and its roster: lie down, greeting, groom, dance, threaten and, with
wings, open wings.

```text
cargo run --example dump -- --walk 12   # a walk cycle over a slope, frame by frame
```

## Cargo features

Both are off by default:

- **`builtin-clips`** embeds `assets/clips.bin` (~200 KiB) and turns on
  `ClipLibrary::builtin`. Meant for development: the baked set is a comparison
  reference rather than a runtime motion source, and a consumer that only
  builds bodies should not carry it — least of all a wasm one. A consumer that
  wants the clips at run time can fetch the file and read it with
  `ClipLibrary::read` without this feature.
- **`serde-avatar`** makes a built `Avatar` serialisable, so one can cross a
  process or worker boundary. A round-tripped avatar is drawable, not
  rebuildable: it keeps its measured surface and its eyes, and drops the
  intermediates the build was made from.

## Status

Early, but a body can be described, built, given a face, eyes and hair,
dressed in its own skin and clothes, rigged, and walked. Records, body plans,
the measured figure and the mesher, rigging, skinning, zones, landmarks, UV
charting, painted skin, hair, garments, extras, the face (expressions, blink, talk
and visemes), and motion (pose, IK, foot placement, inertialization, gait,
goal-space clips, baked-clip playback, gaze) are in place and tested. So are
129 animals on two legs, four, six and eight, from fur, feathers, scales and shells
to gaits, swimming, flight and emotes. A beast or a bird saved before there were
species is read as the species nearest to it.

Still ahead: a GLB writer (the glTF module only *reads*, for clip import);
see [`docs/plan.md`](docs/plan.md). [`docs/budget.md`](docs/budget.md) is the
triangle economy and how to measure a proposal against it;
[`docs/instruments.md`](docs/instruments.md) is the measurement fleet and the
rules for trusting an instrument.

## Licence

MIT, for the code.

`assets/human.bin`, the human figure, derives from Google's [GNM](https://google.github.io/GNM/) and is under the
Apache License 2.0: [`assets/NOTICE-GNM.md`](assets/NOTICE-GNM.md) says what was taken and what was changed.

`assets/wear.bin`, the garments, is our own design, cut to fit that figure.

`assets/hide.bin`, the animals' hide and feet, is our own design too.

`assets/clips.bin` is derived from [mesh2motion](https://github.com/scottpetrovic/mesh2motion-app)'s
animations, which are CC0 1.0 — a public-domain dedication that asks for nothing,
including attribution. [`docs/clips.md`](docs/clips.md) records what was taken
anyway. mesh2motion's retargeting *code* is MIT and none of it was copied; it was
read while ours was designed, and ours is a different formulation.

[`bevy_symbios_avatar`]: https://github.com/TheJanusStream/bevy_symbios_avatar
