# The furrier

Makes `assets/hide.bin`, the one hide every animal of the families wears, and the four feet. Nothing here is part of the
crate: it is run by hand when the hide, its hold on the bones or a foot is changed, and its result is committed.

```text
tools/furrier/furrier.sh cut [PICTURE.png]                cuts the hide and the feet, writes assets/hide.bin, and thins them
tools/furrier/furrier.sh thin [HIDE [FEET]]               the coarse nets of the last cut alone, made again: 5 s
tools/furrier/furrier.sh try PICTURE.png [name ...]       draws the hide of the last cut on the engine's pages
tools/furrier/furrier.sh faces PICTURE.png [name ...]     the same, their heads from near
```

`CPUS` and `JOBS` say what a run may use. A cut takes about a minute with ten threads.

- `cut` walks round the neutral animal (`NEUTRAL` in `src/animal/hide.rs` of the crate), opens its eyes and its mouth
  (`open.rs`), lays a net of even triangles over it (`even.rs`), finds what holds each point (`hold.rs`), cuts the net
  into charts and lays those out for both sides of the sheet. The feet are cut beside it (`feet.rs`). The pictures show
  the net, the charts and what holds the head; `PICTURE_feet.png` the feet.
- `thin` finds the second, coarser list of triangles each net has for the layers of standing hair (`thin.rs`), and
  writes it behind the cut in the same file. The skin, the sheet and the coats do not change by it. An edge is drawn
  together onto one of its own ends, so the coarse net has only corners of the fine one. How far off it lies is asked
  on every species and on two of them with each slider at its ends. `HIDE` and `FEET` say how much it may be off, as a
  share of what the hair hides: 2.2 leaves a wolf 43 of 100 vertices. At 3 the outline of the neck gets smooth, at 5
  painted skin shows between the locks. It needs the engine built with the cut it thins, so `cut` runs it as a
  second step.
- `try` and `faces` stretch that hide over the pages of `src/animal/kinds.rs`.

## Good to know

- **The neutral animal stands still.** Every coat is painted by its places, so a change of it moves every coat, and asks
  for a new cut. A new species is a page of numbers in the crate and needs no cut.
- Only the left half is written. The right one is its mirror image, with a place of its own on the sheet.
- **The edges of the lids and lips are lines of the net** (`Face` in `src/animal/face.rs` says where they run). The
  net is laid over the skin with its eyes and mouth closed, points are put along those lines and kept on them, and the
  cut goes along them: so an edge is as smooth as the line and not as the net. What is folded in behind an edge is made
  row by row, four behind a lid and four behind a lip, and is no part of the skin that is laid out evenly.
- The lids stand on the ball of the eye, a tenth of its radius off, on every page. Kept at their depth under the closed
  skin, as they once were, up to 40 of 59 points of an eye sank into the ball: how thick the skin is there depends on
  the brow, and that is another one on every page.
- A line that comes to a point needs room there. Where the inner corner of an eye ran onto the bridge of the nose the
  net tore; the corner was drawn back, not the net made finer.
- The insides are charted by themselves. In one chart with the skin they pulled the paint under the nose out of shape.
- The engine draws the skin round the eyes even again after a page has bent it, each point the mean of its neighbours
  by the shares it had on the neutral animal. Without that the skin folded over between the eye, which is carried
  whole, and the rest of the head, which is stretched section by section.
- **Noses are painted, not cut.** The hide has one nose, a dog's. A page says how it is shaped (`Page::muzzle`) and
  `Nose` in `src/animal/parts.rs` how it is painted (`Chart::nose` in `coat.rs`); it is carried whole to where that page
  has its nose. Neither asks for a new cut, but `thin` is run again after a page or the fit has changed.
- **No two cuts are alike.** A step length changed by a hundredth gives other charts, and with them up to a seventh more
  or fewer texels to a withers' height, and now and then a chart that ends across a cheek, where it shows. After a cut,
  look at a cheek from near and compare the line `sheet:`. An animal may have 17,000 triangles in all (`tests/budget.rs`),
  so a finer face is paid for on the trunk.
- A leg holds no skin between the legs: there the belly's bones do (`hold.rs`). Held by the elbow, the brisket of an
  animal low on the leg went into the ground when it bowed.
- Which rows of the sheet are the hide's, the feet's, the ears' and the tail's stands in `src/animal/parts.rs`, and
  `ROWS` in `main.rs` must agree.
- After a cut: `cargo test --release animal` in the crate, then look at some animals standing, walking and yawning.
