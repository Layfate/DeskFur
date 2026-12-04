//! Renders the website's static pet images from the real renderer.
//! `cargo run -p deskfur-core --example web_assets -- <out dir>` writes, per species:
//! `<id>-face.png` (256 px face icon) and `<id>.png` (the whole pet at its desk), plus
//! `favicon.png` (the corgi's face, 64 px). For the colour picker it also writes
//! `coats/<coat id>.png` (a 96 px face per built-in coat) and `coats.json` (per species, its
//! coats in menu order: id, name and body colour).

use deskfur_core::config::EyeColor;
use deskfur_core::render::render_icon;
use deskfur_core::skin::{coats_of, species_default};
use deskfur_core::species::ALL;
use deskfur_core::{Pose, RenderOptions, Renderer};

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/web".into()));
    std::fs::create_dir_all(&out).expect("out dir");
    for s in ALL {
        let skin = species_default(s);
        render_icon(&skin, 256, EyeColor::Brown).save_png(out.join(format!("{}-face.png", s.id()))).expect("face");
        let mut r = Renderer::new(1.5);
        let pose = Pose { blush: 0.35, ..Pose::neutral() };
        r.render(&pose, &skin, &RenderOptions { scale: 1.5, ..Default::default() }).save_png(out.join(format!("{}.png", s.id()))).expect("pet");
        println!("{}", s.id());
    }
    std::fs::create_dir_all(out.join("coats")).expect("coats dir");
    let mut json = String::from("{\n");
    for (n, s) in ALL.iter().enumerate() {
        let coats: Vec<String> = coats_of(*s)
            .into_iter()
            .map(|(id, make)| {
                let skin = make();
                render_icon(&skin, 96, EyeColor::Brown).save_png(out.join("coats").join(format!("{id}.png"))).expect("coat face");
                // Swatch colour: the fur, or the limbs when the fur is white and they are not
                // (pandas), so every coat's swatch looks different.
                let lum = |c: deskfur_core::color::Rgba| (0.3 * c.r as f32 + 0.59 * c.g as f32 + 0.11 * c.b as f32) / 255.0;
                let (body, legs) = (skin.palette.body, skin.palette.legs);
                let c = if lum(body) > 0.88 && lum(legs) < 0.75 { legs } else { body };
                let color = format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b);
                format!(r#"    {{ "id": "{id}", "name": "{}", "color": "{color}" }}"#, skin.name)
            })
            .collect();
        let comma = if n + 1 < ALL.len() { "," } else { "" };
        json += &format!("  \"{}\": [\n{}\n  ]{comma}\n", s.id(), coats.join(",\n"));
    }
    json += "}\n";
    std::fs::write(out.join("coats.json"), json).expect("coats.json");
    render_icon(&species_default(ALL[0]), 64, EyeColor::Brown).save_png(out.join("favicon.png")).expect("favicon");
}
