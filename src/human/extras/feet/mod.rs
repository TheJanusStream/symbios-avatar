//! Feet nobody is born with: hooves, paws, talons and machines, in place of
//! the wearer's own from the shin down.
//!
//! The leg stays a person's leg. Its own skin goes on under a coat - fur,
//! scales, feathers, steel - that starts out of nothing on the shin, and the
//! new foot takes over at the ankle. It stands where the old one stood, from
//! about the heel to the ball, so every step that was planned for a person's
//! foot is right for it: what lies before the ball hangs on the ball's joint
//! and bends as toes do.

use glam::Vec3;

use super::make::{chance, mirrored, ramp, scale};
use super::seat::{Body, Seat, Sleeve};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Extra, Kind, Slider, Style};
use crate::human::template::mirrored_joint;
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::Influence;

mod bird;
mod hoof;
mod machine;
mod paw;

const HOOF: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Fur height"),
    (Slider::Width, "Breadth"),
    (Slider::Curve, "Turned up"),
    (Slider::Spread, "Cleft"),
    (Slider::Detail, "Shaggy"),
];

const HORSE: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Fur height"),
    (Slider::Width, "Breadth"),
    (Slider::Curve, "Turned up"),
    (Slider::Detail, "Feathering"),
];

const PAW: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Coat height"),
    (Slider::Width, "Breadth"),
    (Slider::Curve, "Claw length"),
    (Slider::Spread, "Toes spread"),
    (Slider::Detail, "Shaggy"),
];

const TALON: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Coat height"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Claw length"),
    (Slider::Spread, "Toes spread"),
    (Slider::Detail, "Richness"),
];

const STEEL: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Cuff height"),
    (Slider::Width, "Breadth"),
    (Slider::Detail, "Lights"),
];

const BLADES: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Cuff height"),
    (Slider::Width, "Breadth"),
    (Slider::Curve, "Bow"),
    (Slider::Detail, "Lights"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    glow: f32,
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow,
        sliders,
    }
}

const KIND: &str = "feet";

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: KIND,
        label: "Feet",
        group: "Body",
        styles: &[
            style(
                "cloven",
                "Faun hooves",
                [[0.42, 0.28, 0.18], [0.20, 0.16, 0.14]],
                0.0,
                HOOF,
            ),
            style(
                "horse",
                "Horse hooves",
                [[0.86, 0.82, 0.76], [0.30, 0.25, 0.22]],
                0.0,
                HORSE,
            ),
            style(
                "fiend",
                "Fiend's hooves",
                [[0.13, 0.10, 0.11], [1.0, 0.36, 0.08]],
                1.0,
                HOOF,
            ),
            style(
                "wolf",
                "Wolf paws",
                [[0.42, 0.40, 0.40], [0.13, 0.12, 0.12]],
                0.0,
                PAW,
            ),
            style(
                "cat",
                "Cat paws",
                [[0.90, 0.60, 0.32], [0.92, 0.88, 0.82]],
                0.0,
                PAW,
            ),
            style(
                "dragon",
                "Dragon feet",
                [[0.16, 0.34, 0.20], [0.86, 0.80, 0.66]],
                0.0,
                TALON,
            ),
            style(
                "bird",
                "Bird talons",
                [[0.24, 0.20, 0.20], [0.92, 0.66, 0.20]],
                0.0,
                TALON,
            ),
            style(
                "robot",
                "Machine feet",
                [[0.60, 0.62, 0.66], [0.35, 0.85, 1.0]],
                0.9,
                STEEL,
            ),
            style(
                "blades",
                "Running blades",
                [[0.10, 0.10, 0.12], [1.0, 0.42, 0.12]],
                0.7,
                BLADES,
            ),
        ],
    },
    grow,
};

/// Whether a record's pieces put something in the place of its feet.
pub(super) fn replaced(extras: &[Extra]) -> bool {
    worn(extras).is_some()
}

/// The pair that is worn: nobody stands on two of them at once, so the first.
fn worn(extras: &[Extra]) -> Option<&Extra> {
    extras.iter().take(super::MOST).find(|extra| {
        extra.kind == KIND && (extra.style.is_empty() || MAKER.kind.style(&extra.style).is_some())
    })
}

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    // A second pair would stand in the first.
    if grown.shod {
        return;
    }
    grown.shod = true;
    // Horn, claws and lamps keep their own colour when only the coat is dyed.
    let own = Piece {
        tip: piece
            .extra
            .tip
            .map_or(Vec3::from(piece.style.tip), Vec3::from),
        ..*piece
    };
    let piece = &own;
    let leg = Leg::of(piece, body);
    match piece.style.name {
        "cloven" | "horse" | "fiend" => hoof::grow(piece, body, &leg, grown),
        "bird" => bird::grow(piece, body, &leg, grown),
        "robot" => machine::robot(piece, body, &leg, grown),
        "blades" => machine::blades(piece, body, &leg, grown),
        _ => paw::grow(piece, body, &leg, grown),
    }
}

/// The left knee, ankle and ball of the foot.
const KNEE: usize = 6;
const ANKLE: usize = 9;
const BALL: usize = 21;

/// The reference foot, in metres: the ankle's height, and how far before it
/// the ball lies.
const HIGH: f32 = 0.0764;
const REACH: f32 = 0.133;

/// How far back the ankle lies on the figure places are named on, whose legs
/// stand apart, and the middle of its shin at some heights.
const SOLE: f32 = -0.044;
const SHIN: [Vec3; 4] = [
    Vec3::new(0.168, 0.10, -0.046),
    Vec3::new(0.163, 0.20, -0.049),
    Vec3::new(0.155, 0.30, -0.045),
    Vec3::new(0.140, 0.40, -0.022),
];

/// The left leg from the knee down, as the makers of feet see it.
///
/// They place things by how far before the ankle, how high over the floor and
/// how far outward they lie on the reference foot, in metres: the heel ends
/// `0.05` behind, the ball is [`REACH`] before, the toes end at `0.195`.
struct Leg {
    floor: Vec3,
    ahead: Vec3,
    side: Vec3,
    /// This foot's length, and its ankle's height, over the reference foot's.
    unit: f32,
    high: f32,
    /// What the size and the breadth sliders make of the foot itself.
    size: f32,
    wide: f32,
    /// Where the coat starts on the shin, on the reference body.
    top: f32,
    /// Whether trousers hide the shin.
    clothed: bool,
    /// The skin round the lower shin, from [`Leg::LOW`] to [`Leg::UP`].
    shin: Sleeve,
}

impl Leg {
    /// The heights on the reference body between which the shin is measured.
    const LOW: f32 = 0.085;
    const UP: f32 = 0.30;

    fn of(piece: &Piece, body: &Body) -> Self {
        let (knee, ankle, ball) = (body.joint(KNEE), body.joint(ANKLE), body.joint(BALL));
        let ahead = (ball - ankle).with_y(0.0);
        let unit = ahead.length() / REACH;
        let ahead = ahead.normalize_or(Vec3::Z);
        let up = |high: f32| ankle.lerp(knee, (high - HIGH) / (0.4814 - HIGH));
        let shin = (0..body.template.places.len()).filter(|&at| {
            let place = &body.template.places[at];
            !place.head && place.at.x > 0.0 && (0.12..0.30).contains(&place.at.y)
        });
        let (all, clad) = shin.fold((0, 0), |(all, clad), at| {
            (all + 1, clad + usize::from(body.cloth(at) > 0.0))
        });
        // A blade is strapped on further up, and a faun is a goat to the knee.
        let top = match piece.style.name {
            "blades" => 0.300,
            "cloven" | "fiend" => 0.285,
            _ => 0.235,
        };
        // Under a short cuff the ankle's own works have to be hidden still.
        let least = match piece.style.name {
            "robot" | "bird" => 0.86,
            _ => 0.72,
        };
        let small = |slider: Slider| piece.extra.at(slider) < 0.0;
        Self {
            clothed: clad * 5 > all * 4,
            floor: ankle.with_y(0.0),
            ahead,
            side: Vec3::Y.cross(ahead),
            unit,
            high: ankle.y / HIGH,
            // Down only a little: the wearer's own heel has to go in.
            size: piece.grown(
                Slider::Size,
                1.0,
                if small(Slider::Size) { 0.05 } else { 0.16 },
            ),
            wide: piece.grown(
                Slider::Width,
                1.0,
                if small(Slider::Width) { 0.04 } else { 0.14 },
            ),
            top: (top * piece.grown(Slider::Length, 1.0, 0.24)).clamp(top * least, 0.430),
            shin: Sleeve::fit(
                &body.held(&[KNEE, ANKLE]),
                up(Self::LOW),
                up(Self::UP),
                ahead,
                0.012 * body.scale,
            ),
        }
    }

    /// A place of the foot as it is worn: grown from its front end, so a large
    /// one is planted where a small one is.
    fn foot(&self, along: f32, up: f32, out: f32) -> Vec3 {
        const FRONT: f32 = 0.110;
        let along = FRONT + (along - FRONT) * self.size;
        self.floor
            + self.ahead * along * self.unit
            + self.side * out * self.unit * self.size * self.wide
            + Vec3::Y * up * self.high * self.size.det_powf(0.55)
    }

    /// How far before the ankle a place lies, on the reference foot.
    fn along(&self, at: Vec3) -> f32 {
        (at - self.floor).dot(self.ahead) / self.unit
    }

    /// How far round the shin its outside lies, and which way that is.
    fn round(&self, turn: f32) -> f32 {
        if self.shin.out(0.25).x > 0.0 {
            turn
        } else {
            -turn
        }
    }

    /// A place on the skin of the lower shin: at a height of the reference
    /// body, `turn` round it from the front by way of the outside.
    fn skin(&self, high: f32, turn: f32, lift: f32) -> Vec3 {
        let along = (high - Self::LOW) / (Self::UP - Self::LOW);
        self.shin.at(along, self.round(turn), lift)
    }

    /// How a place of the foot is carried: by the ankle, past the ball by the
    /// ball, and above the ankle ever more by the knee.
    fn hold(&self, at: Vec3) -> VertexSkin {
        let toe = ramp(REACH - 0.016, REACH + 0.012, self.along(at));
        if toe > 0.0 {
            return two(ANKLE, BALL, toe);
        }
        two(ANKLE, KNEE, ramp(0.085, 0.125, at.y / self.high))
    }

    /// A ring of the coat between the shin and the foot: the skin's own
    /// outline at a height, `lift` off it.
    fn cuff(&self, high: f32, sides: usize, lift: f32) -> Vec<Vec3> {
        (0..sides)
            .map(|step| self.skin(high, step as f32 / sides as f32, lift))
            .collect()
    }

    /// A ring of the foot: `along`, `up` and `out` are its middle, `long`,
    /// `wide` its half axes, `lean` how much higher its front is than its
    /// back. It starts at the front and runs by way of the outside.
    fn oval(
        &self,
        [along, up, out]: [f32; 3],
        [long, wide, lean]: [f32; 3],
        sides: usize,
    ) -> Vec<Vec3> {
        (0..sides)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as f32 / sides as f32;
                let (ahead, aside) = (turn.det_cos(), turn.det_sin());
                self.foot(along + ahead * long, up + ahead * lean, out + aside * wide)
            })
            .collect()
    }
}

/// One joint's share taken over by another.
fn two(from: usize, to: usize, share: f32) -> VertexSkin {
    let mut skin = VertexSkin::default();
    skin[0] = Influence {
        joint: from as u16,
        weight: 1.0 - share,
    };
    if share > 0.0 {
        skin[1] = Influence {
            joint: to as u16,
            weight: share,
        };
    }
    skin
}

/// Adds a piece of the left foot, each point carried by its own, and its
/// image on the right.
fn both(grown: &mut Grown, mut mesh: PolyMesh, finish: Finish, skins: Vec<VertexSkin>) {
    // A lock or a plate low on the heel ends on the floor, not under it.
    for at in &mut mesh.positions {
        at.y = at.y.max(0.0005);
    }
    let others = skins
        .iter()
        .map(|skin| {
            skin.map(|held| Influence {
                joint: mirrored_joint(usize::from(held.joint)) as u16,
                weight: held.weight,
            })
        })
        .collect();
    grown.add(mirrored(&mesh), finish, &Hold::Each(others));
    grown.add(mesh, finish, &Hold::Each(skins));
}

/// Adds a piece of the foot, carried as the foot is where each point lies.
fn footed(grown: &mut Grown, leg: &Leg, mesh: PolyMesh, finish: Finish) {
    let skins = mesh.positions.iter().map(|&at| leg.hold(at)).collect();
    both(grown, mesh, finish, skins);
}

/// A closed body through rings of as many points each, its ends shut, facing
/// outward whichever way it was laid.
fn loft(rings: &[Vec<Vec3>], shade: impl Fn(usize, usize) -> Vec3) -> PolyMesh {
    let sides = rings[0].len();
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for (row, ring) in rings.iter().enumerate() {
        for (step, &at) in ring.iter().enumerate() {
            mesh.push_vertex(at);
            colours.push(shade(row, step));
        }
    }
    let of = |row: usize, step: usize| (row * sides + step % sides) as u32;
    for row in 1..rings.len() {
        for step in 0..sides {
            mesh.push_face([
                of(row - 1, step),
                of(row - 1, step + 1),
                of(row, step + 1),
                of(row, step),
            ]);
        }
    }
    for (row, turned) in [(0, true), (rings.len() - 1, false)] {
        let middle: Vec3 = rings[row].iter().sum::<Vec3>() / sides as f32;
        let hub = mesh.push_vertex(middle);
        colours.push((0..sides).map(|step| shade(row, step)).sum::<Vec3>() / sides as f32);
        for step in 0..sides {
            let (a, b) = (of(row, step), of(row, step + 1));
            mesh.push_face(if turned { [hub, b, a] } else { [hub, a, b] });
        }
    }
    let volume: f32 = mesh
        .faces
        .iter()
        .flat_map(|face| (2..face.len()).map(move |k| [face[0], face[k - 1], face[k]]))
        .map(|t| {
            let [a, b, c] = t.map(|at| mesh.positions[at as usize]);
            a.dot(b.cross(c))
        })
        .sum();
    if volume < 0.0 {
        mesh.faces.iter_mut().for_each(|face| face.reverse());
    }
    mesh.set_colours(colours);
    mesh
}

/// What of the wearer's own leg goes on under the coat.
struct Stocking {
    /// How far off the skin it lies, in metres of the reference body.
    lift: f32,
    /// How low it goes on the reference body, and how far before the ankle.
    low: f32,
    front: f32,
}

/// The leg's own skin once more, in the coat's colour and a little further
/// out, with the skin under it gone. At its upper edge it dives back into the
/// skin and takes its colour, so that it seems to grow there.
fn stocking(
    body: &Body,
    leg: &Leg,
    grown: &mut Grown,
    of: &Stocking,
    finish: Finish,
    shade: impl Fn(Vec3) -> Vec3,
) {
    let template = body.template;
    // A leg reaches up to here on the reference body, and is nothing's
    // neighbour but the other leg's.
    let legs = |at: usize| {
        let place = &template.places[at];
        !place.head && !place.inside && place.at.y < 0.60 && place.at.x.abs() < 0.30
    };
    for (at, place) in template.places.iter().enumerate() {
        if legs(at) && place.at.y < leg.top - 0.030 {
            grown.hidden.push(at);
        }
    }
    let kept = |at: usize| {
        let place = template.places[at].at;
        place.x > 0.0
            && place.y < leg.top + 0.02
            && place.y > of.low
            && (place.z - SOLE < of.front || place.y > 0.115)
    };
    let mut mesh = PolyMesh::new();
    let (mut colours, mut normals, mut skins) = (Vec::new(), Vec::new(), Vec::new());
    let mut named = std::collections::BTreeMap::new();
    for triangle in &template.triangles {
        let points = triangle.map(|corner| usize::from(template.corners[corner as usize].point));
        if !points.iter().all(|&at| legs(at) && kept(at)) {
            continue;
        }
        let face = points.map(|at| {
            *named.entry(at).or_insert_with(|| {
                let place = template.places[at].at;
                let rise = ramp(leg.top - 0.010, leg.top - 0.045, place.y);
                let cloth = body.cloth(at);
                let most = if cloth > 0.0 { cloth * 0.45 } else { f32::MAX };
                let lift = (of.lift * body.scale).min(most) * rise - 0.0012 * (1.0 - rise);
                // Where the new foot takes over it goes under.
                let tuck =
                    ramp(of.front - 0.030, of.front, place.z - SOLE) * ramp(0.125, 0.100, place.y);
                let lift = lift * (1.0 - tuck) - 0.008 * body.scale * tuck;
                let out = body.shaped.normals[at];
                let on = body.shaped.points[at] + out * lift;
                colours.push(body.tone.lerp(shade(place), rise));
                normals.push(out);
                skins.push(template.skin[at]);
                mesh.push_vertex(on.with_y(on.y.max(0.002)))
            })
        });
        mesh.push_face(face);
    }
    mesh.set_colours(colours);
    mesh.set_normals(normals);
    both(grown, mesh, finish, skins);
}

/// Locks of fur, or feathers: flat pointed leaves laid down the leg.
#[derive(Default)]
struct Coat {
    mesh: PolyMesh,
    colours: Vec<Vec3>,
    normals: Vec<Vec3>,
    skins: Vec<VertexSkin>,
}

impl Coat {
    /// One lock from `root` along `ahead`, `long` and `wide`, its tip `stand`
    /// of its length off the surface that faces `out`. It is lit as that
    /// surface is, so many of them read as one soft coat.
    fn lock(
        &mut self,
        root: Vec3,
        [ahead, out]: [Vec3; 2],
        [long, wide, stand]: [f32; 3],
        [low, high]: [Vec3; 2],
        skin: VertexSkin,
    ) {
        let ahead = (ahead - out * ahead.dot(out)).normalize_or(Vec3::NEG_Y);
        let flat = ahead.cross(out);
        let end = root + (ahead + out * stand) * long;
        let middle = root.lerp(end, 0.45) + out * long * (0.06 + 0.25 * stand);
        let first = self.mesh.vertex_count() as u32;
        for (at, tone) in [
            (root, low),
            (middle + flat * wide * 0.5, low.lerp(high, 0.35)),
            (end, high),
            (middle - flat * wide * 0.5, low.lerp(high, 0.35)),
        ] {
            self.mesh.push_vertex(at.with_y(at.y.max(0.003)));
            self.colours.push(tone);
            self.normals.push((out + ahead * 0.25).normalize_or(out));
            self.skins.push(skin);
        }
        self.mesh
            .push_face([first, first + 1, first + 2, first + 3]);
    }

    fn done(mut self, grown: &mut Grown) {
        if self.mesh.is_empty() {
            return;
        }
        self.mesh.set_colours(self.colours);
        self.mesh.set_normals(self.normals);
        both(grown, self.mesh, Finish::FEATHER, self.skins);
    }
}

/// The spots of a coat's rows down the shin, from its upper edge to `low`,
/// `around` to a row and set between one another: where, how far down of it,
/// and which one. Nothing grows under trousers.
fn rows(
    body: &Body,
    leg: &Leg,
    low: f32,
    [many, around]: [usize; 2],
    mut each: impl FnMut(&Seat, f32, usize),
) {
    for row in 0..many {
        let on = row as f32 / (many - 1).max(1) as f32;
        for step in 0..around {
            let which = row * around + step;
            let own = 0.35 * (chance(which + 40) - 0.5) * (leg.top - low) / many as f32;
            let high = leg.top - 0.012 + (low - leg.top + 0.012) * on + own;
            let turn = std::f32::consts::TAU
                * (step as f32 + 0.5 * (row % 2) as f32 + 0.4 * (chance(which) - 0.5))
                / around as f32;
            let on_shin = ((high - 0.10) * 10.0).max(0.0);
            let below = (on_shin as usize).min(SHIN.len() - 2);
            let middle = SHIN[below].lerp(SHIN[below + 1], on_shin - below as f32);
            let middle = middle.with_y(high);
            let way = Vec3::new(turn.det_sin(), 0.0, turn.det_cos());
            let seat = body.on_body(middle + way * 0.055);
            if seat.cloth <= 0.0 {
                each(&seat, on, which);
            }
        }
    }
}

/// Overlapping scales down the shin, from its upper edge to `low`.
fn scales(
    body: &Body,
    leg: &Leg,
    grown: &mut Grown,
    low: f32,
    count: [usize; 2],
    shade: impl Fn(f32) -> [Vec3; 2],
) {
    let mut mesh = PolyMesh::new();
    let mut skins = Vec::new();
    let long = 1.75 * (leg.top - low) / count[0] as f32 * body.scale;
    let wide = 0.27 / count[1] as f32 * body.scale;
    rows(body, leg, low, count, |seat, on, which| {
        let own = 0.88 + 0.24 * chance(which + 9);
        // The first ones are small and lie close.
        let share = 0.55 + 0.45 * ramp(0.0, 0.35, on);
        let one = scale(
            seat.at + seat.out * 0.001 * body.scale,
            [Vec3::NEG_Y, seat.out],
            [long * share, wide * share, 0.0035 * share, 0.0035 * share],
            shade(on).map(|tone| tone * own),
        );
        skins.extend(std::iter::repeat_n(seat.skin, one.vertex_count()));
        mesh.append(&one);
    });
    if !mesh.is_empty() {
        both(grown, mesh, Finish::dull(0.42), skins);
    }
}
