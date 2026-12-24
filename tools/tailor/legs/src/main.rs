//! The first trousers and shoes of the wardrobe, sculpted on the workshop's bodies:
//! `legs bake FOLDER` writes one `.raw` per piece, `legs draw OUT.png [legs|shoes|waist]` draws them.
mod mesh; mod render; mod sdf; mod wear;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match (a.first().map(String::as_str), a.get(1)) {
        (Some("bake"), Some(folder)) => wear::bake(folder),
        (Some("draw"), Some(out)) => wear::draw(out, &a[2..]),
        _ => panic!("bake FOLDER | draw OUT.png [legs|shoes|waist]"),
    }
}
