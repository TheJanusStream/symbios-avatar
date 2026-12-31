# The triangle economy

What one avatar may cost, where the cost sits, and how to measure a proposal
against it. **Do not quote a figure from this file in an argument: measure it
again.** Every number below is printed by a test.

## The numbers and where they live

| what | limit | where |
| --- | --- | --- |
| a person | 25,450 triangles | `TRIANGLES` in `tests/budget.rs` |
| an animal as its family has it | 17,000 triangles | `ANIMAL_TRIANGLES` in `tests/budget.rs` |
| one born with whiskers, a mane, horns or wings, a bird, or one with scales | 27,000 triangles | `DRESSED_TRIANGLES` in `tests/budget.rs` |
| one with several heads or tails | 55,000 triangles | `MANY_HEADED_TRIANGLES` in `tests/budget.rs` |
| the light body for afar, where one is asked for | 1,600 triangles, one draw | `TRIANGLES` in `src/far.rs`; `AvatarConfig::far_body` |
| draws | 4: skin, hair, cloth, eyes | `DRAWS` in `tests/budget.rs`, each a material the others cannot provide |
| draws for what else a person wears | 2 more: machines and horns, and what light passes through | `EXTRA_DRAWS` in `tests/budget.rs` |

As measured on 2026-12-30:

- the dearest person with their own hair and clothes: **18,564** (seed 23)
- the dearest head of hair on that person: **3,328** (a bob, sculpted brows, a
  pencil moustache, a full chin and sideburns, all long, thick and dense)
- the same person in the dearest hair and the dearest clothes: **25,450**, at the
  limit: an apron over a bare chest, a tutu, sandals, fingerless gloves, a ruff and
  a kabuto, on one born with tusks. Horns, tusks and machines give up triangles
  until a person is at the limit (`src/human/extras/thin.rs`), hair and clothes do
  not. A garment hides the skin under it, so more clothes are not always dearer
- the dearest animal with one head and one tail: **26,664** (a pegasus). Most on
  four legs cost about 17,000, a bird 19,000 to 23,000, a dinosaur 14,000 to
  19,000
- five heads and nine tails on a wolf: **54,976**

A person's body has the same triangles in every shape, so a slider never moves
its cost. What moves it is the hair, the clothes and what is worn on the body. An
animal's standing fur comes on top: it is drawn in shells of the skin it stands on,
as many as whoever draws it asks for.

What the measurement above does not cover: horns, halos and machines are not in
the combination above but for those a seed brings along, and each body wears one
hair cut at a time.

## How to measure

```text
cargo test --release --test integration budget:: -- --nocapture
    the figures above, and what they were found on

cargo run --release --example render -- --budget
    one avatar, mesh by mesh; with --seed, --species or any other flag

cargo run --release --example render -- --cost
    and what it costs to build
```

## The rules, each learned the expensive way

**A guard per axis does not guard the product.** Two tests that each hold one
axis at its worst say nothing about the corner where both are.
`a_person_fits_the_budget_in_the_dearest_hair_and_clothes` is the product written
as a product; a new expensive axis has to join it.

**The dearest style is found, not picked.** Styles of one catalogue do not cost
the same, and which one is dearest changes with the body, the cut and the axis
the style carries. So the test costs every style of every catalogue at the ends
of its axis, on the body the figure is argued for. A new catalogue owes the same.

**A sweep of a few seeds is a few bodies, not the population.** A roll draws its
axes timidly. The sweep pins the ends of what a record may ask for beside the
rolls.

**A garment is paid for twice unless the body stops drawing what it covers.** So
it does, whole faces at a time.
