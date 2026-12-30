# Locomotion playbook

**Read this before touching any gait term.** It has the same standing the
L-system playbook has in overlands: every posture-arc issue (milestone #11)
cites the section it is acting on, and if the section it needs is missing, the
playbook is incomplete — fix that first (#326's rule). The goal is never "the
walk looks better today"; it is **the moving body reads as a person**, judged
on strips against the CC0 references, at natural pace AND at the pace the
consuming app actually travels.

The one lesson that shaped this milestone's method is this repo's own: the
head overhaul shipped five measurable, literature-grounded fixes that moved
the render by nothing, and the gait arrived in the same posture — every term
individually verified by walkaudit and the sum reading wrong. The diagnosis
(#325) found the same shape again: **every constant was in family and the
distribution was wrong** — where the lean lives, where the head's counter
lives, what feeds the pace. So: renders convict, instruments explain, and no
constant moves before a strip shows why.

---

## 1. The method: reference-guided, strips-first

Owner's decision, 2026-08-31, recorded here so it outlives the session that
made it:

- **Reference-guided, not reference-fitted.** Renders are judged side by side
  against the CC0 clips (`assets/clips.bin`, provenance in
  [clips.md](clips.md); the mesh2motion sibling holds the GLB sources). Where
  a literature constant disagrees with the reference and the eye, **the
  reference wins**. Fitting stays offline; the runtime stays procedural and
  deterministic — the architecture is load-bearing for P2P (#237 removed
  runtime clips on purpose; overlands #1067 gates on parity). Full numeric
  curve-fitting was considered and deferred; revisit if the guided pass
  plateaus.
- **Strips are the unit of review.** `bevy_symbios_avatar`'s viewer:
  `cargo run --release -F builtin-clips --example viewer -- --strip out.png`
  — phase-matched rows, `--norelevel` for the head-level ablation,
  `--accel from:to` for transients, `--align` for a clip's arbitrary frame-0
  origin (**`Walk` wants 0.5**). Iterations are judged on strips; only passes
  worth in-world time go to the owner, whose eye is the gate for done.
- **Both paces, always.** Overlands' default `walk_speed` is 4.0 m/s ≈ viewer
  pace 1.5 ≈ Froude 1.81 — a run, held constantly while a player travels
  (walkaudit: pace 1.4 → 3.57 m/s, 1.8 → 5.49). A term that only looks right
  at pace 1.0 is not done.
- **Instruments stay convergence-shaped — except inside this crate's own
  anim path, which is exact since 0.5.1** (#1183, then #323/#324): the same
  source once read 25–50 mm across build environments through `f32`
  transcendentals. `src/det.rs` now routes the whole of `anim/` through the
  pure-Rust `libm`, so a measurement that stays within this crate's
  locomotion arithmetic is the same bits on every build — `det.rs` asserts
  its goldens exactly, and a gait retune regenerates them once, on any box.
  Anything that crosses code the routing cannot reach — the body build, or a
  consuming app's full pipeline through `bevy_math`/`avian` — still carries
  the spread, and its guards stay convergence-shaped: "the step halves at 2×
  sampling", or two runs of the SAME build, never a millimetre threshold
  across builds.

## 2. What a real walker measurably does

### 2.1 The speed axis

One dimensionless number — the Froude number `v²/(gL)` — sets the family:
stride, cadence, duty, and the walk-run transition near **Fr ≈ 0.5**
(dynamic-similarity ceiling for walking; the engine's `FROUDE_TRANSITION`).
This crate already lives on that axis (`anim/speed.rs`, Grieve's relation);
nothing in the arc should introduce a second speed vocabulary beside it.

### 2.2 The cycle's proportions

At natural pace: stance ≈ 60% of the cycle, swing ≈ 40%, double support
≈ 10% twice per cycle — and double support is what a run gives up: it shrinks
with speed to zero at the transition, replaced by flight. The classic "six
determinants" (Saunders/Inman 1953) name the pelvic mechanisms below; the
modern reading (Kuo and others) treats them less as prescriptions than as the
observed smoothing of the centre of mass — useful here as target magnitudes,
not as mechanisms to copy blindly.

### 2.3 The pelvis and the centre of mass

Target magnitudes on an adult at natural pace: pelvic rotation ≈ 8–14° total
about the vertical; pelvic list (Trendelenburg dip toward the swing side)
≈ 5°; vertical centre-of-mass excursion ≈ 3–5 cm (double-bump, two per
cycle); hip sagittal excursion ≈ 40° per cycle, reaching 10–20° of
**extension** at terminal stance. That extension figure matters beyond the
legs — see §2.4.

### 2.4 Where the lean lives — the trunk against speed *(cited by #329)*

How much: self-selected trunk inclination while walking is a few degrees
(2–7° band; this crate's `TRUNK_LEAN` = 5.5° at natural pace sits mid-band,
verified). Recreational runners hold **5–7.5°** across 12–20 km/h; elites
hold less, and hold it constant. Our 8.25° at travel pace is *in family* —
#325 acquitted the magnitude — with one caveat: the literature's lean does
not grow without bound, and records allow `walk_speed` up to 50. A ceiling
belongs in the arc.

Where: **a real lean is a whole-body line, not a waist fold.** A runner's
forward inclination is carried substantially by the ankle and by *hip
extension* — the body falls forward as one unit and the trailing hip opens —
while flexion of the trunk *on* the pelvis stays small, and what there is
distributes through a lumbar curve. The running-form literature frames this
as "lean from the ankles, not the waist"; the reference clips draw it as one
continuous ankle-to-shoulder line. This crate's `lean` pitches rigidly from
the lowest spine joint — deliberately, and the deliberateness is exactly what
#325 convicted: same magnitude as the reference, opposite silhouette (the
waist fold plus the collar kink). The arc's job (#329) is to move the lean's
*anatomy*: hip extension first, a spread counter-curve above, the waist crease
last and least.

### 2.5 Head stabilization in space *(cited by #330)*

Humans stabilize the **head in space**, not the neck angle: across walking,
running and hopping the head's pitch is held within a few degrees *of the
world* (Pozzo, Berthoz & Lefort 1990), and its small residual pitch
oscillation counter-rotates against the head's vertical *translation* — an
inertial gaze platform, two cycles per stride, compensating bob rather than
trunk posture. Three consequences for the arc:

1. The right target is "head level in space", which the current bargain does
   reach — the conviction is not the goal but the delivery: a **15.2°
   counter over an 8.25° visible lean, all at one neck joint** (measured by
   #328's guard; the hinge over-rotates to incline the chord, and the neck
   pays the hinge's angle, not the chord's).
2. A real cervical spine distributes its counter along seven vertebrae; ours
   kinks at one joint, which is the collar crease the strips show.
3. Stabilization is not 100% cancellation of posture: a runner's head rides a
   leaning body whose *face* stays level — the chin does not jut forward off
   a vertical neck. When #329 moves the lean into the hips, the counter the
   neck owes shrinks toward the chord angle, which is half of #330 for free.

### 2.6 The arms *(cited by #331)*

Arm swing is substantially **passive** — the arms ride the trunk's yaw as
damped pendulums (shoulders as elastic linkages; Collins, Adamczyk & Kuo
2009), anti-phase with the legs, cancelling the pelvis's angular momentum.
Amplitude grows with speed. The gait-specific fact the reference row made
unmissable is measured: humans walk with **straight arms (elbow ≈ 35°)** and
run with **bent arms (elbow ≈ 90°)** — and bent-arm *walking* costs about 11%
more oxygen, so the straight arm at a walk is not laziness, it is optimal
(Callens et al., J Exp Biol 2019). At overlands' travel Froude the body is
running, so the elbows must flex and the swing must become a pump at waist
height, with kicked-up swing-leg heels to match. Both should ride the speed
axis continuously (elbow flexion and heel lift as functions of Froude), not
switch with a gait label.

### 2.7 Sideways, backwards, and turning on the spot *(cited by #361, #362, #363)*

**The strafe is a crossover in a split stance, not a shuffle.** The CC0
reference (mesh2motion's `human-addon-animations.glb`, `Strafe_left` and
`Strafe_right`, read by forward kinematics over the source's own bones; the
two names are mirrored in that export, so read a clip's travel off its
planted feet, not its name):

- **The feet never share a depth.** The foot on the trailing side stands
  about 0.40 m in FRONT of the leading one for the whole cycle — about 0.45 of
  the leg — so every swing passes the planted foot at another depth: the
  trailing foot crosses in front, the leading foot steps out from behind. A
  crossover is how a sideways step gets its length; the split is what makes
  it safe. The engine stands half the leg (`SPLIT_OF_REACH`), a touch more,
  because the split also sets where its fade lines the feet up on a backward
  diagonal, and at 0.45 that comes forward into the gentle diagonals. Only a
  stride too long for the square stance needs a split at all, so the engine
  grows it with the stride from nothing (`split_needed`): a turn's short steps
  and a pivot's, which go nowhere, stand square.
- **A walk's timing, sideways.** One cycle a second at about 0.7 m/s, each
  foot down about 55% of it, the feet half a cycle apart; about 0.35 m of
  lateral travel a stance and 0.12–0.15 m of lift at the ankle; a 3 cm pelvis
  bob, two per cycle.
- **Quiet arms, an open chest.** The hands move about 3 cm (an arm swing
  answers fore-and-aft excursion, and there is none); the shoulders turn
  about 20° toward the travel and the pelvis about 3.5° on average, with the
  steps' own ±10° about it.

The literature has both patterns at ordinary speeds — young adults' long
sidesteps and crossovers run 0.70 and 0.73 m with the same peak lateral
speed, about 0.84 m/s (Table 2 of PMC4362666) — and both well inside
running loads at 3 m/s (lateral sidestepping and crossover stepping, badminton
players). The reference chose the crossover, and the reference wins (§1).

**A sideways or backward step is shorter, so the same travel is more
steps — and the gait stays the speed's.** The heading's reach
(`Heading::reach`: 1 forward, 0.75 back, 0.6 sideways) is anatomical. The
stride a heading allows is the speed's own times that reach, and the legs step
it at the cadence that makes each stance cover exactly the ground the body
does, `v · duty / length`. Walking and running do not change with the heading:
they are the leg vaulting over its foot (§2.1's Froude number), and the leg
vaults at the speed the body goes, whichever way it goes. Both references bear
that out — the back-up steps at 1.0 Hz where this gives 1.03, and the
strafe's 0.36 m stance is this to the centimetre — where building the gait
from a faster "working" speed `v / reach` gave the back-up 0.87 Hz and the
strafe 0.46 m, and turned a strafe at walking pace into a run. Taking the
cadence from the speed alone (0.11's way) is a stride shorter than the travel,
and a foot held to the ground under it slides the difference.

**The ground the body covers, not its eased pace's.** The pace eases behind a
change of speed so the posture does not snap (§4), but the legs step the
ground the body actually covers: the cadence is scaled by the raw speed over
the eased pace, so a stance covers what the body covers while the pace catches
up — through a start, a change of pace, the tail of a stop. A first-person
body has stepped so since #362 and every body since #363. On overlands' orbit
chassis, swept, a start from standing slid 316 mm on average at a walk and 506
at a run, and slides 164; a change of pace slid 160 and 114, and slides 3; the
quarter turn overlands agreed by eye (#1323) slid 313 on average, and slides
317. The postural terms stay the pace's, so a step in the raw speed kinks the
clock's rate and jumps no pose.

**A turn on the spot is a gait, bounded by the hip.** Healthy adults turn
180° standing in 2–3 steps in about 1.5 s (s41598-023-49201-2), so 60–90° a
step. What bounds it is how far a body can rotate over a planted foot: the
hip turns about 40° in and 40° out, so a stance can carry about 80° of turn —
±40° either side of midstance, where the foot points along the body. A turn
faster than that steps faster; one faster than the legs can step (their
sprint cadence) spins on its feet, as a body turning that fast does. A pivot's
stride goes nowhere, so a heading handed to it changes nothing, and setting off
from one — or stopping into one — takes the stride from nothing to the
crossing speed's in a frame: the one jump inside locomotion, which the driver
blends as it blends a start from the idle.

### 2.8 Instruments for the three *(cited by #361, #362, #363)*

Overlands' turning harness (`player::humanoid::turning`) drives the real
chassis and the real rig: the planted soles' slide over a second held, and
strained frames, per key held in first person — guarded there, walking and
running, by `in_the_eyes_every_key_keeps_its_planted_soles` and
`in_the_eyes_a_body_turning_where_it_stands_steps_round`. This crate's
`tests/driver.rs` carries a replica of that chassis looking out of its eyes
(`looked`), for the same readings without the application, and in the orbit
(`turned`).

**Sweep the moment a change lands, or measure luck.** What a change of keys,
a start or a stop costs a planted foot depends mostly on where in its stride
the body is when it comes: on the default body at a walk a change into a
strafe slides 183 mm on average across the cycle and 381 at worst, where a
single script's moment read 145. A guard on a transition runs it at every
moment of a cycle (`swept` in the replica, `swept_orbit` in the orbit; a
start from standing begins at cycle 0 whatever the stand, so it is swept by
its speed), and a comparison between two rules compares the sweeps — single
moments flipped the verdict twice while #362's cadence was chosen, and once
more for #363: one moment of the orbit's reversal read 2 mm before and 167
after, where the sweep reads 308 on average before and 286 after.

The viewer films the same motions for strips (`--heading DEG`,
`--turn DEG_PER_S` on the synthetic chassis).

## 3. What makes a walk READ

Not the same question as what a walker does. The craft vocabulary for judging
strips, from the animation canon (Williams, *The Animator's Survival Kit*;
the Disney principles):

- **The four positions**: *contact* (legs split, both toward the ground, arms
  opposite — the pose that says "walking"), *down* (weight taken, the body's
  lowest point — where weight lives), *passing* (one leg vertical under the
  body), *up* (push-off carrying the body to its highest). A strip of 8
  frames crosses each twice; when a strip reads wrong, name WHICH position
  reads wrong before naming a term.
- **Weight is the perceived quantity.** An audience reads the pelvis's drop
  into *down* and the compression out of it; a gait with correct joint angles
  and no down feels floaty, one with exaggerated down feels heavy. The
  engine's pelvis bob and crouch terms are this section's levers.
- **Overlap and follow-through**: parts arrive at different times; an arm
  that reverses exactly with the legs reads mechanical. ARM_LAG 0.07 exists
  for this; the craft question is whether the lag reads at both paces.
- **A run must read airborne**: visible flight frames, heels kicked toward
  the glutes, elbows pumping. A run with a walk's silhouette at a run's speed
  reads as skating — which is precisely how travel pace read in #325's
  sheets.
- Williams' own caveat applies to us doubly: he moves the arm's widest swing
  from *down* to *contact* because it **reads** better, against observation —
  the license the reference-guided method grants. When the literature, the
  reference and the eye disagree, the eye is reading FOR the audience.

## 4. How others made procedural motion not read as a mechanism

- **Very few poses, physical interpolation** (Rosen, "An Indie Approach to
  Procedural Animation", GDC 2014 — Overgrowth ran on ~13 keyframes total):
  the life is in the interpolation and the physics-flavoured overlays, not in
  pose count. Our gait is already this shape; the lesson is that when
  something reads dead, suspect the *transitions and overlays* before adding
  pose vocabulary — the head-overhaul lesson in animation clothing.
- **Layered IK over a simple core** ("IK Rig", Bereznyak, GDC 2016): keep the
  generator simple and re-target/correct at the end. Ours: gait core →
  posture layer → gaze → footing tail. The arc adds terms to layers; it does
  not add layers.
- **Springs and inertialization for every discontinuity** (critically damped
  springs; Bollo's inertialization, GDC 2018): any input that can step —
  source switches, pace, heading — goes through a decaying offset or a
  spring, never raw. This is the frame for the chassis conviction (overlands
  #1192): the engine's postural terms are pure functions of pace, so they are
  exactly as continuous as the pace fed in; overlands assigns velocity at
  39–50 m/s² effective on stops. The smoothing belongs at the consumer (or as
  a rate limit on postural terms — the arc may decide), with a time constant
  around a human load-response: **of the order of one step, ~0.3 s**, not one
  frame.
- **Motion matching** (Clavet, GDC 2016) is what we are deliberately not
  buying: it solves transition quality by searching a mocap database at
  runtime — data-heavy, non-procedural, and unfit for a P2P architecture
  where every peer must derive the identical pose from a record and a clock
  (#237, overlands #1067). Its lesson survives without its database: match
  the *future trajectory*, not the instant — a body should commit to where it
  is going, which is why pace smoothing (§ above) reads as intent rather than
  lag.

## 5. Section map for the arc

| Issue | Acts on | Sections |
|---|---|---|
| #329 lean distribution | hip extension, spread counter-curve, ceiling | §2.4, §2.3, §3 (weight) |
| #330 head-level bargain | partial counter along the cervical chain | §2.5 |
| #331 run character | elbow pump, heel lift, on the speed axis | §2.6, §2.2, §3 (airborne) |
| #378 a beast's gait | the pantograph, the girdles' ride, the fold | §7 |
| overlands #1192 | pace smoothing at the consumer | §4 (springs) |
| #361 turning on the spot | a pivot as a gait, the stance's yaw bounded by the hip | §2.7, §2.8 |
| #362 the sidestep | a heading's cadence, a crossover in a split stance | §2.7, §2.8 |
| #363 the orbit's cadence | the ground covered, for a body with no heading | §2.7, §2.8 |

## 6. Traps already paid for

- **The reference clips pause at the wrap** — six of eight looping clips hold
  a frame there ([clips.md](clips.md)); a strip column near phase 1.0 of a
  clip row may show the source's pause, not a gait defect. `Walk` and
  `Idle_A` close cleanly; prefer `Walk` as the walking reference.
- **A clip's frame 0 is an arbitrary export moment** — align it (`--align`,
  `Walk` = 0.5) or every column compares two different stride moments.
- **The neck counter is larger than the lean** (§2.5, #328's measurement):
  any term that pitches the trunk hinge and "takes it back off" pays the
  hinge angle, not the chord angle. Budget accordingly.
- **Never compare rigs by bone name** (retarget lesson); never trust a
  millimetre threshold across build environments (#1183, §1).
- **Judge a carve POSED and judge a walk MOVING**: idle was fine and the
  hunch appeared only in motion — a term verified at rest says nothing about
  what the gait adds.

## 7. A beast's gait *(#378)*

Everything above is a person's. A beast's motion is `anim/quadruped.rs`,
judged against `docs/research/research-08-quadruped-gait.md`; read the numbers
with `examples/gaitaudit` and judge by the strips and the moving body.

- **A speed in hip heights.** Froude number and stride are on the hip joint's
  rest height (`speed::measure_of`), `lambda = 2.05 h Fr^0.3`. 2.05 and not the
  recalled 2.3: see `QUADRUPED_STRIDE`.
- **Each leg a pantograph.** `quadruped::stand` finds, in the side plane, the
  one swing of the forearm or femur that with the blade and the metapodial
  turned by it the two-bone leg takes; alternating the two diverges near a
  leg's reach, where a millimetre at the ankle turns the thigh by more than the
  metapodial gives back. A body at rest stands its foot upright (`Foot::Stood`):
  only a stride is `Foot::Striding`, or the sit and the lying down move.
- **Each girdle rides on its own feet.** The two harmonics of each pair's load
  (`quadruped::Ride`), a vault at a walk, a spring at a trot and faster, flipping
  through nothing where the duty crosses a half. Everything reads footfalls:
  nothing asks a pattern's name. One depth (`quadruped::depth`), the bob on top.
- **A leg in the air folds last** (`quadruped::articulate`), its pad left where
  the plant and the roll left it but raised round the wrist, so nothing in the
  ground's account of a paw changes and a fold is nothing at both ends.
- **Traps paid for.** A fold past the half turn from flat flips a slerp: turn the
  toes about the side's axis. A swing past its reach must not hunt back. A
  swing short of its goal after the trunk moves read as a layered clip's until
  `Steps::placed` was re-read after the carry. A nod from the neck's own joint
  has a third the lever of one from the withers.
- **Kin.** Nothing asks a family: `quadruped::Kin` reads the upper arm against
  the forearm and cannon, so a cross moves between its parents.

### 7.1 An animal's gait

The species of `crate::animal` go by `anim/quadruped/animal.rs`, on the same
clock, legs and ground as the beasts above. A rig says so itself (`Rig::way`),
and every branch for them is on that: a body without one moves to the bit as it
did.

- **What sank them.** The trunk was let down until a leg taken as a straight
  stick reached its foot at both ends of a stance that grew with the pace: 4 to
  10 percent of the withers' height at a walk, 9 to 18 at a trot and a gallop.
  Three things hold it up now, and each is what an animal does: the blade
  swings with the arm, the foot rolls up over its toes before it leaves, and
  the ground a foot covers stops growing (`Terms::ground`). A faster stride is
  longer in the air.
- **One row a family** (`anim/manner.rs`): when it changes gait, what it gallops
  as, how it carries head, back, shoulders and tail. The motion reads the row
  and never asks for a name.
- **A body that has less room steps shorter.** `Way::room` is fitted when the
  animal is built: legs near straight at rest, or the long end of a slider,
  shorten the stride until the trunk need not sink for it.
- **Judge a slide on the skin.** A foot rolls over the tips of its claws, not
  over its toe joint, so a joint that moves is no slide. Follow the lowest
  drawn vertex from one frame to the next.
- **Traps paid for.** A roll that begins before six tenths of the stance slides
  the pad while it still bears. What a leg asks of the trunk has to fade in and
  out about its stance, or a change of pace drops the body for one frame. A
  back that bends lifts the withers off the plan: hips and withers are put back
  where the ride has them afterwards.

## Sources

Biomechanics: [Trunk lean metabolic optimum (Proc B)](https://doi.org/10.1098/rspb.2025.2717);
[running trunk inclination 5–7.5° recreational](https://www.tandfonline.com/doi/full/10.1080/14763141.2021.1873411);
[trunk flexion effects on limb mechanics](https://www.sciencedirect.com/science/article/pii/S0167945721000658);
[normal gait parameters (AAPM&R)](https://now.aapmr.org/biomechanics-normal-gait/);
[six determinants overview](https://whatispodiatry.com/the-six-determinants-of-gait-foundations-of-efficient-human-locomotion/);
[Pozzo, Berthoz & Lefort 1990, head stabilization](https://link.springer.com/article/10.1007/BF00230002);
[vestibulocollic head control review](https://pmc.ncbi.nlm.nih.gov/articles/PMC4157641/);
[Collins, Adamczyk & Kuo 2009, arm swing](https://journals.biologists.com/jeb/article/212/4/523/18953/Control-and-function-of-arm-swing-in-human-walking);
[straight-arm walking, bent-arm running (JEB 2019)](https://journals.biologists.com/jeb/article/222/13/jeb197228/2704/Straight-arm-walking-bent-arm-running-gait).
Craft: Williams, *The Animator's Survival Kit* ([walk-cycle positions](https://courses.cs.washington.edu/courses/cse459/19au/assignments/assignment_5/index.html)).
Practice: [Rosen, GDC 2014](https://www.gdcvault.com/play/1020583/Animation-Bootcamp-An-Indie-Approach);
[Clavet, GDC 2016 motion matching](https://archive.org/details/GDC2016Clavet);
Bollo, "Inertialization" GDC 2018.

### 7.2 On six or eight legs

Insects, spiders and scorpions share the ground and the flight's inputs with the rest and nothing else
(`anim/crawl/`). There is no pattern of footfalls to tune: the order comes out of three rules.

- **A foot stands where it stands.** It is a place in the world, kept until the leg lifts, and the leg is solved to it
  at every frame. Nothing slides because nothing asks it to follow the body.
- **A leg lifts when its own reach ends** - when the way from its hip to its foot is nearly the leg's length, or it has
  gone back further than its stride - and only while the legs beside it stand. Driven by one common phase, the hind legs
  set off already at the end of their reach and dragged.
- **Both ends of a swing are on the ground**: where it left and where it will stand, which is as far ahead of its place
  under the body as half the time on the ground carries it. A swing that ends where the body was at its beginning lands
  short in a curve.

What changes its pace - feelers, the rowing of a swimmer - has a phase that is added up frame by frame. Time multiplied
by the present rate jumps whenever the rate changes.

A body rears against the slope as far as its hind part allows, which its page knows (`Crawl::rears`).
