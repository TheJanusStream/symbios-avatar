//! Sixteen seeds of people and animals, one line a fact, for comparing two trees line by
//! line: `scripts/compare-published.sh` runs it on HEAD and on the working tree. Every
//! field of each built avatar by hash, its texture maps included; records and codes; and
//! in full, for reading, what an eye goes to first: a person's rig and meshes, an
//! animal's rig and body. The legs a rig declares (#419) are read by the contacts they
//! decide, as a tree from before them has none to compare.
use std::fmt::Write as _;
use symbios_avatar::{
    AnimalParams, Archetype, Avatar, AvatarRecord, Category, LockSet, Rig, TextureMap,
};

/// FNV-1a over what is written to it, so that a whole mesh costs one line.
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Self(0xcbf29ce484222325)
    }
    fn bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

impl std::fmt::Write for Fnv {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.bytes(text.as_bytes());
        Ok(())
    }
}

fn debug_hash(value: &impl std::fmt::Debug) -> u64 {
    let mut fnv = Fnv::new();
    // A winged body's wings (#421): `None` on every person and beast, and
    // absent from a dump made before they were; and a bird's eye range
    // (#424), the same.
    let text = format!("{value:?}")
        .replace(", wings: None", "")
        .replace(", range: None", "");
    fnv.bytes(text.as_bytes());
    fnv.0
}

fn map_hash(map: &TextureMap) -> u64 {
    let mut fnv = Fnv::new();
    fnv.bytes(&map.albedo);
    fnv.bytes(&map.normal);
    fnv.bytes(&map.roughness);
    fnv.bytes(map.emissive.as_deref().unwrap_or_default());
    let _ = write!(fnv, "{} {} {}", map.width, map.height, map.mip_level_count);
    fnv.0
}

/// A rig's every field by hash, but the legs its anatomy declares (#419), which a tree
/// from before them does not have: they are compared by what they decide, the `contacts`
/// row, the limbs the body stands on, which such a tree counted off the rest pose.
fn rig_hash(rig: &Rig) -> u64 {
    let text = format!("{rig:?}");
    let text = match text.find(", legs: ") {
        Some(start) => {
            let end = start + text[start..].find(" }").expect("the anatomy closes");
            format!("{}{}", &text[..start], &text[end..])
        }
        None => text,
    };
    let text = text.replace(", wings: None", "");
    let mut fnv = Fnv::new();
    fnv.bytes(text.as_bytes());
    fnv.0
}

/// Every field of a built avatar, each a row, so that a difference says where it is.
fn whole(out: &mut String, label: &str, a: &Avatar) {
    let _ = writeln!(out, "{label} rig-all {:x}", rig_hash(&a.rig));
    let _ = writeln!(out, "{label} contacts {:?}", a.rig.ground_contacts());
    let _ = writeln!(out, "{label} meshes {:x}", debug_hash(&a.meshes));
    let _ = writeln!(out, "{label} skin-maps {:x}", map_hash(&a.skin));
    let cloth = a.cloth.as_ref().map(map_hash);
    let _ = writeln!(out, "{label} cloth-maps {cloth:x?}");
    let _ = writeln!(out, "{label} budget {:?}", a.budget);
    let _ = writeln!(out, "{label} far-hair {:x}", debug_hash(&a.far_hair));
    let _ = writeln!(out, "{label} parts {:x}", debug_hash(&a.parts));
}

fn main() {
    let path = std::env::args().nth(1).expect("out");
    let mut out = String::new();
    for seed in 0..16i64 {
        let mut person = AvatarRecord::new("P", Archetype::default());
        person.reroll(seed);
        let _ = writeln!(out, "person {seed} code {}", person.share_code());
        let _ = writeln!(
            out,
            "person {seed} json {}",
            serde_json::to_string(&person).unwrap()
        );
        let a = Avatar::build(&person).expect("builds");
        whole(&mut out, &format!("person {seed}"), &a);
        let _ = writeln!(out, "rig {:?}", a.rig.joints);
        let _ = writeln!(
            out,
            "body {:?} {:?}",
            a.parts.body.positions, a.parts.body.faces
        );
        for m in &a.meshes {
            let _ = writeln!(
                out,
                "mesh {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
                m.kind,
                m.mesh.positions,
                m.mesh.faces,
                m.mesh.uvs,
                m.mesh.normals,
                m.mesh.colours,
                m.mesh.skin
            );
        }
        let _ = writeln!(out, "skin {:?}", a.skin.albedo.len());
        let mut h: u64 = 0xcbf29ce484222325;
        for b in a.skin.albedo.iter() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        let _ = writeln!(out, "albedo {h:x}");
        for name in ["wolf", "raven", "fruit bat"] {
            let mut r = AvatarRecord::new("B", animal(name));
            // A roll picks the species anew unless its frame is locked (#595).
            r.locks = LockSet::default().with(Category::Frame);
            r.reroll(seed);
            let _ = writeln!(out, "{name} {seed} code {}", r.share_code());
            let _ = writeln!(
                out,
                "{name} {seed} json {}",
                serde_json::to_string(&r).unwrap()
            );
            let _ = writeln!(out, "{name} {seed} stamp {:?}", r.generator);
            let b = Avatar::build(&r).expect("builds");
            whole(&mut out, &format!("{name} {seed}"), &b);
            let _ = writeln!(out, "{name} {seed} rig {:?}", b.rig.joints);
            let _ = writeln!(out, "{name} {seed} body {:?}", b.parts.body.positions);
        }
    }
    std::fs::write(path, out).unwrap();
}

/// An animal of the species `name`, as it is.
fn animal(name: &str) -> Archetype {
    let species = symbios_avatar::animal::species::named(name)
        .unwrap_or_else(|| panic!("no species is called {name}"));
    Archetype::Animal(AnimalParams::of(species))
}
