//! The sculptor: garments as distance fields on the engine's own resting
//! figures, a woman of 1.70 m and a man of 1.80 m.

mod body;
mod cloth;
mod costume;
mod dressup;
mod ends;
mod everyday;
mod everyday_coats;
mod far;
mod feet;
mod festive;
mod form;
mod hats;
mod legs;
mod limbs;
mod lower;
mod overs;
mod shoes;
mod small;
mod tops;
mod work;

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
    // More for the legs, the feet, the hands and the neck.
    ("wide", true, lower::wide),
    ("dungarees", false, lower::dungarees),
    ("pleated", true, lower::pleated),
    ("kilt", false, lower::kilt),
    ("loafers", false, feet::loafers),
    ("heels", true, feet::heels),
    ("cowboy", false, feet::cowboy),
    ("greaves", false, feet::greaves),
    ("gloves", false, small::gloves),
    ("mittens", false, small::mittens),
    ("gauntlets", false, small::gauntlets),
    ("scarf", false, small::scarf),
    ("tie", false, small::tie),
    ("bow", false, small::bow),
    // On the head.
    ("beanie", false, hats::beanie),
    ("cap", false, hats::cap),
    ("tophat", false, hats::top_hat),
    ("beret", false, hats::beret),
    ("straw", false, hats::straw),
    ("felt", false, hats::felt),
    ("wizard", false, hats::wizard),
    ("bucket", false, hats::bucket),
    ("sedge", false, hats::sedge),
    ("helm", false, hats::helm),
    ("kabuto", false, hats::kabuto),
    ("headscarf", true, hats::headscarf),
    ("tricorne", false, hats::tricorne),
    ("turban", false, hats::turban),
    ("furhat", false, hats::fur_hat),
    // For work and for play.
    ("jersey", false, work::jersey),
    ("bomber", false, work::bomber),
    ("apron", false, work::apron),
    ("raincoat", false, work::raincoat),
    ("labcoat", false, overs::lab_coat),
    ("jumpsuit", false, work::jumpsuit),
    // Of courts, temples and battlefields.
    ("toga", false, dressup::toga),
    ("hanbok", true, dressup::hanbok),
    ("cheongsam", true, dressup::cheongsam),
    ("caftan", false, dressup::caftan),
    ("plate", false, dressup::plate),
    // More for the legs, the feet, the hands and the neck, the second time.
    ("leggings", true, limbs::leggings),
    ("joggers", false, limbs::joggers),
    ("hakama", false, limbs::hakama),
    ("tutu", true, limbs::tutu),
    ("breeches", false, limbs::breeches),
    ("harem", true, limbs::harem),
    ("cuisses", false, limbs::cuisses),
    ("rainboots", false, ends::rain_boots),
    ("clogs", false, ends::clogs),
    ("hightops", false, ends::high_tops),
    ("flats", true, ends::flats),
    ("geta", false, ends::geta),
    ("fingerless", false, ends::fingerless),
    ("evening", true, ends::evening),
    ("ruff", false, ends::ruff),
    ("bandana", false, ends::bandana),
    ("garland", true, ends::garland),
    // Everyday, the second rack.
    ("biker", false, everyday::biker),
    ("turtleneck", true, everyday::turtleneck),
    ("denim", false, everyday::denim),
    ("trench", false, everyday_coats::trench),
    ("polo", false, everyday::polo),
    ("blazer", false, everyday::blazer),
    ("parka", false, everyday_coats::parka),
    ("blouse", true, everyday::blouse),
    ("cardigan", true, everyday_coats::cardigan),
    ("puffer", false, everyday_coats::puffer),
    // Of other times and places, and for feasts.
    ("kimono", false, far::kimono),
    ("gown", true, festive::gown),
    ("poncho", false, far::poncho),
    ("mail", false, far::mail),
    ("tailcoat", false, festive::tailcoat),
    ("sundress", true, festive::sundress),
    ("pirate", false, festive::pirate),
    ("gi", false, far::gi),
    ("corset", true, festive::corset),
    ("sari", true, far::sari),
];

/// Sculpts what is asked for, or everything, into a folder.
/// `raised` is the body in the shoes of a name, if those have a heel.
pub fn all(
    folder: &str,
    only: &[String],
    bodies: [&Body; 2],
    raised: &dyn Fn(&str) -> Option<Body>,
) {
    for (name, woman, make) in SCULPTS {
        if !only.is_empty() && !only.iter().any(|o| o == name) {
            continue;
        }
        let since = std::time::Instant::now();
        let mut mesh = Mesh::default();
        let raised = raised(name);
        for form in make(raised.as_ref().unwrap_or(bodies[usize::from(!woman)])) {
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
