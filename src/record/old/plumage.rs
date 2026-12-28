//! An old bird's feathers: the colour of each part of it, and the sets of them a
//! roll picked among.

use serde::Deserialize;

use super::skip;
use crate::plan::{PlanDecodeError, sanitize_axis, scaled, take_byte, take_unit};

/// The colours of an old bird, part by part.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(in super::super) struct Plumage {
    #[serde(with = "scaled::triple")]
    pub head: [f32; 3],
    #[serde(with = "scaled::triple")]
    pub upper: [f32; 3],
    #[serde(with = "scaled::triple")]
    pub under: [f32; 3],
    #[serde(with = "scaled::triple")]
    pub flight: [f32; 3],
    #[serde(with = "scaled::triple")]
    pub tail: [f32; 3],
    /// What its bars, spots or streaks were drawn in.
    #[serde(with = "scaled::triple")]
    pub mark: [f32; 3],
    /// An owl's face, and the rim round it.
    #[serde(with = "scaled::triple")]
    pub disc: [f32; 3],
    #[serde(with = "scaled::triple")]
    pub ruff: [f32; 3],
    /// The seed its marks were laid out from.
    pub marks: u16,
}

impl Default for Plumage {
    /// A little owl's.
    fn default() -> Self {
        Self::OWL
    }
}

impl Plumage {
    /// Every colour, in the order a share code has them.
    fn colours(&self) -> [&[f32; 3]; 8] {
        [
            &self.head,
            &self.upper,
            &self.under,
            &self.flight,
            &self.tail,
            &self.mark,
            &self.disc,
            &self.ruff,
        ]
    }

    /// Every colour, to be changed.
    fn colours_mut(&mut self) -> [&mut [f32; 3]; 8] {
        [
            &mut self.head,
            &mut self.upper,
            &mut self.under,
            &mut self.flight,
            &mut self.tail,
            &mut self.mark,
            &mut self.disc,
            &mut self.ruff,
        ]
    }

    pub(super) fn sanitize(&mut self) {
        for colour in self.colours_mut() {
            *colour = colour.map(|part| sanitize_axis(part, 0.0, (0.0, 1.0)));
        }
    }

    /// Which of the palettes of `kind` this plumage comes nearest to, whatever
    /// its shade, and whether it is that one: a roll lightens or darkens a
    /// palette, a creator changes a colour of it.
    pub(in super::super) fn nearest(&self, kind: BirdKind) -> (usize, bool) {
        let mut best = (0, f32::INFINITY, false);
        for (which, palette) in palettes(kind).iter().enumerate() {
            let pairs = || {
                let both = self.colours().into_iter().zip(palette.colours());
                both.flat_map(|(own, drawn)| own.iter().zip(drawn))
            };
            // The shade it is nearest in; a channel at the top says nothing.
            let (mut with, mut of) = (0.0, 0.0);
            for (own, drawn) in pairs().filter(|(own, _)| **own < 1.0) {
                with += own * drawn;
                of += drawn * drawn;
            }
            let shade = if of > 0.0 { with / of } else { 1.0 };
            let shade = shade.clamp(1.0 - SHADE_SPREAD, 1.0 + SHADE_SPREAD);
            let (mut off, mut most) = (0.0, 0.0f32);
            for (own, drawn) in pairs() {
                let apart = own - (drawn * shade).min(1.0);
                off += apart * apart;
                most = most.max(apart.abs());
            }
            if off < best.1 {
                // A share code rounds a channel by up to a five hundredth.
                best = (which, off, most < 0.008);
            }
        }
        (best.0, best.2)
    }

    /// It off a share code.
    pub(super) fn decode(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let mut plumage = Self::default();
        for colour in plumage.colours_mut() {
            for part in colour.iter_mut() {
                *part = take_unit(bytes)?;
            }
        }
        // How it was marked, and how glossy it was.
        skip(bytes, 2)?;
        plumage.marks = u16::from_le_bytes([take_byte(bytes)?, take_byte(bytes)?]);
        plumage.sanitize();
        Ok(plumage)
    }
}

/// How much lighter or darker a roll drew a palette, at most, as a factor
/// on every colour.
const SHADE_SPREAD: f32 = 0.10;

/// The kinds of bird there were. No record says which: it is read off the head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum BirdKind {
    /// An owl: a short hooked beak in a full disc.
    Owl,
    /// A parrot: a deep hooked bill, no disc.
    Parrot,
    /// A crow: a long, slightly curved bill.
    Crow,
    /// A songbird: a short straight bill.
    Songbird,
}

impl BirdKind {
    /// Its head's `beakLength`, `beakHook` and `facialDisc`.
    pub(in super::super) const fn axes(self) -> [f32; 3] {
        match self {
            Self::Owl => [0.0, 0.0, 0.0],
            Self::Parrot => [0.3, 1.0, -1.0],
            Self::Crow => [1.0, -1.0, -1.0],
            Self::Songbird => [0.2, -1.3, -1.0],
        }
    }

    /// What a bird with the head `axes` is drawn as: **an owl if it has a
    /// disc** - its `facialDisc` above [`OWL_DISC`] - and otherwise the kind
    /// of the three disc-less ones whose head's axes stand nearest. Ties go
    /// to the earlier.
    ///
    /// The disc decides first: only an owl's roll drew one, so a head that has one
    /// was an owl's however wild its beak came out.
    pub(super) fn of_head(axes: [f32; 3]) -> Self {
        if axes[2] > OWL_DISC {
            return Self::Owl;
        }
        let far = |kind: Self| {
            kind.axes()
                .iter()
                .zip(axes)
                .map(|(a, b)| (a - b) * (a - b))
                .sum::<f32>()
        };
        [Self::Parrot, Self::Crow, Self::Songbird]
            .into_iter()
            .fold((Self::Parrot, f32::INFINITY), |(best, near), kind| {
                let distance = far(kind);
                if distance < near {
                    (kind, distance)
                } else {
                    (best, near)
                }
            })
            .0
    }
}

/// The `facialDisc` above which a head is an owl's: a quarter of a full disc, which
/// lies three spreads under an owl's roll and a quarter over every other kind's.
const OWL_DISC: f32 = -0.75;

/// An sRGB triple, written short.
const fn rgb(r: f32, g: f32, b: f32) -> [f32; 3] {
    [r, g, b]
}

impl Plumage {
    /// A little owl: brown above,
    /// spotted with cream on the back and the crown, buff below, a pale face
    /// ringed dark brown.
    const OWL: Self = Self {
        head: rgb(0.44, 0.33, 0.22),
        upper: rgb(0.42, 0.31, 0.21),
        under: rgb(0.76, 0.66, 0.52),
        flight: rgb(0.36, 0.27, 0.18),
        tail: rgb(0.38, 0.28, 0.19),
        mark: rgb(0.92, 0.88, 0.78),
        disc: rgb(0.84, 0.78, 0.66),
        ruff: rgb(0.28, 0.20, 0.13),
        marks: 0,
    };

    /// A carrion crow: black all over, glossed blue and violet on its back and wings.
    const CROW: Self = Self {
        head: rgb(0.07, 0.07, 0.08),
        upper: rgb(0.07, 0.07, 0.09),
        under: rgb(0.09, 0.09, 0.10),
        flight: rgb(0.06, 0.06, 0.08),
        tail: rgb(0.06, 0.06, 0.08),
        mark: rgb(0.07, 0.07, 0.09),
        disc: rgb(0.07, 0.07, 0.08),
        ruff: rgb(0.07, 0.07, 0.08),
        marks: 0,
    };

    /// A scarlet macaw: red, its flight feathers blue, its long tail red.
    const PARROT: Self = Self {
        head: rgb(0.80, 0.10, 0.08),
        upper: rgb(0.78, 0.12, 0.08),
        under: rgb(0.74, 0.10, 0.08),
        flight: rgb(0.10, 0.28, 0.74),
        tail: rgb(0.76, 0.14, 0.10),
        mark: rgb(0.96, 0.80, 0.10),
        disc: rgb(0.80, 0.10, 0.08),
        ruff: rgb(0.80, 0.10, 0.08),
        marks: 0,
    };

    /// An eastern bluebird: blue above, rust below.
    const SONGBIRD: Self = Self {
        head: rgb(0.20, 0.36, 0.74),
        upper: rgb(0.22, 0.38, 0.76),
        under: rgb(0.80, 0.46, 0.22),
        flight: rgb(0.16, 0.28, 0.62),
        tail: rgb(0.18, 0.30, 0.66),
        mark: rgb(0.92, 0.90, 0.86),
        disc: rgb(0.20, 0.36, 0.74),
        ruff: rgb(0.20, 0.36, 0.74),
        marks: 0,
    };
}

/// The palettes a roll picked among for a kind of bird, its own first.
pub(in super::super) fn palettes(kind: BirdKind) -> &'static [Plumage] {
    match kind {
        BirdKind::Owl => &OWLS,
        BirdKind::Parrot => &PARROTS,
        BirdKind::Crow => &CROWS,
        BirdKind::Songbird => &SONGBIRDS,
    }
}

/// A plumage of one colour on every tract but those given: what most
/// palettes below differ from.
const fn plain(colour: [f32; 3]) -> Plumage {
    Plumage {
        head: colour,
        upper: colour,
        under: colour,
        flight: colour,
        tail: colour,
        mark: colour,
        disc: colour,
        ruff: colour,
        marks: 0,
    }
}

const OWLS: [Plumage; 5] = [
    Plumage::OWL,
    // A tawny owl: rufous brown, its breast streaked dark.
    Plumage {
        head: rgb(0.50, 0.32, 0.18),
        upper: rgb(0.48, 0.30, 0.17),
        under: rgb(0.78, 0.62, 0.44),
        flight: rgb(0.40, 0.27, 0.16),
        tail: rgb(0.42, 0.28, 0.17),
        mark: rgb(0.26, 0.16, 0.10),
        disc: rgb(0.68, 0.50, 0.33),
        ruff: rgb(0.26, 0.16, 0.10),
        marks: 0,
    },
    // A barn owl: golden buff above, white below, a white face ringed buff.
    Plumage {
        head: rgb(0.80, 0.64, 0.40),
        upper: rgb(0.78, 0.62, 0.40),
        under: rgb(0.95, 0.93, 0.88),
        flight: rgb(0.82, 0.68, 0.46),
        tail: rgb(0.82, 0.68, 0.46),
        mark: rgb(0.46, 0.44, 0.42),
        disc: rgb(0.97, 0.95, 0.92),
        ruff: rgb(0.70, 0.52, 0.30),
        marks: 0,
    },
    // A snowy owl: white, barred dark.
    Plumage {
        mark: rgb(0.22, 0.20, 0.18),
        ruff: rgb(0.80, 0.80, 0.78),
        ..plain(rgb(0.95, 0.95, 0.93))
    },
    // A great grey owl: grey, streaked darker, a pale face ringed dark.
    Plumage {
        head: rgb(0.54, 0.53, 0.51),
        upper: rgb(0.50, 0.49, 0.47),
        under: rgb(0.66, 0.65, 0.62),
        flight: rgb(0.42, 0.41, 0.40),
        tail: rgb(0.44, 0.43, 0.42),
        mark: rgb(0.24, 0.23, 0.22),
        disc: rgb(0.78, 0.77, 0.74),
        ruff: rgb(0.20, 0.19, 0.18),
        marks: 0,
    },
];

const CROWS: [Plumage; 5] = [
    Plumage::CROW,
    // A raven: blacker and glossier.
    Plumage {
        ..plain(rgb(0.05, 0.05, 0.07))
    },
    // A jackdaw: a grey nape over a black back.
    Plumage {
        head: rgb(0.40, 0.41, 0.44),
        under: rgb(0.16, 0.16, 0.18),
        ..plain(rgb(0.09, 0.09, 0.11))
    },
    // A hooded crow: a grey body, the head, wings and tail black.
    Plumage {
        upper: rgb(0.56, 0.56, 0.57),
        under: rgb(0.60, 0.60, 0.61),
        ..plain(rgb(0.07, 0.07, 0.08))
    },
    // A magpie: black and white, its wings blue-black and its tail green.
    Plumage {
        under: rgb(0.94, 0.94, 0.92),
        flight: rgb(0.08, 0.10, 0.22),
        tail: rgb(0.06, 0.12, 0.10),
        ..plain(rgb(0.06, 0.06, 0.07))
    },
];

const PARROTS: [Plumage; 6] = [
    Plumage::PARROT,
    // A blue-and-yellow macaw.
    Plumage {
        head: rgb(0.18, 0.52, 0.34),
        upper: rgb(0.10, 0.40, 0.80),
        under: rgb(0.98, 0.76, 0.10),
        flight: rgb(0.08, 0.30, 0.72),
        tail: rgb(0.10, 0.38, 0.78),
        ..plain(rgb(0.10, 0.40, 0.80))
    },
    // A rainbow lorikeet: a blue head, a green back, an orange breast.
    Plumage {
        head: rgb(0.14, 0.24, 0.74),
        under: rgb(0.98, 0.46, 0.08),
        ..plain(rgb(0.14, 0.58, 0.20))
    },
    // A budgerigar: a yellow face, a green body, its back barred black.
    Plumage {
        head: rgb(0.95, 0.88, 0.22),
        upper: rgb(0.42, 0.74, 0.20),
        under: rgb(0.40, 0.80, 0.22),
        flight: rgb(0.30, 0.54, 0.18),
        tail: rgb(0.14, 0.30, 0.64),
        mark: rgb(0.08, 0.08, 0.06),
        ..plain(rgb(0.40, 0.76, 0.22))
    },
    // An African grey: grey, its tail red.
    Plumage {
        head: rgb(0.56, 0.57, 0.58),
        upper: rgb(0.50, 0.51, 0.53),
        under: rgb(0.62, 0.63, 0.64),
        flight: rgb(0.30, 0.31, 0.33),
        tail: rgb(0.82, 0.10, 0.10),
        ..plain(rgb(0.56, 0.57, 0.58))
    },
    // A cockatoo: white, its tail washed yellow.
    Plumage {
        tail: rgb(0.95, 0.90, 0.66),
        flight: rgb(0.93, 0.92, 0.82),
        ..plain(rgb(0.95, 0.95, 0.93))
    },
];

const SONGBIRDS: [Plumage; 6] = [
    Plumage::SONGBIRD,
    // A robin: olive brown above, an orange face and breast.
    Plumage {
        head: rgb(0.86, 0.46, 0.20),
        upper: rgb(0.44, 0.38, 0.27),
        under: rgb(0.88, 0.50, 0.24),
        flight: rgb(0.38, 0.32, 0.23),
        tail: rgb(0.40, 0.34, 0.24),
        ..plain(rgb(0.44, 0.38, 0.27))
    },
    // A house sparrow: a streaked brown back, a grey breast, a chestnut head.
    Plumage {
        head: rgb(0.52, 0.34, 0.20),
        upper: rgb(0.56, 0.40, 0.26),
        under: rgb(0.70, 0.69, 0.66),
        flight: rgb(0.42, 0.30, 0.20),
        tail: rgb(0.40, 0.30, 0.22),
        mark: rgb(0.16, 0.11, 0.08),
        ..plain(rgb(0.52, 0.34, 0.20))
    },
    // A cardinal: red all over, its wings a deeper red.
    Plumage {
        flight: rgb(0.60, 0.10, 0.08),
        tail: rgb(0.62, 0.10, 0.08),
        ..plain(rgb(0.82, 0.12, 0.10))
    },
    // A blue tit: a blue cap, a green back, a yellow breast, blue wings.
    Plumage {
        head: rgb(0.22, 0.44, 0.80),
        upper: rgb(0.52, 0.62, 0.28),
        under: rgb(0.96, 0.84, 0.22),
        flight: rgb(0.24, 0.40, 0.72),
        tail: rgb(0.24, 0.40, 0.72),
        ..plain(rgb(0.22, 0.44, 0.80))
    },
    // A song thrush: brown above, a cream breast spotted dark.
    Plumage {
        head: rgb(0.48, 0.38, 0.26),
        upper: rgb(0.48, 0.38, 0.26),
        under: rgb(0.92, 0.86, 0.72),
        flight: rgb(0.42, 0.33, 0.22),
        tail: rgb(0.44, 0.34, 0.23),
        mark: rgb(0.24, 0.17, 0.10),
        ..plain(rgb(0.48, 0.38, 0.26))
    },
];
