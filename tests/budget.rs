//! What one avatar is allowed to cost.
//!
//! The first consuming application is wasm32 on WebGL2, where the ceiling is
//! one draw call per skinned mesh and there is no batching to hide behind. That
//! makes the budget a property of the engine rather than of the app: a body that
//! costs too much cannot be made cheaper by whoever renders it.
//!
//! Two tests, deliberately. One is a **ratchet** at the figure the crate has
//! actually reached, so nothing silently gets worse; the other is the
//! **target**, which was ignored until it could pass and passes now. Writing
//! only the target would leave a red test in CI and teach everyone to ignore
//! it; writing only the ratchet would quietly bless whatever today happens to
//! cost.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use symbios_avatar::face::{Canon, Skull};
use symbios_avatar::hair::clump::{Bed, Sowing};
use symbios_avatar::hair::{
    BrowStyle, ChinStyle, Cut, FlankStyle, Follicle, Growth, HairRecord, MoustacheStyle,
    ScalpStyle, Tress,
};
use symbios_avatar::{Archetype, Avatar, AvatarRecord, Vec3};

/// Triangles a WebGL2-tier avatar may draw.
///
/// The upper end of the 15–30k band the reference games sit in.
///
/// **Retaken and left where it is** (#292, 2026-08-19). `torso::refine_chest`'s
/// second pass wanted this at about 30,600 and the decision went the other way
/// once the pass was measured rather than argued: see `torso::CHEST_PASSES`,
/// whose docstring carries what 596 triangles bought and what it did not.
//
/// **RELAXED to 31,500 during the junction re-mesh** (milestone #10, owner's
/// method): geometry is being judged by render, not against this number, and
/// the reconciliation is #308's wireframe de-densify pass — which re-tightens
/// this to what the finished body measures. The welded hand (#297/#298) costs
/// about 1,150 at the dearest corner over the six appended solids it replaced.
/// **31,500 → 32,000** for the trapezius (#302): the shoulder band is split
/// once so the fill has surface to hold it, 432 triangles at the dearest
/// corner; #308 reconciles.
/// **32,000 → 32,600** for the swelled chest's own refinement pass (#311):
/// a lobe past 1.4× the reference footprint was split once more over its
/// steep walls, about 1,200 at the dearest rolled corner. **Back to 32,200**
/// at #312, when that pass started selecting cells by the relief they carry
/// rather than by footprint: 44 cells on the dearest rolled body where there
/// were 470, and the product corner measures 31,554; #308 reconciles.
///
/// **RECONCILED AT THE HAIR OVERHAUL'S RELEASE SLICE and left at 32,200**
/// (#351, 2026-09-16). Re-measured on this file's own heads: the product
/// corner is 31,962 with `hair::clump::MAX_TRIANGLES` at its new 3,300 (it was
/// 31,668 at 2,850), the greedy-hair body 30,314, the default body 28,444. The
/// hair overhaul (#338-#350) spent nothing here that a rolled body pays: a
/// helmet is a record's choice, and the tenth of re-rolls that now draw one
/// cost about 50 triangles of mean hair per tenth.
///
/// **RAISED TO 33,500 at #353, by the owner's call (2026-11-06)**, when the
/// sweeps started visiting the bodies a re-roll actually makes. The six seeds
/// were not the dearest: over 300 rolled seeds the tail was lean, thin and
/// tall, and every one of its dearest bodies wore a top whose notch fill had
/// climbed over the jaw (`no_top_climbs_onto_the_head`, fixed in
/// `garment::close`). With the collar fixed, the composites' lean, thin, tall
/// corners are pinned on twenty seeds beside the six ([`corners`],
/// [`CORNER_SEEDS`]), and this target is what the product of the dearest of
/// them and the greediest legal hair needs: **33,440 at seed 2 long broad,
/// lean thin tall at frame 0**, measured 2026-11-06, the bald body there
/// 30,142 and the leftover 3,358 for a hair ceiling of 3,300 whose floor is
/// 3,276. It holds by 60 (it was 33,200 for a few hours, which held over six
/// seeds and broke over eighty).
///
/// **What it does not cover, and says so** - printed by
/// `probe_the_rolled_population` every time it runs: the head envelope's ends
/// past the (1, 1) pin (31,954 bald at (3, 3)), and the heavy, fat, feminine,
/// tall corner (mass +2, body fat at the top of its range), a documented tail
/// by the owner's call rather than a pinned corner. With each seed's own hair
/// over seeds 0-79 it reads p50 31,888 and p99 34,160, and puts 10 of 320
/// bodies past this target, the dearest 34,664 (seed 2 long broad, frame +1).
/// Re-measured at #489 under generation 12: 32,476 bald at (3, 3); the heavy
/// corner p50 31,962 and p99 34,310, 11 of 320 past, the dearest 35,048 (the
/// same body); and a new tail the sweeps do not reach, 300 rolled seeds at the
/// long broad pin bald to 30,892 (seed 207), 766 past the swept corner -
/// reported in `docs/budget.md` for the owner, not yet explained.
///
/// **The product it holds is a bound since #489, and the target does not
/// move.** It was read off one fixed record built on every swept body, and
/// that record was the dearest legal hair on two other heads only. The hair
/// ceiling grows no more than `hair::clump::MAX_TRIANGLES` of any head (a
/// solid head included: the most of one no tier can thin is 2,934), so the
/// dearest head with any legal hair on it is the dearest bald body plus that
/// ceiling: **33,426** = 30,126 + 3,300 at seed 2 long broad, lean thin tall
/// at frame 0, 74 under. Built, the hair derived on that head asks 4,738 and
/// reads 33,412, the old record 33,420. The tier holds a head to the ceiling
/// only within [`TIER_SLACK`], so the bound must fit under the target with
/// that slack on it: 33,459.
///
/// **LOWERED TO 25,000 at milestone #16, by the owner's call (2026-11-22):
/// bank the savings and keep the hair ceiling.** Round B took 9,002 triangles
/// off the dearest bald body: the face's refinement halves DOWN where its
/// cells were already fine across (#189, the nose-base pair's second pass and
/// the lip band), and a garment's inner wall no longer draws the trunk's
/// refinement a second time (#493). The owner chose to bank them rather than
/// spend them on hair, so `hair::clump::MAX_TRIANGLES` stays 3,300, and that
/// pins this constant inside a window. The leftover test wants the ceiling
/// under what the dearest bald body leaves and spending at least 80 percent
/// of it, so the target sits between that body plus 3,300 and plus 4,125,
/// and the product bound puts [`TIER_SLACK`] on the bottom. Measured
/// 2026-11-22: the dearest bald body is **21,124**, seed 2 as rolled, lean
/// thin tall at frame 0 (the long broad head, which the face's refinement
/// cost most, was the dearest before this round), so the window runs from
/// 24,457 to 25,249. At 25,000 hair is left 3,876 and spends 85 percent of
/// it, 543 over the product bound (24,424 + 33) and 249 short of the 80
/// percent line. The greedy-hair body reads 22,706 and the default body
/// 20,878.
///
/// **And what it does not cover, re-measured the same day** by
/// `probe_the_rolled_population`. The lean, thin, tall corners over eighty
/// seeds rather than twenty reach 21,172 bald (seed 31 long broad, frame
/// +2), bounded at 24,472 with the hair ceiling on it: inside, with the
/// slack. The heavy, fat, feminine tail is not: with each seed's own hair
/// over seeds 0-79, 2 of 320 bodies read past this target, the dearest
/// 25,150 (seed 64 long broad, frame +1), where 11 of 320 read past 33,500 at
/// #489. Seed 207 at the long broad pin, that tail reached by a natural roll
/// (#491), is 22,084 bald, 960 past the swept corner, and the hair ceiling on
/// it would read 384 past. The 80 percent line is read on the swept corners,
/// so this target cannot be raised to cover them without raising the hair
/// ceiling too; the tail stays reported, not pinned, by the owner's call of
/// 2026-11-06.
///
/// **25,000 -> 25,300 during milestone #25's re-mesh** (2026-12-06), by the
/// owner's standing rule for a re-mesh: a limit hit mid-re-mesh is raised with
/// a note pointing at the de-densify pass (#525), which re-tightens this and
/// [`TRIANGLE_CEILING`] to what the finished body measures. The chin's turn
/// and pad (#515) put 292 triangles on the dearest bald body, seed 2 as
/// rolled, lean thin tall at frame 0, now **21,682**: the rows it halves and
/// the row it cuts through the chin's anchor, over the chin's front. With the
/// hair ceiling and the slack on it that is 25,055, past 25,000. Set at
/// 25,300, which spares 245, about the 237 the product bound had to spare
/// after #514; hair is left 3,618 and spends 92 percent of it.
///
/// **25,300 -> 25,550 during the same re-mesh** (2026-12-06), by the same
/// rule. The chin's turn drawn on twice the rows (#531) puts 264 more on the
/// same corner, now **21,946**, and with the hair ceiling and the slack on it
/// that is 25,319. Set at 25,550, which spares 231, about what it spared
/// before; hair is left 3,604 and spends 93 percent of it.
///
/// **25,550 -> 26,850 during the same re-mesh** (2026-12-06), by the same
/// rule. Meshing the neck's sides and nape (#517), the column split by size
/// down to 0.15 head radii, the back of the head with it and the head's coarse
/// faces below its joint at any azimuth, puts 1,324 more on the same corner,
/// now **23,270**, and with the hair ceiling and the slack on it that is
/// 26,643. Set at 26,850, which spares 207, about what it spared before; hair
/// is left 3,580 and spends 93 percent of it. The default body reads 22,410
/// and the greedy-hair body 24,308.
///
/// **26,850 -> 26,700 at the re-mesh's de-densify pass** (#525, 2026-12-08),
/// which re-tightens what the re-mesh raised. The passes after the neck's own
/// halve the back of the neck's tall cells down their length instead of
/// quartering them (`face::neck`'s `HALVE_BEHIND`), and the dearest bald body,
/// still seed 2 as rolled, lean thin tall at frame 0, is **23,108**, 176 under
/// the 23,284 it read before the pass; with the hair ceiling and the slack on
/// it that is 26,481. The rest of what the re-mesh added, 1,984 on this body
/// since Round B, stays: under the chin and round the nape's hollow its rows
/// turn 6 to 33 degrees each, as far as the trunk's edges or further, and the
/// sides of the neck keep their columns because halving there moved the apex
/// of a fan the column already had (#499). Set at 26,700, which spares 219,
/// about what the re-mesh spared; hair is left 3,592 and spends 93 percent of
/// it. The default body reads 22,272 and the greedy-hair body 24,250.
const TRIANGLE_TARGET: usize = 26_700;

/// Triangles a WebGL2-tier beast may draw.
///
/// **Its own constant since milestone #16** (2026-11-22, the owner's call to
/// bank Round B's savings). A beast was judged against [`TRIANGLE_TARGET`]
/// while that was 33,500, and Round B, which changed no beast, lowered it to
/// 25,000, under the dearest beast. This holds beasts where they stand
/// instead: the dearest built is **28,960** (a horse, every axis low at
/// 0.05 m) and the dearest bald **20,452** (seed 18), which with fur's own
/// ceiling on it (`hair::fur::MAX_TRIANGLES`, 9,000) is 29,452. Over 300
/// rolled beasts the dearest bald is a cat at 20,608 (seed 289,
/// `probe_the_rolled_population`), 29,608 with the ceiling on it. Set at
/// 29,800, over both, with about the libm cushion [`TRIANGLE_CEILING`] keeps
/// on the second. Still inside the 15-30k band the reference games sit in; a
/// winged body is held to its own public ceiling, `wing::MAX_TRIANGLES`.
const BEAST_TRIANGLE_TARGET: usize = 29_800;

/// How far past `hair::clump::MAX_TRIANGLES` the tier may leave a head of hair
/// (#489, found by the gate's `--libm` run). `tiered` stops after its scaling
/// passes with no final clamp, and a shell it cannot thin slows it, so its hold
/// on the ceiling is not exact: under CI's libm (the nudge down by one place)
/// the hair derived on seed 2 long broad, lean thin tall at frame 0 is tiered
/// to 3,306, six over, where 2,080 random legal records under the local libm
/// grew at most exactly 3,300 (#489's critic). One percent of the ceiling; the
/// product bound carries it, and a record that needs more is the tier's defect
/// to fix, not this number's to grow (#492). Held on a fixed random sample of
/// mixed legal hair on every run, under both libms, by
/// `the_tier_holds_a_sample_of_mixed_legal_hair_to_the_ceiling`.
const TIER_SLACK: usize = 33;

/// Draw calls a WebGL2-tier avatar may cost.
///
/// **Four, by the owner's decision of 2026-08-02, and it was three.** Three
/// would mean folding the eye globes into the skin material and giving up the
/// specular eye at exactly the framing a face is judged from — a quality loss
/// taken to satisfy a number. So the bar is four draws with each one justified
/// by a material the others cannot provide: skin takes the atlas, hair is
/// alpha-tested, cloth has its own roughness, an eye is glossy. See #6, whose
/// criterion 1 this is.
const MESH_TARGET: usize = 4;

/// Triangles the crate currently draws, across the whole parameter space.
///
/// Not a target — a high-water mark. Lowering it is the work; raising it needs
/// a reason written down beside the change.
///
/// What follows is that ledger, oldest first: each layer's figures were true
/// when written and are corrected by the layers under it, so only the last
/// speaks for the constant.
///
/// It rose from 29,600 when the front of the head was refined (#59): the head
/// arrives from the cage with a mean mesh edge of 24 mm and every feature a
/// face needs is smaller than that, so there was nothing there to shape. The
/// refinement is graded and confined to the face, and a third pass went in with
/// #59 because a nostril crease is 5 mm wide and 7 mm cells cannot hold one.
/// Three passes cost about 4,800 triangles against the 12,000 two more whole
/// subdivision levels would, and take the face to a 3.6 mm cell.
///
/// Measured after that, the dearest legal record — maximum hair, every axis at
/// its most expensive — is 25,660. This ceiling has four thousand of slack in
/// it and is due a ratchet down; it is left where it is only because lowering a
/// ceiling in the same change that raises a cost hides which did what.
///
/// It was 43,500 before the hair cut (#40), of which hair alone was 30,208.
/// Sampling each lock by how far it actually travels, rather than giving every
/// lock the count the crown row needs, took hair to 15,976 without touching the
/// cross-section, the group count, or any axis a creator sets.
///
/// One thing that used to be true here no longer is. A body's cost used to be
/// almost independent of its parameters, because every lock cost the same and
/// the group count was fixed; now a lock's price follows its length and its
/// wave, and a head of hair ranges over more than a factor of five. What keeps
/// the ceiling is [`symbios_avatar::hair::clump::MAX_TRIANGLES`], which tiers
/// the clump counts down when the rest of the axes are expensive. (That constant
/// went with the shell at #202 and came back at #209, for the same reason it
/// existed: a record can ask for hair the budget does not hold.)
///
/// **Up 100 while #61 moved both sides of it, which is worth writing out because
/// the two nearly cancelled and neither is small.**
///
/// The face's refinement bands became fractions of each head's own lower face
/// rather than raw skull radii, because a face-length axis slides the whole
/// feature stack through bands measured in radii and the lip line walks out of
/// its own refinement at both ends. On the default body that re-basing is
/// bit-identical — it was derived from that body — and off it, it costs: a band
/// edge lands ON a ring of faces rather than between them, so seed 42's stretch
/// differing from the default's by 1.4% moved a whole row of quads inside and
/// cost 976 triangles.
///
/// It was paid for twice over. The finest pass came in from ±0.85 of a lip stack
/// to ±0.7, where the groove it exists for is seven parts in ten thousand of its
/// peak — 390 triangles on the default and 750 on the dearest. And `refine_face`
/// now asks its azimuth of the UNSECTIONED head, so a narrow skull no longer
/// passes more of its own circumference into every band: that alone was worth
/// 2,700 triangles between the two ends of the breadth axis, a tenth of the
/// whole avatar decided by which way a slider was pushed.
///
/// Net, measured: the default fell from 27,464 to 27,078, every seed the test
/// below rolls fell too, and the 100 is bought entirely by the corners the test
/// now visits — the dearest body reachable anywhere in the space is seed 42 with
/// a long broad skull at 29,886, where six seeds as rolled reach only 29,352.
/// The high-water mark rose because the space being measured grew, not because
/// a body got dearer.
///
/// **What is left of it, measured 2026-08-11 rather than quoted: 82.** The
/// dearest corner is still seed 42 long broad and it stands at 29,818, of which
/// #181's dorsum band is the last 548 — the figure on this constant's own
/// docstring was 29,886 and the one on #115 was 29,092, and neither was within
/// two hundred of the truth by the time it was next needed. The test below
/// prints it now instead of computing it and throwing it away, so the next
/// proposal can start from a number rather than from a docstring.
///
/// **Down 1,200 because a dressed body stopped drawing the skin under its
/// clothes** (#46/#117). The saving is the whole claim of both garments less
/// the row of faces their hems run through, which has to stay drawn now that
/// the hems are smoothed off the face boundaries they were cut along: 1,490
/// triangles claimed, 274 given back, 1,216 net on the default body and 1,236
/// at this corner. It is a ratchet rather than a target, so it moves down with
/// the measurement and not to the nearest round number; `garmentaudit` prints
/// the claim, the give-back and the net.
///
/// **Up from 28,700 for the jaw-band refinement pass, by owner decision**
/// (#196, 2026-08-12): the tenth `FACE_PASSES` entry costs 2,848 at the
/// dearest sweep corner — 31,430 measured at seed 42 long broad — and the
/// owner chose the smooth crease on the A/B sheet over the arithmetic.
///
/// **And back DOWN to 28,900 when hair became clumps** (#202). A ratchet moves
/// down with the measurement, which is the whole of what makes it one: the
/// dearest sweep corner reads 28,722 now against 31,430, because the shell and
/// its locks cost about 3,000 triangles that 150 scalp clumps do not. The jaw
/// pass has not been given back — it is still in every one of these figures —
/// it is simply no longer sitting on top of the dearest hair the old system
/// could grow.
///
/// **And down again to 27,800, which is fifty over the measurement** (#209). The
/// dearest corner this sweep reaches is 27,750 at seed 1 long broad and has been
/// since #204; the constant was left round while the hair catalogues landed one
/// after another, and a ratchet that is left round is a ratchet with 250
/// triangles of drift in it. Fifty is thin on purpose — a ratchet moves down
/// with the measurement and not to the nearest round number.
///
/// **And UP 50 to 27,850 when a re-roll started drawing the whole scalp
/// catalogue** (#203), which is the direction this constant's own first
/// paragraph says needs a reason written beside it. The reason is that the space
/// being measured grew rather than that a body got dearer: every rolled body
/// wore a `Crop` from #204 until #203, and a crop is the cheapest of the five
/// styles. Rolling all five moved the dearest corner in this sweep from 27,750
/// to 27,786.
///
/// **Thirty-six triangles is the whole cost of it, and that is the interesting
/// number.** The dearest scalp style costs nearly three times a crop per card,
/// so this could as easily have been two thousand; it is thirty-six because
/// #209 sized each style's clump count by what a card of it actually costs. The
/// sizing was done for the greedy corner and this is what it bought at the
/// rolled one.
///
/// Note what this does NOT guard, because it is the corner that mattered at
/// #209 and it is guarded somewhere else now: a record off the network choosing
/// its own hair rather than rolling it. That product is bounded by
/// construction — the dearest bald body plus `hair::clump::MAX_TRIANGLES` — and
/// `the_hair_ceiling_is_what_the_budget_actually_leaves` re-measures both halves
/// rather than ratcheting the product.
/// **Up 1,036 to 28,300 for the chest's refinement pass** (#285,
/// 2026-08-19), which is the direction this constant's own first paragraph says
/// needs a reason written beside it. The reason is #271's bound: the trunk's
/// surface ring carries ONE facet between the midline and the first vertex out,
/// so a paired chest needed 30 to 40 mm of relief before a section read as
/// two-sided at all, and a male pectoral stands 10 to 20. Measured with
/// `examples/chestsection --lobe` on the default body, a 30 mm lobe's sternal
/// groove went from 0.78 mm to 5.64 and the threshold dropped under 25.
///
/// The dearest corner is seed 1 long broad at 28,286 against 27,250 — a spend
/// of 1,036, well inside the 2,000 the owner capped `torso::refine_chest` at,
/// and the cap was never what bound it. It is twice what the skin alone costs,
/// and that factor is the interesting number:
/// a refined trunk is a refined GARMENT too, because the cloth is cut from the
/// body's own faces. `examples/chestsection --band` counts the skin and is
/// exact about it — its perimeter-aware prediction matched the measurement to
/// the triangle at every band tried — and it cannot see the second half of the
/// bill. A costing probe on the skin is a lower bound on a dressed body.
///
/// It was paid for out of hair rather than out of the target: see
/// `hair::clump::MAX_TRIANGLES`, which fell 3,300 → 2,938 in the same change
/// because it is defined as what the body leaves. That constant's own floor —
/// #209's rule that no re-rollable head is ever trimmed, measured at about
/// 2,750 — is what held the refinement to one pass instead of two, and it
/// bound long before this ceiling or the owner's cap did.
///
/// **Up 100 to 28,400 for the chest band's floor** (#292, 2026-08-19). The
/// pass itself is unchanged; what moved is where it stops, from 0.05 of the
/// waist-to-girdle span to −0.10 — the value #285 measured, wanted, and could
/// not afford. It costs 108 triangles on the dearest bald body (27,032 →
/// 27,140) and 108 here (28,256 → 28,364), and it is correctness rather than
/// resolution: a band edge INSIDE a lobe reads as a fold, which #284 measured
/// at 5.40 mm of false notch, and at 0.05 that edge sits in the lower tail of
/// any chest that age and lift together drag down.
///
/// It was paid for out of hair again — `hair::clump::MAX_TRIANGLES` 2,938 →
/// 2,830 — rather than out of [`TRIANGLE_TARGET`], which is the choice #292
/// made when the second pass did not earn the target's raise. The leftover is
/// 2,860 and #209's floor under that ceiling is about 2,750, so there is 80
/// triangles of room left there and no more: the NEXT thing the trunk wants
/// comes out of the target.
//
/// **RELAXED to 29,600 during the junction re-mesh** — see [`TRIANGLE_TARGET`]
/// and #308. Dearest corner measured 29,508 with the welded hand in, and
/// 29,940 with the trapezius's shoulder band split (#302): **29,600 → 30,000**.
/// **30,000 → 31,000** for the swelled chest's refinement pass (#311): the
/// dearest rolled corner measured 30,782 with it. **Back to 30,000** at
/// #312, with the pass selecting by relief: 29,906 at the dearest corner;
/// #308 reconciles. **30,000 → 30,200** for the hair refinement (#316):
/// staggered hangs and per-card hairlines lengthen about half the cards a
/// little, 30,116 at the same corner; #308 reconciles.
///
/// **RECONCILED AT THE HAIR OVERHAUL'S RELEASE SLICE and left at 30,200**
/// (#351, 2026-09-16). The dearest corner is still 30,116 at seed 1 long
/// broad, 84 under, because nothing a re-roll draws on these six seeds moved:
/// #338's helmet and sculpted styles are a record's choice, and the tenth of
/// re-rolls #351 gave a helmet is a coin on its own stream that lands on none
/// of seeds 1, 7, 23, 29, 42 or 99. Measured on the same bodies, a helmet on
/// the dearest of them would read 30,568 (a bun) against 30,534 for the
/// dearest card style put there.
///
/// **That was also this ratchet's blind spot** (#353): the six seeds were not
/// the dearest bodies a re-roll makes, and the dearest were a cloth defect - a
/// top's collar fill climbing over the jaw - which `garment::close` no longer
/// does. **Up to 32,050 when the sweep started visiting the composites' dear
/// corners** ([`corners`]: lean, thin and tall at five places on the frame
/// axis, on twenty seeds at the two dear heads), which is the direction this
/// constant's first paragraph says needs a reason beside it. The reason is the
/// one #61 gave: the space measured grew, and no body got dearer - every seed
/// the sweep visited before reads what it read. Measured 2026-11-06 with the
/// collar under its level line: **32,012 at seed 2 long broad, lean thin tall
/// at frame 0**, where the six seeds alone reach 29,988 (seed 1 long broad).
/// **Set at 32,200, not just over it**: under the gate's libm nudge (CI's
/// glibc rounds differently, `scripts/gate.sh --libm`) the same body read
/// 32,056 two steps up, past a ceiling of 32,050, so the margin covers about
/// four times the swing the nudge showed.
///
/// **32,200 -> 32,600 for generation 12** (#486, Overlands #1953, the main
/// session's call): no body got dearer, a seed re-rolled. Seed 2 rolls a
/// masculine frame now, and with it a TiedBack scalp and a full beard
/// (Chevron, Full and FullConnect) where it wore a Curly crop and none, so its
/// long broad, lean thin tall corner at frame 0 - the same dearest corner, its
/// composites set rather than rolled - wears that hair: **32,452**. Set at
/// 32,600, that mark plus the 144 the old pin kept over its libm-nudged
/// reading (32,200 over 32,056); the nudged reading of the new mark is the
/// gate's `--libm` to check. The target
/// does not move, and nor does `hair::clump::MAX_TRIANGLES`.
///
/// **32,600 -> 23,600 at milestone #16** (Round B, 2026-11-22): re-pinned to
/// the mark the round left, as #308 promised the re-mesh's raises would be.
/// The dearest corner is now seed 2 as rolled, lean thin tall at frame 0, at
/// **23,428**, 9,024 under the 32,452 mark, from the face's refinement
/// halving DOWN (#189) and a garment's inner wall no longer drawing the
/// trunk's refinement twice (#493). The same seed's long broad head, the
/// dearest until now, gave more back: the face's refinement cost it most. Set
/// at 23,600, the mark plus about the libm cushion this pin has kept since
/// #353.
///
/// **23,600 -> 23,900 during milestone #25's re-mesh** (2026-12-06), by the
/// owner's standing rule for a re-mesh: a limit hit mid-re-mesh is raised with
/// a note pointing at the de-densify pass (#525), which re-pins it to what the
/// finished body measures. The dearest corner is still seed 2 as rolled, lean
/// thin tall at frame 0, at **23,702**: 274 over the mark it was pinned at,
/// 266 of them the rows under the chin (#514, the eleventh `FACE_PASSES`
/// region). Set at 23,900, the mark plus about the same libm cushion.
///
/// **23,900 -> 24,200 during the same re-mesh** (2026-12-06), by the same
/// rule. The dearest corner is still seed 2 as rolled, lean thin tall at frame
/// 0, at **23,970**: 268 over 23,702, the chin's turn and pad (#515, its
/// halved rows and its row through the anchor) adding 292 and its hair, which
/// re-draws on a changed face, 24 fewer. Set at 24,200, the mark plus about
/// the same libm cushion.
///
/// **24,200 -> 24,450 during the same re-mesh** (2026-12-06), by the same
/// rule. The dearest corner is still seed 2 as rolled, lean thin tall at frame
/// 0, at **24,242**: 272 over 23,970, the chin's turn drawn on twice the rows
/// (#531) adding 264 to the body and its hair 8. Set at 24,450, the mark plus
/// about the same libm cushion.
///
/// **24,450 -> 25,700 during the same re-mesh** (2026-12-06), by the same
/// rule. The dearest corner is now seed 2 long broad, lean thin tall at frame
/// 0, at **25,460**, 1,218 over 24,242: meshing the neck's sides and nape
/// (#517) splits the column by size, the back of the head with it and the
/// head's coarse faces below its joint. Seed 2 as rolled at frame 0, the
/// dearest until now, is still the dearest bald body. Set at 25,700, the mark
/// plus about the same libm cushion.
///
/// **25,700 -> 25,450 at the re-mesh's de-densify pass** (#525, 2026-12-08),
/// re-pinned to the mark the re-mesh left. The dearest corner is seed 2 as
/// rolled again, lean thin tall at frame 0, at **25,260**: the back of the
/// neck's tall cells are halved instead of quartered (`face::neck`'s
/// `HALVE_BEHIND`), 176 off its body, and its hair, which re-draws on a
/// changed head, adds 38. The long broad head, the dearest before the pass at
/// 25,490, reads 25,200. Set at 25,450, the mark plus about the same libm
/// cushion.
const TRIANGLE_CEILING: usize = 25_450;

/// Draw calls the crate currently costs.
///
/// **Four, which is [`MESH_TARGET`], so this constant no longer has a job.** It
/// was five — skin, hair, cloth, eye globes, lids — and #118 gave the four lids
/// joints on the rig and folded their shells into the skin's own mesh, so a
/// blink is a pose rather than a rebuild and the draw went with it. It is kept
/// only so that the ratchet below still names a number of its own; the test
/// that matters is now `a_default_avatar_fits_the_webgl2_draw_budget`, which is
/// no longer ignored.
const MESH_CEILING: usize = 4;

fn built(seed: Option<i64>) -> Avatar {
    let mut record = AvatarRecord::new("Budget", Archetype::default());
    if let Some(seed) = seed {
        record.reroll(seed);
    }
    Avatar::build_for_shape(&record).expect("a biped builds")
}

/// The seeds every person sweep here rolls.
const SEEDS: [i64; 6] = [1, 7, 23, 29, 42, 99];

/// The head's two axes pinned to their dear ends (#61): a name, and the
/// breadth and face length, or `None` for the seed's own.
type HeadCorner = (&'static str, Option<(f32, f32)>);

/// Every head corner the ratchet and the leftover visit.
const HEADS: [HeadCorner; 4] = [
    ("as rolled", None),
    ("long broad", Some((1.0, 1.0))),
    ("long narrow", Some((-1.0, 1.0))),
    ("short broad", Some((1.0, -1.0))),
];

/// The two the product corner visits, and the two every composite corner is
/// built at.
const DEAR_HEADS: [HeadCorner; 2] = [HEADS[0], HEADS[1]];

/// The seeds the composites' [`corners`] are pinned on: twenty, by the owner's
/// call (#353, 2026-11-06). Six were not enough - over eighty seeds the same
/// corners' dearest bald body was seed 2's, past every one of the six - and
/// seeds 0-19 hold seed 2.
const CORNER_SEEDS: std::ops::Range<i64> = 0..20;

/// The composites' dear corners, pinned on every seed as the head's axes are
/// (#353): lean, thin and tall, at each of five places on the frame axis.
///
/// **Chosen from what the population's tail turned out to be, not argued.**
/// Over 300 rolled seeds the dearest bodies were all lean (body fat 0.08 or
/// less) and thin (mass -0.9 or lower), and every frame band from -2 to +1
/// reached the tail; their tops' collar fill climbed over the jaw, which is
/// what `no_top_climbs_onto_the_head` now holds. Six seeds rolled none of
/// them, and a seed draws mass and fat no further than a timid roll does, so
/// they are pinned: mass at -2 (the population's 1st percentile is -2.42),
/// body fat at the bottom of [`symbios_avatar::plan::BODY_FAT_RANGE`], the
/// stature at the top of the conservative height range (2.2 m: height moves a
/// body's cost by tens of triangles, and it is pinned because the tail is
/// tall). A label, then femininity, mass, body fat and height.
fn corners() -> Vec<(String, [f32; 4])> {
    let lean = symbios_avatar::plan::BODY_FAT_RANGE.0;
    let tall = symbios_avatar::plan::humanoid_height_range().1;
    [-2.0f32, -1.0, 0.0, 1.0, 2.0]
        .into_iter()
        .map(|frame| {
            (
                format!("lean thin tall at frame {frame:+}"),
                [frame, -2.0, lean, tall],
            )
        })
        .collect()
}

/// Every person a sweep here builds, with `dress` applied last: each of
/// [`SEEDS`] as rolled at each of `heads`, and each of [`CORNER_SEEDS`] at
/// each of the composites' [`corners`] at the two [`DEAR_HEADS`].
///
/// One list read by the ratchet, the leftover and the product alike, so the
/// three can never sweep different bodies (#353). The corners take the two
/// dear heads only - every dearest corner measured was long broad, and the
/// narrow and short heads would double the sweep for none of them - and are
/// built on [`costed`]'s threads.
fn swept(heads: &[HeadCorner], dress: impl Fn(&mut AvatarRecord)) -> Vec<(String, AvatarRecord)> {
    let lean: Vec<(String, Option<[f32; 4]>)> = corners()
        .into_iter()
        .map(|(name, corner)| (name, Some(corner)))
        .collect();
    let corner_seeds: Vec<i64> = CORNER_SEEDS.collect();
    let mut bodies = swept_over(&SEEDS, &[(String::new(), None)], heads, &dress);
    bodies.extend(swept_over(&corner_seeds, &lean, &DEAR_HEADS, &dress));
    bodies
}

/// [`swept`]'s builder, over any seeds and composite corners: each seed at
/// each corner (`None` for the seed's own composites) at each head.
fn swept_over(
    seeds: &[i64],
    composites: &[(String, Option<[f32; 4]>)],
    heads: &[HeadCorner],
    dress: &impl Fn(&mut AvatarRecord),
) -> Vec<(String, AvatarRecord)> {
    let mut bodies = Vec::new();
    for &seed in seeds {
        for (label, corner) in composites {
            for &(name, skull) in heads {
                let mut record = AvatarRecord::new("Budget", Archetype::default());
                record.reroll(seed);
                if let Some([femininity, mass, body_fat, _]) = *corner {
                    record.composites.femininity = femininity;
                    record.composites.mass = mass;
                    record.composites.body_fat = body_fat;
                }
                if let Archetype::Humanoid(params) = &mut record.archetype {
                    if let Some((breadth, length)) = skull {
                        params.head_breadth = breadth;
                        params.face_length = length;
                    }
                    if let Some([_, _, _, height]) = *corner {
                        params.height = height;
                    }
                }
                dress(&mut record);
                record.sanitize();
                let label = if label.is_empty() {
                    String::new()
                } else {
                    format!(" {label}")
                };
                bodies.push((format!("seed {seed} {name}{label}"), record));
            }
        }
    }
    bodies
}

#[test]
fn the_default_avatar_does_not_get_more_expensive() {
    let avatar = built(None);
    // Said out loud for the same reason the sweep's dearest corner is (#185):
    // the default body's own figure is quoted in half the docstrings in this
    // crate and every one of them goes stale silently.
    println!("the default body: {} triangles", avatar.budget.tris);
    assert!(
        avatar.budget.tris <= TRIANGLE_CEILING,
        "the default body grew to {} triangles, past the {TRIANGLE_CEILING} it had reached",
        avatar.budget.tris
    );
    assert!(
        avatar.budget.meshes <= MESH_CEILING,
        "the default body grew to {} draws, past the {MESH_CEILING} it had reached",
        avatar.budget.meshes
    );
    // A ceiling nobody is near stops being a ceiling. If this fires, the body
    // got much cheaper and the constant should follow it down.
    assert!(
        avatar.budget.tris > TRIANGLE_CEILING / 2,
        "the body now costs {} triangles; lower TRIANGLE_CEILING to match",
        avatar.budget.tris
    );
}

#[test]
fn the_ceiling_holds_across_the_parameter_space() {
    // The default is one point in the space, and a budget that only holds there
    // is not a budget — the first version of this test asserted against the
    // default's own figure and seed 23 came in forty triangles above it.
    //
    // **A seed is not the whole space, and the axes that cost geometry are the
    // ones a seed draws timidly** (#61). Re-rolls hold head breadth and face
    // length inside ±0.7, so six seeds sampled a body a record can ask for and
    // never reached it: the dearest seed came in at 29,352 while the same seed
    // with a long broad skull costs 29,886, and the whole of that 534 is a
    // record's to spend. The head's own two axes are pinned to their ends here
    // for the same reason `tests/plan.rs` sweeps corners rather than samples.
    //
    // **And so are the composites', since #353**: the dearest bodies a re-roll
    // makes were lean, thin and tall, and six seeds drew none of them. See
    // [`corners`], which every person sweep here shares through [`swept`].
    let bodies = swept(&HEADS, |_| {});
    let built = costed(&bodies, |at, record| {
        let avatar =
            Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{at} does not build"));
        (avatar.budget.tris, avatar.budget.meshes)
    });
    let mut worst = (String::new(), 0);
    for ((at, _), &(tris, meshes)) in bodies.iter().zip(&built) {
        if tris > worst.1 {
            worst = (at.clone(), tris);
        }
        assert!(meshes <= MESH_CEILING, "{at} costs {meshes} draws");
    }
    // **The triangle assertion is made AFTER the sweep, and printed either way,
    // because computing the dearest corner and then throwing it away is what
    // this test did until #185.** Every proposal that spends triangles on the
    // face has to be argued against the dearest body rather than the default
    // one — the default is 27,788 and the corner it does not visit runs two
    // thousand past it — and the last figure on record was five days and
    // three body changes stale before anyone noticed, because the only way to
    // get the number was to make this test fail. Asserting inside the loop also
    // reported the FIRST corner over the line rather than the dearest, which is
    // a different body on most changes. `cargo test --release --test budget --
    // --nocapture` now says it whether it passes or not.
    println!("dearest corner: {} at {}", worst.1, worst.0);
    assert!(
        worst.1 <= TRIANGLE_CEILING,
        "{} costs {} triangles",
        worst.0,
        worst.1
    );
    let worst = worst.1;
    // And the spread really is as narrow as the constant's note claims. If a
    // parameter ever does buy real geometry, this is where that shows up.
    assert!(
        worst < TRIANGLE_CEILING,
        "a seed reached the ceiling exactly at {worst}"
    );
}

#[test]
fn a_creature_is_not_more_expensive_than_a_person() {
    // Creatures are day-one scope, and a quadruped wears nothing, so it should
    // be comfortably the cheaper of the two. If that ever inverts, something is
    // being built for it that should not be.
    let beast = Avatar::build_for_shape(&AvatarRecord::new(
        "Beast",
        Archetype::Quadruped(symbios_avatar::QuadrupedParams::default()),
    ))
    .expect("a quadruped builds");
    assert!(
        beast.budget.tris < built(None).budget.tris,
        "the quadruped costs {} triangles",
        beast.budget.tris
    );
}

#[test]
fn every_quadruped_roll_fits_the_webgl2_budget() {
    // #365. The creature work is about to spend triangles on heads, feet and
    // fur, and what it spends against has to be measured across the rolls a
    // seed makes and the corners of the plan's own axes - never on the default
    // beast alone, which is the lesson the person's sweep learned twice (#185,
    // #353). Printed either way, so the figure the next phase is argued from
    // is never stale.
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
            avatar.budget.meshes <= MESH_TARGET,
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
        worst.1 <= BEAST_TRIANGLE_TARGET,
        "{} costs {} triangles",
        worst.0,
        worst.1
    );
    assert!(
        bald.1 + symbios_avatar::hair::fur::MAX_TRIANGLES <= BEAST_TRIANGLE_TARGET,
        "{} bald costs {} triangles, and fur's ceiling of {} on it is past the target",
        bald.0,
        bald.1,
        symbios_avatar::hair::fur::MAX_TRIANGLES
    );
}

#[test]
fn no_one_part_of_a_body_dominates_its_budget() {
    // This test has now been rewritten twice by its own failure, which is what
    // it is for. It began asserting hair was over 60% of the budget. The hair
    // cut (#40) took that to 54.9% and it was inverted to catch the share
    // climbing back. Rebuilding hair as a sculpted shell (#68) took it to 19%,
    // and the lower bound fired with the message that the next cut belongs
    // elsewhere. It does: skin is now the largest single part.
    //
    // So it asks the question that outlives any particular answer — is any one
    // part eating the body? — rather than naming a part.
    //
    // **Raised from 0.55 to 0.60 by the mouth's refinement pass (#85), and that
    // is a decision rather than an accommodation.** Skin was already 53% of the
    // default body before it; the pass took it to 57%, spending 2,154 triangles
    // to halve the cell size in the band from the nose base to below the chin.
    // The absolute budget is not what this guards — the body is 23,182 against
    // a 30,000 target, the ceiling holds on every seed, and the greedy-hair
    // record still fits. What it guards is balance, and the honest answer for
    // this crate is that a character generator whose deliverable is a FACE
    // should spend its triangles on one: at 3.6 mm cells every term in the lip
    // field was about one cell wide and the mouth rendered as a stack of bars.
    //
    // The number to watch is now hair (3,416) and cloth (5,936). If the total
    // ever presses the ceiling, those are where the room is, not the face.
    //
    // **Raised again from 0.60 to 0.63 by the foot (#111), and it is the same
    // kind of decision.** The heel took skin from 14,440 to 16,320 — 1,880
    // triangles — and with it skin's share from 58% to 61%. What this guard is
    // for is an *ornament* eating the body: hair that costs more than the
    // person wearing it, which is the state #40 found and fixed. A foot is not
    // an ornament, it is the body, and the alternative to paying for it is a
    // biped with no heel. The total did press the ceiling, and the prediction
    // in the paragraph above turned out to be right — the room came out of
    // hair, whose leftover-defined ceiling had gone stale at three times the
    // room that existed (the shell era's `hair::MAX_TRIANGLES`, 16,500 -> 6,000).
    //
    // The room left is now cloth (6,248), and after that the face's refinement
    // passes. There is not a third raise in this number.
    //
    // **Re-based from 0.63 to 0.75 by the eight-point cage (#107), and it is
    // NOT the third raise that paragraph rules out.** Every raise above spent
    // more on the face against a fixed body. This is the opposite: the body got
    // cheaper and took the counterweight with it. Decomposed on the default
    // avatar, before and after:
    //
    // ```text
    //            before    after
    //   skin     16,320   19,896     of which base body 5,092, face refinement 14,804
    //   cloth     6,248    2,936     cut from body faces, and there are half as many
    //   hair      3,416    3,816
    //   eye         768      768
    //   total    ~26,750   27,416     the ceiling is 30,000
    //   share       61%     72.6%
    // ```
    //
    // Two of the three moved the same way. Eight-point rings at one subdivision
    // more than halved the body's own mesh — skin without any face refinement is
    // 5,092 triangles — and cloth is cut from body faces, so it halved with it,
    // for free. Against that the head arrived a whole subdivision level coarser
    // and `FACE_PASSES` had to buy that level back, which is the broad first
    // pass. The total barely moved and every ceiling test still passes.
    //
    // **The floor under this is the mouth, and it was measured rather than
    // assumed.** Three cheaper pass sets were built and costed. Dropping either
    // the second broad-front pass or one of the two nose-base passes takes skin
    // to 10,506 and 11,734 — comfortably under the old 0.63 — and both fail
    // `the_mouth_is_wider_than_the_mesh_under_it` at 1.41 cells, which is the
    // terraced lower face of #85 coming straight back. The mouth's band needs
    // six splits under this cage and there is no arrangement of passes that
    // gives it six and lands under 0.63. Dropping one of the two jaw-flank
    // passes is the only cut that holds every face test, and it is worth 1,184
    // triangles and undoes #80's gonion work to get them.
    //
    // So this number has 2.4 points of room, which is thinner than a guard
    // should carry, and the reason it is left thin rather than rounded up is
    // that the next cut is now identified: face refinement is 54% of the whole
    // avatar and 74% of skin. That is where the room is, and it is filed.
    //
    // **The jaw's two passes took skin from 57.3% to 57.9% for 652 triangles
    // (#80), and the guard is what stopped a third.** The jaw's border out at
    // the gonion is carved across three quarters of a cell; a third pass over
    // the knee's own band would take it to 1.9 and cost 664 more, which lands
    // at 59.0% — one percent of guard left. A guard with one percent left in it
    // is not a guard, so the pass was not taken and the softness is recorded in
    // `FACE_PASSES` instead. Note also that the default body is NOT the worst
    // case here: the refinement bands are fixed heights in head radii, so a
    // record with a small head refines more (#86).
    let avatar = built(None);
    let mut largest = ("nothing", 0usize);
    let mut by_kind: Vec<(&str, usize)> = Vec::new();
    for drawn in avatar.drawn(0.0) {
        let tris = drawn.mesh.triangulated().len();
        let name = drawn.kind.name();
        if let Some(entry) = by_kind.iter_mut().find(|(kind, _)| *kind == name) {
            entry.1 += tris;
        } else {
            by_kind.push((name, tris));
        }
    }
    for (name, tris) in &by_kind {
        if *tris > largest.1 {
            largest = (name, *tris);
        }
    }
    let share = largest.1 as f32 / avatar.budget.tris as f32;
    // **0.75 -> 0.80 -> 0.84 because the OTHER parts got cheaper, twice** (#202,
    // #204), which is the one way a share can move that says nothing about the
    // part it names. Skin is 20,384 triangles here and was 20,384 before either
    // hair rewrite, bit for bit. What changed both times is the denominator: the
    // shell and its locks left and took about 3,000 with them, and then a hair
    // element stopped being a swept volume and became one flat card, which took
    // most of what was left — the whole hair layer is now about 1,600 triangles on
    // this body against 2,500 for a scalp of cards and 3,000 for the shell era.
    //
    // So skin's share has risen from 73% to 82% while skin has not moved at all. A
    // ratio test that fires on an improvement elsewhere is measuring something
    // other than its own name. What it still says is worth keeping: if one part
    // ever reaches this share by GROWING, that is where the next cut goes.
    assert!(
        share < 0.84,
        "{} is {:.0}% of the budget, and a body that is mostly one thing is \
         where the next cut goes: {by_kind:?}",
        largest.0,
        share * 100.0
    );
}

#[test]
fn a_default_avatar_fits_the_webgl2_triangle_budget() {
    // The number the engine is actually judged by. It was ignored until the
    // hair cut (#40) landed; the ceilings above are now only a guard against
    // drifting back toward it.
    let avatar = built(None);
    assert!(
        avatar.budget.tris <= TRIANGLE_TARGET,
        "{} triangles against a budget of {TRIANGLE_TARGET}",
        avatar.budget.tris
    );
}

/// One body, built once, whose hair can be regrown as often as a sweep needs.
///
/// **Because a catalogue sweep is thirty-five haircuts and a body build is half
/// a second** (#209). `greedy_bun` used to hand-pick the dearest variant of each
/// region and say so in its own comment; deriving it instead means costing every
/// style in every catalogue, and doing that through `Avatar::build` would put
/// twenty seconds into a test suite to answer a question about hair.
///
/// So the body is built once and the hair is regrown on it. That is only worth
/// anything if the regrown hair is the hair the body ships, which is not
/// something to assume — see `the_regrown_hair_is_the_hair_the_body_ships`,
/// which asserts it region by region before any sweep reads a number from here.
struct Head {
    avatar: Avatar,
    /// The record it was built from, hair and all.
    ///
    /// Kept whole rather than as a seed, because the body a sweep costs against
    /// has to be reproducible field for field: a `Head` that remembered only its
    /// seed could not say which skull axes were pinned on it.
    record: AvatarRecord,
    skull: Skull,
    canon: Canon,
    /// What to call this body in a report.
    at: String,
}

impl Head {
    /// Builds one body and measures the head hair is grown on.
    fn of(seed: i64, skull: Option<(f32, f32)>) -> Self {
        let (at, record) = Self::rolled(seed, skull);
        Self::of_record(at, record)
    }

    /// The record [`Head::of`] builds, and what to call it, without building
    /// it - for a sweep that builds on [`costed`]'s threads.
    fn rolled(seed: i64, skull: Option<(f32, f32)>) -> (String, AvatarRecord) {
        let mut record = AvatarRecord::new("Ledger", Archetype::default());
        record.reroll(seed);
        let at = match skull {
            Some(_) => format!("seed {seed} long broad"),
            None => format!("seed {seed} as rolled"),
        };
        if let (Archetype::Humanoid(params), Some((breadth, length))) =
            (&mut record.archetype, skull)
        {
            params.head_breadth = breadth;
            params.face_length = length;
        }
        (at, record)
    }

    /// Builds the body a finished record describes, as a sweep's [`swept`]
    /// list hands it over.
    fn of_record(at: String, record: AvatarRecord) -> Self {
        let avatar = Avatar::build_for_shape(&record).expect("a biped builds");
        let skull = Skull::measure(&avatar.parts.body, &avatar.rig).expect("a biped has a head");
        let canon = Canon::measure(&avatar.rig, &skull, &record.eyes);
        Self {
            avatar,
            record,
            skull,
            canon,
            at,
        }
    }

    /// The dearest legal hair on THIS head, derived region by region rather
    /// than picked (#489).
    ///
    /// **A fixed record is the dearest on the heads it was measured on and
    /// nowhere else.** `greedy_bun` was derived on two bodies (#209, #347),
    /// and over seeds 0-39 as rolled 24 heads have a scalp style more than
    /// [`CLOSE_ENOUGH`] dearer than its bun - a bob with no fringe up to 1,984
    /// triangles, a crop 2,354 on seed 2, against the bun's 1,748 - so every
    /// figure argued from "the dearest legal hair" was argued from a hair that
    /// is not the dearest on the head it was argued for.
    ///
    /// So each region's whole catalogue is costed on this head, at the
    /// greediest cut, in `Follicle::ALL` order, and the dearest style is worn
    /// before the next region is costed. Each style is costed at every droop
    /// of [`AXES`], because droop is the one cut axis that is not monotone in
    /// what it costs (see [`GREEDY`]) and it does not rank the styles the same
    /// way at each end: on seed 42 long broad a crop is the dearest scalp at
    /// droop 1 (1,764) and a bob with no fringe at droop 0 (2,068), so a
    /// style picked at one droop and its droop picked after would miss the
    /// dearest by 17 per cent. **Each pick is exact for its region given the
    /// ones before it**, for the reason [`Head::region`] is exact: a region's cost reaches
    /// back only through the root stream, and the stream is advanced by one
    /// number for each region sown before it, whatever its count (#532), so
    /// no later pick can move an earlier region's cost.
    /// `the_dearest_hair_is_derived_on_the_head_it_is_argued_for` holds that.
    ///
    /// **It is not shown to be the global maximum of the sum, and nothing
    /// here needs it to be.** Before #532 a style dearer by 44 triangles could
    /// root a count that moved every later region's stream and take 88 off
    /// them (seed 28 as rolled); a count no longer moves the stream, only
    /// whether a region is sown at all. What the budget needs from this record is narrower - that the dearest
    /// hair on the dearest head asks for more than the hair ceiling, and that
    /// the tier holds it there - and the product test,
    /// `the_budget_holds_for_the_dearest_hair_on_the_dearest_head`, asks it
    /// exactly that.
    ///
    /// About two hundred region costings a head, most of them scalps: 30 to 43
    /// seconds a head on one thread while the rest of this file runs beside
    /// it. That is why it runs on the dearest bodies only.
    fn dearest_hair(&self) -> (HairRecord, Vec<(Follicle, String, usize)>) {
        let mut hair = greedy_bun();
        let mut picked = Vec::new();
        macro_rules! pick {
            ($follicle:expr, $field:ident, $catalogue:expr) => {{
                let mut best: Option<(String, _, f32, usize)> = None;
                for (name, style) in $catalogue {
                    for droop in AXES {
                        let mut trial = hair.clone();
                        trial.$field.style = style;
                        trial.$field.cut.droop = droop;
                        trial.sanitize();
                        let tris = self.region(&trial, $follicle);
                        if best.as_ref().is_none_or(|(.., dearest)| tris > *dearest) {
                            best = Some((name.clone(), style, droop, tris));
                        }
                    }
                }
                let (name, style, droop, tris) = best.expect("a catalogue is not empty");
                hair.$field.style = style;
                hair.$field.cut.droop = droop;
                hair.sanitize();
                picked.push(($follicle, format!("{name} at droop {droop}"), tris));
            }};
        }
        pick!(Follicle::Scalp, scalp, scalp_catalogue());
        pick!(Follicle::Brows, brows, brow_catalogue());
        pick!(Follicle::Moustache, moustache, moustache_catalogue());
        pick!(Follicle::Chin, chin, chin_catalogue());
        pick!(Follicle::Flanks, flanks, flank_catalogue());
        (hair, picked)
    }

    /// Grows one head of hair on it, through the same call `Avatar::build` makes.
    ///
    /// `grow_head` rather than a copy of its loop: the five regions come off one
    /// stream in `Follicle::ALL` order and are tiered together to fit the hair
    /// ceiling, and a sweep that reproduced that by hand would be a second
    /// opinion about the one thing that has to match (#89).
    fn regrow(&self, hair: &HairRecord) -> Growth {
        self.regrow_under(hair, symbios_avatar::hair::clump::MAX_TRIANGLES)
    }

    /// The same, under a ceiling of the caller's choosing.
    ///
    /// `usize::MAX` is what a catalogue is ranked under: the tier is a property
    /// of the whole head, and ranking styles through it would rank them by how
    /// much of one ceiling each happened to be granted rather than by what each
    /// costs.
    fn regrow_under(&self, hair: &HairRecord, ceiling: usize) -> Growth {
        let follicles = symbios_avatar::Follicles::of(
            &self.avatar.rig,
            &self.skull,
            &self.canon,
            &hair.regions,
        );
        let bed = Bed {
            body: &self.avatar.parts.body,
            rig: &self.avatar.rig,
            weights: &self.avatar.parts.weights,
            follicles: &follicles,
        };
        let sown: Vec<_> = Follicle::ALL
            .into_iter()
            .filter_map(|follicle| {
                hair.sowing(follicle, &follicles)
                    .map(|sown| (follicle, sown))
            })
            .collect();
        let sowings: Vec<_> = sown
            .iter()
            .map(|(follicle, sown)| Sowing {
                follicle: *follicle,
                count: sown.clumps,
                shape: sown.shape.as_ref(),
                roots: Vec3::from_array(sown.roots),
                tips: Vec3::from_array(sown.tips),
            })
            .collect();
        symbios_avatar::hair::clump::grow_head(&bed, &sowings, self.record.seed, ceiling)
    }

    /// Grows both tiers of one head of hair on it, through the same call
    /// `Avatar::build_with` makes when a far tier is asked for (#350).
    ///
    /// Untiered like a catalogue sweep: what is compared is what each tier ASKS
    /// for. `the_two_tiers_regrown_are_the_two_tiers_the_body_ships` holds this
    /// copy of the build's own loop to the shipped article.
    fn tiers_under(&self, hair: &HairRecord, ceiling: usize) -> (Growth, Growth) {
        let follicles = symbios_avatar::Follicles::of(
            &self.avatar.rig,
            &self.skull,
            &self.canon,
            &hair.regions,
        );
        let bed = Bed {
            body: &self.avatar.parts.body,
            rig: &self.avatar.rig,
            weights: &self.avatar.parts.weights,
            follicles: &follicles,
        };
        let sown: Vec<_> = Follicle::ALL
            .into_iter()
            .filter_map(|follicle| {
                hair.sowing(follicle, &follicles)
                    .map(|sown| (follicle, sown))
            })
            .collect();
        fn sowing(follicle: Follicle, sown: &symbios_avatar::hair::Sown) -> Sowing<'_> {
            Sowing {
                follicle,
                count: sown.clumps,
                shape: sown.shape.as_ref(),
                roots: Vec3::from_array(sown.roots),
                tips: Vec3::from_array(sown.tips),
            }
        }
        let far_sown: Vec<_> = sown
            .iter()
            .filter_map(|(follicle, _)| {
                hair.far_sowing(*follicle, &follicles)
                    .map(|far| (*follicle, far))
            })
            .collect();
        let sowings: Vec<_> = sown.iter().map(|(f, s)| sowing(*f, s)).collect();
        let stand_ins: Vec<_> = far_sown.iter().map(|(f, s)| sowing(*f, s)).collect();
        symbios_avatar::hair::clump::grow_tiers(
            &bed,
            &sowings,
            &stand_ins,
            self.record.seed,
            ceiling,
        )
    }

    /// What one region of a head of hair costs on this body.
    ///
    /// **Only the region asked for is lofted, and the regions before it are
    /// scattered and thrown away** (#209). A sweep is seventy haircuts and the
    /// scalp is by far the dearest thing on a head to grow, so costing a
    /// moustache by growing a whole head of hair five times over put seventy-odd
    /// seconds into this file to answer a question about a lip.
    ///
    /// It is exact rather than an approximation, and the reason is narrow enough
    /// to write down: the only thing the regions share is the root stream, the
    /// only thing that draws from it is `scatter`, and `scatter` is handed a
    /// COUNT and a mask — never a style. So advancing the stream by scattering
    /// the earlier regions and discarding their roots leaves this region's own
    /// roots bit-identical, and the regions AFTER it cannot reach backward at
    /// all. `the_cheap_way_to_cost_a_region_agrees_with_the_dear_one` holds it.
    fn region(&self, hair: &HairRecord, follicle: Follicle) -> usize {
        let follicles = symbios_avatar::Follicles::of(
            &self.avatar.rig,
            &self.skull,
            &self.canon,
            &hair.regions,
        );
        let mut stream = Pcg64Mcg::seed_from_u64(self.record.seed as u64);
        let bed = Bed {
            body: &self.avatar.parts.body,
            rig: &self.avatar.rig,
            weights: &self.avatar.parts.weights,
            follicles: &follicles,
        };
        for earlier in Follicle::ALL {
            let Some(sown) = hair.sowing(earlier, &follicles) else {
                continue;
            };
            if earlier != follicle {
                // Discarded on purpose: the roots are not wanted, only the
                // stream state they leave behind — drawn the way the style
                // seats them, or the two costings disagree (#316).
                let _ = symbios_avatar::hair::clump::scatter::roots(
                    &bed,
                    earlier,
                    sown.shape.seating(),
                    sown.clumps,
                    &mut stream,
                );
                continue;
            }
            let mut growth = Growth::on(follicles.head);
            growth.grow(
                &bed,
                &Sowing {
                    follicle,
                    count: sown.clumps,
                    shape: sown.shape.as_ref(),
                    roots: Vec3::from_array(sown.roots),
                    tips: Vec3::from_array(sown.tips),
                },
                &mut stream,
            );
            // UNTIERED, deliberately: what this answers is what a style ASKS
            // for, which is what a catalogue is ranked by. See `regrow_under`.
            return growth.tris();
        }
        0
    }
}

/// Prints what each region of one head of hair cost.
///
/// **The per-zone ledger** (#209). Every figure in this file until now was a
/// whole body, and a whole body is the wrong unit for the only part of it a
/// record can move: when the greedy corner moved 424 triangles at #207 there was
/// no way to read from any test which region had spent them. `Grown` has carried
/// a per-region breakdown since #202 and nothing printed it.
fn ledger(label: &str, growth: &Growth) {
    println!("{label}: {} triangles of hair", growth.tris());
    for follicle in Follicle::ALL {
        let grown = growth.grown.iter().find(|grown| grown.follicle == follicle);
        let (clumps, tris, shell) =
            grown.map_or((0, 0, 0), |grown| (grown.clumps, grown.tris, grown.shell));
        // **The shell as its own line** (#345): it is most of what a helmet
        // style costs, and a region's total cannot say whether its triangles
        // went on the solid or on the cards that break its rim.
        println!(
            "  {:<10} {clumps:>4} clumps {tris:>6} triangles{}",
            follicle.name(),
            if shell > 0 {
                format!(" ({shell} of them its shell)")
            } else {
                String::new()
            }
        );
    }
}

/// How far along its own axis each parametric style is costed.
///
/// Ends and middle. An axis does not have to be monotone in what it costs — a
/// bob's fringe at zero is swept to the temples at the sides' length, which is
/// the LONGER of its two ends and the one that turns (#341) — so sampling one
/// end would be picking a corner again with more steps.
const AXES: [f32; 3] = [0.0, 0.5, 1.0];

/// Every scalp style a record may ask for, costed one at a time.
fn scalp_catalogue() -> Vec<(String, ScalpStyle)> {
    let mut all = vec![("crop".to_string(), ScalpStyle::Crop)];
    for axis in AXES {
        all.push((format!("bob {axis}"), ScalpStyle::Bob { fringe: axis }));
        all.push((format!("long {axis}"), ScalpStyle::Long { weight: axis }));
        all.push((format!("tied {axis}"), ScalpStyle::TiedBack { tail: axis }));
        all.push((format!("curly {axis}"), ScalpStyle::Curly { curl: axis }));
        // **And the helmet family, which is on the wire since #346**: a record
        // can ask for one, so the sweep has to cost one. A shell is most of what
        // a helmet costs and it is a fixed grid, so these land within a few
        // triangles of each other whatever their axes say - which is exactly why
        // they had to be costed rather than assumed cheap.
        all.push((format!("cap {axis}"), ScalpStyle::Cap { fringe: axis }));
        all.push((
            format!("slick {axis}"),
            ScalpStyle::SlickBack { volume: axis },
        ));
        all.push((format!("bell {axis}"), ScalpStyle::Bell { length: axis }));
        // And #347's two, which are a shell plus an appendage: a bun's ball is
        // 48 triangles on top of the shell and a crest's fin is free, being
        // thickness on a grid that is the same size whatever it is asked for.
        all.push((format!("bun {axis}"), ScalpStyle::Bun { height: axis }));
        all.push((format!("crest {axis}"), ScalpStyle::Crest { height: axis }));
        // And #348's two, a round mass and a ridged one: both the same grid
        // again and neither grows a card, so they cost the shell and no more.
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
        // #349's sculpted wedge: a solid on a grid sized from the brow's own
        // measured extent, costed like any card style.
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
        // #349: the flare adds a column at each end, so the axis is costed.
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

/// The cut every catalogue is costed at: the greediest a record may ask for
/// on every axis but droop.
///
/// Length and density only add triangles and thickness widens a card for
/// nothing, so their tops are the dearest; droop is not monotone (#489: a
/// crop on seed 2 long broad's lean corner costs 3,066 at droop 1 and 3,194
/// at 0), so [`Head::dearest_hair`] derives it per region rather than trusting
/// the 1 here.
const GREEDY: Cut = Cut {
    length: 1.0,
    thickness: 1.0,
    density: 1.0,
    droop: 1.0,
};

/// How far one style may cost past another before the two are called
/// different bills rather than a coin toss, as a share.
///
/// Three per cent: the spread between two styles whose ranking swaps from
/// one body to the next, measured at #316 (crop against long, natural brows
/// against thick). Until #489 it was the margin by which `greedy_bun` had to
/// match every catalogue's dearest style on two bodies; now that the dearest
/// hair is derived per head ([`Head::dearest_hair`]), it is what says a
/// derived style really is a different bill from the bun.
const CLOSE_ENOUGH: f32 = 0.03;

/// A fixed greedy record: every region grown at [`GREEDY`]'s cut, under a nape
/// bun.
///
/// **It was called `greediest` and is not** (#489). Its styles were derived on
/// two bodies - the default head and seed 42 long broad (#209), then the bun
/// when #347 made a helmet the dearest scalp there - and on most rolled heads a
/// card style costs materially more (see [`Head::dearest_hair`], which derives
/// the dearest hair on the head a figure is argued for). What it still is, and
/// what the tests that wear it want it for: a fixed record that grows every
/// region at once, a helmet's shell among them, so the instrument checks
/// (`the_regrown_hair_is_the_hair_the_body_ships`, the far tier's twin) and
/// the tier's squeeze have one record to share whose answer does not move
/// with a catalogue sweep.
///
/// The bun, since #347: a shell is a fixed grid of 1,656 triangles whatever it
/// is asked for, and a bun hangs a closed ball of 48 more off it - 1,748 on
/// most heads, the dearest helmet. Before that a bob with no fringe (#341),
/// and before that long (#316).
fn greedy_bun() -> HairRecord {
    HairRecord {
        scalp: Tress {
            style: ScalpStyle::Bun { height: 0.0 },
            cut: GREEDY,
            ..Default::default()
        },
        brows: Tress {
            style: BrowStyle::Natural,
            cut: GREEDY,
            ..Default::default()
        },
        moustache: Tress {
            style: MoustacheStyle::Handlebar { sweep: 1.0 },
            cut: GREEDY,
            ..Default::default()
        },
        chin: Tress {
            style: ChinStyle::Full,
            cut: GREEDY,
            ..Default::default()
        },
        flanks: Tress {
            style: FlankStyle::FullConnect { reach: 1.0 },
            cut: GREEDY,
            ..Default::default()
        },
        ..HairRecord::default()
    }
}

/// The head of hair a tier can least thin: every region in its solid style
/// (#489).
///
/// **The tier holds a head of hair to [`symbios_avatar::hair::clump::MAX_TRIANGLES`]
/// by rooting fewer clumps, and a solid roots none** (#347): a helmet's shell
/// is `COLUMNS x ROWS` whatever it is asked for, and the sculpted brow, lip,
/// chin and flank solids (#349) are grids sized off the face. A region keeps
/// at least one clump however hard the tier bites. So whether EVERY legal head
/// of hair fits under the ceiling - which is what lets the product corner be
/// the dearest bald body plus the ceiling, rather than whatever one record
/// happened to cost - comes down to whether this one does: the most of a head
/// no count can touch. The bun is the dearest helmet (its ball is 48 more
/// than the bare shell; a cap's or a bell's extra is fringe cards, which the
/// tier can thin), a sculpted moustache's flare adds a column at each end, and
/// a sculpted chin is costed at its longest. Measured at #489: 2,934 triangles
/// at most over the product test's 212 bodies (seed 9 long broad's lean corner
/// at frame 0; 2,832 of the 2,924 on seed 42 long broad are shell), against a
/// ceiling of 3,300, so the tier never has to touch it.
fn greedy_solids() -> HairRecord {
    let mut hair = greedy_bun();
    hair.brows.style = BrowStyle::Sculpted;
    hair.moustache.style = MoustacheStyle::Sculpted { flare: 1.0 };
    hair.chin.style = ChinStyle::Sculpted { length: 1.0 };
    hair.flanks.style = FlankStyle::Sculpted;
    hair.sanitize();
    hair
}

#[test]
fn the_budget_holds_for_a_record_that_asks_for_the_most_expensive_hair() {
    // The target has to survive a record off the network, not just the default
    // one. Hair is the only part whose cost a record can move, and until #40 it
    // could move it to twice the whole avatar's budget.
    //
    // **The dearest hair derived on the default head itself** (#489), not a
    // record derived on two other heads: on this one a bob with no fringe beats
    // the bun, and it was the bun this test wore until then.
    let mut record = AvatarRecord::new("Greedy", Archetype::default());
    record.sanitize();
    let (hair, picked) =
        Head::of_record("the default body".to_string(), record.clone()).dearest_hair();
    record.hair = hair;
    record.sanitize();
    let avatar = Avatar::build_for_shape(&record).expect("a biped builds");
    println!(
        "the greedy-hair body: {} triangles, wearing {}",
        avatar.budget.tris,
        picked
            .iter()
            .map(|(follicle, name, _)| format!("{} {name}", follicle.name()))
            .collect::<Vec<_>>()
            .join(", ")
    );
    assert!(
        avatar.budget.tris <= TRIANGLE_TARGET,
        "the dearest legal hair brought the body to {} triangles",
        avatar.budget.tris
    );
}

#[test]
fn the_budget_holds_for_the_dearest_hair_on_the_dearest_head() {
    // **NO LONGER IGNORED, as of #204**, which is what this whole hair makeover
    // was for: the epic said it would end with this test un-ignored and passing.
    // The history, since a target that was ignored for four issues is worth being
    // able to read:
    //
    // - 31,482 under the shell era, when hair was a sculpted mass plus locks.
    // - 31,994 at #202, when hair became clumps — worse, and honestly so: the
    //   clumps cost less than the shell and the ratchet came down 2,600, but this
    //   corner is a PRODUCT of two worst cases and it moved the other way.
    // - 31,952 at #205, then 30,512 and 30,028 as a scalp clump became a wide card
    //   that walks the skull rather than a bristle standing off it.
    // - 29,268 here, once an element stopped being a swept volume and became ONE
    //   FLAT CARD (owner call). A swept tube pays `sides x 2` triangles a segment
    //   plus two caps; a card pays two. That is the whole of the last 800.
    //
    // The jaw pass has not been given back, and none of the three givebacks this
    // reason used to name were needed: not the greedy cut's cap, not the tenth
    // FACE_PASSES band, not thinner clumps on the dearest heads.
    //
    // **The corner neither of the two tests above visits, and it was 1,050
    // triangles over target the whole time** (#187). One pins the head's axes
    // at their dearest and rolls whatever hair a seed gives it; the other pins
    // the hair at the dearest a record may legally ask for and builds a DEFAULT
    // head under it. A record off the network is under no obligation to pick
    // one. Measured, every seed in the sweep was over 30,000 with greedy hair
    // on it and the worst was seed 42 long broad at 31,050 — while both tests
    // passed, because a body is not the maximum of its parts.
    //
    // It is a product and it is written as one: the same head axes, the same
    // hair, and the two together. What it caught is that
    // `hair::MAX_TRIANGLES` is defined as what is left over and had been
    // computed on the default body, where the leftover is eight hundred
    // triangles larger than on a long broad seeded one. Its replacement is
    // measured rather than quoted, by
    // `the_hair_ceiling_is_what_the_budget_actually_leaves` (#209).
    //
    // **The product is a BOUND since #489, not one record's cost.** Until then
    // this built every swept body in `greediest` (now `greedy_bun`) and read
    // the dearest: 33,420 at seed 2 long broad's lean corner. That record was
    // the dearest legal hair on two other heads only - on this one a crop at
    // droop 0 asks 4,738 triangles of hair where the bun asks 3,304 - and the
    // reason the figure was right anyway is the tier: whatever a record asks
    // for, the hair ceiling grows no more than `MAX_TRIANGLES` of it, so the
    // crop built here reads 33,412 and the bun 33,420. Which record lands highest under
    // the tier is a coin toss of a few dozen triangles (it aims 2% under the
    // line), and a record that asks just under the ceiling is not tiered at
    // all. So the product of the dearest head and ANY legal hair is the
    // dearest bald body plus `MAX_TRIANGLES`, provided three things hold, and
    // this test checks each where it matters:
    //
    // - **the tier can hold every legal head of hair to the ceiling.** It
    //   thins cards and cannot thin a solid, so every swept body wears
    //   `greedy_solids`, the most of a head no count can touch, and it has to
    //   fit (its body's bald cost is read off the same build, hair subtracted);
    // - **hair costs only its own triangles**, so the bald body plus the hair
    //   is the body;
    // - **the dearest hair really reaches the ceiling**, or the bound would be
    //   room no record can spend. Those two are checked with the dearest hair
    //   DERIVED on the dearest body at each of the two heads, its catalogue
    //   costed on that head (`Head::dearest_hair`), and built.
    //
    // Two derivations and not two hundred: a derivation is about two hundred
    // region costings (30 to 43 s a head), the bound already reads every swept body's
    // bald cost, and the solids hold the tier's half of it on every one. What
    // the derivation adds - a real head of cards asking past the ceiling,
    // tiered under it, and built - is needed only where the bound is set.
    // Measured at #489 with each region's dearest style at the greedy cut on
    // all 212 swept bodies (six minutes on eight threads): the dearest product
    // that builds is 33,416, on this same body, and none passes the bun's
    // 33,420.
    //
    // The same bodies the ratchet sweeps, composites' corners and all
    // (#353), at the two heads that are ever the dearest.
    let ceiling = symbios_avatar::hair::clump::MAX_TRIANGLES;
    let bodies = swept(&DEAR_HEADS, |record| record.hair = greedy_solids());
    let built = costed(&bodies, |at, record| {
        let avatar =
            Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{at} does not build"));
        let hair = avatar.parts.hair.as_ref().map_or(0, Growth::tris);
        (avatar.budget.tris, hair)
    });
    // The dearest bald body at each head: (its bald cost, its index).
    let mut dearest: Vec<Option<(usize, usize)>> = vec![None; DEAR_HEADS.len()];
    let mut solid = (String::new(), 0);
    for (index, ((at, _), &(tris, hair))) in bodies.iter().zip(&built).enumerate() {
        assert!(
            hair <= ceiling,
            "{at} wears {hair} triangles of solid hair against a ceiling of {ceiling}: the tier \
             cannot thin a solid, so a record off the network wearing it is past the ceiling and \
             the bald body plus the ceiling no longer bounds the product"
        );
        if hair > solid.1 {
            solid = (at.clone(), hair);
        }
        let bald = tris - hair;
        for (slot, (name, _)) in DEAR_HEADS.iter().enumerate() {
            if at.contains(&format!(" {name}"))
                && dearest[slot].is_none_or(|(dearest, _)| bald > dearest)
            {
                dearest[slot] = Some((bald, index));
            }
        }
    }
    let dearest: Vec<(usize, &(String, AvatarRecord))> = dearest
        .into_iter()
        .flatten()
        .map(|(bald, index)| (bald, &bodies[index]))
        .collect();
    let (bald, (at, _)) = dearest
        .iter()
        .max_by_key(|(bald, _)| *bald)
        .expect("the sweep is not empty");
    let bound = bald + ceiling;
    println!(
        "dearest product corner: {bound} at {at} - the body bald, {bald}, and the hair \
         ceiling's {ceiling}, which the tier holds every legal head of hair to within \
         {TIER_SLACK}"
    );
    println!(
        "  the most of a head the tier cannot thin: {} at {}",
        solid.1, solid.0
    );
    assert!(
        bound + TIER_SLACK <= TRIANGLE_TARGET,
        "{at} costs {bald} bald, {bound} with the hair ceiling's worth of hair on it, and {} \
         with the tier's slack",
        bound + TIER_SLACK
    );

    let records: Vec<(String, AvatarRecord)> = dearest
        .iter()
        .map(|(_, (at, record))| (at.clone(), record.clone()))
        .collect();
    let derived = costed(&records, |at, record| {
        let head = Head::of_record(at.to_string(), record.clone());
        let (hair, picked) = head.dearest_hair();
        let asked = head.regrow_under(&hair, usize::MAX).tris();
        let mut dressed = record.clone();
        dressed.hair = hair;
        dressed.sanitize();
        let avatar =
            Avatar::build_for_shape(&dressed).unwrap_or_else(|| panic!("{at} does not build"));
        let grown = avatar.parts.hair.as_ref().map_or(0, Growth::tris);
        (picked, asked, grown, avatar.budget.tris)
    });
    for ((bald, (at, _)), (picked, asked, grown, tris)) in dearest.iter().zip(&derived) {
        println!(
            "  the dearest hair on {at} asks {asked} untiered, tiered to {grown}: {tris} built, \
             wearing {}",
            picked
                .iter()
                .map(|(follicle, name, _)| format!("{} {name}", follicle.name()))
                .collect::<Vec<_>>()
                .join(", ")
        );
        assert_eq!(
            *tris,
            bald + grown,
            "{at} costs {tris} with {grown} triangles of hair on a body costing {bald} bald: \
             hair costs more than its own triangles, and the bound above is not the product"
        );
        assert!(
            *grown <= ceiling + TIER_SLACK,
            "the tier left the dearest hair on {at} at {grown} triangles, past the ceiling of \
             {ceiling} and the tier's slack of {TIER_SLACK}"
        );
        assert!(
            *asked > ceiling,
            "the dearest legal hair on {at} asks only {asked} triangles, under the ceiling of \
             {ceiling}: the bound above is room no record can reach, and the ceiling could come \
             down to meet the hair"
        );
    }
}

#[test]
fn a_default_avatar_fits_the_webgl2_draw_budget() {
    // **No longer ignored, as of #118.** This was written as the target rather
    // than the state, against a body that drew five, and it stayed ignored for
    // nine days on one draw: the lid shells, which moved without a joint to move
    // them. They have joints now. The four that remain are the four the owner's
    // 2026-08-02 decision named, each justified by a material the others cannot
    // provide — skin takes the atlas, hair is alpha-tested, cloth has its own
    // roughness, an eye is glossy.
    let avatar = built(None);
    assert!(
        avatar.budget.meshes <= MESH_TARGET,
        "{} draws against a budget of {MESH_TARGET}",
        avatar.budget.meshes
    );
}

#[test]
fn the_regrown_hair_is_the_hair_the_body_ships() {
    // **The instrument check the sweep below rests on, and it is not a
    // formality** (#209). `Head::regrow` is a second copy of the loop in
    // `Avatar::build`, written so that costing thirty-five haircuts takes one
    // body build rather than thirty-five. A second copy of a loop is a second
    // opinion about what the body does, and the way that goes wrong is silent:
    // the roots come off one shared stream in `Follicle::ALL` order, so a copy
    // that seeds its own stream per region, or visits the regions in a different
    // order, or reads the follicle masks from `FollicleParams::default()` rather
    // than from the record, still grows a plausible head of hair — of the wrong
    // cost, on every row of a ledger that looks right.
    //
    // So it is checked against the shipped article, region by region rather than
    // in total, on two bodies and three haircuts. A total can agree while two
    // regions are swapped.
    for head in [Head::of(0, None), Head::of(42, Some((1.0, 1.0)))] {
        for (what, hair) in [
            ("the default", HairRecord::default()),
            ("the greedy bun", greedy_bun()),
            ("a bald head", HairRecord::bald()),
            // **A fourth, because the three above all carry the DEFAULT
            // regions** and a copy of the loop that read the masks from
            // `FollicleParams::default()` instead of from the record would agree
            // with the body on every one of them. The masks are what decide
            // where a root may land and how many find a seat, so reading the
            // wrong ones is the mutation this test most needs to catch and was
            // the one it could not.
            ("a moved hairline", {
                let mut hair = greedy_bun();
                hair.regions.scalp.line = -0.8;
                hair.regions.scalp.temples = 1.0;
                hair.regions.flanks.cheek = 1.0;
                hair.regions.chin.under = 1.0;
                hair
            }),
        ] {
            let mut record = head.record.clone();
            record.hair = hair;
            record.sanitize();
            let shipped = Avatar::build_for_shape(&record).expect("a biped builds");
            let regrown = head.regrow(&record.hair);
            let shipped = shipped
                .parts
                .hair
                .map(|growth| growth.grown)
                .unwrap_or_default();
            let regrown: Vec<_> = regrown
                .grown
                .into_iter()
                .filter(|grown| grown.tris > 0)
                .collect();
            let shipped: Vec<_> = shipped.into_iter().filter(|grown| grown.tris > 0).collect();
            assert_eq!(
                regrown, shipped,
                "regrowing {what} on {} is not what the body ships",
                head.at
            );
        }
    }
}

#[test]
fn the_dearest_hair_is_derived_on_the_head_it_is_argued_for() {
    // **This was `the_dearest_variant_of_each_region_is_the_one_the_greedy_
    // record_wears`** (#209), and it claimed what #489 found to be true on
    // its two bodies only: that one fixed record wore the dearest style of
    // every catalogue to within [`CLOSE_ENOUGH`]. Over seeds 0-39 as rolled,
    // 24 heads have a scalp style more than that past the bun, and generation
    // 12 had already had to pin one of the two bodies to generation 11's
    // composites to keep the claim standing. No one record wears the dearest
    // style of every head, so the budget no longer argues from one:
    // [`Head::dearest_hair`] derives it on the head a figure is argued for,
    // and the product test wears what it derives.
    //
    // What is left to hold is that the derivation is what it says. Its picks
    // are made one region at a time in `Follicle::ALL` order, each costed
    // through [`Head::region`] with the regions before it already wearing
    // their picks, and that is exact only while no region reaches backward:
    // grown whole, the derived head must cost region for region what each
    // pick said. A change that let a later region move an earlier one's roots
    // fails here, naming the region.
    //
    // On ONE head, because a derivation is about two hundred region costings
    // and what this holds is a property of the mechanism rather than of a
    // body; the product test derives on the dearest bodies. Seed 2 as rolled,
    // where #489 was found: at the greedy cut a crop there costs 2,354
    // triangles against the bun's 1,748, and a bob with no fringe at droop 0
    // costs 2,684.
    let heads: Vec<(String, AvatarRecord)> = vec![Head::rolled(2, None)];
    let read = costed(&heads, |at, record| {
        let head = Head::of_record(at.to_string(), record.clone());
        let (hair, picked) = head.dearest_hair();
        let whole = head.regrow_under(&hair, usize::MAX);
        let bun = head.region(&greedy_bun(), Follicle::Scalp);
        (picked, whole, bun)
    });
    let mut wrong: Vec<String> = Vec::new();
    for ((at, _), (picked, whole, bun)) in heads.iter().zip(&read) {
        ledger(&format!("\nthe dearest hair derived on {at}"), whole);
        for (follicle, name, tris) in picked {
            let grown = whole
                .grown
                .iter()
                .find(|grown| grown.follicle == *follicle)
                .map_or(0, |grown| grown.tris);
            println!("  {:<10} {name:<24} {tris:>6} triangles", follicle.name());
            if grown != *tris {
                wrong.push(format!(
                    "on {at} the {} picked `{name}` at {tris} triangles, and grown with every \
                     later pick it costs {grown}",
                    follicle.name()
                ));
            }
        }
        println!("  (the bun's scalp here: {bun} triangles)");
    }
    // Collected and asserted at the end, as every sweep in this file is: the
    // table is the point.
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    // Liveness, and the reason for all of it: on seed 2 as rolled a fixed
    // bun is not the dearest scalp by more than the margin the old claim
    // allowed, so a record derived elsewhere would argue from the wrong hair.
    let (scalp, tris) = read[0]
        .0
        .iter()
        .find(|(follicle, _, _)| *follicle == Follicle::Scalp)
        .map(|(_, name, tris)| (name, *tris))
        .expect("a scalp is derived");
    let bun = read[0].2;
    assert!(
        (bun as f32) < (tris as f32) * (1.0 - CLOSE_ENOUGH),
        "on {} the derived scalp, `{scalp}`, costs {tris} and a bun {bun}: a fixed record is the \
         dearest here again, so this no longer shows why the hair is derived",
        heads[0].0
    );
}

#[test]
fn the_cheap_way_to_cost_a_region_agrees_with_the_dear_one() {
    // `Head::region` grows one region and scatters the rest away, which is the
    // whole reason the catalogue sweep finishes. It rests on a claim about the
    // root stream — that only `scatter` draws from it, and that it is handed a
    // count rather than a style — and a claim of that shape is exactly the kind
    // that stays true until somebody adds a draw somewhere else.
    //
    // So it is checked against growing the lot, on the two bodies the sweep
    // uses, for every region, on a record where every region is grown and the
    // counts differ region to region.
    for head in [Head::of(0, None), Head::of(42, Some((1.0, 1.0)))] {
        let hair = greedy_bun();
        let whole = head.regrow_under(&hair, usize::MAX);
        for follicle in Follicle::ALL {
            let dear = whole
                .grown
                .iter()
                .find(|grown| grown.follicle == follicle)
                .map_or(0, |grown| grown.tris);
            assert_eq!(
                head.region(&hair, follicle),
                dear,
                "costing the {} alone on {} disagrees with growing the whole head",
                follicle.name(),
                head.at
            );
        }
    }
}

#[test]
fn the_shell_prototype_costs_what_the_hair_ceiling_allows() {
    // **The helmet family, costed the way every other head of hair here is**
    // (#345, and #346 which put it on the wire). A shell is a scalp STYLE since
    // #346 - `AvatarConfig::helmet` is gone - so it is asked for through the
    // record like anything else, and the sweep above already ranks it against
    // the card catalogue. What this line adds is that every named shell fits in
    // the room the body leaves, on every measured head.
    //
    // Measured when the generator landed: 1,656 triangles of shell and about
    // 190 of rim cards, 1,836 to 1,852 in all, against a ceiling of 2,850. The
    // bound is the ceiling itself rather than those figures, because what
    // matters is that a helmet fits beside everything else a head wears.
    for (seed, at) in [(0i64, "the default body"), (42, "seed 42"), (7, "seed 7")] {
        for style in [
            ScalpStyle::Cap { fringe: 0.0 },
            ScalpStyle::Cap { fringe: 1.0 },
            ScalpStyle::SlickBack { volume: 0.0 },
            ScalpStyle::SlickBack { volume: 1.0 },
            ScalpStyle::Bell { length: 0.0 },
            ScalpStyle::Bell { length: 1.0 },
            ScalpStyle::Bun { height: 0.0 },
            ScalpStyle::Bun { height: 1.0 },
            ScalpStyle::Crest { height: 0.0 },
            ScalpStyle::Crest { height: 1.0 },
            ScalpStyle::Afro { size: 0.0 },
            ScalpStyle::Afro { size: 1.0 },
            ScalpStyle::Braids { rows: 0.0 },
            ScalpStyle::Braids { rows: 1.0 },
        ] {
            let at = &format!("{at} in {style:?}");
            let mut record = AvatarRecord::new("Helmet", Archetype::default());
            record.reroll(seed);
            record.hair.scalp.style = style;
            record.hair.scalp.cut = GREEDY;
            record.sanitize();
            let avatar = Avatar::build_with(&record, &symbios_avatar::AvatarConfig::default())
                .expect("a biped builds");
            let hair = avatar
                .parts
                .hair
                .as_ref()
                .expect("a helmeted head grows hair");
            ledger(at, hair);
            let shell: usize = hair.grown.iter().map(|grown| grown.shell).sum();
            assert!(shell > 0, "{at} wore a helmet and drew no shell at all");
            assert!(
                hair.tris() <= symbios_avatar::hair::clump::MAX_TRIANGLES,
                "{at} costs {} triangles of hair against a ceiling of {}",
                hair.tris(),
                symbios_avatar::hair::clump::MAX_TRIANGLES
            );
            // And the whole body with it on, which is the figure the target is
            // written against.
            assert!(
                avatar.budget.tris <= TRIANGLE_TARGET,
                "{at} costs {} triangles against a budget of {TRIANGLE_TARGET}",
                avatar.budget.tris
            );
        }
    }
}

#[test]
fn the_hair_ceiling_is_what_the_budget_actually_leaves() {
    // **A leftover-defined ceiling goes stale silently, and the last one did**
    // (#187: `hair::MAX_TRIANGLES` was computed on the default body, where the
    // leftover is eight hundred triangles larger than on a long broad seeded
    // one, and nothing noticed for weeks). So the leftover is re-measured here
    // rather than quoted, on the dearest body the sweep reaches, and the
    // constant has to be under it.
    //
    // Measured as the body WITHOUT hair rather than as a subtraction from a
    // haired one, because a tiered head of hair is not the hair the sum was
    // taken over.
    //
    // Over the same bodies the ratchet sweeps, the composites' corners
    // included (#353): the leftover is only what the DEAREST body leaves.
    let bodies = swept(&HEADS, |record| record.hair = HairRecord::bald());
    let built = costed(&bodies, |at, record| {
        Avatar::build_for_shape(record)
            .unwrap_or_else(|| panic!("{at} does not build"))
            .budget
            .tris
    });
    let mut worst = (String::new(), 0);
    for ((at, _), &tris) in bodies.iter().zip(&built) {
        if tris > worst.1 {
            worst = (at.clone(), tris);
        }
    }
    let leftover = TRIANGLE_TARGET - worst.1;
    println!(
        "the dearest bald body: {} at {}, leaving {leftover} for hair",
        worst.1, worst.0
    );
    assert!(
        symbios_avatar::hair::clump::MAX_TRIANGLES <= leftover,
        "the hair ceiling is {} against a body that leaves {leftover} at {}",
        symbios_avatar::hair::clump::MAX_TRIANGLES,
        worst.0
    );
    // And it is not so far under the leftover that hair is being starved of room
    // the body is not using. If this fires, the body got cheaper and the ceiling
    // should follow it up — which is a decision, not an automatic one, since
    // every triangle it takes back is one the face cannot have later.
    assert!(
        symbios_avatar::hair::clump::MAX_TRIANGLES * 5 >= leftover * 4,
        "the body leaves {leftover} triangles for hair and the ceiling only \
         spends {}",
        symbios_avatar::hair::clump::MAX_TRIANGLES
    );
}

#[test]
#[ignore = "probe for #116: where the 676 triangles went"]
fn probe_where_the_body_got_cheaper() {
    // The one question that separates a budget improvement from a quality
    // regression: is the drop in the MESH or in what is DRAWN from it? An
    // unchanged raw body with a smaller drawn total is suppression; a smaller
    // raw body is refinement, and a face 676 triangles less resolved is a
    // defect wearing a saving's clothes.
    for (seed, name, breadth, length) in [
        (1i64, "long broad", 1.0f32, 1.0f32),
        (42, "long broad", 1.0, 1.0),
    ] {
        let mut record = AvatarRecord::new("Bald", Archetype::default());
        record.reroll(seed);
        if let Archetype::Humanoid(params) = &mut record.archetype {
            params.head_breadth = breadth;
            params.face_length = length;
        }
        record.hair = HairRecord::bald();
        record.sanitize();
        let avatar = Avatar::build_for_shape(&record).expect("a biped builds");
        println!(
            "seed {seed} {name}: raw body {} faces / {} tris, drawn total {} tris",
            avatar.parts.body.face_count(),
            avatar.parts.body.triangulated().len(),
            avatar.budget.tris
        );
        for mesh in avatar.drawn(0.0) {
            println!(
                "    {:?}: {} tris",
                mesh.kind,
                mesh.mesh.triangulated().len()
            );
        }
    }
}

/// Triangles of garment claim on head-owned skin: faces whose nearest bone is
/// the head's. No cut claims any, and since #353 no notch fill reaches any.
fn on_the_head(avatar: &Avatar) -> usize {
    let body = &avatar.parts.body;
    let rig = &avatar.rig;
    avatar
        .parts
        .outfit
        .garments
        .iter()
        .flat_map(|garment| &garment.claim)
        .map(|&face| face as usize)
        .filter(|&face| {
            let at = body.face_centroid(face);
            rig.joints[rig.nearest_bone(at).joint].zone == symbios_avatar::Zone::Head
        })
        .map(|face| body.faces[face].len() - 2)
        .sum()
}

#[test]
fn no_top_climbs_onto_the_head() {
    // **#353's defect, held.** A top claims the chest, the abdomen and its
    // sleeves, and `garment::close` fills the notches in that claim's hem to a
    // fixed point. On lean, thin bodies the fill used to climb from the collar
    // up the column and over the jaw - a garment on the chin, cloth at 7,000
    // to 17,000 triangles where a median body wears 4,400, and every one of
    // the dearest bodies a re-roll made. The raw claim never took head skin;
    // the fill now treats it as held.
    //
    // On the bodies it was measured on (seed 175 as rolled took 2,736
    // triangles of head; seed 237 long broad 3,600) and on the composites'
    // lean, thin corners the sweeps pin, at two seeds (seed 42 at frame -2
    // reached 5,996).
    let mut bodies: Vec<(String, AvatarRecord)> = [
        (175, None),
        (246, None),
        (212, None),
        (202, None),
        (237, Some((1.0f32, 1.0f32))),
        (8, Some((1.0, 1.0))),
        (267, Some((1.0, 1.0))),
    ]
    .into_iter()
    .map(|(seed, skull)| {
        let mut record = AvatarRecord::new("Collar", Archetype::default());
        record.reroll(seed);
        if let (Archetype::Humanoid(params), Some((breadth, length))) =
            (&mut record.archetype, skull)
        {
            params.head_breadth = breadth;
            params.face_length = length;
        }
        record.sanitize();
        let head = if skull.is_some() {
            "long broad"
        } else {
            "as rolled"
        };
        (format!("seed {seed} {head}"), record)
    })
    .collect();
    let lean: Vec<(String, Option<[f32; 4]>)> = corners()
        .into_iter()
        .map(|(name, corner)| (name, Some(corner)))
        .collect();
    bodies.extend(swept_over(&[42, 63, 99], &lean, &DEAR_HEADS, &|_| {}));
    //
    // **And the collar it stops at is level, with no spikes and no sawteeth**
    // (#353's review). Stopped at the head alone, the fill still climbed the
    // whole band of neck-owned skin up to the head's boundary, which is not a
    // level ring: two points of cloth stood above the collar and the boundary
    // kept two to ten open notches. So the collar's highest neck face may
    // stand no more than [`COLLAR_RISE`] over the raw claim's own top, and at
    // most one mirrored pair of notches may stay open - the grid's step where
    // the neck's refined band meets the coarse surface, which `close`'s own
    // docstring explains no line avoids.
    //
    // **One pair on the tilted root too** (#535). After #518 carved the
    // shoulder top up to a root that climbs to C7 behind, every line square to
    // the neck bone left seed 42's long broad lean thin tall body two pairs at
    // frames -1 and -2, 82 and 103 degrees round the neck; `close` now tries
    // level lines after them, which leave one.
    let read = costed(&bodies, |at, record| {
        let avatar =
            Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{at} does not build"));
        let (rise, notches) = collar(&avatar, record);
        (
            avatar.parts.outfit.len(),
            on_the_head(&avatar),
            rise,
            notches,
        )
    });
    let mut climbed = Vec::new();
    for ((at, _), &(garments, head, rise, notches)) in bodies.iter().zip(&read) {
        assert!(
            garments > 0,
            "{at} wears nothing, so this proves nothing about it"
        );
        println!(
            "{at}: collar {:.1} mm over the raw claim, {notches} notches",
            rise * 1000.0
        );
        if head > 0 {
            climbed.push(format!("{at}: {head} triangles of garment on the head"));
        }
        if rise > COLLAR_RISE {
            climbed.push(format!(
                "{at}: the collar stands {:.1} mm over the raw claim's top",
                rise * 1000.0
            ));
        }
        if notches > 2 {
            climbed.push(format!("{at}: {notches} notches open in the collar"));
        }
    }
    assert!(climbed.is_empty(), "{}", climbed.join("\n"));
}

/// How far a top's collar may stand over its raw claim's highest point along
/// the neck bone, in metres. An unchanged body's fill stands about 7 mm over
/// it, and a collar re-cut under a level line -1 to 16 (seed 267 long broad).
/// Stopped at the head alone, the fill stood 20 mm and more over it (36 at
/// seed 8 long broad), with up to eight notches open where it met the head.
///
/// **27 mm since #518 (it was 20), fitted to the agreed shape (#524).** #518
/// tilted the neck's root up to C7 and the trapezius now climbs to it, so the
/// skin at the side neck point stands higher: on seed 63 long broad lean thin
/// tall at frame +1 both trees claim the same 858 faces and the collar's top is
/// the same face, 18.8 mm higher, while the front did not move and C7 rose 3 mm.
/// The collar read 3 to 15 mm higher on most bodies, 25.7 at most. The cloth
/// covers the same skin; it is the gauge, height along the neck bone, that
/// reads the tilted root.
///
/// #535's level lines read higher by this gauge than they stand: a level
/// collar's back is further up a neck bone that leans back. Four bodies take
/// one, and the highest reads 24.6 mm (seed 99 long broad lean thin tall at
/// frame -1, 14.7 under the bone's lines), where in height it stands 18.9 mm
/// over the raw claim's top against 12.4. On the agreed shape the collars read
/// 2.6 to 24.6 mm, that body still the highest.
///
/// **The gauge stays the neck bone's, and that costs the bound the low end of
/// its defect.** Read per azimuth instead, each collar against the raw claim
/// under it in the same sector of 24 round the neck bone, it reads up to
/// 120 mm: the zones give the upper back under C7 and the front of the throat
/// to the neck, so the raw claim's top there sits far under the root the
/// collar follows. A gauge that follows the root needs `face::neck`'s own root,
/// which no test can reach. At 27 mm the defect's worst, 36 mm, still fails,
/// and so do its notches; a fill climbing 20 to 27 mm with none open would pass.
const COLLAR_RISE: f32 = 0.027;

/// How a body's top meets its neck: how far its highest neck- or head-owned
/// face's centroid stands over the raw claim's highest face along the neck
/// bone, and how many notches stay open in the claim - unclaimed faces the
/// trousers do not hold whose claimed neighbours touch two of their sides, a
/// side being a run of consecutive edges within about twenty degrees of each
/// other (a coarse face over a refined row touches it twice along one side,
/// and that is a straight hem).
///
/// The raw claim is the top's cut as `dress::Outfit::wear` makes it: the
/// chest and the abdomen, and each arm to the sleeve's length.
fn collar(avatar: &Avatar, record: &AvatarRecord) -> (f32, usize) {
    use symbios_avatar::Zone;
    use symbios_avatar::dress::{GarmentCut, garment};
    use symbios_avatar::plan::{Limb, ZoneSet};
    let body = &avatar.parts.body;
    let rig = &avatar.rig;
    let length = record.outfit.top.length;
    let cut = GarmentCut {
        zones: ZoneSet::default().with(Zone::Chest).with(Zone::Abdomen),
        limbs: [Limb::ForeLeft, Limb::ForeRight]
            .map(|limb| (length > 0.0).then_some((limb, length))),
        ..Default::default()
    };
    let raw = garment::claimed(body, rig, &avatar.parts.zones, &cut);
    let mut claimed = vec![false; body.faces.len()];
    let mut held = vec![false; body.faces.len()];
    let [trousers, top] = &avatar.parts.outfit.garments[..] else {
        panic!("a person wears a top and trousers");
    };
    for &face in &top.claim {
        claimed[face as usize] = true;
    }
    for &face in &trousers.claim {
        held[face as usize] = true;
    }
    let neck = rig.in_zone(Zone::Neck)[0];
    let (root, tip) = rig.bone(neck);
    let axis = (tip - root).normalize();
    let along = |face: usize| (body.face_centroid(face) - root).dot(axis);
    let top_of_raw = (0..raw.len())
        .filter(|&face| raw[face])
        .map(along)
        .fold(f32::NEG_INFINITY, f32::max);
    let top_of_collar = (0..claimed.len())
        .filter(|&face| {
            claimed[face]
                && matches!(
                    rig.joints[rig.nearest_bone(body.face_centroid(face)).joint].zone,
                    Zone::Neck | Zone::Head
                )
        })
        .map(along)
        .fold(f32::NEG_INFINITY, f32::max);
    let mut users: std::collections::HashMap<(u32, u32), Vec<usize>> =
        std::collections::HashMap::new();
    for (index, face) in body.faces.iter().enumerate() {
        for at in 0..face.len() {
            let (a, b) = (face[at], face[(at + 1) % face.len()]);
            users.entry((a.min(b), a.max(b))).or_default().push(index);
        }
    }
    let notches = (0..body.faces.len())
        .filter(|&index| !claimed[index] && !held[index])
        .filter(|&index| {
            let face = &body.faces[index];
            let count = face.len();
            let direction = |edge: usize| {
                (body.positions[face[(edge + 1) % count] as usize]
                    - body.positions[face[edge] as usize])
                    .normalize_or_zero()
            };
            let turns =
                |edge: usize| direction(edge).dot(direction((edge + count - 1) % count)) < 0.94;
            let start = (0..count).find(|&edge| turns(edge)).unwrap_or(0);
            let mut sides: Vec<usize> = (0..count)
                .filter(|&at| {
                    let (a, b) = (face[at], face[(at + 1) % count]);
                    users[&(a.min(b), a.max(b))]
                        .iter()
                        .any(|&other| other != index && claimed[other])
                })
                .map(|at| {
                    (1..=((at + count - start) % count))
                        .filter(|&step| turns((start + step) % count))
                        .count()
                })
                .collect();
            sides.sort_unstable();
            sides.dedup();
            sides.len() >= 2
        })
        .count();
    (top_of_collar - top_of_raw, notches)
}

/// How many seeds [`probe_the_rolled_population`] rolls of each plan.
const POPULATION: i64 = 300;

/// Builds every record on its own thread share and returns what `cost` reads
/// off each, in the order the records were given.
fn costed<T: Send>(
    records: &[(String, AvatarRecord)],
    cost: impl Fn(&str, &AvatarRecord) -> T + Sync,
) -> Vec<T> {
    shared(records, |(at, record)| cost(at, record))
}

/// [`costed`]'s threads over anything: `each` of `items` on its own thread
/// share, handed back in the order the items were given.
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

/// Prints the median, the 90th and 99th percentiles and the dearest of a
/// population's costs, nearest-rank.
fn tail(label: &str, costs: &[(String, usize)]) {
    let mut sorted: Vec<usize> = costs.iter().map(|(_, tris)| *tris).collect();
    sorted.sort_unstable();
    let at = |share: f32| sorted[((share * sorted.len() as f32) as usize).min(sorted.len() - 1)];
    let dearest = costs
        .iter()
        .max_by_key(|(_, tris)| *tris)
        .expect("a population is not empty");
    println!(
        "{label}: p50 {} p90 {} p99 {}, dearest {} at {} (of {})",
        at(0.5),
        at(0.9),
        at(0.99),
        dearest.1,
        dearest.0,
        costs.len()
    );
}

#[test]
#[ignore = "instrument for #353: the rolled population's tail, to set beside the sweeps' corners"]
fn probe_the_rolled_population() {
    // **The sweeps above pin corners, and a corner is only worth pinning if it
    // is where the population's tail is** (#353). Six seeds were never the
    // dearest bodies a re-roll makes, and nothing in the suite said so until
    // #351 rolled 300 by hand. This rolls them on demand - a few minutes -
    // and prints what the sweeps' printed corners are to be read against.
    //
    // People bald, because the hair ceiling is what a bald body leaves: as
    // rolled, on the long broad head the sweeps pin, and at the head
    // envelope's ends past it, (2, 2) and (3, 3), which a roll reaches the
    // first of and a record both - kept visible here rather than pinned, by
    // the owner's call. Beside each, how many wear a garment on HEAD-owned
    // skin, which should be none: before #353 a top's notch fill climbed over
    // the jaw on lean, thin bodies, and those were every one of the dearest.
    let heads: [HeadCorner; 4] = [
        HEADS[0],
        HEADS[1],
        ("head at (2, 2)", Some((2.0, 2.0))),
        ("head at (3, 3)", Some((3.0, 3.0))),
    ];
    let people: Vec<(String, AvatarRecord)> = (0..POPULATION)
        .flat_map(|seed| {
            heads.map(|(name, skull)| {
                let mut record = AvatarRecord::new("Population", Archetype::default());
                record.reroll(seed);
                if let (Archetype::Humanoid(params), Some((breadth, length))) =
                    (&mut record.archetype, skull)
                {
                    params.head_breadth = breadth;
                    params.face_length = length;
                }
                record.hair = HairRecord::bald();
                record.sanitize();
                (format!("seed {seed} {name}"), record)
            })
        })
        .collect();
    let read = costed(&people, |at, record| {
        let avatar =
            Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{at} does not build"));
        (avatar.budget.tris, on_the_head(&avatar))
    });
    for (name, _) in heads {
        let rows: Vec<(String, usize, usize)> = people
            .iter()
            .zip(&read)
            .filter(|((at, _), _)| at.ends_with(name))
            .map(|((at, _), &(tris, head))| (at.clone(), tris, head))
            .collect();
        let costs: Vec<(String, usize)> = rows.iter().map(|(at, t, _)| (at.clone(), *t)).collect();
        tail(&format!("bald people {name}"), &costs);
        let collared: Vec<&(String, usize, usize)> =
            rows.iter().filter(|(_, _, head)| *head > 0).collect();
        println!(
            "  {} of them wear a garment on head-owned skin{}",
            collared.len(),
            collared
                .iter()
                .max_by_key(|(_, tris, _)| *tris)
                .map_or(String::new(), |(at, tris, head)| format!(
                    ", the dearest {at} at {tris} ({head} on the head)"
                ))
        );
    }

    // **And the swept corners over eighty seeds rather than six** (#353's
    // review): the sweeps pin the lean, thin, tall corners on six seeds, and
    // a corner's cost still depends on everything else a seed rolls. Bald at
    // both of the product's heads, then the dearest legal hair on the
    // dearest of those - the leftover and the product the target is argued
    // from, over a wider draw. The hair is derived on each of the eight
    // (#489: no one record is the dearest on every head), and beside what it
    // builds, the bound the product test argues: the dearest bald body plus
    // the hair ceiling the tier holds every head of hair to.
    let wide: Vec<i64> = (0..80).collect();
    let lean: Vec<(String, Option<[f32; 4]>)> = corners()
        .into_iter()
        .map(|(name, corner)| (name, Some(corner)))
        .collect();
    let bald = swept_over(&wide, &lean, &DEAR_HEADS, &|record: &mut AvatarRecord| {
        record.hair = HairRecord::bald();
    });
    let read = costed(&bald, |at, record| {
        Avatar::build_for_shape(record)
            .unwrap_or_else(|| panic!("{at} does not build"))
            .budget
            .tris
    });
    let mut costs: Vec<(String, usize)> = bald
        .iter()
        .zip(&read)
        .map(|((at, _), &tris)| (at.clone(), tris))
        .collect();
    tail("bald lean thin tall corners, seeds 0-79", &costs);
    costs.sort_by_key(|(_, tris)| std::cmp::Reverse(*tris));
    println!(
        "  bounded at {} with the hair ceiling's {} on the dearest",
        costs[0].1 + symbios_avatar::hair::clump::MAX_TRIANGLES,
        symbios_avatar::hair::clump::MAX_TRIANGLES
    );
    let dearest: Vec<(String, AvatarRecord)> = costs
        .iter()
        .take(8)
        .filter_map(|(at, _)| bald.iter().find(|(name, _)| name == at).cloned())
        .collect();
    let read = costed(&dearest, |at, record| {
        let (hair, _) = Head::of_record(at.to_string(), record.clone()).dearest_hair();
        let mut dressed = record.clone();
        dressed.hair = hair;
        dressed.sanitize();
        Avatar::build_for_shape(&dressed)
            .unwrap_or_else(|| panic!("{at} does not build"))
            .budget
            .tris
    });
    let product: Vec<(String, usize)> = dearest
        .iter()
        .zip(&read)
        .map(|((at, _), &tris)| (at.clone(), tris))
        .collect();
    tail(
        "  the dearest hair derived on each of the eight dearest",
        &product,
    );

    // **And the composites' corner the sweeps do NOT pin** (#353): heavy,
    // fat, feminine and tall, where the swelled chest's own refinement pass
    // and the cloth cut over it cost most - with each seed's OWN hair, which
    // is what a re-roll that lands near it would wear. Pinned, it would leave
    // the hair less than its floor under the target: a question for the
    // owner, printed here so it stays one.
    let heavy: Vec<(String, Option<[f32; 4]>)> = [1.0f32, 2.0]
        .into_iter()
        .map(|frame| {
            (
                format!("heavy fat tall at frame {frame:+}"),
                Some([
                    frame,
                    2.0,
                    symbios_avatar::plan::BODY_FAT_RANGE.1,
                    symbios_avatar::plan::humanoid_height_range().1,
                ]),
            )
        })
        .collect();
    let haired = swept_over(&wide, &heavy, &DEAR_HEADS, &|_| {});
    let read = costed(&haired, |at, record| {
        Avatar::build_for_shape(record)
            .unwrap_or_else(|| panic!("{at} does not build"))
            .budget
            .tris
    });
    let costs: Vec<(String, usize)> = haired
        .iter()
        .zip(&read)
        .map(|((at, _), &tris)| (at.clone(), tris))
        .collect();
    tail(
        "heavy corners with their own hair, seeds 0-79 (not pinned)",
        &costs,
    );
    println!(
        "  {} of {} past the {TRIANGLE_TARGET} target",
        costs
            .iter()
            .filter(|(_, tris)| *tris > TRIANGLE_TARGET)
            .count(),
        costs.len()
    );

    // Beasts per family, built as rolled and bald as the beast sweep shears
    // them (no fur, a unicorn's horn): the sweep pins each family's every
    // axis at both ends, and this is the population those corners stand for.
    let beasts: Vec<(String, AvatarRecord)> = (0..POPULATION)
        .map(|seed| {
            let mut record = AvatarRecord::new(
                "Population",
                Archetype::Quadruped(symbios_avatar::QuadrupedParams::default()),
            );
            record.reroll(seed);
            (format!("seed {seed}"), record)
        })
        .collect();
    let read = costed(&beasts, |at, record| {
        let built =
            Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{at} does not build"));
        let mut shorn = record.clone();
        let mut family = "";
        if let Archetype::Quadruped(params) = &mut shorn.archetype {
            family = params.family.name();
            params.fur = symbios_avatar::Fur::default();
            params.ornaments = symbios_avatar::Ornaments {
                horn: Some(symbios_avatar::Ornament::UNICORN),
                ..symbios_avatar::Ornaments::default()
            };
        }
        let bald =
            Avatar::build_for_shape(&shorn).unwrap_or_else(|| panic!("{at} bald does not build"));
        (family, built.budget.tris, bald.budget.tris)
    });
    for family in symbios_avatar::Family::ALL {
        let rows: Vec<(String, usize, usize)> = beasts
            .iter()
            .zip(&read)
            .filter(|(_, (rolled, _, _))| *rolled == family.name())
            .map(|((at, _), &(_, built, bald))| (at.clone(), built, bald))
            .collect();
        if rows.is_empty() {
            continue;
        }
        let built: Vec<(String, usize)> = rows.iter().map(|(at, t, _)| (at.clone(), *t)).collect();
        let bald: Vec<(String, usize)> = rows.iter().map(|(at, _, t)| (at.clone(), *t)).collect();
        tail(&format!("{}, built", family.name()), &built);
        tail(&format!("{}, bald", family.name()), &bald);
    }
}

#[test]
fn the_tier_bites_only_where_a_record_asks_for_more_than_the_budget_holds() {
    // **The whole claim the tier rests on** (#209). A ceiling that trimmed
    // ordinary heads would be the smaller-counts answer wearing a ceiling's
    // name: every scalp style's count and width were tuned by render at #204 and
    // #210, and a tier that shaved a rolled body would pay for one unreachable
    // record with every reachable one.
    //
    // So: nothing a re-roll can produce is trimmed, on any of the styles, at any
    // cut a re-roll can reach. Measured as the tiered growth against the same
    // growth with no ceiling at all — the same head, region for region — because
    // a total that matches can still be two regions trading.
    for head in [Head::of(0, None), Head::of(42, Some((1.0, 1.0)))] {
        for (name, style) in scalp_catalogue() {
            for density in [0.0, 0.5, 1.0] {
                let mut hair = HairRecord::default();
                hair.scalp.style = style;
                hair.scalp.cut.density = density;
                // Everything a re-roll can put on a face at once, so this is not
                // a scalp on a bare head.
                hair.moustache.style = MoustacheStyle::Chevron;
                hair.chin.style = ChinStyle::Full;
                hair.flanks.style = FlankStyle::FullConnect { reach: 0.5 };
                hair.sanitize();
                let free = head.regrow_under(&hair, usize::MAX);
                let tiered = head.regrow(&hair);
                assert_eq!(
                    tiered.grown,
                    free.grown,
                    "the tier trimmed a `{name}` at density {density} on {}, which costs \
                     {} against a ceiling of {}",
                    head.at,
                    free.tris(),
                    symbios_avatar::hair::clump::MAX_TRIANGLES
                );
            }
        }
    }

    // **And on a ROLLED face, since a re-roll draws helmets** (#351). The loop
    // above wears one fixed beard, and a re-roll does not: a seed's own cut and
    // facial hair under a helmet reach further than that set does. Seed 102 as
    // rolled is the dearest face #351 measured over 300 rolled seeds - a bun on
    // its own cut and beard costs 3,276 untiered, which is what put
    // `MAX_TRIANGLES` at 3,300 - so every scalp style is grown on it here. At
    // the old 2,850 a cap, a bell and a bun on this face were all trimmed.
    //
    // **Seed 114 since generation 12** (#486), which re-rolled every person:
    // seed 102's new face costs 2,590 under a bun. Over the same 300 rolled
    // seeds, every catalogue style on each seed's own face, the dearest is a
    // bun on seed 114 at 3,276 (generation 11's, measured again on its tree:
    // seed 102 at 3,250), so `MAX_TRIANGLES` holds where it was.
    //
    // **Seed 114 still, at 3,312, since the chin's shelf** (#514): the shelf
    // lengthens the surface its beard roots on, and over the same 300 seeds
    // it is the only face past 3,300 (3,206 without the shelf; seed 85 next,
    // at 3,134). `MAX_TRIANGLES` rose to 3,340 for it.
    let rolled = Head::of(114, None);
    for (name, style) in scalp_catalogue() {
        let mut hair = rolled.record.hair.clone();
        hair.scalp.style = style;
        hair.sanitize();
        let free = rolled.regrow_under(&hair, usize::MAX);
        let tiered = rolled.regrow(&hair);
        assert_eq!(
            tiered.grown,
            free.grown,
            "the tier trimmed a `{name}` on {}'s own rolled face, which costs {} against a \
             ceiling of {}",
            rolled.at,
            free.tris(),
            symbios_avatar::hair::clump::MAX_TRIANGLES
        );
    }
    // Liveness: that face under a bun really is dearer than the old ceiling,
    // so the corner above is one a smaller ceiling would fail.
    let mut bun = rolled.record.hair.clone();
    bun.scalp.style = ScalpStyle::Bun { height: 0.0 };
    bun.sanitize();
    let bun_tris = rolled.regrow_under(&bun, usize::MAX).tris();
    assert!(
        bun_tris > 2_850,
        "a bun on {}'s rolled face costs only {bun_tris}; the corner no longer reaches past \
         the ceiling #351 moved",
        rolled.at
    );

    // **And it is a backstop with nothing to reach it, which is the state it is
    // meant to be in.** The dearest legal record costs about 3,050 triangles of
    // hair against a 3,200 ceiling, because #209 sized the scalp's counts by
    // what a card of each style actually costs rather than leaving a tier to
    // clean up after them. That is the right order: a ceiling that bites in
    // ordinary use is smaller counts wearing a ceiling's name, and it takes them
    // out of whichever region the scaling happens to reach — a dear haircut
    // thinning somebody's beard.
    //
    // So what is checked is that it still WORKS, against a ceiling set low
    // enough to bite, and that every region shrinks together rather than one
    // being shaved out.
    //
    // **And what the tier can squeeze is the CARDS, because a shell is a fixed
    // grid** (#347). The tier trims a region by rooting fewer clumps; a helmet's
    // solid is `COLUMNS x ROWS` whatever anybody asks for, so a greedy record
    // wearing one carries 1,656 triangles no count can touch, plus a bun's 48.
    // Since #347 the greedy record DOES wear one - a bun is the dearest scalp
    // style there is - so asked for half of everything this read 2,118 against
    // a half of 3,390 and failed, which is true and is not a defect in the tier.
    //
    // So the claim is the one the tier can actually make: it halves what it can
    // reach. A shell that a tier could thin would be #350's LOD twin, and
    // whether the grid is the right size for what the budget has to buy was
    // #351's, with the owner: the grid stayed, and the ceiling rose to 3,300
    // so no measured rolled head reaches it.
    //
    // **The bun is no longer "the dearest legal hair"** (#489): on most heads a
    // card style asks more, and the product test derives the dearest on the
    // head it argues for. The bun record stays here because what this half
    // holds is the shell clause, and a crop's head has no shell to hold it on.
    // That every legal head's solids fit under the ceiling at all - the
    // other half of the shell question - is `greedy_solids`', held on every
    // swept body by the product test.
    let head = Head::of(42, Some((1.0, 1.0)));
    let free = head.regrow_under(&greedy_bun(), usize::MAX);
    let solid: usize = free.grown.iter().map(|grown| grown.shell).sum();
    let squeezed = head.regrow_under(&greedy_bun(), free.tris() / 2);
    let reachable = free.tris().saturating_sub(solid);
    assert!(
        squeezed.tris() <= solid + reachable / 2,
        "squeezed to half of {}, a head of hair still costs {} - of which {solid} is a shell no \
         count can thin, so the {reachable} triangles the tier can reach should have come to at \
         most {}",
        free.tris(),
        squeezed.tris(),
        reachable / 2
    );
    assert!(
        solid == 0 || squeezed.tris() < free.tris(),
        "the tier took nothing at all off a head of hair costing {}",
        free.tris()
    );
    assert_eq!(
        squeezed.grown.len(),
        free.grown.len(),
        "the tier shaved a whole region out of a head of hair: {:?} against {:?}",
        squeezed.grown,
        free.grown
    );
    ledger("a greedy bun on seed 42 long broad", &free);
    ledger("the same, squeezed to half", &squeezed);
}

/// A legal head of hair drawn at random, for the tier's guard (#492).
///
/// A scalp from `scalps`, and every other region grown in a style drawn from
/// its catalogue - a bare region only asks the tier for less - each at the
/// greediest cut with its droop drawn anywhere from 0 to 1, since droop is the
/// one cut axis that is not monotone in what it costs (see [`GREEDY`]); and
/// every hairline parameter at one of -1, -0.5, 0, 0.5 and 1, so the regions
/// move as a record can move them. Drawn from the catalogues, so a style added
/// to one is drawn here as well; a region added to the record has to be added
/// here by hand.
fn drawn(rng: &mut Pcg64Mcg, scalps: &[(String, ScalpStyle)]) -> HairRecord {
    const STEPS: [f32; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];
    fn any<T: Copy>(rng: &mut Pcg64Mcg, catalogue: &[(String, T)]) -> T {
        catalogue[rng.random_range(0..catalogue.len())].1
    }
    let cut = |rng: &mut Pcg64Mcg| Cut {
        droop: rng.random_range(0.0..=1.0),
        ..GREEDY
    };
    let mut hair = HairRecord::default();
    hair.scalp.style = any(rng, scalps);
    hair.scalp.cut = cut(rng);
    hair.brows.style = any(rng, &brow_catalogue());
    hair.brows.cut = cut(rng);
    hair.moustache.style = any(rng, &moustache_catalogue());
    hair.moustache.cut = cut(rng);
    hair.chin.style = any(rng, &chin_catalogue());
    hair.chin.cut = cut(rng);
    hair.flanks.style = any(rng, &flank_catalogue());
    hair.flanks.cut = cut(rng);
    let regions = &mut hair.regions;
    for value in [
        &mut regions.scalp.line,
        &mut regions.scalp.temples,
        &mut regions.scalp.nape,
        &mut regions.brows.rise,
        &mut regions.brows.apart,
        &mut regions.brows.reach,
        &mut regions.brows.arch,
        &mut regions.moustache.width,
        &mut regions.moustache.drop,
        &mut regions.chin.width,
        &mut regions.chin.under,
        &mut regions.chin.rise,
        &mut regions.flanks.cheek,
        &mut regions.flanks.under,
        &mut regions.flanks.sideburn,
    ] {
        *value = STEPS[rng.random_range(0..STEPS.len())];
    }
    hair.sanitize();
    hair
}

#[test]
fn the_tier_holds_a_sample_of_mixed_legal_hair_to_the_ceiling() {
    // **The product bound's premise, sampled where it is tightest** (#492).
    // The product corner is the dearest bald body plus `MAX_TRIANGLES` only
    // while the tier holds every legal head of hair to that ceiling, and
    // `tiered` stops after its scaling passes with no final clamp. What slows
    // it is a shell: each pass scales every count and a shell roots none, so a
    // helmet under dear beard cards comes down by the cards' share alone. The
    // product test holds the two ends - every region solid on every swept
    // body, and the dearest hair derived on the two dearest - and neither end
    // is a mixed head: a helmet under card beards, a card scalp over solids, a
    // hairline moved.
    //
    // So this grows a fixed random sample of them ([`drawn`]), #489's critic's
    // probe made lean, on the critic's four bodies: the dearest bald bodies,
    // where a head is largest. The critic drew 2,080 records there and none
    // grew past 3,300 under the local libm while several grew exactly 3,300 -
    // no headroom, which is why a new style or region owed that sample again,
    // and why a sample now runs on every gate, under both libms. A head the
    // tier leaves past the slack is the tier's defect to fix (#492: a final
    // clamp, or more passes), not the slack's to grow.
    //
    // **Drawn in two kinds, by what each costs to grow.** A helmet scalp is a
    // shell, where the tier is slowest, and grows in under a tenth of a second;
    // a card scalp takes most of a second, and is where the gate's `--libm` run
    // found the one head the tier left over (a crop and card beards beside
    // sculpted flanks, tiered to 3,306). So helmets are drawn many times and
    // card scalps a few. And only a head that asks past the ceiling is tiered:
    // one that asks no more is left as it asked (`tiered` stops at once at or
    // under the ceiling), and growing it twice would double the cost for
    // nothing. Measured at #492: 11 of the 64 card scalps and 58 of the 480
    // helmets ask past the ceiling, up to 5,580, and the tier leaves none past
    // 3,300, 35 within one percent of it; 26 s alone on eight threads.
    const HELMETS: usize = 120;
    const CARDS: usize = 16;
    let ceiling = symbios_avatar::hair::clump::MAX_TRIANGLES;
    let at_frame = |frame: &str| {
        corners()
            .into_iter()
            .find(|(name, _)| name.ends_with(&format!("frame {frame}")))
            .map(|(name, corner)| (name, Some(corner)))
            .expect("the composites pin a corner at every frame from -2 to +2")
    };
    let long_broad = [HEADS[1]];
    let mut bodies = swept_over(&[2, 9, 42], &[at_frame("+0")], &long_broad, &|_| {});
    bodies.extend(swept_over(&[13], &[at_frame("-2")], &long_broad, &|_| {}));
    let heads = costed(&bodies, |at, record| {
        Head::of_record(at.to_string(), record.clone())
    });
    let (helmets, cards): (Vec<_>, Vec<_>) =
        scalp_catalogue().into_iter().partition(|(_, style)| {
            matches!(
                style,
                ScalpStyle::Cap { .. }
                    | ScalpStyle::SlickBack { .. }
                    | ScalpStyle::Bell { .. }
                    | ScalpStyle::Bun { .. }
                    | ScalpStyle::Crest { .. }
                    | ScalpStyle::Afro { .. }
                    | ScalpStyle::Braids { .. }
            )
        });
    // The card scalps first, so `shared` deals the dear draws out evenly.
    let mut rng = Pcg64Mcg::seed_from_u64(492);
    let mut sample: Vec<(&Head, HairRecord)> = Vec::new();
    for (scalps, draws) in [(&cards, CARDS), (&helmets, HELMETS)] {
        for draw in 0..draws * heads.len() {
            sample.push((&heads[draw % heads.len()], drawn(&mut rng, scalps)));
        }
    }
    let costs = shared(&sample, |(head, hair)| {
        let asked = head.regrow_under(hair, usize::MAX).tris();
        let grown = if asked > ceiling {
            head.regrow(hair).tris()
        } else {
            asked
        };
        (asked, grown)
    });
    let split = CARDS * heads.len();
    let mut tiered = [0, 0];
    let mut close = 0;
    let mut dearest = (0, 0, "");
    for (draw, ((head, hair), &(asked, grown))) in sample.iter().zip(&costs).enumerate() {
        assert!(
            grown <= ceiling + TIER_SLACK,
            "the tier left draw {draw} on {} at {grown} triangles, past the ceiling of {ceiling} \
             and the tier's slack of {TIER_SLACK}; it asked {asked}: {hair:?}",
            head.at
        );
        if asked > ceiling {
            tiered[usize::from(draw >= split)] += 1;
            close += usize::from(grown + ceiling / 100 >= ceiling);
        }
        if grown > dearest.0 {
            dearest = (grown, asked, head.at.as_str());
        }
    }
    let most = costs.iter().map(|&(asked, _)| asked).max().unwrap_or(0);
    println!(
        "the tier over {} sampled heads of hair: {} of {split} card scalps and {} of {} helmets \
         asked past the ceiling of {ceiling}, the most {most}; {close} of them were left within \
         one percent of it, the most {} on {} (asked {})",
        sample.len(),
        tiered[0],
        tiered[1],
        sample.len() - split,
        dearest.0,
        dearest.2,
        dearest.1
    );
    // Liveness: a sample the tier never had to bite on would pass whatever the
    // tier did.
    assert!(
        tiered[0] * 20 >= split && tiered[1] * 20 >= sample.len() - split,
        "only {} of {split} card scalps and {} of {} helmets drawn ask past the ceiling of \
         {ceiling}: the sample no longer reaches the tier",
        tiered[0],
        tiered[1],
        sample.len() - split
    );
}

#[test]
fn the_two_tiers_regrown_are_the_two_tiers_the_body_ships() {
    // The instrument check for the far-tier rail below, and for the same
    // reason `the_regrown_hair_is_the_hair_the_body_ships` exists: a copy of
    // the build's loop is a second opinion (#350).
    for head in [Head::of(0, None), Head::of(7, None)] {
        for (what, hair) in [
            ("its own hair", head.record.hair.clone()),
            ("the greedy bun", greedy_bun()),
            ("a short curl", {
                let mut hair = head.record.hair.clone();
                hair.scalp.style = ScalpStyle::Curly { curl: 0.0 };
                hair.scalp.cut.length = 0.2;
                hair
            }),
        ] {
            let mut record = head.record.clone();
            record.hair = hair;
            record.sanitize();
            let shipped = Avatar::build_with(
                &record,
                &symbios_avatar::AvatarConfig {
                    far_hair: true,
                    ..Default::default()
                },
            )
            .expect("a biped builds");
            let (near, far) =
                head.tiers_under(&record.hair, symbios_avatar::hair::clump::MAX_TRIANGLES);
            assert_eq!(
                Some(&near.grown),
                shipped.parts.hair.as_ref().map(|growth| &growth.grown),
                "regrowing {what}'s near tier on {} is not what the body ships",
                head.at
            );
            assert_eq!(
                Some(&far),
                shipped.parts.far_hair.as_ref(),
                "regrowing {what}'s far tier on {} is not what the body ships",
                head.at
            );
        }
    }
}

#[test]
fn a_far_tier_never_costs_more_than_the_near_tier_it_stands_for() {
    // **The issue's premise, turned into a rail** (#350). It said a helmet twin
    // "costs nothing visually and saves the cards", and measured it did not: on
    // the committed 36 x 12 grid a twin costs 196 to 1,346 triangles MORE than
    // a crop's, a bob's or a curl's cards at an ordinary cut. So the far grid is
    // coarse (`hair::shell::FAR_COLUMNS` by `FAR_ROWS`), and a region whose
    // cards are still cheaper than its stand-in keeps them. What this holds is
    // the owner's rule: a far tier is never dearer, in triangles or in
    // vertices, than the near tier it replaces - over every scalp style in the
    // catalogue, at each head's own cut and at the greediest, on three heads.
    //
    // And the ledger prints BOTH tiers, which is the acceptance's other half.
    let mut dearest_far = (String::new(), 0usize);
    for head in [Head::of(0, None), Head::of(42, None), Head::of(7, None)] {
        for (name, style) in scalp_catalogue() {
            for greedy in [false, true] {
                let mut hair = head.record.hair.clone();
                hair.scalp.style = style;
                if greedy {
                    hair.scalp.cut = GREEDY;
                }
                hair.sanitize();
                let at = format!(
                    "{name} on {} at {} cut",
                    head.at,
                    if greedy { "the greediest" } else { "its own" }
                );
                let (near, far) = head.tiers_under(&hair, usize::MAX);
                if head.record.seed == 0 && !greedy {
                    ledger(&format!("{at}, near tier"), &near);
                    ledger(&format!("{at}, far tier"), &far);
                }
                assert!(
                    far.tris() <= near.tris(),
                    "{at}: the far tier costs {} triangles against the near tier's {}",
                    far.tris(),
                    near.tris()
                );
                assert!(
                    far.mesh.vertex_count() <= near.mesh.vertex_count(),
                    "{at}: the far tier costs {} vertices against the near tier's {}",
                    far.mesh.vertex_count(),
                    near.mesh.vertex_count()
                );
                if far.tris() > dearest_far.1 {
                    dearest_far = (at, far.tris());
                }
            }
        }
    }
    println!(
        "the dearest far tier: {} triangles, {}",
        dearest_far.1, dearest_far.0
    );
    // Liveness: the same reading refuses a far tier on the COMMITTED grid - a
    // crop's twin at 36 x 12, grown alone on the default head, against the
    // crop's own cards there.
    use symbios_avatar::hair::shell::Cap;
    let head = Head::of(0, None);
    let mut hair = head.record.hair.clone();
    hair.scalp.style = ScalpStyle::Crop;
    let follicles =
        symbios_avatar::Follicles::of(&head.avatar.rig, &head.skull, &head.canon, &hair.regions);
    let mut committed = Cap::crop(0.0).far();
    committed.shell.columns = symbios_avatar::hair::shell::COLUMNS;
    committed.shell.rows = symbios_avatar::hair::shell::ROWS;
    let sown = committed.sowing(&hair.scalp, &follicles);
    let bed = Bed {
        body: &head.avatar.parts.body,
        rig: &head.avatar.rig,
        weights: &head.avatar.parts.weights,
        follicles: &follicles,
    };
    let mut twin = Growth::on(follicles.head);
    twin.grow(
        &bed,
        &Sowing {
            follicle: Follicle::Scalp,
            count: sown.clumps,
            shape: sown.shape.as_ref(),
            roots: Vec3::from_array(sown.roots),
            tips: Vec3::from_array(sown.tips),
        },
        &mut Pcg64Mcg::seed_from_u64(0),
    );
    let cards = head.region(&hair, Follicle::Scalp);
    assert!(
        twin.tris() > cards,
        "a crop's twin on the committed grid costs {} against its cards' {cards}, so the rail \
         above could not see a dearer far tier",
        twin.tris()
    );
}

#[test]
fn a_far_tier_is_no_extra_draw() {
    // **Beside the meshes and never among them** (#350). A consumer draws every
    // entry of `Avatar::meshes`, so a far tier there would be drawn on top of
    // the near one and cost a fifth draw; `budget.meshes` keeps meaning the
    // near tier, which is what is drawn at any one time.
    let mut record = AvatarRecord::new("Far", Archetype::default());
    record.reroll(42);
    let avatar = Avatar::build_with(
        &record,
        &symbios_avatar::AvatarConfig {
            far_hair: true,
            ..Default::default()
        },
    )
    .expect("a biped builds");
    assert!(
        avatar.budget.meshes <= MESH_TARGET,
        "{} draws against a budget of {MESH_TARGET}",
        avatar.budget.meshes
    );
    let drawn = avatar.drawn(0.0);
    assert_eq!(drawn.len(), avatar.budget.meshes);
    assert_eq!(
        drawn
            .iter()
            .filter(|mesh| mesh.kind == symbios_avatar::MeshKind::Hair)
            .count(),
        1,
        "a far tier was handed back among the drawn meshes"
    );
    let far = avatar.far_hair.as_ref().expect("a far tier was asked for");
    assert_eq!(far.kind, symbios_avatar::MeshKind::Hair);
    assert!(
        far.mesh.channels_are_consistent() && far.mesh.skin.len() == far.mesh.vertex_count(),
        "the far tier is not drawable as the near hair is"
    );
}
