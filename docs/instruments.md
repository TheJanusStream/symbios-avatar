# The instruments, and the rules for trusting one

This crate is developed measurement-first, and its most repeated failure —
caught more than twenty-five times — is an instrument answering a different
question than its name asks. Every one had been passing; every one was caught
because **a number moved when the geometry had not**, or because two
instruments disagreed. This file is the fleet and the distilled rules.

## The gate

`scripts/gate.sh` runs fmt, the suite with every feature on, clippy on each entry of
CI's feature matrix, both doc gates, the wasm check and the no-default-features check,
side by side where they share no build lock, and skips a step that passed while
everything that can decide it is the same. A file the sources name and git ignores fails
it: nothing that reads one builds on a fresh clone. It says `gate: passed` only when every step
it owes has reported a pass and nothing it read moved under it. CI also runs the suite
with no features; no test is cut by a feature's absence, so that run proves nothing the
all-features one does not, unless a test leans on a feature without gating it.
`--viewer` adds the viewer's tests and clippy against this tree. `--libm` runs a chosen
set of tests (the filters are in the script: animation, the beast's face, charts, coats,
plans, records, fur, cages and junctions; the driver, rests, charts, budget and lexicon
in the integration target) with every libm function a last place or two off
(`tools/libm-nudge`), because CI's glibc differs from a desktop's.

`scripts/compare-published.sh` reads sixteen seeds of people and beasts against HEAD,
line by line, and exits 1 if anything moved: every field of each built avatar, its
texture maps by hash; records and share codes; the rows the eye can read, like joints and
bodies, in full. Sixteen seeds are a sample and no more.

A test that reads a body's shape and no texel builds it with
`Avatar::build_for_shape`, which paints a small atlas: a beast costs 70 ms against 535.

## The fleet

All under `examples/`, all release-built (`cargo run --release --example …`).

| instrument | what it measures |
| --- | --- |
| `render` | the software renderer: four-view contact sheets, `--head` close-ups, `--pass normal`, clip playback through the real retarget path; `--pass baked` the atlas's own occlusion, its ORM red (#501), which the lit picture never reads |
| `people` | people written as plain meshes with their painted atlas, each asked for by its seed and any axis of its record, standing or at the moments of a motion |
| `walkaudit`, `swimaudit`, `idleaudit`, `gestureaudit` | how a person moves: gait excursions and planted feet, the stroke, the idle, the roster of gestures |
| `render -- --far 12`, `--tier far` | the distance tier (#350): `--far` draws each view at the pixels a 1080-line, 60-degree camera spends on it that many metres off, scaled back up so sheets stitch (proved byte-identical at the near framing); `--tier far` builds the far tier and draws it in the hair's place, `--tier near` builds it and draws the near hair - the control that asking for a far tier moves no byte; `--budget` prints both tiers |
| `render -- --gallery 16` | many rolls of one plan side by side (#365): one standing side view per seed, each filling its tile on one ground line; `--pass silhouette` draws them black on white, which is how a creature's shape is judged; `--to-scale` draws them all at the largest body's scale, for comparing sizes; `--quadruped` for the beasts and `--winged` for what flies; `--family lion` keeps the rolls of one species and `--family cross` the crosses (#366), printing each tile's seed, its coat and its sliders; `--portrait` draws each head alone from the front three quarters, which is where a face is judged (#367) |
| `render -- --quadruped --close head` | a beast's face (#367): front, three-quarter, side and top, framed on the head without its neck, which is as long as the head and shrinks the face to a third of the view; `--jaw 25` opens the hinged jaw, `--tongue 0.8` turns the tongue out over the lip (with both, a pant); `--species "snow leopard"` is any species by its name, `--species "wolf+fox@0.3"` a cross, and `--coat` any coat; `--close foot` frames a paw or a hoof |
| `render -- --quadruped --speed 3 --strip 8` | a beast's gait (#370): eight side views across one cycle, each frame's feet on the ground and the trunk's pitch and the loin's arch printed under it, each as its change from the rest pose; `--gait canter` (or walk, trot, pace, gallop, rotary-gallop) holds one pattern whatever the speed; `--gesture "Play Bow"` plays an emote across the strip instead, `--swim 0.6` a paddle and `--leap 3` a jump; with `--gesture Sit --rise` (or `"Lie Down"`), getting up from the state, and with `--gesture Sit --interrupt SECONDS` the driver asked for it and told to get up that many seconds in, part of the way down or held, from the asking to standing again (#377). Every strip draws a dashed ground line across each frame, over the body, so skin below the ground shows below the line: the renderer has no ground plane, and its backdrop stands behind the body (#377). `--gesture NAME --at 1` draws one moment of a gesture, its four views on the same line - `--at 1` the pose a state ends in |
| `render -- --far-body 1600` | the light body for afar (#603): the whole body as one mesh of that many triangles, in the colours of its own atlas; with `--far 40` at the pixels a camera that many metres off spends on it |
| `render -- --graze --strip 8` | a beast or a bird with its head down in the grass (#603), and the figures it is laid down by; a body that cannot reach the ground says so |
| `render -- --sit 0.45 --strip 8`, `--lie 0.5` | a person sitting down on a board that high behind them, or lying down on a bed, from standing to down across the strip (#603); `--turned RADIANS` turns the camera of a strip |
| `walkaudit --quadruped`, `swimaudit --quadruped`, `idleaudit --quadruped`, `gestureaudit --quadruped` | the same four instruments on a beast (#370): its walk, trot, canter and gallop driven, with the hips' and withers' rise and fall and worst step in a frame, the rock, the fold, the head's swing and a paw's slide through midstance (`--seed` for a rolled one); the paddle's closure, mirror and pull; the idle with no free arms and the trunk, not the head, over the feet; and the beast's roster over ten bodies, with strain, the trunk's height, any paw off the ground, the drawn skin's lowest through the clip (below zero is in the ground) and each state's seconds, getting up from Sit and Lie Down as rows of their own, and a table of what each body rests on at the end of each: the lowest skin of its haunches, hind feet, forelegs, forefeet and chest (#377) |
| `gaitaudit` | a beast's gait read off the real driver against research-08 (#378), per body and gait: stride against Alexander, duty, the leg's angle at touch-down and lift-off, the pantograph's two bones, carpus, MCP, hock and MTP in swing and stance, the leg's length change, the swinging foot's clearance, the head's, withers' and pelvis's bob with its phase, the spine's bends, the planted slide and the worst one-sample jolt of any joint; `--kin wolf`, `--seed N`, `--verbose` for where a jolt came |
| `render -- --close throat` | the neck and the collar: front, three-quarter, side and rear three-quarter; `head`, `hand`, `foot`, `chest` and `crotch` frame the others |
| `locomotion` | procedural gait vs baked clips: feet-to-ground across body scales and grades, and what the imported set does between its own frames |
| `dump`, `retargetaudit`, `bakeclips` | mesh export, clip retarget checks, artifact baking with its loop-seam and teleport readings |

The second instrument is the Bevy viewer (`../bevy_symbios_avatar`,
`--example viewer`): `--face` framing, `--still`, `--shot`, `--gait/--cadence/
--pace/--phase`, `--clip`. **The two-renderer rule:** a defect visible in one
renderer is the renderer's; a defect visible in both is the body's. No
judgement is final on one instrument.

## The rules

1. **When a number moves and nothing physical did, suspect the measurement
   first.** The converse too: when a real change reads as no change, the
   instrument may be blind to it (a median over the face's 2:1 quads once read
   a halving of every edge as `3.53 → 3.58`).

2. **Ask the surface, not the vertex list.** Bisect against
   `PolyMesh::contains`; never bin vertices in a height window (row spacing
   changes under you and the window comes back empty — and `f32::MIN - f32::MIN`
   is a tidy zero). Share of *area*, never share of *vertices*.

3. **Ask the crate for its constants.** A tool carrying its own copy of a
   fraction, a landmark or a build path measures the crate that existed when it
   was written.

4. **Report a quantity in the units its subject is designed in**, and check
   the units of the number in a failure message before explaining it. Compare
   at equal stature or not at all; before comparing a rate against a reference,
   divide out the reference's size; prefer the quantity itself to a difference
   of it. A reference encodes a style as often as an anatomy — it is not an
   authority on size.

5. **Distrust single-number summaries.** If a population can be bimodal, look
   at the distribution; if a quantity has a direction, report it per direction;
   if a test bound is handed out by step index instead of by anatomy, it is
   true of the span and of no particular body.

6. **Anchor on constructed landmarks, not measured crests.** An instrument
   anchored on a crest follows the surface it is supposed to judge.

7. **A guard per axis does not guard the product** — see `docs/budget.md`.
   If two tests each pin one axis at its worst, write a third that pins both.

8. **Know what each renderer cannot see, and re-ask when it changes.** The
   software renderer sees nothing outside the atlas it is handed, and a relief
   is only as visible as the light angle chosen for the shot. Before concluding
   that a change is invisible, check whether the thing that made it invisible
   is still there.

9. **Print the number the test computes.** A test that computes its worst case
   and asserts silently makes the figure obtainable only by breaking the
   build; the budget tests print theirs under `--nocapture` for exactly this
   reason. When a bound must tolerate slack, write the measured reason for the
   tolerance beside it.

10. **Read the construction before modelling it.** Issues filed from
    arithmetic about unread code have a perfect record of dying in their own
    first measurement. Everything that survives comes from an instrument.

11. **Render before believing.** Quality defects have passed every test this
    crate owns; when a test disagrees with the render, suspect the test. The
    two-renderer rule above decides whose defect it is.

## Goldens: the render tool's own gate, and why it is local

`examples/render` is the instrument every other judgement leans on, and it has
twice produced a false diagnosis. `--golden` is its insurance: two fixed
questions — the DEFAULT record's standing sheet and its head close-up —
rendered through the very path every other run uses and resolved down one
factor.

```sh
cargo run --release --example render -- --golden bless   # write the fixtures
cargo run --release --example render -- --golden check   # compare against them
```

Run it bare. `--golden` composes with no other flag, because a fixture that
moves with a flag set is not a fixture. `check` exits nonzero on drift and
names the worst channel and the share of pixels past
`GOLDEN_PIXEL_SHARE`; the tolerances are two steps of sRGB per channel and half
a percent of pixels, sized to sit under what an eye can judge and over the
float wobble two machines disagree by.

**The fixtures are deliberately NOT committed** (owner decision, 2026-08-18),
so `tests/golden/` is empty on a fresh clone and there is no `cargo test` gate
behind this. That makes it a *session-local* instrument, and the workflow it
needs is different from a committed golden's:

1. **Bless before you change anything**, on the tree as you found it. A golden
   blessed after a change is a photograph of the change, not a baseline.
2. **Check after**, and read the number rather than the verdict. A shading
   change should move a large share of pixels; a geometry change should move a
   small share in one place. A drift you cannot explain is the finding.
3. **Re-bless deliberately**, having eyeballed the sheets, when the drift is
   the change you meant to make.
4. **Do not trust a green check across a rebuild of the fixtures.** The
   comparison only means something while both sides came from the same bless.

What this costs, stated plainly so nobody rediscovers it as a surprise: a
shading change that lands without a bless-and-check has no baseline at all,
because the previous session's fixtures are gone. The insurance is real but it
is only as good as the habit, which is the trade the owner took to keep binary
fixtures out of the repository.

## The backdrop: where the wall stands

Every render stands a wall behind the subject, square to the view, for the
shadow to land on. It used to stand a fixed third of the frame's span behind
the frame's centre, which is behind a person and inside a beast: a close-up's
span is the part's own, and a beast's barrel runs the better part of a span
behind it. The wall hid what was behind it, and what it left in front read as
the body's own defect - a round lump hanging under a horse's belly that was the
far hind leg's stifle, the rest of the leg behind the wall (#379). The wall
now stands behind everything the frame draws, on every body: a person was cut
too, the head close-up's view from above through the shoulders and the side
view past the far hand, so the goldens were blessed again on a tree where
nothing else had moved (#380).

```sh
cargo run --release --example render -- --quadruped --walls 3000  # per view and frame: past the old wall, and behind the wall now
```

`cargo test --release` runs the instrument's own test of it
(`nothing_a_frame_draws_stands_behind_its_backdrop`).

**A piece of a body that floats free in one view and not another is a framing
question before it is a mesh one.** Render it with `--pass silhouette`, which
draws no wall: a piece the wall was hiding comes back whole there.
