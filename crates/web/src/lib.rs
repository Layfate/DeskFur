//! DeskFur in the browser: the real pet, rig and renderer behind a tiny C ABI, compiled to
//! `wasm32-unknown-unknown` for the website's live demos. No wasm-bindgen: the page calls these
//! functions directly and copies the RGBA frame into a `<canvas>`.
//!
//! Build: `cargo build -p deskfur-web --release --target wasm32-unknown-unknown`
//!
//! Each `<canvas>` gets its own instance (a handle). Strings go in through [`df_alloc`].

use std::cell::RefCell;

use deskfur_core::config::KeyboardTheme;
use deskfur_core::geom::pt;
use deskfur_core::keymap::{key_from_set1, label_from_set1};
use deskfur_core::render::pixel_size;
use deskfur_core::skin::{self, Skin};
use deskfur_core::species::{self, Species};
use deskfur_core::{FrameInput, InputEvent, MoodConfig, MouseButton, Pet, RenderOptions, Renderer};

struct Instance {
    pet: Pet,
    skin: Skin,
    renderer: Renderer,
    opts: RenderOptions,
    cfg: MoodConfig,
    /// The last frame, straight (not premultiplied) RGBA for `ImageData`.
    rgba: Vec<u8>,
    width: u32,
    height: u32,
}

thread_local! {
    static INSTANCES: RefCell<Vec<Instance>> = const { RefCell::new(Vec::new()) };
}

fn with<R>(h: u32, f: impl FnOnce(&mut Instance) -> R) -> Option<R> {
    INSTANCES.with(|v| v.borrow_mut().get_mut(h as usize).map(f))
}

fn species_at(i: u32) -> Species {
    species::ALL.get(i as usize).copied().unwrap_or(Species::Corgi)
}

/// Reserves `len` bytes for the page to write a string into.
#[no_mangle]
pub extern "C" fn df_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Frees memory from [`df_alloc`].
///
/// # Safety
/// `ptr` and `len` must come from one `df_alloc` call.
#[no_mangle]
pub unsafe extern "C" fn df_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        drop(Vec::from_raw_parts(ptr, 0, len.max(1)));
    }
}

/// Number of species (`df_species_name` gives their names).
#[no_mangle]
pub extern "C" fn df_species_count() -> u32 {
    species::ALL.len() as u32
}

/// A new pet of species `i` (index into the menu order) drawn at `scale` pixels per unit.
#[no_mangle]
pub extern "C" fn df_new(i: u32, scale: f32, seed: u32) -> u32 {
    let skin = skin::species_default(species_at(i));
    let inst = Instance {
        pet: Pet::new(seed),
        skin,
        renderer: Renderer::new(scale),
        opts: RenderOptions { scale, ..Default::default() },
        cfg: MoodConfig { sleep: false, ..Default::default() },
        rgba: Vec::new(),
        width: 0,
        height: 0,
    };
    INSTANCES.with(|v| {
        let mut v = v.borrow_mut();
        v.push(inst);
        (v.len() - 1) as u32
    })
}

#[no_mangle]
pub extern "C" fn df_set_species(h: u32, i: u32) {
    with(h, |s| s.skin = skin::species_default(species_at(i)));
}

/// Coat `j` of species `i`, in the app's menu order (0 is the species' default coat).
#[no_mangle]
pub extern "C" fn df_set_coat(h: u32, i: u32, j: u32) {
    let coats = skin::coats_of(species_at(i));
    let make = coats.get(j as usize).or(coats.first()).map(|(_, f)| *f);
    with(h, |s| s.skin = make.map_or_else(|| skin::species_default(species_at(i)), |f| f()));
}

/// Number of coats species `i` has.
#[no_mangle]
pub extern "C" fn df_coat_count(i: u32) -> u32 {
    skin::coats_of(species_at(i)).len() as u32
}

#[no_mangle]
pub extern "C" fn df_set_scale(h: u32, scale: f32) {
    with(h, |s| s.opts.scale = scale.clamp(0.2, 6.0));
}

#[no_mangle]
pub extern "C" fn df_set_keyboard(h: u32, i: u32) {
    with(h, |s| s.opts.keyboard = KeyboardTheme::ALL.get(i as usize).copied().unwrap_or(KeyboardTheme::Cream));
}

/// Turns the keyboard's RGB lighting on (1) or off (0). It fades rather than switching.
#[no_mangle]
pub extern "C" fn df_set_rgb(h: u32, on: u32) {
    with(h, |s| s.cfg.rgb = on != 0);
}

/// Naps after `seconds` without input (0 = never).
#[no_mangle]
pub extern "C" fn df_set_nap(h: u32, seconds: f32) {
    with(h, |s| {
        s.cfg.sleep = seconds > 0.0;
        s.cfg.sleep_after = seconds.max(0.5) as f64;
    });
}

/// A key in PC scan code set 1 (`e0` for extended keys). Shows the keycap pop-up on a press.
#[no_mangle]
pub extern "C" fn df_key(h: u32, make: u32, e0: u32, down: u32) {
    let (make, e0) = (make as u16, e0 != 0);
    let Some(id) = key_from_set1(make, e0) else { return };
    with(h, |s| {
        if down != 0 {
            s.pet.handle(InputEvent::KeyDown(id));
            if let Some(label) = label_from_set1(make, e0) {
                s.pet.show_key(id, label);
            }
        } else {
            s.pet.handle(InputEvent::KeyUp(id));
        }
    });
}

#[no_mangle]
pub extern "C" fn df_mouse_move(h: u32, dx: f32, dy: f32) {
    with(h, |s| s.pet.handle(InputEvent::MouseMove { dx, dy }));
}

/// 0 = left, 1 = right, 2 = middle.
#[no_mangle]
pub extern "C" fn df_mouse_button(h: u32, button: u32, down: u32) {
    let button = match button {
        1 => MouseButton::Right,
        2 => MouseButton::Middle,
        _ => MouseButton::Left,
    };
    with(h, |s| s.pet.handle(InputEvent::MouseButton { button, down: down != 0 }));
}

/// A pat on the head (a click on it).
#[no_mangle]
pub extern "C" fn df_boop(h: u32) {
    with(h, |s| s.pet.boop());
}

#[no_mangle]
pub extern "C" fn df_wave(h: u32) {
    with(h, |s| s.pet.wave());
}

#[no_mangle]
pub extern "C" fn df_release_all(h: u32) {
    with(h, |s| s.pet.handle(InputEvent::ReleaseAll));
}

/// True when canvas point (x, y), in canvas units, is on the pet's head.
#[no_mangle]
pub extern "C" fn df_head_hit(h: u32, x: f32, y: f32) -> u32 {
    with(h, |s| s.pet.head_hit(pt(x, y), &s.skin) as u32).unwrap_or(0)
}

/// Shows the song bubble. The text at `ptr` is UTF-8 "title\nartist".
///
/// # Safety
/// `ptr` must point to `len` readable bytes (from [`df_alloc`]).
#[no_mangle]
pub unsafe extern "C" fn df_song(h: u32, ptr: *const u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let bytes = std::slice::from_raw_parts(ptr, len);
    let text = String::from_utf8_lossy(bytes);
    let (title, artist) = text.split_once('\n').unwrap_or((&text, ""));
    with(h, |s| s.pet.show_song(title, artist));
}

/// Steps the pet by `dt` seconds and renders a frame. The cursor is in canvas units
/// (`has_cursor` 0 when it is outside the page); the screen point is 0..1 each way.
/// Returns a pointer to `df_width × df_height` straight RGBA pixels.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn df_frame(
    h: u32,
    dt: f32,
    cx: f32,
    cy: f32,
    has_cursor: u32,
    sx: f32,
    sy: f32,
    dragging: u32,
    vx: f32,
    vy: f32,
    music: u32,
) -> *const u8 {
    with(h, |s| {
        let input = FrameInput {
            cursor: (has_cursor != 0).then(|| pt(cx, cy)),
            cursor_screen: (has_cursor != 0).then(|| pt(sx.clamp(0.0, 1.0), sy.clamp(0.0, 1.0))),
            dragging: dragging != 0,
            drag_velocity: pt(vx, vy),
            music: music != 0,
        };
        s.pet.update(dt, &input, &s.skin, &s.cfg);
        let pm = s.renderer.render(s.pet.pose(), &s.skin, &s.opts);
        let (w, hgt) = pixel_size(s.opts.scale);
        s.width = w;
        s.height = hgt;
        s.rgba.resize((w * hgt * 4) as usize, 0);
        demultiply_into(pm.data(), &mut s.rgba);
        s.rgba.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

/// Premultiplied RGBA (tiny-skia) to straight RGBA (`ImageData`). Most of the canvas is fully
/// transparent or fully opaque, so those skip the division: this was a fifth of every frame.
fn demultiply_into(src: &[u8], dst: &mut [u8]) {
    for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
        match s[3] {
            0 => d.copy_from_slice(&[0, 0, 0, 0]),
            255 => d.copy_from_slice(s),
            a => {
                let a32 = a as u32;
                let un = |c: u8| ((c as u32 * 255 + a32 / 2) / a32).min(255) as u8;
                d.copy_from_slice(&[un(s[0]), un(s[1]), un(s[2]), a]);
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn df_width(h: u32) -> u32 {
    with(h, |s| s.width).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn df_height(h: u32) -> u32 {
    with(h, |s| s.height).unwrap_or(0)
}

/// The pet's current mood as a small number (0 idle, see `Mood`), for page captions.
#[no_mangle]
pub extern "C" fn df_mood(h: u32) -> u32 {
    with(h, |s| s.pet.mood() as u32).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_every_species() {
        for i in 0..df_species_count() {
            let h = df_new(i, 0.5, 1);
            let p = df_frame(h, 1.0 / 30.0, 100.0, 100.0, 1, 0.5, 0.5, 0, 0.0, 0.0, 1);
            assert!(!p.is_null());
            assert_eq!((df_width(h), df_height(h)), pixel_size(0.5));
        }
    }

    #[test]
    fn fast_demultiply_matches_tiny_skia() {
        let mut r = Renderer::new(1.0);
        let pm = r.render(&deskfur_core::Pose::neutral(), &skin::species_default(Species::Corgi), &RenderOptions::default());
        let mut out = vec![0; pm.data().len()];
        demultiply_into(pm.data(), &mut out);
        let mut edges = 0;
        for (px, d) in pm.pixels().iter().zip(out.chunks_exact(4)) {
            let c = px.demultiply();
            let want = [c.red(), c.green(), c.blue(), c.alpha()];
            for k in 0..4 {
                assert!((want[k] as i32 - d[k] as i32).abs() <= 1, "{want:?} vs {d:?}");
            }
            edges += (c.alpha() > 0 && c.alpha() < 255) as u32;
        }
        assert!(edges > 100, "the frame has anti-aliased edges to check");
    }
}
