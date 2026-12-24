//! The sculptor: garments as distance fields on the engine's own resting
//! figures, a woman of 1.70 m and a man of 1.80 m.

mod body;
mod cloth;
mod costume;
mod form;
mod legs;
mod overs;
mod shoes;
mod tops;

pub use body::Body;
pub use form::CODES;
use form::Form;

use crate::mesh::Mesh;

/// A sculpt's name, whether it is made on the woman, and how.
type Sculpt = (&'static str, bool, fn(&Body) -> Vec<Form>);

const SCULPTS: &[Sculpt] = &[
    ("tee", false, tops::tee),
    ("top", true, tops::top),
    ("sweater", false, tops::sweater),
    ("tank", true, tops::tank),
    ("dress", true, tops::dress),
    ("tunic", false, tops::tunic),
    ("jacket", true, overs::jacket),
    ("shirt", false, overs::shirt),
    ("coat", true, overs::coat),
    ("overcoat", false, overs::overcoat),
    ("hoodie", false, overs::hoodie),
    ("waistcoat", false, overs::waistcoat),
    ("robe", false, costume::robe),
    ("cloak", false, costume::cloak),
    ("breastplate", false, costume::breastplate),
    ("suit", true, costume::suit),
    ("cargo", false, legs::cargo),
    ("longskirt", true, legs::long_skirt),
    ("tallboots", false, shoes::tall_boots),
    ("sandals", true, shoes::sandals),
    ("techboots", false, shoes::tech_boots),
];

/// Sculpts what is asked for, or everything, into a folder.
pub fn all(folder: &str, only: &[String], bodies: [&Body; 2]) {
    for (name, woman, make) in SCULPTS {
        if !only.is_empty() && !only.iter().any(|o| o == name) {
            continue;
        }
        let since = std::time::Instant::now();
        let mut mesh = Mesh::default();
        for form in make(bodies[usize::from(!woman)]) {
            mesh.join(&form.mesh());
        }
        mesh.save(&format!("{folder}/{name}.raw"));
        println!(
            "{name}: {} triangles in {:.0} s",
            mesh.triangles.len(),
            since.elapsed().as_secs_f32()
        );
    }
}
