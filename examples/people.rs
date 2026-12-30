//! People for the workshop's own renderer: each asked for by its seed and any
//! axis of its record, written as plain meshes with their painted atlas.
//!
//! ```text
//! cargo run --release --example people -- DIR 'big:seed=4,archetype.headSize=3' 'plain:'
//! cargo run --release --example people -- DIR 'walk:speed=1.4,phase=0/1/8' 'hi:clip=Greeting,t=0/2.4/8'
//! ```
//!
//! `hair`, `brows`, `lip`, `chin` and `flanks` name a style of that region,
//! whose own axes stand at `axis`; `colour=0.3/0.2/0.1` is all hair's, and
//! `aside` and `nod` where the head looks, in degrees.
//!
//! `extra` adds a piece nobody is born with, its sliders and colours after it:
//! `extra=horns/devil/curve=2/colour=0.9:0.1:0.1`. It may be given many times.
//!
//! `seed` rolls a whole person first; every other key is an axis by its wire
//! name, in the units the record's fields are in. `pose` is `stand` (the
//! default), `rest`, or a point in a walk's cycle as a number; `arms` raises
//! both by so many degrees, and `bare=1` leaves the clothes off.
//! `save=1` writes the record beside the mesh, for a viewer to read.
//!
//! # Film
//!
//! Any of these keys drives the person with [`Driver`], as an application does,
//! and draws it at the moments asked for:
//!
//! * `t=1.2` a moment in seconds, or `t=0/3/8` eight of them from 0 to 3; the
//!   files are then `NAME-0.bin`, `NAME-1.bin`, ...
//! * `phase=0/1/8` the same in walking cycles, counted after two seconds.
//! * `speed=1.4` metres a second, `heading=90` degrees to the left of the
//!   face, `turn=1` radians a second to the left. Motion is under way at `t=0`;
//!   with `stop=1` it ends there, with `go=1` it begins there, and with
//!   `was=1.4` it went at that speed until then.
//! * `jump=3` leaves the ground at `t=0`, at that many metres a second.
//! * `slope=15` ground rising that many degrees ahead, `tilt=10` to the left;
//! * `swim=1` in deep water, `clip=Greeting` a gesture by its name begun at
//!   `t=0`, `up=2.5` when a rest is told to get up, `play=Walk` a baked clip of
//!   `assets/clips.bin` laid over the body, and `talk=1` the talking idle.
//! * `roll=7` is the driver's own seed.

use std::io::Write;

use glam::Vec3;
use symbios_avatar::anim::driver::{Driver, Inputs, level_ground};
use symbios_avatar::anim::{ClipLibrary, Ground, Heading, Idle, IdleConfig, Pose, Walk, emote};
use symbios_avatar::{Avatar, AvatarRecord, MeshKind};

/// What a film shows: see the module's own account of the keys.
#[derive(Clone, Debug)]
struct Film {
    asked: bool,
    moments: Vec<f32>,
    cycles: bool,
    speed: f32,
    heading: f32,
    turn: f32,
    stop: bool,
    go: bool,
    was: Option<f32>,
    jump: f32,
    swim: bool,
    talk: bool,
    clip: Option<String>,
    up: f32,
    play: Option<String>,
    roll: u64,
    slope: f32,
    tilt: f32,
}

impl Default for Film {
    fn default() -> Self {
        Self {
            asked: false,
            moments: vec![0.0],
            cycles: false,
            speed: 0.0,
            heading: 0.0,
            turn: 0.0,
            stop: false,
            go: false,
            was: None,
            jump: 0.0,
            swim: false,
            talk: false,
            clip: None,
            up: f32::INFINITY,
            play: None,
            roll: 3,
            slope: 0.0,
            tilt: 0.0,
        }
    }
}

impl Film {
    /// Takes a key of its own, or says it is not one.
    fn takes(&mut self, key: &str, to: &str) -> bool {
        let number = || to.parse::<f32>().expect("a number");
        match key {
            "t" | "phase" => {
                self.cycles = key == "phase";
                let parts: Vec<f32> = to
                    .split('/')
                    .map(|x| x.parse().expect("a moment"))
                    .collect();
                self.moments = match parts[..] {
                    [from, until, count] => (0..count as usize)
                        // A cycle's last moment is its first, so it is left out.
                        .map(|at| {
                            from + (until - from) * at as f32 / (count - f32::from(!self.cycles))
                        })
                        .collect(),
                    _ => parts,
                };
            }
            "speed" => self.speed = number(),
            "heading" => self.heading = number().to_radians(),
            "turn" => self.turn = number(),
            "stop" => self.stop = true,
            "go" => self.go = true,
            "was" => self.was = Some(number()),
            "jump" => self.jump = number(),
            "swim" => self.swim = true,
            "talk" => self.talk = true,
            "clip" => {
                self.clip = Some(to.replace('_', " ").replace("Sitting Idle", "Sitting_Idle"))
            }
            "up" => self.up = number(),
            "play" => self.play = Some(to.to_owned()),
            "roll" => self.roll = number() as u64,
            "slope" => self.slope = number().to_radians(),
            "tilt" => self.tilt = number().to_radians(),
            _ => return false,
        }
        self.asked = true;
        true
    }

    /// The ground at a point: level, or a plane through the body's feet.
    fn ground(&self, point: Vec3) -> Option<Ground> {
        if self.slope == 0.0 && self.tilt == 0.0 {
            return level_ground(point);
        }
        let normal = Vec3::new(-self.tilt.tan(), 1.0, -self.slope.tan()).normalize();
        let y = point.x * self.tilt.tan() + point.z * self.slope.tan();
        Some(Ground {
            position: Vec3::new(point.x, y, point.z),
            normal,
        })
    }

    /// The corners of the piece of ground to draw, where it is not level.
    fn slab(&self) -> Option<[Vec3; 4]> {
        (self.slope != 0.0 || self.tilt != 0.0).then(|| {
            [(-0.5, -0.8), (0.5, -0.8), (0.5, 0.8), (-0.5, 0.8)].map(|(x, z)| {
                self.ground(Vec3::new(x, 0.0, z))
                    .expect("ground everywhere")
                    .position
            })
        })
    }

    /// The poses at the moments asked for, each lifted to where the body is.
    fn run(&self, avatar: &Avatar) -> Vec<Pose> {
        const HZ: f32 = 60.0;
        const BEFORE: f32 = 2.0;
        let rig = &avatar.rig;
        let mut driver = Driver::seeded(self.roll);
        if self.talk {
            driver.set_idle_config(IdleConfig::talking());
        }
        let library = self.play.as_ref().map(|_| {
            let baked = std::fs::read("assets/clips.bin").expect("the baked clips");
            ClipLibrary::read(&baked).expect("the baked clips read")
        });
        let played = self.play.as_ref().map(|name| {
            let library = library.as_ref().expect("read above");
            library
                .get(name)
                .unwrap_or_else(|| panic!("no clip {name}: {:?}", library.names()))
        });
        let (mut at, mut facing, mut up, mut rise) = (Vec3::ZERO, 0.0f32, 0.0f32, 0.0f32);
        let (mut turned, mut last) = (0.0f32, 0.0f32);
        let mut out = Vec::new();
        for frame in 0.. {
            let t = frame as f32 / HZ - BEFORE;
            let under_way = if t < 0.0 { !self.go } else { !self.stop };
            let pace = self.was.filter(|_| t < 0.0).unwrap_or(self.speed);
            let (speed, turn) = if under_way {
                (pace, self.turn)
            } else {
                (0.0, 0.0)
            };
            facing += turn / HZ;
            let bound = facing + self.heading;
            let mut velocity = Vec3::new(bound.sin(), 0.0, bound.cos()) * speed;
            if self.jump > 0.0 && (0.0..1.0 / HZ).contains(&t) {
                rise = self.jump;
            }
            up += rise / HZ;
            rise -= 9.81 / HZ;
            if up <= 0.0 {
                (up, rise) = (0.0, 0.0);
            }
            velocity.y = rise;
            at += Vec3::new(velocity.x, 0.0, velocity.z) / HZ;
            let now = |when: f32| (t - when).abs() < 0.5 / HZ;
            let gesture = if now(self.up) {
                Some(emote::GET_UP)
            } else if now(0.0) {
                self.clip.as_deref()
            } else {
                None
            };
            let layer = |rig: &symbios_avatar::Rig, pose: &mut Pose| {
                if let Some(clip) = played {
                    clip.apply(rig, pose, t.max(0.0));
                }
            };
            let driven = driver
                .drive(
                    rig,
                    &Inputs {
                        delta: 1.0 / HZ,
                        velocity,
                        at,
                        facing,
                        heading: (self.heading != 0.0).then(|| {
                            Heading::toward(Vec3::new(self.heading.sin(), 0.0, self.heading.cos()))
                        }),
                        turn,
                        swimming: self.swim,
                        gesture,
                        over_locomotion: played.is_some().then_some(&layer),
                        ..Inputs::default()
                    },
                    |point| self.ground(point),
                )
                .expect("a person is posed");
            turned += (driver.cycle() - last).rem_euclid(1.0);
            last = driver.cycle();
            let clock = if self.cycles { turned } else { t };
            if t < 0.0 {
                turned = turned.fract();
                continue;
            }
            let from = if self.cycles { 1.0 } else { 0.0 };
            while out.len() < self.moments.len() && clock >= from + self.moments[out.len()] - 1e-4 {
                let mut pose = driven.pose.clone();
                pose.translation.y += up;
                out.push(pose);
            }
            if out.len() == self.moments.len() || t > 60.0 {
                break;
            }
        }
        out
    }
}

fn linear(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// A finish as the renderer's number: a hundred steps of roughness, a thousand
/// for metal, and ten thousand for a lamp, whose steps are its brightness.
fn code(sheet: &symbios_avatar::TextureMap, at: glam::Vec2) -> u32 {
    let texel = |share: f32| (share * sheet.width as f32) as usize;
    let place = (texel(at.y) * sheet.width as usize + texel(at.x)) * 4;
    let share = |byte: u8| u32::from(byte) * 99 / 255;
    let glow = sheet.emissive.as_ref().map_or(0, |glow| {
        *glow[place..place + 3].iter().max().expect("three channels")
    });
    if glow > 0 {
        return 10_000 + share(glow);
    }
    share(sheet.roughness[place + 1]) + u32::from(sheet.roughness[place + 2] > 127) * 1000
}

/// Every axis a hair style of any region may have.
const STYLE_AXES: [&str; 16] = [
    "fringe", "weight", "tail", "curl", "volume", "length", "height", "size", "rows", "point",
    "twist", "sweep", "ride", "flare", "drop", "reach",
];

/// `horns/devil/curve=2/colour=.9:.1:.1` as a piece.
fn extra(spec: &str) -> symbios_avatar::Extra {
    use symbios_avatar::extras::Slider;
    let mut words = spec.split('/');
    let mut piece = symbios_avatar::Extra::new(words.next().unwrap_or(""), "");
    for word in words {
        let Some((key, to)) = word.split_once('=') else {
            word.clone_into(&mut piece.style);
            continue;
        };
        let number = |text: &str| text.parse::<f32>().expect("a number");
        let colour = || {
            let parts: Vec<f32> = to.split(':').map(number).collect();
            Some(<[f32; 3]>::try_from(parts).expect("three shares of colour"))
        };
        match key {
            "colour" => piece.colour = colour(),
            "tip" => piece.tip = colour(),
            "glow" => piece.glow = Some(number(to)),
            _ => {
                let slider = Slider::ALL
                    .into_iter()
                    .find(|slider| format!("{slider:?}").eq_ignore_ascii_case(key));
                *piece.at_mut(slider.unwrap_or_else(|| panic!("no slider {key}"))) = number(to);
            }
        }
    }
    piece
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("a directory to write to");
    for spec in args {
        let (name, axes) = spec.split_once(':').unwrap_or((&spec, ""));
        let mut record = AvatarRecord::default();
        let (mut stance, mut closure, mut atlas) = ("stand".to_owned(), 0.0f32, 2048);
        let (mut mood, mut open) = (symbios_avatar::face::Expression::NEUTRAL, 0.0f32);
        let mut film = Film::default();
        let pairs: Vec<(&str, &str)> = axes
            .split(',')
            .filter_map(|one| one.split_once('='))
            .collect();
        if let Some((_, seed)) = pairs.iter().find(|(key, _)| *key == "seed") {
            record.seed = seed.parse().expect("a whole seed");
            record.reroll(record.seed);
        }
        let mut wire = serde_json::to_value(&record).expect("a record writes");
        // Written only when they hold something, and still to be asked for.
        for (slot, own) in [
            ("hands", &record.outfit.hands),
            ("neck", &record.outfit.neck),
            ("head", &record.outfit.head),
        ] {
            wire["outfit"][slot] = serde_json::to_value(own).expect("a garment writes");
        }
        let (mut dressed, mut arms, mut saved) = (true, 0.0f32, false);
        let mut hat = None;
        let mut extras = Vec::new();
        let (mut turned, mut nodded, mut style_axis) = (0.0f32, 0.0f32, 0.5f64);
        for (path, to) in pairs {
            if film.takes(path, to) {
                continue;
            }
            match path {
                "seed" => {}
                "bare" => dressed = false,
                "hat" => {
                    hat = Some(match to {
                        "cap" => symbios_avatar::Hat::Cap,
                        "band" => symbios_avatar::Hat::Band,
                        _ => panic!("a cap or a band"),
                    });
                }
                "save" => saved = true,
                "arms" => arms = to.parse().expect("degrees"),
                "extra" => extras.push(extra(to)),
                "pose" => to.clone_into(&mut stance),
                "mood" => mood = symbios_avatar::face::Expression::named(to).expect("a mood"),
                "jaw" => open = to.parse().expect("degrees"),
                "blink" => closure = to.parse().expect("a number"),
                "atlas" => atlas = to.parse().expect("a number"),
                "aside" => turned = to.parse().expect("degrees"),
                "nod" => nodded = to.parse().expect("degrees"),
                "axis" => style_axis = to.parse().expect("a number"),
                "hair" | "brows" | "lip" | "chin" | "flanks" => {
                    let region = match path {
                        "hair" => "scalp",
                        "lip" => "moustache",
                        other => other,
                    };
                    let mut style = serde_json::json!({ "name": to });
                    for own in STYLE_AXES {
                        style[own] = serde_json::json!((style_axis * 1000.0).round() as i64);
                    }
                    wire["hair"][region]["style"] = style;
                }
                "colour" => {
                    let share = |one: &str| (one.parse::<f64>().expect("a number") * 1000.0) as i64;
                    let all: Vec<i64> = to.split('/').map(share).collect();
                    let (roots, tips) = (&all[..3], &all[all.len() - 3..]);
                    for region in ["scalp", "brows", "moustache", "chin", "flanks"] {
                        wire["hair"][region]["roots"] = serde_json::json!(roots);
                        wire["hair"][region]["tips"] = serde_json::json!(tips);
                        wire["hair"][region]["skin"]["colour"] = serde_json::json!(roots);
                    }
                }
                _ => {
                    // A colour's channel by its number, an accent's as well.
                    let slot = path.split('.').try_fold(&mut wire, |at, key| {
                        if let Ok(channel) = key.parse::<usize>() {
                            return at.get_mut(channel);
                        }
                        if key == "accent" && at.get(key).is_none() {
                            at[key] = serde_json::json!([0, 0, 0]);
                        }
                        if key == "fit" && at.get(key).is_none() {
                            at[key] = serde_json::json!(0);
                        }
                        at.get_mut(key)
                    });
                    let slot = slot.unwrap_or_else(|| panic!("no axis {path}"));
                    let Ok(to) = to.parse::<f64>() else {
                        *slot = serde_json::json!(to);
                        continue;
                    };
                    *slot = if path.ends_with("age") {
                        serde_json::json!(to as i64)
                    } else {
                        serde_json::json!((to * 1000.0).round() as i64)
                    };
                }
            }
        }
        let mut record: AvatarRecord = serde_json::from_value(wire).expect("the record reads back");
        record.extras.extend(extras);
        record.sanitize();
        if saved {
            let json = serde_json::to_string_pretty(&record).expect("a record writes");
            std::fs::write(format!("{dir}/{name}.json"), json).expect("the record is saved");
        }
        let config = symbios_avatar::AvatarConfig {
            atlas,
            dressed,
            hat,
            ..Default::default()
        };
        let started = std::time::Instant::now();
        let avatar = Avatar::build_with(&record, &config).expect("a person builds");
        let built = started.elapsed().as_secs_f32() * 1000.0;
        let poses = if film.asked {
            film.run(&avatar)
        } else {
            vec![still(&avatar, &stance)]
        };
        // Looking aside and down, shared by the neck and the head.
        let look = glam::Quat::from_rotation_y((turned * 0.5).to_radians())
            * glam::Quat::from_rotation_x((nodded * 0.5).to_radians());
        let blink = mood.closure_at(closure);
        let films = poses.len() > 1;
        for (at, mut pose) in poses.into_iter().enumerate() {
            mood.apply(&avatar.rig, &mut pose);
            // The jaw's own joint: the first after the crown's in every person.
            pose.rotations[23] *= glam::Quat::from_rotation_x(open.to_radians());
            // Arms raised sideways, from the shoulders.
            for (shoulder, side) in [(16, -1.0), (17, 1.0)] {
                pose.rotations[shoulder] *= glam::Quat::from_rotation_z(side * arms.to_radians());
            }
            pose.rotations[10] *= look;
            pose.rotations[15] *= look;
            let name = if films {
                format!("{name}-{at}")
            } else {
                name.to_owned()
            };
            let path = format!("{dir}/{name}.bin");
            write(&path, &avatar, &pose, blink, atlas, film.slab());
        }
        let tall = avatar.parts.body.bounds().1.y;
        println!(
            "{name}: {} triangles, {} draws, {tall:.2} m, {built:.0} ms",
            avatar.budget.tris, avatar.budget.meshes
        );
    }
}

/// The person in a pose of one moment: `rest`, `stand`, or a point in a walk.
fn still(avatar: &Avatar, stance: &str) -> Pose {
    let mut pose = Pose::rest(&avatar.rig);
    let ground = |foot: Vec3| Some(Ground::level(Vec3::new(foot.x, 0.0, foot.z)));
    match stance {
        "rest" => {}
        "stand" => {
            let mut idle = Idle::seeded(3);
            idle.drive(&avatar.rig, &mut pose, 0.4);
        }
        cycle => {
            let gait = symbios_avatar::Gait::natural(&avatar.rig);
            let stride = symbios_avatar::Stride::for_body(&avatar.rig, 1.0);
            Walk::at(cycle.parse().expect("a number")).drive(
                &avatar.rig,
                &mut pose,
                &gait,
                &stride,
                ground,
            );
        }
    }
    avatar
        .rig
        .stir(&mut pose, &symbios_avatar::Stirring::at(0.4));
    pose
}

/// Writes the person as the workshop's renderer reads it.
fn write(
    path: &str,
    avatar: &Avatar,
    pose: &Pose,
    closure: f32,
    atlas: u32,
    slab: Option<[Vec3; 4]>,
) {
    let (mut v, mut n, mut c) = (Vec::new(), Vec::new(), Vec::new());
    let (mut t, mut uv, mut mat) = (Vec::<[u32; 3]>::new(), Vec::new(), Vec::<u32>::new());
    for drawn in avatar.posed(pose, closure) {
        let first = v.len() as u32;
        let mesh = &drawn.mesh;
        let kind = match drawn.kind {
            MeshKind::Skin => 0,
            MeshKind::Eye => 1,
            MeshKind::Hair => 135,
            MeshKind::Cloth if avatar.cloth.is_some() => 3,
            MeshKind::Cloth => 106,
            MeshKind::Extra => 10_000,
            MeshKind::Veil => 30_000,
        };
        v.extend_from_slice(&mesh.positions);
        n.extend(mesh.shading_normals());
        // Hair is drawn through its strands, which this has no picture for: at
        // each vertex, as light as the strand image is there.
        let strands = avatar.strand_mask();
        let through = |at: usize| match mesh.uvs.get(at) {
            Some(at) if drawn.kind == MeshKind::Hair => {
                let texel = (*at * strands.side as f32).as_uvec2();
                linear(
                    f32::from(strands.rgba[((texel.y * strands.side + texel.x) * 4) as usize])
                        / 255.0,
                )
            }
            _ => 1.0,
        };
        let lit = |(at, colour): (usize, &Vec3)| colour.map(linear) * through(at);
        c.extend(mesh.colours.iter().enumerate().map(lit));
        c.resize(v.len(), Vec3::splat(0.5));
        for triangle in mesh.triangulated() {
            uv.push(triangle.map(|at| mesh.uvs.get(at as usize).copied().unwrap_or_default()));
            t.push(triangle.map(|at| at + first));
            let finish = avatar.finish.as_ref().filter(|_| kind >= 10_000);
            let place = mesh
                .uvs
                .get(triangle[0] as usize)
                .copied()
                .unwrap_or_default();
            mat.push(kind + finish.map_or(0, |sheet| code(sheet, place)));
        }
    }
    if let Some(corners) = slab {
        let first = v.len() as u32;
        let up = (corners[2] - corners[0])
            .cross(corners[1] - corners[0])
            .normalize();
        v.extend(corners);
        n.extend([up; 4]);
        c.extend([Vec3::splat(0.35); 4]);
        for triangle in [[0, 2, 1], [0, 3, 2]] {
            t.push(triangle.map(|at: u32| at + first));
            uv.push([glam::Vec2::ZERO; 3]);
            mat.push(106);
        }
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).expect("the file opens"));
    let mut word = |bits: u32| out.write_all(&bits.to_le_bytes()).expect("the file writes");
    for count in [v.len() as u32, t.len() as u32, atlas] {
        word(count);
    }
    for point in v.iter().chain(&n).chain(&c) {
        point.to_array().iter().for_each(|x| word(x.to_bits()));
    }
    t.iter().flatten().for_each(|&at| word(at));
    for at in uv.iter().flatten() {
        word(at.x.to_bits());
        word(at.y.to_bits());
    }
    mat.iter().for_each(|&kind| word(kind));
    for texel in avatar.skin.albedo.as_chunks::<4>().0 {
        for &channel in &texel[..3] {
            word(linear(f32::from(channel) / 255.0).to_bits());
        }
    }
    for _ in 0..512 * 512 * 3 {
        word(0);
    }
    // How rough and how metallic the skin is, and the light it gives off.
    let dark = vec![0; avatar.skin.albedo.len()];
    let glow = avatar.skin.emissive.as_ref().unwrap_or(&dark);
    for (finish, glow) in avatar
        .skin
        .roughness
        .as_chunks::<4>()
        .0
        .iter()
        .zip(glow.as_chunks::<4>().0)
    {
        for &channel in &finish[1..3] {
            word((f32::from(channel) / 255.0).to_bits());
        }
        for &channel in &glow[..3] {
            word(linear(f32::from(channel) / 255.0).to_bits());
        }
    }
    // The cloth's own atlas, as the bytes it ships.
    if let Some(cloth) = &avatar.cloth {
        word(cloth.width);
        word(cloth.height);
        for map in [&cloth.albedo, &cloth.normal, &cloth.roughness] {
            for texel in map[..cloth.base_len()].as_chunks::<4>().0 {
                word(u32::from_le_bytes([texel[0], texel[1], texel[2], texel[3]]));
            }
        }
    }
}
