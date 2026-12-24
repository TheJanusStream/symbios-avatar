# Where the human figure comes from

`human.bin` holds the resting human figure and the directions its sliders move it along. Its shape data derives from
**GNM**, Google's Generative aNthropometric Model, version 4.0, <https://google.github.io/GNM/>: its body, its head,
the head's named expressions, and from the model's repository the average faces and the list of facial landmarks.

- Copyright 2026 Google LLC, licensed under the Apache License, Version 2.0. The full text, with the notice for the
  tongue meshes by Salvador Medina (MIT), is in [`LICENSE-GNM`](LICENSE-GNM), as it came with the model.

**It has been changed.** From the model's means and shape directions this crate's own tools made one lighter mesh of
head and body, cut and laid out anew for one texture; mixed and scaled the directions into this crate's sliders;
added a style of its own; joined it to this crate's rig; and stored it in this crate's own format. None of GNM's code
is part of this crate, and Google has no part in what it draws.

The figure's joints, how its skin hangs on them, the size of its eyes and the angles of its lids are worked out from
the same data and are part of `human.bin`. `wear.bin` holds clothes of this crate's own design, cut to fit that figure.

Everything else that makes a person here - paint, hair, ornaments, movement - is this crate's own and under its MIT
licence.
