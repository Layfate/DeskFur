//! Renders the frames of the README demo clips: typing, the mouse, petting, being picked up,
//! music and a nap. Each clip uses a different pet, coat and keyboard theme, on a soft
//! gradient backdrop, with a mouse pointer where the cursor is.
//!
//! Clips are rendered at 60 fps (`FPS`) with two simulation steps per frame. Their scripts
//! are written in `SCRIPT_FPS` ticks; pointer paths are evaluated at fractional ticks, so the
//! motion stays smooth at any frame rate.
//!
//! Run with `cargo run --release -p deskfur-core --example demo_clips`. It writes
//! `out/demo/<name>/f0000.png …`; `tools/demo_clips.sh` runs this and encodes
//! `assets/demo_<name>.webp` with ffmpeg.

use std::path::Path;

use deskfur_core::coats;
use deskfur_core::config::KeyboardTheme;
use deskfur_core::geom::{pt, Pt};
use deskfur_core::keymap::{key_from_set1, label_from_set1};
use deskfur_core::skin::{self, Skin};
use deskfur_core::tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect, SpreadMode, Stroke,
    Transform,
};
use deskfur_core::{FrameInput, InputEvent, MoodConfig, MouseButton, Pet, RenderOptions, Renderer};

/// Layout size in logical pixels; the frames are `RES` times larger.
const W: u32 = 520;
const H: u32 = 460;
const RES: f32 = 1.0;
/// Output frame rate.
const FPS: f32 = 60.0;
/// The rate the clip scripts below are written in (one tick = 40 ms).
const SCRIPT_FPS: f32 = 25.0;
/// Simulation steps per output frame (120 Hz simulation at 60 fps).
const SUBSTEPS: usize = 2;
const SCALE: f32 = 1.4;
/// Where the pet's canvas sits in the frame (pixels).
const OFFSET: Pt = pt(8.0, -12.0);

fn to_canvas(px: Pt) -> Pt {
    (px - OFFSET) * (1.0 / SCALE)
}

/// A soft two-colour studio backdrop with a gentle glow behind the pet.
fn backdrop(top: [u8; 3], bottom: [u8; 3]) -> Pixmap {
    let (w, h) = (W as f32 * RES, H as f32 * RES);
    let mut bg = Pixmap::new(w as u32, h as u32).unwrap();
    let rect = Rect::from_xywh(0.0, 0.0, w, h).unwrap();
    let base = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(w, h),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(top[0], top[1], top[2], 255)),
            GradientStop::new(1.0, Color::from_rgba8(bottom[0], bottom[1], bottom[2], 255)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap();
    bg.fill_rect(rect, &Paint { shader: base, ..Paint::default() }, Transform::identity(), None);
    let glow = RadialGradient::new(
        Point::from_xy(w * 0.48, h * 0.42),
        Point::from_xy(w * 0.48, h * 0.42),
        w * 0.55,
        vec![GradientStop::new(0.0, Color::from_rgba8(255, 255, 255, 70)), GradientStop::new(1.0, Color::from_rgba8(255, 255, 255, 0))],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap();
    bg.fill_rect(rect, &Paint { shader: glow, ..Paint::default() }, Transform::identity(), None);
    bg
}

/// A standard arrow pointer with its tip at `tip` (logical pixels).
fn draw_cursor(pm: &mut Pixmap, tip: Pt) {
    let tip = tip * RES;
    let pts = [(0.0, 0.0), (0.0, 17.0), (4.2, 13.2), (7.0, 19.6), (9.8, 18.4), (7.1, 12.2), (12.4, 12.2)];
    let mut pb = PathBuilder::new();
    for (i, &(x, y)) in pts.iter().enumerate() {
        let (x, y) = (tip.x + x * 1.15 * RES, tip.y + y * 1.15 * RES);
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    pb.close();
    let path = pb.finish().unwrap();
    let mut black = Paint::default();
    black.set_color_rgba8(0x14, 0x14, 0x16, 255);
    black.anti_alias = true;
    let mut white = Paint::default();
    white.set_color_rgba8(255, 255, 255, 255);
    white.anti_alias = true;
    let stroke = Stroke { width: 2.2 * RES, line_join: deskfur_core::tiny_skia::LineJoin::Round, ..Stroke::default() };
    pm.stroke_path(&path, &white, &stroke, Transform::identity(), None);
    pm.fill_path(&path, &black, FillRule::Winding, Transform::identity(), None);
}

/// Set-1 scan code of a character typed in the demos.
fn scan(c: char) -> u16 {
    let rows: [(&str, u16); 3] = [("qwertyuiop", 0x10), ("asdfghjkl", 0x1E), ("zxcvbnm", 0x2C)];
    match c {
        ' ' => 0x39,
        '\u{8}' => 0x0E, // Backspace
        '\n' => 0x1C,    // Enter
        _ => rows.iter().find_map(|(row, base)| row.find(c).map(|i| base + i as u16)).expect("demo character"),
    }
}

/// The span of script time covered by one output frame: events at ticks in `(prev, now]` fire.
#[derive(Clone, Copy)]
struct Tick {
    prev: f32,
    now: f32,
}

impl Tick {
    fn hit(self, tick: usize) -> bool {
        let t = tick as f32;
        self.prev < t && t <= self.now
    }
}

/// One demo frame's input, and where to draw the pointer (pixels), if anywhere.
struct Frame {
    input: FrameInput,
    pointer: Option<Pt>,
    /// Where the pet's canvas sits (logical pixels); it moves while it is carried.
    pet_at: Pt,
}

/// Cursor input for a pointer at `px` in the frame. The whole frame stands in for the
/// screen, so the pet's mouse slides around its pad as the pointer moves.
fn at(px: Pt) -> Frame {
    Frame {
        input: FrameInput { cursor: Some(to_canvas(px)), cursor_screen: Some(pt(px.x / W as f32, px.y / H as f32)), ..Default::default() },
        pointer: Some(px),
        pet_at: OFFSET,
    }
}

fn press(pet: &mut Pet, c: char) {
    let make = scan(c);
    let id = key_from_set1(make, false).unwrap();
    pet.handle(InputEvent::KeyDown(id));
    if let Some(label) = label_from_set1(make, false) {
        pet.show_key(id, label);
    }
}

fn release(pet: &mut Pet, c: char) {
    pet.handle(InputEvent::KeyUp(key_from_set1(scan(c), false).unwrap()));
}

/// Presses and releases the keys of a script (tick, character) as their ticks pass.
fn type_script(pet: &mut Pet, t: Tick, script: &[(usize, char)]) {
    for &(f, c) in script {
        if t.hit(f) {
            press(pet, c);
        }
        if t.hit(f + 2) {
            release(pet, c);
        }
    }
}

fn click(pet: &mut Pet, button: MouseButton, down: bool) {
    pet.handle(InputEvent::MouseButton { button, down });
}

struct Demo {
    name: &'static str,
    skin: fn() -> Skin,
    keyboard: KeyboardTheme,
    rgb: bool,
    backdrop: ([u8; 3], [u8; 3]),
    /// Length in script ticks.
    ticks: usize,
    step: fn(&mut Pet, Tick) -> Frame,
    /// Idle seconds before a nap, shortened for the nap demo.
    sleep_after: Option<f64>,
}

/// Typing "hello world", a few quick Backspaces (a puzzled head tilt), then "hi".
fn typing(pet: &mut Pet, t: Tick) -> Frame {
    type_script(
        pet,
        t,
        &[
            (4, 'h'), (8, 'e'), (12, 'l'), (15, 'l'), (19, 'o'), (24, ' '),
            (28, 'w'), (31, 'o'), (34, 'r'), (37, 'l'), (40, 'd'),
            (52, '\u{8}'), (56, '\u{8}'), (60, '\u{8}'),
            (96, 'h'), (99, 'i'), (104, '\n'),
        ],
    );
    at(pt(470.0, 70.0))
}

/// Gliding the pointer around (the pet's mouse follows it), a few clicks, then a wave.
fn mouse(pet: &mut Pet, t: Tick) -> Frame {
    let a = t.now / 116.0 * std::f32::consts::TAU;
    let px = pt(260.0 + 215.0 * a.sin(), 62.0 + 34.0 * (2.0 * a).sin() + 10.0 * a.cos());
    for (tick, button, down) in [
        (34, MouseButton::Left, true),
        (36, MouseButton::Left, false),
        (40, MouseButton::Left, true),
        (42, MouseButton::Left, false),
        (64, MouseButton::Right, true),
        (67, MouseButton::Right, false),
    ] {
        if t.hit(tick) {
            click(pet, button, down);
        }
    }
    if t.hit(84) {
        pet.wave();
    }
    at(px)
}

/// Petting the head back and forth (hearts), then clicking fast for zoomies.
fn petting(pet: &mut Pet, t: Tick) -> Frame {
    let head = pt(219.0, 148.0) * SCALE + OFFSET;
    let i = t.now;
    let px = if i <= 11.0 {
        pt(480.0, 70.0).lerp(head + pt(40.0, -10.0), smooth(i / 11.0))
    } else if i <= 62.0 {
        let s = i - 12.0;
        head + pt(42.0 * (s * 0.42).cos(), -10.0 + 4.0 * (s * 0.84).sin())
    } else if i <= 72.0 {
        let from = head + pt(42.0 * (50.0f32 * 0.42).cos(), -10.0 + 4.0 * (50.0f32 * 0.84).sin());
        from.lerp(pt(470.0, 80.0), smooth((i - 62.0) / 10.0))
    } else {
        pt(470.0, 80.0)
    };
    // Nine quick clicks in about a second.
    for tick in 76..=100 {
        if t.hit(tick) {
            match (tick - 76) % 3 {
                0 => click(pet, MouseButton::Left, true),
                1 => click(pet, MouseButton::Left, false),
                _ => {}
            }
        }
    }
    at(px)
}

/// Where the carried pet's canvas is at tick `i` of the pick-up demo, and whether it is held.
fn carried(i: f32) -> (Pt, bool) {
    if (24.0..=104.0).contains(&i) {
        let u = (i - 24.0) / 80.0;
        // The dangling pose already lifts the pet; ease it down a little so the ears stay in frame.
        let lift = (u * std::f32::consts::PI).sin();
        let swing = (u * std::f32::consts::TAU * 1.5).sin() * (1.0 - (2.0 * u - 1.0).abs().powf(3.0));
        (OFFSET + pt(70.0 * swing, 12.0 * lift), true)
    } else {
        (OFFSET, false)
    }
}

/// Picked up by the scruff and swung about (the desk drops away), then set back down.
fn pickup(_: &mut Pet, t: Tick) -> Frame {
    let grab = pt(219.0, 182.0) * SCALE + OFFSET;
    let rest = pt(470.0, 80.0);
    let i = t.now;
    let (pet_at, dragging) = carried(i);
    let px = if i <= 19.0 {
        rest.lerp(grab, smooth(i / 19.0))
    } else if i <= 105.0 {
        grab + (pet_at - OFFSET)
    } else {
        grab.lerp(rest, smooth((i - 105.0) / 16.0))
    };
    // Drag velocity in canvas units per second, like the app (it smooths over a few frames).
    let velocity = if dragging {
        let (prev, _) = carried((i - 2.0).max(0.0));
        (pet_at - prev) * (SCRIPT_FPS / (2.0 * SCALE))
    } else {
        pt(0.0, 0.0)
    };
    Frame {
        input: FrameInput {
            cursor: Some((px - pet_at) * (1.0 / SCALE)),
            cursor_screen: Some(pt(px.x / W as f32, px.y / H as f32)),
            dragging,
            drag_velocity: velocity,
            music: false,
        },
        pointer: Some(px),
        pet_at,
    }
}

/// Music starts: headphones on, swaying along, a little typing in between.
fn music(pet: &mut Pet, t: Tick) -> Frame {
    type_script(pet, t, &[(70, 'n'), (74, 'i'), (77, 'c'), (80, 'e')]);
    let mut f = at(pt(470.0, 70.0));
    f.input.music = t.now >= 10.0;
    f
}

/// Nobody around: a big yawn, then a nap (the RGB backlight dims to a slow breathing glow).
fn nap(_: &mut Pet, _: Tick) -> Frame {
    Frame { input: FrameInput::default(), pointer: None, pet_at: OFFSET }
}

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn main() {
    let demos = [
        Demo {
            name: "typing",
            skin: skin::tricolor,
            keyboard: KeyboardTheme::Charcoal,
            rgb: true,
            backdrop: ([0xD9, 0xDE, 0xE8], [0xAE, 0xB6, 0xC6]),
            ticks: 116,
            step: typing,
            sleep_after: None,
        },
        Demo {
            name: "mouse",
            skin: coats::cat_orange,
            keyboard: KeyboardTheme::Cream,
            rgb: false,
            backdrop: ([0xDD, 0xE2, 0xDC], [0xB3, 0xBA, 0xB5]),
            ticks: 116,
            step: mouse,
            sleep_after: None,
        },
        Demo {
            name: "pet",
            skin: coats::panda_sakura,
            keyboard: KeyboardTheme::Sakura,
            rgb: false,
            backdrop: ([0xEE, 0xE2, 0xE4], [0xC9, 0xB6, 0xBB]),
            ticks: 136,
            step: petting,
            sleep_after: None,
        },
        Demo {
            name: "pickup",
            skin: coats::fox_arctic,
            keyboard: KeyboardTheme::Charcoal,
            rgb: false,
            backdrop: ([0xDB, 0xE4, 0xE9], [0xAF, 0xBE, 0xC6]),
            ticks: 126,
            step: pickup,
            sleep_after: None,
        },
        Demo {
            name: "music",
            skin: coats::capybara_honey,
            keyboard: KeyboardTheme::Cream,
            rgb: false,
            backdrop: ([0xE9, 0xE3, 0xD6], [0xC4, 0xB9, 0xA4]),
            ticks: 126,
            step: music,
            sleep_after: None,
        },
        Demo {
            name: "nap",
            skin: coats::axolotl,
            keyboard: KeyboardTheme::Sakura,
            rgb: true,
            backdrop: ([0xE4, 0xDF, 0xEC], [0xB9, 0xB1, 0xC8]),
            ticks: 140,
            step: nap,
            sleep_after: Some(1.2),
        },
    ];
    let only = std::env::args().nth(1);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/demo");
    let mut renderer = Renderer::new(SCALE * RES);
    let dt = 1.0 / (FPS * SUBSTEPS as f32);
    let ticks_per_frame = SCRIPT_FPS / FPS;
    for demo in demos.iter().filter(|d| only.as_deref().map_or(true, |n| n == d.name)) {
        let opts = RenderOptions { scale: SCALE * RES, keyboard: demo.keyboard, ..Default::default() };
        let mut cfg = MoodConfig { rgb: demo.rgb, ..Default::default() };
        if let Some(s) = demo.sleep_after {
            cfg.sleep_after = s;
        }
        let bg = backdrop(demo.backdrop.0, demo.backdrop.1);
        let dir = root.join(demo.name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let skin = (demo.skin)();
        let mut pet = Pet::new(7);
        // Settle into the starting pose before recording.
        let first = (demo.step)(&mut Pet::new(7), Tick { prev: -1.0, now: 0.0 });
        for _ in 0..(FPS as usize * SUBSTEPS) {
            pet.update(dt, &first.input, &skin, &cfg);
        }
        let frames = (demo.ticks as f32 / ticks_per_frame).round() as usize;
        for i in 0..frames {
            let now = i as f32 * ticks_per_frame;
            let tick = Tick { prev: if i == 0 { -1.0 } else { now - ticks_per_frame }, now };
            let frame = (demo.step)(&mut pet, tick);
            for _ in 0..SUBSTEPS {
                pet.update(dt, &frame.input, &skin, &cfg);
            }
            let mut pm = bg.clone();
            let drawn = renderer.render(pet.pose(), &skin, &opts);
            let at = frame.pet_at * RES;
            let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() };
            pm.draw_pixmap(0, 0, drawn.as_ref(), &paint, Transform::from_translate(at.x, at.y), None);
            if let Some(p) = frame.pointer {
                draw_cursor(&mut pm, p);
            }
            pm.save_png(dir.join(format!("f{i:04}.png"))).unwrap();
        }
        println!("wrote out/demo/{}/ ({} frames at {} fps, {})", demo.name, frames, FPS, skin.name);
    }
}
