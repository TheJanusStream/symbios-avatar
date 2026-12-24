# The forge

Makes `assets/human.bin`, the one file that all people of this crate are built from, out of a public model of
scanned human bodies.

The file holds a mean figure and a list of **directions**. A direction says how far every point and every joint moves
for one step of one slider. A person is the mean plus a weighted sum of directions, so the crate needs no modelling
code: `src/human/template.rs` reads the file and `src/human/shape.rs` adds it up.

You only need this tool to change the figure itself. Building the crate needs just the finished file.

## What it needs

Python 3 and numpy, nothing else. It was made with Python 3.14, numpy 2.5 and OpenBLAS.

The scan model is **GNM v4.0** by Google, project page <https://google.github.io/GNM/>, under the Apache License 2.0.
Put these five files into one folder:

| File | From | Used for |
| --- | --- | --- |
| `gnm_body.npz` | `v4_0/` of `google/gnm-v4` on Hugging Face | body shapes, skeleton, texture layout |
| `gnm_head.npz` | the same | faces and expressions |
| `gnm_openxr_head.npz` | the same | expressions with names, such as `jaw_drop` |
| `identity_decoder_model.npz` | `gnm/shape/data/semantic_sampler/` of `google/GNM` on GitHub | average and random faces |
| `head_sparse_68.txt` | `gnm/shape/data/landmarks/` of the same | the 68 landmarks of a face |

The Hugging Face folder has a `checksums.sha256` for its three. The other two come from a branch that can change;
these were used:

```text
8fea40438bcf168a4e921964900576f45b480fad5bb7bd73601aab6f7b2ea309  identity_decoder_model.npz
d8b6066a87ca37c48bcf4d0834542db841709b65cb983e873fa1e441a22219d0  head_sparse_68.txt
```

None of GNM's code is used or run. What is made from its data stays under its licence: see `assets/NOTICE-GNM.md`.

## How to run it

```bash
python3 -I forge.py path/to/gnm-files human.bin
cmp human.bin path/to/symbios-avatar/assets/human.bin
```

It takes one to two minutes and 1.3 GB of memory. It writes the output file and nothing else, and has no caches.

Without changes the result is the shipped file, byte for byte. The last bits of a sum depend on how the linear
algebra library splits it over threads, so `forge.py` always asks for eight. Another library or another kind of
processor may still round differently. Then expect a handful of different bytes, in numbers that are zero but for
rounding: with one thread instead of eight there are two.

## The stages

| Stage | File | What happens |
| --- | --- | --- |
| Reading | `gnm.py` | Loads the data and finds each point of the head model on the body model. |
| Bodies | `body.py` | Solves for a woman and a man with the measures we want. |
| Faces | `face.py` | The same for two faces, then lays the drawn style over them. |
| Mean figure | `figure.py` | Puts heads on bodies, takes the mean of both and brings it into the rest pose. |
| Joints | `rig.py` | Places the engine's 85 joints and finds how the skin hangs on them. |
| Lighter mesh | `reduce.py` | Drops points until 14,000 triangles of skin are left. |
| Sliders | `sliders.py` | Works out every direction. |
| Texture | `atlas.py` | Lays out the islands, and makes small sheets for teeth and tongue. |
| Writing | `write.py` | Orders the points and writes the file. |

`geometry.py` holds the small maths they share. All numbers with a choice in them are constants at the top of the
file that uses them, or stand next to the slider they belong to. Most were chosen by eye, from pictures.

## What is in `human.bin`

Everything is little-endian and follows without gaps. `i8`, `u8`, `i16`, `u16` and `u32` are whole numbers, `f32`
is a float. A name is a `u8` length and that many bytes of text.

Only the left half of the figure is stored (left is +x, up is +y, ahead is +z). The reader makes the right half as
its mirror image. The number of points in the half, H, is the sum of the four point counts. The sizes are those of
the shipped file.

| Section | Type | Count | Bytes |
| --- | --- | --- | --- |
| Magic `SYMH` | bytes | 4 | 4 |
| Version (2), then the counts, see below | `u32` | 11 | 44 |
| Radius of an eye's globe; unused; angles in radians that shut the upper and the lower lid | `f32` | 4 | 16 |
| Points at rest, in 1/16000 m | `i16` | 3 H | 21,780 |
| Skin: four pairs of joint and weight (of 255) | `u8` | 8 H | 29,040 |
| Shading turn, 127 is 0.5 radians | `i8` | 3 H | 10,890 |
| Place for the painter, in 1/16000 m | `i16` | 3 H | 21,780 |
| For the painter: head, ear, lip, inside the mouth (of 255) | `u8` | 4 H | 14,520 |
| Corners: which point | `u16` | corners | 7,870 |
| Corners: place in the texture, 65535 is 1 | `u16` | 2 per corner | 15,740 |
| Corners: which island | `u8` | corners | 3,935 |
| Triangles, as corners | `u16` | 3 per triangle | 42,420 |
| For each island the u it is mirrored at, or 0 if both sides share it | `f32` | islands | 40 |
| Joints at rest, in metres | `f32` | 3 per joint | 1,020 |
| Names of the islands | name | islands | 61 |
| Marks: a name and a point | name, `u16` | marks | 194 |
| Directions, see below | mixed | directions | 332,668 |

The counts are, in this order: head points on the midline (75), head points on the left (744), body points on the
midline (64), body points on the left (2,747), corners (3,935), triangles (7,070), joints (85), directions (69),
islands (10) and marks (15). The points stand in the file in the order of the first four counts.

- The **shading turn** is what the fine scan's surface turns by against the light mesh. It gives the light mesh the
  scan's shading.
- The **place for the painter** is where the point lies on GNM's own resting figure. It is the same for every person,
  so paint finds a cheek on any face. Head points are measured in the head model's frame, the others in the body's.
- **Marks** may name a point of the mirrored half. Those points are numbered after the half: first the head's left
  points, then the body's.

Each direction is:

| Part | Type | Count |
| --- | --- | --- |
| Name | name | 1 |
| 1 if it moves the head only, else 0 | `u8` | 1 |
| Metres per unit of the moves; metres per unit of the joints; change of the globe's radius | `f32` | 3 |
| Move of each joint | `i16` | 3 per joint |
| Move of each point: of the head's points if it moves the head only, else of all H | `i8` | 3 per point |

The directions named `like0` to `like31` are not sliders. They are the main ways in which faces differ, and the
reader mixes them by a person's seed.

## How to change something

After any change, copy the result to `assets/human.bin`, run the crate's tests and look at rendered people.

**What a slider does.** Find its name in `sliders.py` and change the measures it asks for, or the shape it moulds.
The measures are explained in `body.py` (percent of a width or depth) and `face.py` (shares of a distance, or metres
for how far something stands out). The reader needs no change. Saved people will look different.

**A new slider.** Add a `Direction` in `sliders.py`; mark it `face_only` only if it moves nothing below the head. The
reader takes any number of directions, but moves nothing by a name it does not know: give the name a value in
`sliders()` in `src/human/shape.rs`. A slider that is removed here stops working there without an error.

**The mean figure.** The measures `WOMAN` and `MAN` in `body.py` and `face.py`, the style in `face.py`, and the rest
pose in `figure.py`. The poses and clothes of the crate are made for this rest pose.

**Where a joint sits.** Change it in `Rig.joints` in `rig.py`. The reader needs no change, animations may.

**A new joint.** This one has to change on both sides at once: `JOINTS` and the pairs in `rig.py`, and `JOINTS`,
`PAIRS` and the `FIRST_` numbers in `src/human/template.rs`, besides the rig in the crate that gives the joint a
parent. The reader refuses a file with another number of joints.

**The number of triangles.** `HALF_TRIANGLES` in `reduce.py`. A corner and a point must fit in a `u16`.

**The file format.** Change `human_file` in `write.py` and `Template::parse` in `src/human/template.rs` together, and
raise the version in both.

Names the crate asks for must stay: the islands, the mark `lip_top`, and the sliders in `src/human/shape.rs`.

## Known oddities

These are in the shipped file. The tool repeats them on purpose, so that it makes that same file.

- **The light mesh was made with fingers bent backward.** One of the figures `reduce.py` watches has its fingers bent
  by -55 degrees where +55 was meant.
- **The edge of the lips counts 70 there** (`LIPS_EDGE`). It was raised to 400 later in the work, but the mesh made
  with that was never put into the file.
