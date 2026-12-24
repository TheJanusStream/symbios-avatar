# The triangle economy

What one avatar may cost, where the cost sits, and how to measure a proposal
against it. **Do not quote a figure from this file in an argument: measure it
again.** Every number below is printed by a test.

## The numbers and where they live

| what | limit | where |
| --- | --- | --- |
| a person | 25,450 triangles | `TRIANGLES` in `tests/budget.rs` |
| a beast | 29,800 triangles | `BEAST_TRIANGLES` in `tests/budget.rs` |
| draws | 4: skin, hair, cloth, eyes | `DRAWS` in `tests/budget.rs`, each a material the others cannot provide |
| draws for what else a person wears | 2 more: machines and horns, and what light passes through | `EXTRA_DRAWS` in `tests/budget.rs` |
| a beast's fur | 9,000 triangles | `hair::fur::MAX_TRIANGLES`, which the fur is thinned to |

As measured on 2026-12-24:

- the dearest person with their own hair and clothes: **17,920** (seed 23)
- the dearest head of hair on that person: **3,336** (a bob, sculpted brows, a
  pencil moustache, a full chin and sideburns, all long, thick and dense)
- the same person in the dearest hair and the dearest clothes: **22,810**. The
  dearest clothes are few: a garment hides the skin under it, so the dearest
  outfit is a pair of sneakers
- the dearest beast: **28,960** (a horse, every axis low, 5 cm tall), and bald
  **20,452** (seed 18)

A person's body has the same triangles in every shape, so a slider never moves
its cost. What moves it is the hair, the clothes and what is worn on the body. A
beast is meshed from its own bones, and its cost moves with every axis.

What the measurement above does not cover: horns, halos and machines are not in
the combination of 22,810, and each body wears one hair cut at a time.

## How to measure

```text
cargo test --release --test integration budget:: -- --nocapture
    the figures above, and what they were found on

cargo run --release --example render -- --budget
    one avatar, mesh by mesh; with --seed, --quadruped or any other flag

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

**Coverage is area, and width is free.** A card costs the same however wide it
is, so fur that reads thin wants bigger cards before more of them.

**A beast's head ornaments come out of its fur's ceiling** (#402). A horn is 140
triangles, a stag's antlers 696, and six kinds at their dearest about 5,500, so
`hair::fur::grow` gives up whatever a body wears past a unicorn's 140.

**A garment is paid for twice unless the body stops drawing what it covers.** So
it does, whole faces at a time.
