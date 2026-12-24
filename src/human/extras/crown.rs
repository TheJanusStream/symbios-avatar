//! What is set on a head: crowns, wreaths and circlets.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3};

use super::antlers::{blossom, leaf};
use super::craft::{
    blade, chance, creased, crystal, curve, ease, egg, faceted, facing, glint, hoop, joined, loft,
    round, stone,
};
use super::seat::Body;
use super::skull::{Band, EYES};
use super::{Finish, Grown, Hold, Maker, Piece, brow};
use crate::det::{DetMath, sin_cos};
use crate::extras::{Kind, Slider, Style};
use crate::human::HEAD;
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Role};

const fn sliders(tall: &'static str, rich: &'static str) -> [(Slider, &'static str); 7] {
    [
        (Slider::Size, "Size"),
        (Slider::Length, tall),
        (Slider::Width, "Thickness"),
        (Slider::Spread, "Flare"),
        (Slider::Lean, "Tip forward"),
        (Slider::Place, "Height on the head"),
        (Slider::Detail, rich),
    ]
}

const POINTS: &[(Slider, &str)] = &sliders("Height of the points", "More points");
const LEAVES: &[(Slider, &str)] = &sliders("Length of the leaves", "More leaves");
const THORNS: &[(Slider, &str)] = &sliders("Length of the thorns", "More thorns");
const CRYSTALS: &[(Slider, &str)] = &sliders("Height of the crystals", "More crystals");
const SHARDS: &[(Slider, &str)] = &sliders("Height of the shards", "More shards");
const FLOWERS: &[(Slider, &str)] = &sliders("Size of the leaves", "More flowers");
const STONES: &[(Slider, &str)] = &sliders("Size of the drop", "More stones");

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

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "crown",
        label: "Crown",
        group: "Head",
        styles: &[
            style(
                "royal",
                "Royal",
                [[0.98, 0.79, 0.44], [0.68, 0.06, 0.13]],
                0.0,
                POINTS,
            ),
            style(
                "circlet",
                "Circlet",
                [[0.80, 0.82, 0.86], [0.20, 0.46, 0.86]],
                0.0,
                STONES,
            ),
            style(
                "laurel",
                "Laurel",
                [[0.92, 0.72, 0.38], [1.0, 0.90, 0.62]],
                0.0,
                LEAVES,
            ),
            style(
                "flowers",
                "Flowers",
                [[0.33, 0.50, 0.20], [0.98, 0.70, 0.76]],
                0.0,
                FLOWERS,
            ),
            style(
                "thorn",
                "Thorns",
                [[0.23, 0.16, 0.13], [0.62, 0.20, 0.17]],
                0.0,
                THORNS,
            ),
            style(
                "ice",
                "Ice",
                [[0.52, 0.76, 0.93], [0.93, 0.98, 1.0]],
                0.12,
                CRYSTALS,
            ),
            style(
                "shards",
                "Floating shards",
                [[1.0, 0.78, 0.36], [1.0, 0.90, 0.60]],
                0.25,
                SHARDS,
            ),
        ],
    },
    grow,
};

const GOLD: Finish = Finish {
    roughness: 0.24,
    metal: 1.0,
    glow: Vec3::ZERO,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let extra = piece.extra;
    // Where it lies: over the brow and lower behind, clear of the hair's roots.
    // A small one cannot pass the head's breadth: it sits nearer to the top.
    let over = 0.0062 * extra.place - 0.0110 * extra.size.min(0.0);
    let head = body.head;
    let (front, back) = match piece.style.name {
        "circlet" => (EYES + 0.050, EYES + 0.034),
        "royal" | "ice" => (EYES + 0.066, EYES + 0.062),
        "shards" => (EYES + 0.070, EYES + 0.066),
        _ => (EYES + 0.056, EYES + 0.042),
    };
    let clear = if piece.style.name == "circlet" {
        0.0028
    } else {
        0.0055
    };
    let band = body
        .band(
            (front + over).min(0.398),
            (back + over).min(0.394),
            clear * head,
        )
        .raised(0.0, piece.grown(Slider::Size, 1.0, 0.14).max(1.0))
        .tipped(0.16 * extra.lean);
    match piece.style.name {
        "circlet" => circlet(piece, body, grown, &band),
        "laurel" => laurel(piece, body, grown, &band),
        "flowers" => flowers(piece, body, grown, &band),
        "thorn" => thorn(piece, body, grown, &band),
        "ice" => ice(piece, body, grown, &band),
        "shards" => shards(piece, body, grown, &band),
        _ => royal(piece, body, grown, &band),
    }
}

/// `hoop` round a head's own band.
fn worn(
    band: &Band,
    around: usize,
    off: impl Fn(f32) -> Vec2,
    section: impl Fn(f32) -> Vec<Vec2>,
    shade: impl Fn(f32, usize) -> Vec3,
) -> PolyMesh {
    hoop(
        band.middle,
        band.turn(),
        around,
        |turn| {
            let (sin, cos) = sin_cos(turn);
            let off = off(turn);
            Vec3::new(sin, 0.0, cos) * (band.reach(turn) + off.x) + Vec3::Y * off.y
        },
        section,
        shade,
    )
}

/// A king's: a heavy band that rises into points, a pearl on each, stones
/// between.
fn royal(piece: &Piece, body: &Body, grown: &mut Grown, band: &Band) {
    let head = body.head;
    let points = (8.0 + piece.extra.detail).round().clamp(5.0, 11.0);
    let around = points as usize * 8;
    let tall = head * piece.grown(Slider::Length, 0.036, 0.40);
    let wall = head * piece.grown(Slider::Width, 0.0024, 0.30);
    let base = head * 0.0200;
    let flare = 0.20 + 0.13 * piece.extra.spread;
    // How high the wall stands: hollow arcs between sharp points.
    let rise = |turn: f32| {
        let off = (turn * points / TAU).rem_euclid(1.0);
        let off = (off * 2.0 - 1.0).abs();
        off.det_powf(2.6)
    };
    let mesh = worn(
        band,
        around,
        |_| Vec2::ZERO,
        |turn| {
            let up = rise(turn);
            let top = base + tall * up;
            let out = (top - base) * flare;
            let thin = wall * (1.0 - 0.45 * up);
            vec![
                Vec2::new(wall * 1.9, 0.0),
                Vec2::new(wall * 2.3, base * 0.20),
                Vec2::new(wall * 1.0, base * 0.32),
                Vec2::new(wall * 1.0, base * 0.88),
                Vec2::new(wall * 1.9, base * 1.0),
                Vec2::new(wall + out, (base * 1.12).max(top)),
                Vec2::new(wall - thin + out, (base * 1.12).max(top)),
                Vec2::new(0.0, base * 0.5),
                Vec2::new(0.0, 0.0),
            ]
        },
        |turn, side| {
            let worn = [1.0, 1.08, 0.70, 0.86, 1.08, 1.05, 0.8, 0.55, 0.5][side];
            piece.colour * worn * (1.0 + 0.10 * rise(turn))
        },
    );
    let hold = Hold::Joint(HEAD);
    grown.add(creased(&mesh, 0.62), GOLD, &hold);
    let (mut pearls, mut stones) = (Vec::new(), Vec::new());
    for which in 0..points as usize {
        let turn = TAU * which as f32 / points;
        let size = head * 0.0050 * piece.grown(Slider::Width, 1.0, 0.16);
        let at = band.at(turn, wall * 0.5 + tall * flare, base + tall + size * 0.55);
        pearls.push(egg(at, Quat::IDENTITY, Vec3::splat(size), [4, 7], |_| {
            Vec3::new(0.94, 0.91, 0.86)
        }));
        let off = turn + PI / points;
        let stand = facing(band.out(off), band.up);
        let great = which % 2 == 0;
        let wide = base * if great { 0.27 } else { 0.20 };
        let colour = if great {
            piece.tip
        } else {
            Vec3::new(0.10, 0.24, 0.62)
        };
        stones.push(stone(
            band.at(off, wall * 1.15, base * 0.60),
            stand,
            Vec2::new(wide * if great { 1.25 } else { 1.0 }, wide),
            wide * 0.7,
            colour,
            which,
        ));
    }
    grown.add(
        joined(pearls),
        Finish::dull(0.16).lit(piece.tip, piece.glow),
        &hold,
    );
    grown.add(
        joined(stones),
        Finish::GEM.lit(piece.tip, piece.glow.max(0.05)),
        &hold,
    );
}

/// A slender band that dips to a stone over the brow, a drop under it.
fn circlet(piece: &Piece, body: &Body, grown: &mut Grown, band: &Band) {
    let head = body.head;
    let thick = piece.grown(Slider::Width, 1.0, 0.36);
    let bar = head * 0.0016 * thick;
    let dip = |turn: f32| {
        let near = turn.min(TAU - turn);
        // Two waves of wire that meet at the stone.
        head * 0.0125 * (1.0 - ease(0.0, 0.42, near)) + head * 0.004 * (1.0 - ease(0.35, 1.1, near))
    };
    let flare = head * 0.002 * piece.extra.spread;
    let mut parts = Vec::new();
    for side in [1.0f32, -1.0] {
        parts.push(worn(
            band,
            44,
            |turn| {
                let near = turn.min(TAU - turn);
                let part = ease(0.10, 0.50, near) * (1.0 - ease(1.2, 2.0, near));
                Vec2::new(
                    flare,
                    side * part * head * 0.0058 - dip(turn) * if side > 0.0 { 0.55 } else { 1.0 },
                )
            },
            |_| round(Vec2::new(bar, bar * 1.25), 5),
            |_, at| piece.colour * [1.1, 1.0, 0.8, 0.7, 0.9][at],
        ));
    }
    let hold = Hold::Joint(HEAD);
    // Beads where the two wires part and meet.
    let pairs = (2.0 + piece.extra.detail).round().clamp(0.0, 5.0) as usize;
    let mut stones = Vec::new();
    for which in 1..=pairs {
        for side in [1.0f32, -1.0] {
            let turn = 0.13 + 0.20 * which as f32;
            let at = band.at(turn * side, bar + flare, -dip(turn) * 0.78);
            let wide = head * (0.0040 - 0.0004 * which as f32) * thick.min(1.6);
            stones.push(stone(
                at,
                facing(band.out(turn * side), band.up),
                Vec2::splat(wide),
                wide * 0.8,
                piece.tip,
                which,
            ));
        }
    }
    let own = head * 0.0082 * thick.min(1.8);
    let middle = band.at(0.0, bar + flare, -dip(0.0) * 0.78);
    let stand = facing(band.out(0.0), band.up);
    stones.push(stone(
        middle,
        stand,
        Vec2::new(own, own * 1.15),
        own * 0.7,
        piece.tip,
        0,
    ));
    let long = head * piece.grown(Slider::Length, 0.0070, 0.42);
    let link = own * 1.35;
    stones.push(brow::drop(
        middle - band.up * (link + long) + band.out(0.0) * own * 0.15,
        long,
        piece.tip,
    ));
    parts.push(hoop(
        middle,
        stand,
        16,
        |turn| {
            let (sin, cos) = sin_cos(turn);
            Vec3::new(sin * own, 0.0, cos * own * 1.15)
        },
        |_| round(Vec2::splat(bar * 1.35), 4),
        |_, _| piece.colour,
    ));
    grown.add(joined(parts), GOLD, &hold);
    grown.add(
        joined(stones),
        Finish::GEM.lit(piece.tip, piece.glow.max(0.08)),
        &hold,
    );
}

/// Two boughs of leaves that meet behind and stay open over the brow.
fn laurel(piece: &Piece, body: &Body, grown: &mut Grown, band: &Band) {
    let head = body.head;
    let pairs = (9.0 + 1.4 * piece.extra.detail).round().clamp(4.0, 13.0) as usize;
    let long = head * piece.grown(Slider::Length, 0.046, 0.32);
    let wide = piece.grown(Slider::Width, 0.29, 0.24);
    let flare = 0.34 + 0.16 * piece.extra.spread;
    let mut parts = Vec::new();
    for side in [1.0f32, -1.0] {
        let turn = |at: f32| side * (PI * 0.985 - at * (PI - 0.42));
        let lift = |at: f32| head * 0.004 * (at * 9.0).det_sin();
        let stem: Vec<Vec3> = (0..=14)
            .map(|step| {
                let at = step as f32 / 14.0;
                band.at(turn(at), head * 0.0015, lift(at))
            })
            .collect();
        parts.push(loft(
            &stem,
            band.up,
            4,
            |at, round| {
                let (sin, cos) = sin_cos(round);
                Vec2::new(cos, sin) * head * 0.0019 * (1.0 - 0.6 * at)
            },
            |_, _| piece.colour * 0.62,
        ));
        for which in 0..pairs * 2 + 1 {
            let at = (which / 2) as f32 / pairs as f32;
            let last = which == pairs * 2;
            let (from, out) = (
                band.at(turn(at), head * 0.0015, lift(at)),
                band.out(turn(at)),
            );
            let ahead = (band.at(turn(at + 0.03), 0.0, 0.0) - band.at(turn(at - 0.03), 0.0, 0.0))
                .normalize_or(Vec3::X);
            let over = if last {
                0.1
            } else if which % 2 == 0 {
                0.62
            } else {
                -0.55
            };
            let way =
                (ahead + band.up * over + out * flare * if which % 2 == 0 { 1.0 } else { 0.8 })
                    .normalize_or(ahead);
            let own = long * (0.80 + 0.30 * chance(which + 3)) * (1.0 - 0.22 * at);
            let path = curve(
                &[
                    from,
                    from + way * own * 0.52 + out * own * 0.10,
                    from + way * own,
                ],
                3,
            );
            let across = way.cross(out).normalize_or(band.up);
            let light = 0.80 + 0.35 * chance(which * 3 + 1);
            parts.push(blade(
                &path,
                across,
                |at| {
                    own * wide
                        * (at.max(0.0).det_powf(0.68) * PI * 0.97 + 0.08)
                            .det_sin()
                            .max(0.03)
                },
                |_| own * 0.030,
                |at, off| piece.shade(0.9 * (1.0 - off.abs())) * light * (0.72 + 0.34 * at),
            ));
        }
    }
    let finish = Finish {
        roughness: 0.36,
        ..GOLD
    };
    grown.add(
        joined(parts),
        finish.lit(piece.tip, piece.glow),
        &Hold::Joint(HEAD),
    );
}

/// A wreath of blossoms among leaves.
fn flowers(piece: &Piece, body: &Body, grown: &mut Grown, band: &Band) {
    let head = body.head;
    let count = (11.0 + 2.0 * piece.extra.detail).round().clamp(3.0, 15.0) as usize;
    let green = Piece {
        extra: piece.extra,
        style: piece.style,
        colour: piece.colour,
        tip: piece.colour,
        glow: 0.0,
    };
    let big = piece.grown(Slider::Width, 1.0, 0.26);
    let long = head * piece.grown(Slider::Length, 0.030, 0.34);
    let mut greens = vec![worn(
        band,
        30,
        |turn| Vec2::new(0.0, head * 0.003 * (turn * 5.0).det_sin()),
        |_| round(Vec2::splat(head * 0.0030), 4),
        |_, side| piece.colour * [0.8, 0.95, 0.6, 0.5][side],
    )];
    let mut heads = Vec::new();
    // White and deeper ones among those of the piece's own colour.
    let kinds = [
        piece.tip,
        piece.tip.lerp(Vec3::ONE, 0.75),
        piece.tip * Vec3::new(0.95, 0.62, 0.78),
    ];
    for which in 0..count {
        let spread = TAU / count as f32;
        let turn = spread * (which as f32 + 0.30 * (chance(which + 2) - 0.5));
        let over = (chance(which + 8) - 0.45) * head * 0.012;
        let at = band.at(turn, head * 0.0040, over);
        let way =
            (band.out(turn) + band.up * (0.35 + 0.22 * piece.extra.spread)).normalize_or(Vec3::Y);
        let own = Piece {
            tip: kinds[which % 3],
            ..Piece {
                extra: piece.extra,
                style: piece.style,
                colour: piece.colour,
                tip: piece.tip,
                glow: piece.glow,
            }
        };
        let wide = head
            * big
            * if which % 3 == 0 { 0.0220 } else { 0.0165 }
            * (0.9 + 0.25 * chance(which + 40));
        heads.push(blossom(&own, at, way, wide, which));
        for side in [1.0f32, -1.0] {
            let from = band.at(turn + spread * 0.30 * side, 0.0, over * 0.5);
            let along = band.out(turn).cross(band.up) * -side;
            let up = band.up * (chance(which * 2 + usize::from(side > 0.0)) * 1.5 - 0.55);
            let way = (along * 0.8 + up + band.out(turn) * 0.55).normalize_or(Vec3::Y);
            greens.push(leaf(
                &green,
                from,
                way,
                long,
                which * 2 + usize::from(side > 0.0),
            ));
        }
    }
    let hold = Hold::Joint(HEAD);
    grown.add(joined(greens), Finish::dull(0.50), &hold);
    grown.add(
        joined(heads),
        Finish::dull(0.62).lit(piece.tip, piece.glow),
        &hold,
    );
}

/// Two briars wound round each other, thorns every way.
fn thorn(piece: &Piece, body: &Body, grown: &mut Grown, band: &Band) {
    const WAVES: f32 = 5.0;
    let head = body.head;
    let thick = head * piece.grown(Slider::Width, 0.0040, 0.34);
    let long = head * piece.grown(Slider::Length, 0.019, 0.42);
    let coil = |vine: usize, turn: f32| {
        let (sin, cos) = sin_cos(turn * WAVES + PI * vine as f32);
        let rough = 0.35 * (turn * 11.0 + vine as f32 * 2.0).det_sin();
        Vec2::new((1.1 + cos) * thick, (sin * 1.5 + rough) * thick)
    };
    let mut parts = Vec::new();
    for vine in 0..2 {
        parts.push(worn(
            band,
            40,
            |turn| coil(vine, turn),
            |turn| {
                let knot = 1.0 + 0.22 * (chance((turn * 9.0) as usize + vine * 70) - 0.5);
                round(Vec2::splat(thick * knot), 5)
            },
            |turn, side| {
                let grain = chance((turn * 7.0) as usize * 5 + side + vine * 31);
                piece.colour * (0.70 + 0.55 * grain)
            },
        ));
    }
    let count = (22.0 + 6.0 * piece.extra.detail).round().clamp(6.0, 40.0) as usize;
    for which in 0..count {
        let turn = TAU * (which as f32 + 0.6 * chance(which)) / count as f32;
        let vine = which % 2;
        let off = coil(vine, turn);
        let from = band.at(turn, off.x, off.y);
        let along = band.out(turn).cross(band.up);
        let lean = chance(which + 90) - 0.5;
        let rise = 0.15 + 1.4 * chance(which + 60) + 0.25 * piece.extra.spread;
        let way =
            (band.out(turn) * 0.9 + band.up * rise + along * lean * 1.6).normalize_or(band.up);
        let own = long * (0.62 + 0.62 * chance(which + 33));
        let path = [
            from,
            from + way * own * 0.4 - along * lean * own * 0.05,
            from + way * own + band.up * own * 0.10,
        ];
        parts.push(loft(
            &path,
            along,
            4,
            |at, round| {
                let (sin, cos) = sin_cos(round);
                Vec2::new(cos, sin) * thick * [0.78, 0.36, 0.0][(at * 2.0).round() as usize]
            },
            |at, _| piece.shade(ease(0.2, 1.0, at)),
        ));
    }
    grown.add(
        joined(parts),
        Finish::dull(0.55).lit(piece.tip, piece.glow),
        &Hold::Joint(HEAD),
    );
}

/// Crystals of ice that stand out of a frosted band, tallest over the brow.
fn ice(piece: &Piece, body: &Body, grown: &mut Grown, band: &Band) {
    let head = body.head;
    let tall = head * piece.grown(Slider::Length, 0.074, 0.38);
    let thick = head * piece.grown(Slider::Width, 0.0076, 0.30);
    let count = (17.0 + 4.0 * piece.extra.detail).round().clamp(7.0, 29.0) as usize;
    let flare = 0.30 + 0.20 * piece.extra.spread;
    let shine = Finish::GEM.lit(piece.colour, piece.glow);
    let hold = Hold::Joint(HEAD);
    let foot = worn(
        band,
        26,
        |turn| Vec2::new(0.0, head * 0.0022 * (turn * 7.0).det_sin()),
        |turn| {
            let rough = 1.0 + 0.5 * (chance((turn * 12.0) as usize + 7) - 0.5);
            let (wide, high) = (head * 0.0056 * rough, head * 0.0085 * rough);
            vec![
                Vec2::new(wide, 0.0),
                Vec2::new(wide * 0.5, high),
                Vec2::new(-wide * 0.6, high * 0.8),
                Vec2::new(-wide * 0.6, -high * 0.5),
                Vec2::new(wide * 0.4, -high * 0.8),
            ]
        },
        |_, _| piece.shade(0.55),
    );
    let mut parts = vec![faceted(&foot, |face, _, own| glint(own, face, 0.30))];
    for which in 0..count {
        let turn = TAU * (which as f32 + 0.4 * (chance(which + 1) - 0.5)) / count as f32;
        let front = 0.5 + 0.5 * turn.det_cos();
        let great = if which % 2 == 0 { 1.0 } else { 0.55 };
        let own = tall * great * (0.42 + 0.62 * front * front) * (0.80 + 0.40 * chance(which + 14));
        let along = band.out(turn).cross(band.up);
        let way = (band.up
            + band.out(turn) * (flare + 0.25 * chance(which + 25))
            + along * (chance(which + 36) - 0.5) * 0.45)
            .normalize_or(band.up);
        let wide = thick * (0.72 + 0.35 * great) * (0.8 + 0.4 * chance(which + 47));
        parts.push(crystal(
            band.at(turn, 0.0, 0.0),
            way,
            [own, wide],
            [piece.colour, piece.tip],
            which,
        ));
    }
    grown.add(joined(parts), shine, &hold);
}

/// Shards that hang in the air in a crown's place and turn slowly round.
fn shards(piece: &Piece, body: &mut Body, grown: &mut Grown, band: &Band) {
    let head = body.head;
    let tall = head * piece.grown(Slider::Length, 0.060, 0.38);
    let thick = head * piece.grown(Slider::Width, 0.0100, 0.32);
    let count = (9.0 + 2.0 * piece.extra.detail).round().clamp(4.0, 15.0) as usize;
    let gap = head * (0.020 + 0.007 * piece.extra.spread).max(0.004);
    let Some(joint) = body.attach(HEAD, band.middle, Role::Helper) else {
        return;
    };
    grown.moving.push(Moving::turning(joint, band.up, 0.022));
    let around = (0..8)
        .map(|step| band.reach(TAU * step as f32 / 8.0))
        .sum::<f32>()
        / 8.0;
    let widest = (0..8)
        .map(|step| band.reach(TAU * step as f32 / 8.0))
        .fold(around, f32::max);
    let mut parts = Vec::new();
    for which in 0..count {
        let turn = TAU * which as f32 / count as f32;
        // They turn round the head, so they keep to one circle.
        let out = band.out(turn);
        let great = if which % 2 == 0 { 1.0 } else { 0.58 };
        let own = tall * great;
        let middle = band.middle + out * (widest + gap) + band.up * (head * 0.022 + own * 0.30);
        let up = (band.up + out * 0.22).normalize_or(band.up);
        let side = up.cross(out).normalize_or(Vec3::X);
        let face = side.cross(up);
        let mut shard = PolyMesh::new();
        let waist = middle + up * own * 0.12;
        let wide = thick * (0.7 + 0.3 * great);
        for at in [
            middle - up * own * 0.5,
            waist + side * wide,
            waist + face * wide * 0.45,
            waist - side * wide,
            waist - face * wide * 0.45,
            middle + up * own * 0.5,
        ] {
            shard.push_vertex(at);
        }
        for edge in 0..4u32 {
            let next = (edge + 1) % 4;
            shard.push_face([0, 1 + next, 1 + edge]);
            shard.push_face([5, 1 + edge, 1 + next]);
        }
        shard.paint(piece.shade(chance(which + 5)));
        let out_first = {
            let [a, b, c] = [0usize, 2, 1].map(|at| shard.positions[at]);
            (b - a).cross(c - a).dot((a + b + c) / 3.0 - middle) > 0.0
        };
        if !out_first {
            for corners in &mut shard.faces {
                corners.reverse();
            }
        }
        parts.push(faceted(&shard, |face, _, own| {
            glint(own, face + which * 11, 0.25)
        }));
    }
    let finish = Finish {
        roughness: 0.18,
        ..GOLD
    };
    grown.add(
        joined(parts),
        finish.lit(piece.colour, piece.glow),
        &Hold::Joint(joint),
    );
}
