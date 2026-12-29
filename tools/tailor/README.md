# The tailor

Makes `assets/wear.bin`, every garment a person can wear. Nothing here is part of the crate: it is run by hand when a
garment is added or changed, and its result is committed.

```text
SCULPTS=/big/folder tools/tailor/tailor.sh legs                  the seven oldest sculpts (needs the gnm bodies)
SCULPTS=/big/folder tools/tailor/tailor.sh sculpt [name ...]     the other sculpts, all or by name
SCULPTS=/big/folder tools/tailor/tailor.sh sew [garment ...]     garments from sculpts, then assets/wear.bin
```

`CPUS` and `JOBS` say what a run may use. The sculpts take about 700 MB and stay out of the repository; the default
folder is `exports/humanoid/wear-sculpts`.

- `sculpt` (`src/sculpt/`) describes each garment as a distance field on the engine's own resting figure, a woman of
  1.70 m or a man of 1.80 m, and writes a fine mesh, `NAME.raw`. `SCULPTS` in `src/sculpt/mod.rs` lists them.
- `legs` (`legs/`) does the same for jeans, belt, slims, button, short skirt, ankle boots and sneakers, which were made
  earlier on the workshop's bodies. It reads the bodies from `BODIES` (`exports/humanoid/gnm/work/final`) and
  `man-e.mats`, `woman-e.mats` from `SCULPTS`, which `legs/engine_mats.py` writes. With the seven `.raw` files kept
  there is no need to run it.
- `sew` (`src/main.rs`) takes the garments of `TABLE`: it drops what nobody sees, reduces, unwraps, bakes the relief
  and hangs each garment on the body. Without names every garment is sewn anew. With names only those are; the others
  are taken as they were sewn last, from `NAME.sewn` beside the sculpts. `TAILOR_LOOK=FOLDER` writes the sheets
  as pictures.

## To add a garment

1. A function in `src/sculpt/` and its line in `SCULPTS`; paint its parts with the colours of `CODES`.
2. A `Garment` in `TABLE` (`src/main.rs`): which sculpts, how many triangles the left half keeps, the size of its sheet.
3. In the engine: its kind in `src/human/wear/kind.rs`, its place in the lists the record names (`lexicons/`,
   `src/record/`), and how often it is rolled in `src/dress/roll.rs`.
4. `sculpt NAME`, `sew NAME`, then look at it on a thin, a heavy, a female and a male body, standing and walking.

## Good to know

- The step the relief is rounded in, `FINE`, stands in `src/main.rs` and in `src/human/wardrobe.rs` and must be the
  same in both. A larger one makes the file smaller and blurs knitting first.
- The points of the skin are what a garment is hung on: 1,024 of them, listed in `anchors.bin`, and a `.sewn` names
  them by their place in that list. Leave the list alone. When the skin's points or their order change, pick a new one
  and sew everything again: `sew` without names, which needs every `.raw`.
- `sew` prints the state of each mesh: edges with more or less than two triangles, open borders, handles. A garment
  with many of them comes out with holes.
