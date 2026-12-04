//! Text for the menu: the desktop's sans-serif font (found with fontconfig), drawn with
//! `ab_glyph`. If no font can be found, DeskFur's own stroke font (capitals only) is used.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use deskfur_core::glyphs;
use deskfur_core::tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

pub struct Text {
    font: Option<FontVec>,
}

/// Font files tried when `fc-match` is missing or fails.
const FALLBACK_FONTS: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/google-noto-vf/NotoSans[wght].ttf",
    "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
    "/usr/share/fonts/cantarell/Cantarell-VF.otf",
];

fn load(path: &str) -> Option<FontVec> {
    let bytes = std::fs::read(path).ok()?;
    if path.ends_with(".ttc") || path.ends_with(".otc") {
        FontVec::try_from_vec_and_index(bytes, 0).ok()
    } else {
        FontVec::try_from_vec(bytes).ok()
    }
}

fn find_font() -> Option<FontVec> {
    let matched = std::process::Command::new("fc-match")
        .args(["--format=%{file}", "sans-serif:style=Regular"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|p| !p.is_empty());
    matched.as_deref().and_then(load).or_else(|| FALLBACK_FONTS.iter().find_map(|p| load(p)))
}

impl Text {
    pub fn new() -> Text {
        Text { font: find_font() }
    }

    /// Width of `s` at `px` pixels per em.
    pub fn width(&self, s: &str, px: f32) -> f32 {
        match &self.font {
            Some(f) => {
                let sf = f.as_scaled(PxScale::from(px));
                let mut w = 0.0;
                let mut prev = None;
                for c in s.chars() {
                    let id = sf.glyph_id(c);
                    if id.0 == 0 {
                        continue;
                    }
                    if let Some(p) = prev {
                        w += sf.kern(p, id);
                    }
                    w += sf.h_advance(id);
                    prev = Some(id);
                }
                w
            }
            None => glyphs::layout(&fallback_text(s)).1 * px * 0.11,
        }
    }

    /// Draws `s` with its baseline at `y`, starting at `x`. `rgb` is the colour.
    pub fn draw(&self, pm: &mut Pixmap, s: &str, x: f32, y: f32, px: f32, rgb: [u8; 3]) {
        match &self.font {
            Some(f) => draw_font(f, pm, s, x, y, px, rgb),
            None => draw_strokes(pm, s, x, y, px, rgb),
        }
    }
}

/// The stroke font only has capitals, digits and keyboard punctuation.
fn fallback_text(s: &str) -> String {
    s.chars().map(|c| c.to_ascii_uppercase()).filter(|c| c.is_ascii_graphic() || *c == ' ').collect()
}

fn draw_font(f: &FontVec, pm: &mut Pixmap, s: &str, x: f32, y: f32, px: f32, rgb: [u8; 3]) {
    let sf = f.as_scaled(PxScale::from(px));
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let data = pm.data_mut();
    let mut pen = x;
    let mut prev = None;
    for c in s.chars() {
        let id = sf.glyph_id(c);
        if id.0 == 0 {
            continue;
        }
        if let Some(p) = prev {
            pen += sf.kern(p, id);
        }
        let glyph = id.with_scale_and_position(PxScale::from(px), ab_glyph::point(pen, y));
        pen += sf.h_advance(id);
        prev = Some(id);
        let Some(outline) = f.outline_glyph(glyph) else { continue };
        let b = outline.px_bounds();
        outline.draw(|gx, gy, cov| {
            let (px_, py_) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
            if px_ < 0 || py_ < 0 || px_ >= w || py_ >= h {
                return;
            }
            let a = (cov.clamp(0.0, 1.0) * 255.0) as u32;
            if a == 0 {
                return;
            }
            let i = ((py_ * w + px_) * 4) as usize;
            let inv = 255 - a;
            // Source-over in premultiplied RGBA.
            for (k, c) in rgb.iter().enumerate() {
                data[i + k] = ((*c as u32 * a + data[i + k] as u32 * inv) / 255) as u8;
            }
            data[i + 3] = (a + data[i + 3] as u32 * inv / 255).min(255) as u8;
        });
    }
}

fn draw_strokes(pm: &mut Pixmap, s: &str, x: f32, y: f32, px: f32, rgb: [u8; 3]) {
    let (strokes, _) = glyphs::layout(&fallback_text(s));
    // Glyphs are 6 units tall; make capitals about 0.7 em.
    let k = px * 0.7 / glyphs::GLYPH_H;
    let mut pb = PathBuilder::new();
    for st in &strokes {
        let mut first = true;
        for p in st {
            let (qx, qy) = (x + p.x * k, y - glyphs::GLYPH_H * k + p.y * k);
            if first {
                pb.move_to(qx, qy);
                first = false;
            } else {
                pb.line_to(qx, qy);
            }
        }
    }
    let Some(path) = pb.finish() else { return };
    let mut paint = Paint::default();
    paint.set_color_rgba8(rgb[0], rgb[1], rgb[2], 255);
    paint.anti_alias = true;
    let stroke = Stroke { width: (px * 0.09).max(1.0), line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
}
