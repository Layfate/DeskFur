//! Renders an HD showcase video of DeskFur from the real animation code: six short scenes
//! (typing, the mouse, petting and zoomies, being picked up, a nap, and the whole crew), each
//! with a different pet, on the same soft studio backdrop as the README GIFs.
//!
//! It writes raw RGBA frames (1920 x 1200, 30 fps) to stdout, to pipe into ffmpeg:
//!
//!   cargo run --release -p deskfur-core --example demo_video |
//!     ffmpeg -f rawvideo -pix_fmt rgba -s 1920x1200 -r 30 -i - -c:v libx264 -pix_fmt yuv420p demo.mp4
//!
//! With `--timeline` it only prints the scenes (`scene <name> <first frame> <frames> <caption>`),
//! for adding captions at the right times.

use std::io::{BufWriter, Write};

use deskfur_core::geom::{pt, Pt};
use deskfur_core::keymap::{key_from_set1, label_from_set1};
use deskfur_core::skin::{self, Skin};
use deskfur_core::tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect, SpreadMode, Stroke,
    Transform,
};
use deskfur_core::{FrameInput, InputEvent, MoodConfig, MouseButton, Pet, RenderOptions, Renderer};

const W: u32 = 1920;
const H: u32 = 1200;
const FPS: f32 = 30.0;
/// Simulation steps per frame, so the springs move as smoothly as in the app.
const SUBSTEPS: usize = 4;
/// Pixels per canvas unit for the single dog (the canvas is 360 x 340 units).
const SCALE: f32 = 3.2;
/// Where the single dog's canvas sits in the frame, centred with room for a caption below.
const HOME: Pt = pt((W as f32 - 360.0 * SCALE) / 2.0, 6.0);
/// Frames of fade at each end of a scene.
const FADE: usize = 9;

/// The soft studio backdrop: light grey-green at the top left, a little deeper at the
/// bottom right, with a gentle glow behind the dog.
fn backdrop() -> Pixmap {
    let mut bg = Pixmap::new(W, H).unwrap();
    let rect = Rect::from_xywh(0.0, 0.0, W as f32, H as f32).unwrap();
    let base = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(W as f32, H as f32),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(0xDD, 0xE2, 0xDC, 255)),
            GradientStop::new(1.0, Color::from_rgba8(0xB3, 0xBA, 0xB5, 255)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap();
    bg.fill_rect(rect, &Paint { shader: base, ..Paint::default() }, Transform::identity(), None);
    let glow = RadialGradient::new(
        Point::from_xy(W as f32 * 0.5, H as f32 * 0.42),
        Point::from_xy(W as f32 * 0.5, H as f32 * 0.42),
        W as f32 * 0.5,
        vec![GradientStop::new(0.0, Color::from_rgba8(255, 255, 255, 80)), GradientStop::new(1.0, Color::from_rgba8(255, 255, 255, 0))],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap();
    bg.fill_rect(rect, &Paint { shader: glow, ..Paint::default() }, Transform::identity(), None);
    bg
}

/// A standard arrow pointer with its tip at `tip` (pixels).
fn draw_cursor(pm: &mut Pixmap, tip: Pt, alpha: f32) {
    const K: f32 = 2.6;
    let pts = [(0.0, 0.0), (0.0, 17.0), (4.2, 13.2), (7.0, 19.6), (9.8, 18.4), (7.1, 12.2), (12.4, 12.2)];
    let mut pb = PathBuilder::new();
    for (i, &(x, y)) in pts.iter().enumerate() {
        let (x, y) = (tip.x + x * K, tip.y + y * K);
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    pb.close();
    let path = pb.finish().unwrap();
    let a = (alpha.clamp(0.0, 1.0) * 255.0) as u8;
    let mut black = Paint::default();
    black.set_color_rgba8(0x14, 0x14, 0x16, a);
    black.anti_alias = true;
    let mut white = Paint::default();
    white.set_color_rgba8(255, 255, 255, a);
    white.anti_alias = true;
    let stroke = Stroke { width: 2.2 * K, line_join: deskfur_core::tiny_skia::LineJoin::Round, ..Stroke::default() };
    pm.stroke_path(&path, &white, &stroke, Transform::identity(), None);
    pm.fill_path(&path, &black, FillRule::Winding, Transform::identity(), None);
}

/// Set-1 scan code of a character typed in the demo.
fn scan(c: char) -> u16 {
    let rows: [(&str, u16); 3] = [("qwertyuiop", 0x10), ("asdfghjkl", 0x1E), ("zxcvbnm", 0x2C)];
    match c {
        ' ' => 0x39,
        '\u{8}' => 0x0E, // Backspace
        '\n' => 0x1C,    // Enter
        _ => rows.iter().find_map(|(row, base)| row.find(c).map(|i| base + i as u16)).expect("demo character"),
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

fn click(pet: &mut Pet, button: MouseButton, down: bool) {
    pet.handle(InputEvent::MouseButton { button, down });
}

/// One frame of a single-dog scene: what the dog is told, where the pointer is drawn, and
/// where the dog's canvas sits (it moves while it is carried).
struct Frame {
    input: FrameInput,
    pointer: Option<Pt>,
    dog_at: Pt,
}

/// The pointer at `px` (pixels) with the dog at its home spot. The whole frame stands in
/// for the screen, so the dog's mouse slides around its pad as the pointer moves.
fn at(px: Pt) -> Frame {
    Frame {
        input: FrameInput {
            cursor: Some((px - HOME) * (1.0 / SCALE)),
            cursor_screen: Some(pt(px.x / W as f32, px.y / H as f32)),
            ..Default::default()
        },
        pointer: Some(px),
        dog_at: HOME,
    }
}

/// The head, in frame pixels, for a dog at its home spot.
fn head() -> Pt {
    pt(219.0, 148.0) * SCALE + HOME
}

/// Per-scene state that isn't in the pet: the carried dog's position and drag velocity.
#[derive(Default)]
struct Carry {
    dog_at: Option<Pt>,
    velocity: Pt,
}

/// Types a phrase, puzzles over three quick Backspaces, then a fast burst.
fn typing(pet: &mut Pet, i: usize, _: &mut Carry) -> Frame {
    let mut script: Vec<(usize, char)> = Vec::new();
    for (k, c) in "hello corgi".chars().enumerate() {
        script.push((14 + k * 5, c));
    }
    script.extend([(84, '\u{8}'), (89, '\u{8}'), (94, '\u{8}')]);
    for (k, c) in "the quick brown fox".chars().enumerate() {
        script.push((148 + k * 2, c));
    }
    script.push((188, '\n'));
    for &(f, c) in &script {
        if i == f {
            press(pet, c);
        }
        if i == f + 2 {
            release(pet, c);
        }
    }
    at(pt(1700.0, 150.0))
}

/// Gliding the pointer around, a few clicks, a fast shake (it chases), then a wave.
fn mouse(pet: &mut Pet, i: usize, _: &mut Carry) -> Frame {
    let px = if (96..=122).contains(&i) {
        // A quick side-to-side shake across the top of the frame.
        let u = (i - 96) as f32;
        pt(960.0 + 620.0 * (u * 1.3).sin(), 170.0 + 40.0 * (u * 0.7).cos())
    } else {
        let t = i as f32 / 150.0 * std::f32::consts::TAU;
        pt(960.0 + 760.0 * t.sin(), 170.0 + 70.0 * (2.0 * t).sin() + 25.0 * t.cos())
    };
    match i {
        30 | 37 => click(pet, MouseButton::Left, true),
        32 | 39 => click(pet, MouseButton::Left, false),
        62 => click(pet, MouseButton::Right, true),
        65 => click(pet, MouseButton::Right, false),
        134 => pet.wave(),
        _ => {}
    }
    at(px)
}

/// Petting the head back and forth (hearts), then clicking fast for zoomies.
fn petting(pet: &mut Pet, i: usize, _: &mut Carry) -> Frame {
    let rest = pt(1640.0, 200.0);
    let rub = head() + pt(96.0, -30.0);
    let px = match i {
        0..=14 => rest.lerp(rub, i as f32 / 14.0),
        15..=84 => head() + pt(96.0 * ((i - 15) as f32 * 0.36).cos(), -30.0 + 10.0 * ((i - 15) as f32 * 0.72).sin()),
        85..=97 => rub.lerp(rest, (i - 85) as f32 / 12.0),
        _ => rest,
    };
    if (102..=132).contains(&i) {
        // Ten quick clicks in a second.
        match (i - 102) % 3 {
            0 => click(pet, MouseButton::Left, true),
            1 => click(pet, MouseButton::Left, false),
            _ => {}
        }
    }
    at(px)
}

/// Picked up by the scruff, carried around (the desk drops away), then set back down.
fn pickup(_: &mut Pet, i: usize, carry: &mut Carry) -> Frame {
    let grab_canvas = pt(219.0, 182.0);
    let grab = grab_canvas * SCALE + HOME;
    let start = pt(1600.0, 240.0);
    let dt = 1.0 / FPS;
    carry.velocity = carry.velocity * (-dt * 6.0).exp();
    let (px, dragging) = match i {
        0..=22 => (start.lerp(grab, ease(i as f32 / 22.0)), false),
        23..=27 => (grab, false),
        28..=124 => {
            // Lift, swing left and right, and bring it home.
            let u = (i - 28) as f32 / 96.0;
            let lift = (u * std::f32::consts::PI).sin();
            let swing = (u * std::f32::consts::TAU * 1.5).sin() * (1.0 - (2.0 * u - 1.0).abs().powf(3.0));
            (grab + pt(420.0 * swing, -70.0 * lift), true)
        }
        _ => {
            let u = ((i - 125) as f32 / 20.0).min(1.0);
            (grab.lerp(start, ease(u)), false)
        }
    };
    let dog_at = if dragging { px - grab + HOME } else { HOME };
    if dragging {
        let prev = carry.dog_at.unwrap_or(HOME);
        let raw = (dog_at - prev) * (1.0 / (dt * SCALE));
        carry.velocity = carry.velocity.lerp(raw.clamp_len(4000.0), 0.5);
    }
    carry.dog_at = Some(dog_at);
    Frame {
        input: FrameInput {
            cursor: Some((px - dog_at) * (1.0 / SCALE)),
            cursor_screen: Some(pt(px.x / W as f32, px.y / H as f32)),
            dragging,
            drag_velocity: carry.velocity,
            music: false,
        },
        pointer: Some(px),
        dog_at,
    }
}

/// Nobody around: a yawn, then a nap (the nap delay is shortened for the video).
fn nap(_: &mut Pet, _: usize, _: &mut Carry) -> Frame {
    Frame { input: FrameInput::default(), pointer: None, dog_at: HOME }
}

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

type Step = fn(&mut Pet, usize, &mut Carry) -> Frame;

struct Scene {
    name: &'static str,
    caption: &'static str,
    skin: fn() -> Skin,
    frames: usize,
    step: Step,
    sleep_after: Option<f64>,
}

fn fade(i: usize, n: usize) -> f32 {
    let a = ((i + 1) as f32 / FADE as f32).min(1.0);
    let b = ((n - i) as f32 / FADE as f32).min(1.0);
    ease(a.min(b))
}

fn emit(out: &mut impl Write, pm: &Pixmap) {
    // The backdrop is opaque, so premultiplied RGBA is plain RGBA here.
    out.write_all(pm.data()).unwrap();
}

fn main() {
    let scenes = [
        Scene { name: "typing", caption: "Copies every key you type", skin: skin::corgi, frames: 200, step: typing, sleep_after: None },
        Scene { name: "mouse", caption: "Moves its mouse along with yours", skin: deskfur_core::coats::cat_orange, frames: 165, step: mouse, sleep_after: None },
        Scene { name: "pet", caption: "Pet it, or click fast for zoomies", skin: deskfur_core::coats::bunny, frames: 170, step: petting, sleep_after: None },
        Scene { name: "pickup", caption: "Pick it up and it drops its desk", skin: deskfur_core::coats::fox, frames: 170, step: pickup, sleep_after: None },
        Scene { name: "nap", caption: "Yawns, then naps while you're away", skin: deskfur_core::coats::capybara, frames: 200, step: nap, sleep_after: Some(1.6) },
    ];
    let coats_frames = 120;
    let coats_caption = "Eleven pets, five colours each";

    let mut start = 0;
    for scene in &scenes {
        eprintln!("scene {} {} {} {}", scene.name, start, scene.frames, scene.caption);
        start += scene.frames;
    }
    eprintln!("scene coats {start} {coats_frames} {coats_caption}");
    if std::env::args().any(|a| a == "--timeline") {
        return;
    }

    let bg = backdrop();
    let stdout = std::io::stdout();
    let mut out = BufWriter::with_capacity(1 << 22, stdout.lock());
    let mut renderer = Renderer::new(SCALE);
    let opts = RenderOptions { scale: SCALE, ..Default::default() };
    let dt = 1.0 / (FPS * SUBSTEPS as f32);
    let mut frame_no = 0usize;

    for scene in &scenes {
        let skin = (scene.skin)();
        let mut cfg = MoodConfig::default();
        if let Some(s) = scene.sleep_after {
            cfg.sleep_after = s;
        }
        let mut pet = Pet::new(7);
        let mut carry = Carry::default();
        // Settle into the starting pose before recording.
        let first = (scene.step)(&mut Pet::new(7), 0, &mut Carry::default());
        for _ in 0..(FPS as usize * SUBSTEPS) {
            pet.update(dt, &first.input, &skin, &cfg);
        }
        for i in 0..scene.frames {
            let frame = (scene.step)(&mut pet, i, &mut carry);
            for _ in 0..SUBSTEPS {
                pet.update(dt, &frame.input, &skin, &cfg);
            }
            let alpha = fade(i, scene.frames);
            let mut pm = bg.clone();
            let dog = renderer.render(pet.pose(), &skin, &opts);
            let paint = PixmapPaint { opacity: alpha, ..PixmapPaint::default() };
            pm.draw_pixmap(frame.dog_at.x.round() as i32, frame.dog_at.y.round() as i32, dog.as_ref(), &paint, Transform::identity(), None);
            if let Some(p) = frame.pointer {
                draw_cursor(&mut pm, p, alpha);
            }
            emit(&mut out, &pm);
        }
        frame_no += scene.frames;
    }

    // The whole crew in two rows (six, then five), looking up at the pointer, waving one after
    // another.
    let small = 1.06;
    let coats: Vec<Skin> = deskfur_core::species::ALL.iter().map(|s| skin::species_default(*s)).collect();
    // Space the pets by what is drawn (pet, desk and pad span about x 55..300 of the canvas),
    // not by the canvas, so each row is evenly spread; their canvases may overlap.
    let drawn_mid = 180.0;
    let per_row = 6;
    let spots: Vec<Pt> = (0..coats.len())
        .map(|k| {
            let (row, i) = (k / per_row, k % per_row);
            let n = if row == 0 { per_row.min(coats.len()) } else { coats.len() - per_row };
            let margin = 70.0;
            let x = margin + (W as f32 - 2.0 * margin) * (i as f32 + 0.5) / n as f32;
            pt(x - drawn_mid * small, 50.0 + row as f32 * 370.0 * small)
        })
        .collect();
    let mut pets: Vec<Pet> = (0..coats.len()).map(|k| Pet::new(11 + k as u32)).collect();
    let mut renderers: Vec<Renderer> = (0..coats.len()).map(|_| Renderer::new(small)).collect();
    let small_opts = RenderOptions { scale: small, ..Default::default() };
    let cfg = MoodConfig::default();
    let pointer_at = |i: usize| pt(960.0 + 520.0 * (i as f32 / coats_frames as f32 * std::f32::consts::TAU).sin(), 150.0);
    for _ in 0..(FPS as usize * SUBSTEPS) {
        for (k, pet) in pets.iter_mut().enumerate() {
            let p = pointer_at(0);
            let input = FrameInput { cursor: Some((p - spots[k]) * (1.0 / small)), cursor_screen: Some(pt(p.x / W as f32, p.y / H as f32)), ..Default::default() };
            pet.update(dt, &input, &coats[k], &cfg);
        }
    }
    for i in 0..coats_frames {
        let p = pointer_at(i);
        let alpha = fade(i, coats_frames);
        let mut pm = bg.clone();
        for (k, pet) in pets.iter_mut().enumerate() {
            if i == 20 + k * 9 {
                pet.wave();
            }
            let input = FrameInput { cursor: Some((p - spots[k]) * (1.0 / small)), cursor_screen: Some(pt(p.x / W as f32, p.y / H as f32)), ..Default::default() };
            for _ in 0..SUBSTEPS {
                pet.update(dt, &input, &coats[k], &cfg);
            }
            let dog = renderers[k].render(pet.pose(), &coats[k], &small_opts);
            let paint = PixmapPaint { opacity: alpha, ..PixmapPaint::default() };
            pm.draw_pixmap(spots[k].x.round() as i32, spots[k].y.round() as i32, dog.as_ref(), &paint, Transform::identity(), None);
        }
        draw_cursor(&mut pm, p, alpha);
        emit(&mut out, &pm);
    }
    frame_no += coats_frames;
    out.flush().unwrap();
    eprintln!("done {frame_no} frames {W}x{H} @ {FPS} fps");
}
