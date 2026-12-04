//! The Linux app: an override-redirect, 32-bit ARGB X11 window for the pet (it also runs
//! under XWayland), XInput2 raw events for the keys and clicks typed anywhere (or the kernel's
//! evdev devices on Wayland), DeskFur's own popup menu, and the shared [`AppCore`].
//!
//! One thread waits for X events and sends them, together with evdev input, Now Playing and
//! "wake" messages from a second copy, through one channel to the main thread, which also
//! paces the frames.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use deskfur_core::app::{opaque_rects, to_bgra, AppCore, Effect, PlatformInfo, Track, STREAM_GREEN};
use deskfur_core::geom::{pt, Pt};
use deskfur_core::keymap::{key_from_linux, label_from_linux, KEY_COUNT};
use deskfur_core::render::pixel_size;
use deskfur_core::{FrameInput, MouseButton, WEBSITE};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xinput::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{CURRENT_TIME, NONE};

use crate::menu::{Bounds, Menu, MenuKey, Outcome};
use crate::mpris::NowPlaying;
use crate::text::Text;
use crate::{evdev, instance, shell};

/// Everything the main thread waits for.
pub(crate) enum Msg {
    X(Event),
    XClosed,
    /// evdev (Wayland): a key with its `KEY_*` code.
    Key { code: u16, down: bool },
    Button { button: MouseButton, down: bool },
    Motion { dx: f32, dy: f32 },
    Wheel,
    Track(Option<Track>),
    /// A second copy of DeskFur was started.
    Wake,
    Import(PathBuf),
}

type Rects = Vec<(i16, i16, u16, u16)>;

// X11 key codes (evdev code + 8) the menu understands.
const XK_ESCAPE: u8 = 9;
const XK_RETURN: u8 = 36;
const XK_KP_ENTER: u8 = 104;
const XK_UP: u8 = 111;
const XK_LEFT: u8 = 113;
const XK_RIGHT: u8 = 114;
const XK_DOWN: u8 = 116;

/// Clicks this close in time and space count as a double-click.
const DOUBLE_CLICK_SECS: f64 = 0.45;

struct Atoms {
    utf8_string: Atom,
    net_wm_name: Atom,
    net_wm_window_type: Atom,
    net_wm_window_type_utility: Atom,
    net_wm_window_type_popup_menu: Atom,
    net_workarea: Atom,
    cm_owner: Atom,
    clipboard: Atom,
    deskfur_clip: Atom,
}

fn intern(conn: &RustConnection, name: &str) -> Atom {
    conn.intern_atom(false, name.as_bytes()).ok().and_then(|c| c.reply().ok()).map(|r| r.atom).unwrap_or(NONE)
}

/// The X server connection and what we learned about it.
struct X {
    conn: Arc<RustConnection>,
    root: Window,
    root_visual: Visualid,
    root_depth: u8,
    black: u32,
    screen_w: u16,
    screen_h: u16,
    /// A 32-bit visual and its colormap, for windows with real transparency.
    argb: Option<(Visualid, Colormap)>,
    msb_first: bool,
    has_shape: bool,
    atoms: Atoms,
}

impl X {
    fn depth(&self) -> u8 {
        if self.argb.is_some() {
            32
        } else {
            self.root_depth
        }
    }

    /// A borderless, override-redirect window (the window manager leaves it alone).
    fn create_window(&self, b: Bounds, events: EventMask, popup: bool) -> Option<(Window, Gcontext)> {
        let c = &*self.conn;
        let win = c.generate_id().ok()?;
        let aux = CreateWindowAux::new().override_redirect(1).event_mask(events).border_pixel(0);
        let (depth, visual, aux) = match self.argb {
            Some((v, cmap)) => (32, v, aux.background_pixel(0).colormap(cmap)),
            None => (x11rb::COPY_DEPTH_FROM_PARENT, self.root_visual, aux.background_pixel(self.black)),
        };
        c.create_window(depth, win, self.root, b.x as i16, b.y as i16, b.w.max(1) as u16, b.h.max(1) as u16, 0, WindowClass::INPUT_OUTPUT, visual, &aux)
            .ok()?;
        let _ = c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, b"deskfur\0DeskFur\0");
        let _ = c.change_property8(PropMode::REPLACE, win, self.atoms.net_wm_name, self.atoms.utf8_string, b"DeskFur");
        let kind = if popup { self.atoms.net_wm_window_type_popup_menu } else { self.atoms.net_wm_window_type_utility };
        let _ = c.change_property32(PropMode::REPLACE, win, self.atoms.net_wm_window_type, AtomEnum::ATOM, &[kind]);
        let gc = c.generate_id().ok()?;
        c.create_gc(gc, win, &CreateGCAux::new().graphics_exposures(0)).ok()?;
        Some((win, gc))
    }

    /// Uploads BGRA pixels, split into requests the server accepts.
    fn put(&self, win: Window, gc: Gcontext, w: u16, h: u16, bgra: &[u8]) {
        let c = &*self.conn;
        let stride = w as usize * 4;
        if stride == 0 {
            return;
        }
        let max_rows = ((c.maximum_request_bytes().saturating_sub(64)) / stride).clamp(1, h.max(1) as usize);
        let mut y = 0usize;
        while y < h as usize {
            let rows = max_rows.min(h as usize - y);
            let data = &bgra[y * stride..(y + rows) * stride];
            let _ = c.put_image(ImageFormat::Z_PIXMAP, win, gc, w, rows as u16, 0, y as i16, 0, self.depth(), data);
            y += rows;
        }
    }

    /// Sets a window's input or bounding shape; `None` resets it to the whole window.
    fn shape(&self, win: Window, kind: shape::SK, rects: Option<&Rects>) {
        if !self.has_shape {
            return;
        }
        let c = &*self.conn;
        match rects {
            Some(r) => {
                let list: Vec<Rectangle> = r.iter().map(|&(x, y, width, height)| Rectangle { x, y, width, height }).collect();
                let _ = c.shape_rectangles(shape::SO::SET, kind, ClipOrdering::UNSORTED, win, 0, 0, &list);
            }
            None => {
                let _ = c.shape_mask(shape::SO::SET, kind, win, 0, 0, NONE);
            }
        }
    }

    fn compositing(&self) -> bool {
        self.atoms.cm_owner != NONE
            && self.conn.get_selection_owner(self.atoms.cm_owner).ok().and_then(|c| c.reply().ok()).is_some_and(|r| r.owner != NONE)
    }

    fn pointer(&self) -> Option<(i32, i32, KeyButMask)> {
        let r = self.conn.query_pointer(self.root).ok()?.reply().ok()?;
        Some((r.root_x as i32, r.root_y as i32, r.mask))
    }

    fn monitors(&self) -> (Vec<Bounds>, usize) {
        let whole = Bounds { x: 0, y: 0, w: self.screen_w as i32, h: self.screen_h as i32 };
        let list = self.conn.randr_get_monitors(self.root, true).ok().and_then(|c| c.reply().ok()).map(|r| r.monitors).unwrap_or_default();
        if list.is_empty() {
            return (vec![whole], 0);
        }
        let primary = list.iter().position(|m| m.primary).unwrap_or(0);
        (list.iter().map(|m| Bounds { x: m.x as i32, y: m.y as i32, w: m.width as i32, h: m.height as i32 }).collect(), primary)
    }

    /// `_NET_WORKAREA` of the first desktop: the screen minus panels and docks.
    fn workarea(&self) -> Option<Bounds> {
        let r = self.conn.get_property(false, self.root, self.atoms.net_workarea, AtomEnum::CARDINAL, 0, 4).ok()?.reply().ok()?;
        let v: Vec<u32> = r.value32()?.collect();
        (v.len() == 4 && v[2] > 0 && v[3] > 0).then(|| Bounds { x: v[0] as i32, y: v[1] as i32, w: v[2] as i32, h: v[3] as i32 })
    }

    /// Pixels per logical pixel, from `Xft.dpi` (what GNOME and KDE set for scaled displays).
    fn display_scale(&self) -> f32 {
        if let Some(s) = std::env::var("DESKFUR_SCALE").ok().and_then(|v| v.parse::<f32>().ok()) {
            return s.clamp(0.5, 4.0);
        }
        let dpi = x11rb::resource_manager::new_from_default(&*self.conn)
            .ok()
            .and_then(|db| db.get_string("Xft.dpi", "").and_then(|s| s.trim().parse::<f32>().ok()));
        (dpi.unwrap_or(96.0) / 96.0).clamp(0.75, 4.0)
    }
}

fn intersect(a: Bounds, b: Bounds) -> Option<Bounds> {
    let (x0, y0) = (a.x.max(b.x), a.y.max(b.y));
    let (x1, y1) = ((a.x + a.w).min(b.x + b.w), (a.y + a.h).min(b.y + b.h));
    (x1 > x0 && y1 > y0).then_some(Bounds { x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
}

struct Drag {
    grab: (i32, i32),
    start: (i32, i32),
    moved: bool,
    on_head: bool,
    last: (i32, i32),
    last_t: Instant,
}

struct OpenMenu {
    menu: Menu,
    windows: Vec<(Window, Gcontext, Bounds)>,
    drawn: u64,
}

struct App {
    x: X,
    core: AppCore,
    tx: Sender<Msg>,
    win: Window,
    gc: Gcontext,
    pos: (i32, i32),
    size: (i32, i32),
    scale: f32,
    buf: Vec<u8>,
    alpha: Vec<u8>,
    input_rects: Option<Rects>,
    bounding: Option<Rects>,
    bounding_set: bool,
    compositing: bool,
    transparent: bool,
    drag: Option<Drag>,
    drag_velocity: Pt,
    monitors: Vec<Bounds>,
    primary: usize,
    workarea: Option<Bounds>,
    last_monitors: f64,
    last_raise: f64,
    last_keycheck: f64,
    last_cm_check: f64,
    /// The X key code last seen for each mini-keyboard key (for stuck-key checks).
    key_code: [u8; KEY_COUNT],
    evdev: bool,
    media: Option<NowPlaying>,
    menu: Option<OpenMenu>,
    text: Text,
    clip_pending: Option<f64>,
    quit: bool,
}

impl App {
    fn render_scale(&self) -> f32 {
        self.core.render_scale(self.scale)
    }

    fn monitor_at(&self, p: (i32, i32)) -> Bounds {
        let m = self
            .monitors
            .iter()
            .copied()
            .find(|m| p.0 >= m.x && p.1 >= m.y && p.0 < m.x + m.w && p.1 < m.y + m.h)
            .unwrap_or(self.monitors[self.primary.min(self.monitors.len() - 1)]);
        self.workarea.and_then(|wa| intersect(m, wa)).unwrap_or(m)
    }

    fn default_pos(&self, w: i32, h: i32) -> (i32, i32) {
        let m = self.monitors[self.primary.min(self.monitors.len() - 1)];
        let wa = self.workarea.and_then(|wa| intersect(m, wa)).unwrap_or(m);
        (wa.x + wa.w - w - 12, wa.y + wa.h - h + h / 40)
    }

    fn visible(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        self.monitors.iter().any(|m| intersect(*m, Bounds { x: x + w / 4, y: y + h / 4, w: w / 2, h: h / 2 }).is_some())
    }

    fn move_window(&mut self, x: i32, y: i32) {
        self.pos = (x, y);
        let _ = self.x.conn.configure_window(self.win, &ConfigureWindowAux::new().x(x).y(y));
        let _ = self.x.conn.flush();
    }

    fn refresh_screens(&mut self) {
        let (m, p) = self.x.monitors();
        self.monitors = m;
        self.primary = p;
        self.workarea = self.x.workarea();
    }

    // ---- frames ----------------------------------------------------------------------------------

    fn frame(&mut self) {
        let t = self.core.secs();
        if t - self.last_monitors > 5.0 {
            self.last_monitors = t;
            self.refresh_screens();
        }
        if t - self.last_cm_check > 3.0 {
            self.last_cm_check = t;
            let c = self.x.compositing();
            if c != self.compositing {
                self.compositing = c;
                self.bounding = None;
            }
        }
        let rs = self.render_scale();
        let pointer = self.x.pointer();
        let cursor = pointer.map(|(x, y, _)| pt((x - self.pos.0) as f32 / rs, (y - self.pos.1) as f32 / rs));
        let cursor_screen = pointer.map(|(x, y, _)| {
            let m = self.monitors.iter().find(|m| x >= m.x && y >= m.y && x < m.x + m.w && y < m.y + m.h).copied().unwrap_or(self.monitors[0]);
            pt((x - m.x) as f32 / (m.w - 1).max(1) as f32, (y - m.y) as f32 / (m.h - 1).max(1) as f32)
        });
        self.drag_velocity = self.drag_velocity * (-0.016f32 * 6.0).exp();
        self.transparent = self.core.click_through_now(self.drag.is_some());
        if t - self.last_keycheck > 0.5 {
            self.last_keycheck = t;
            self.check_stuck_keys();
        }
        let input = FrameInput {
            cursor,
            cursor_screen,
            dragging: self.drag.as_ref().is_some_and(|d| d.moved),
            drag_velocity: self.drag_velocity,
            music: false,
        };
        self.core.frame(input);
        self.present();
        if t - self.last_raise > 2.0 && self.drag.is_none() && self.menu.is_none() {
            self.last_raise = t;
            if self.core.settings.always_on_top {
                let _ = self.x.conn.configure_window(self.win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
            }
        }
        if self.clip_pending.is_some_and(|deadline| t > deadline) {
            self.clip_pending = None;
            self.core.activate_text("");
        }
        let _ = self.x.conn.flush();
    }

    fn present(&mut self) {
        let rs = self.render_scale();
        let stream = self.core.settings.stream_mode;
        let pm = self.core.render(rs);
        let (w, h) = (pm.width() as i32, pm.height() as i32);
        let n = (w * h) as usize;
        self.buf.resize(n * 4, 0);
        self.alpha.resize(n, 0);
        to_bgra(pm.data(), &mut self.buf, stream.then_some(STREAM_GREEN));
        for (a, px) in self.alpha.iter_mut().zip(pm.data().chunks_exact(4)) {
            *a = px[3];
        }
        if self.x.msb_first {
            for px in self.buf.chunks_exact_mut(4) {
                px.reverse();
            }
        }
        if (w, h) != self.size {
            if self.size != (0, 0) {
                // Keep the pet's seat (bottom centre) in place when the size changes.
                self.pos = (self.pos.0 + (self.size.0 - w) / 2, self.pos.1 + (self.size.1 - h));
            }
            self.size = (w, h);
            let aux = ConfigureWindowAux::new().x(self.pos.0).y(self.pos.1).width(w as u32).height(h as u32);
            let _ = self.x.conn.configure_window(self.win, &aux);
            self.input_rects = None;
            self.bounding = None;
        }
        self.x.put(self.win, self.gc, w as u16, h as u16, &self.buf);

        let (wu, hu) = (w as usize, h as usize);
        let alpha = &self.alpha;
        let input: Rects = if self.transparent {
            Vec::new()
        } else if stream {
            vec![(0, 0, w as u16, h as u16)]
        } else {
            opaque_rects(|x, y| alpha[y * wu + x], wu, hu, 24)
        };
        if self.input_rects.as_ref() != Some(&input) {
            self.x.shape(self.win, shape::SK::INPUT, Some(&input));
            self.input_rects = Some(input);
        }
        // Without a compositor (or a 32-bit visual), cut the window to the pet's outline.
        let cut = !stream && (!self.compositing || self.x.argb.is_none());
        if cut {
            let outline = opaque_rects(|x, y| alpha[y * wu + x], wu, hu, 110);
            if self.bounding.as_ref() != Some(&outline) {
                self.x.shape(self.win, shape::SK::BOUNDING, Some(&outline));
                self.bounding = Some(outline);
                self.bounding_set = true;
            }
        } else if self.bounding_set {
            self.x.shape(self.win, shape::SK::BOUNDING, None);
            self.bounding_set = false;
            self.bounding = None;
        }
    }

    fn alpha_at(&self, x: i32, y: i32) -> u8 {
        let (lx, ly) = (x - self.pos.0, y - self.pos.1);
        if lx < 0 || ly < 0 || lx >= self.size.0 || ly >= self.size.1 {
            return 0;
        }
        self.alpha.get((ly * self.size.0 + lx) as usize).copied().unwrap_or(0)
    }

    fn check_stuck_keys(&mut self) {
        let stale = self.core.stale_keys();
        if stale.is_empty() {
            return;
        }
        let Some(keys) = self.x.conn.query_keymap().ok().and_then(|c| c.reply().ok()).map(|r| r.keys) else { return };
        for id in stale {
            let code = self.key_code[id.0 as usize];
            // With evdev input on Wayland, X may not see the key at all: trust evdev.
            let down = self.evdev || (code != 0 && keys[(code / 8) as usize] & (1 << (code % 8)) != 0);
            self.core.confirm_key(id, down);
        }
    }

    // ---- input -----------------------------------------------------------------------------------

    /// A key from either source, as an evdev `KEY_*` code.
    fn key(&mut self, code: u16, down: bool) {
        if let Some(id) = key_from_linux(code) {
            self.key_code[id.0 as usize] = (code + 8).min(255) as u8;
            self.core.key(id, down, label_from_linux(code));
        }
    }

    fn button(&mut self, button: MouseButton, down: bool) {
        self.core.mouse_button(button, down);
        if button == MouseButton::Left && down && self.transparent {
            if let Some((x, y, _)) = self.x.pointer() {
                let on_pet = self.alpha_at(x, y) > 24;
                let slop = (6.0 * self.scale) as i32;
                self.core.through_click(on_pet, (x, y), DOUBLE_CLICK_SECS, slop);
            }
        }
    }

    fn raw_motion(&mut self, e: &xinput::RawMotionEvent) {
        let (mut dx, mut dy) = (0.0, 0.0);
        let mut i = 0;
        for (word, bits) in e.valuator_mask.iter().enumerate() {
            for bit in 0..32 {
                if bits & (1 << bit) == 0 {
                    continue;
                }
                let axis = word * 32 + bit;
                if let Some(v) = e.axisvalues_raw.get(i) {
                    let f = v.integral as f32 + v.frac as f32 / 4_294_967_296.0;
                    match axis {
                        0 => dx = f,
                        1 => dy = f,
                        _ => {}
                    }
                }
                i += 1;
            }
        }
        self.core.mouse_move(dx, dy);
    }

    fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::X(e) => self.on_x(e),
            Msg::XClosed => self.quit = true,
            Msg::Key { code, down } => self.key(code, down),
            Msg::Button { button, down } => self.button(button, down),
            Msg::Motion { dx, dy } => self.core.mouse_move(dx, dy),
            Msg::Wheel => self.core.wheel(),
            Msg::Track(t) => {
                if self.core.wants_music() {
                    self.core.set_track(t);
                }
            }
            Msg::Wake => {
                self.core.wake();
                let c = (self.pos.0 + self.size.0 / 2, self.pos.1 + self.size.1 / 2);
                self.open_menu(c);
            }
            Msg::Import(path) => self.core.import_skin(&path),
        }
    }

    fn on_x(&mut self, e: Event) {
        if self.menu.is_some() && self.menu_event(&e) {
            return;
        }
        match e {
            Event::XinputRawKeyPress(e) if !self.evdev => self.key((e.detail as u16).saturating_sub(8), true),
            Event::XinputRawKeyRelease(e) if !self.evdev => self.key((e.detail as u16).saturating_sub(8), false),
            Event::XinputRawButtonPress(e) if !self.evdev => match e.detail {
                1 => self.button(MouseButton::Left, true),
                2 => self.button(MouseButton::Middle, true),
                3 => self.button(MouseButton::Right, true),
                4..=7 => self.core.wheel(),
                _ => {}
            },
            Event::XinputRawButtonRelease(e) if !self.evdev => match e.detail {
                1 => self.button(MouseButton::Left, false),
                2 => self.button(MouseButton::Middle, false),
                3 => self.button(MouseButton::Right, false),
                _ => {}
            },
            Event::XinputRawMotion(e) if !self.evdev => self.raw_motion(&e),
            Event::ButtonPress(e) if e.event == self.win && e.detail == 1 => {
                let (x, y) = (e.root_x as i32, e.root_y as i32);
                let rs = self.render_scale();
                let on_head = self.core.head_hit(pt((x - self.pos.0) as f32 / rs, (y - self.pos.1) as f32 / rs));
                self.drag = Some(Drag { grab: (x - self.pos.0, y - self.pos.1), start: (x, y), moved: false, on_head, last: (x, y), last_t: Instant::now() });
            }
            Event::MotionNotify(e) if e.event == self.win => {
                let (x, y) = (e.root_x as i32, e.root_y as i32);
                let lock = self.core.settings.lock_position;
                let rs = self.render_scale();
                let Some(d) = self.drag.as_mut() else { return };
                if !d.moved && !lock && (x - d.start.0).abs() + (y - d.start.1).abs() > 4 {
                    d.moved = true;
                }
                if d.moved {
                    let dt = d.last_t.elapsed().as_secs_f32();
                    if dt > 0.004 {
                        let v = pt((x - d.last.0) as f32, (y - d.last.1) as f32) * (1.0 / (dt * rs));
                        self.drag_velocity = self.drag_velocity.lerp(v.clamp_len(4000.0), 0.5);
                        d.last = (x, y);
                        d.last_t = Instant::now();
                    }
                    let to = (x - d.grab.0, y - d.grab.1);
                    self.move_window(to.0, to.1);
                }
            }
            Event::ButtonRelease(e) if e.event == self.win => match e.detail {
                1 => {
                    if let Some(d) = self.drag.take() {
                        if d.moved {
                            self.core.remember_position(self.pos.0, self.pos.1);
                        } else if d.on_head {
                            self.core.pet.boop();
                        }
                    }
                }
                3 => self.open_menu((e.root_x as i32, e.root_y as i32)),
                _ => {}
            },
            Event::SelectionNotify(e) if e.requestor == self.win && self.clip_pending.is_some() => {
                self.clip_pending = None;
                let text = if e.property == NONE {
                    String::new()
                } else {
                    let r = self.x.conn.get_property(true, self.win, e.property, AtomEnum::ANY, 0, 1 << 16).ok().and_then(|c| c.reply().ok());
                    r.map(|r| String::from_utf8_lossy(&r.value).into_owned()).unwrap_or_default()
                };
                self.core.activate_text(&text);
            }
            _ => {}
        }
    }

    // ---- menu ------------------------------------------------------------------------------------

    fn open_menu(&mut self, at: (i32, i32)) {
        self.close_menu();
        self.drag = None;
        self.core.autostart = shell::autostart_enabled();
        let items = self.core.menu();
        let screen = self.monitor_at(at);
        let menu = Menu::open(items, at, screen, self.scale, &self.text);
        self.menu = Some(OpenMenu { menu, windows: Vec::new(), drawn: u64::MAX });
        self.sync_menu();
        if let Some(&(w, _, _)) = self.menu.as_ref().and_then(|m| m.windows.first()) {
            let c = &*self.x.conn;
            let mask = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION;
            let _ = c.grab_pointer(true, w, mask, GrabMode::ASYNC, GrabMode::ASYNC, NONE, NONE, CURRENT_TIME).map(|c| c.reply());
            let _ = c.grab_keyboard(true, w, CURRENT_TIME, GrabMode::ASYNC, GrabMode::ASYNC).map(|c| c.reply());
        }
    }

    fn close_menu(&mut self) {
        let Some(om) = self.menu.take() else { return };
        let c = &*self.x.conn;
        let _ = c.ungrab_pointer(CURRENT_TIME);
        let _ = c.ungrab_keyboard(CURRENT_TIME);
        for (w, gc, _) in om.windows {
            let _ = c.free_gc(gc);
            let _ = c.destroy_window(w);
        }
        let _ = c.flush();
    }

    /// Gives every open menu level a window of the right size and draws them.
    fn sync_menu(&mut self) {
        let Some(om) = self.menu.as_mut() else { return };
        if om.drawn == om.menu.generation {
            return;
        }
        let c = &*self.x.conn;
        let events = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION | EventMask::KEY_PRESS;
        for (i, level) in om.menu.levels.iter().enumerate() {
            let b = level.bounds;
            if om.windows.get(i).is_some_and(|(_, _, wb)| *wb != b) {
                let (w, gc, _) = om.windows.remove(i);
                let _ = c.free_gc(gc);
                let _ = c.destroy_window(w);
            }
            if om.windows.len() <= i {
                if let Some((w, gc)) = self.x.create_window(b, events, true) {
                    let _ = c.map_window(w);
                    om.windows.insert(i, (w, gc, b));
                }
            }
        }
        while om.windows.len() > om.menu.levels.len() {
            if let Some((w, gc, _)) = om.windows.pop() {
                let _ = c.free_gc(gc);
                let _ = c.destroy_window(w);
            }
        }
        for (i, (w, gc, b)) in om.windows.iter().enumerate() {
            if let Some(pm) = om.menu.render(i, &self.text) {
                let mut buf = vec![0u8; pm.data().len()];
                to_bgra(pm.data(), &mut buf, None);
                if self.x.msb_first {
                    for px in buf.chunks_exact_mut(4) {
                        px.reverse();
                    }
                }
                self.x.put(*w, *gc, b.w as u16, b.h as u16, &buf);
                if self.x.argb.is_none() || !self.compositing {
                    let alpha: Vec<u8> = pm.data().chunks_exact(4).map(|p| p[3]).collect();
                    let (wu, hu) = (b.w as usize, b.h as usize);
                    self.x.shape(*w, shape::SK::BOUNDING, Some(&opaque_rects(|x, y| alpha[y * wu + x], wu, hu, 110)));
                }
            }
        }
        om.drawn = om.menu.generation;
        let _ = c.flush();
    }

    /// Routes pointer and key events to the open menu. Returns true if the event was used.
    fn menu_event(&mut self, e: &Event) -> bool {
        let Some(om) = self.menu.as_mut() else { return false };
        let text = &self.text;
        let outcome = match e {
            Event::MotionNotify(m) => {
                om.menu.motion((m.root_x as i32, m.root_y as i32), text);
                Outcome::Nothing
            }
            Event::ButtonPress(b) => om.menu.press((b.root_x as i32, b.root_y as i32)),
            Event::ButtonRelease(b) if b.detail == 1 || b.detail == 3 => om.menu.release((b.root_x as i32, b.root_y as i32), text),
            Event::ButtonRelease(_) => Outcome::Nothing,
            Event::KeyPress(k) => {
                let key = match k.detail {
                    XK_ESCAPE => Some(MenuKey::Escape),
                    XK_RETURN | XK_KP_ENTER => Some(MenuKey::Enter),
                    XK_UP => Some(MenuKey::Up),
                    XK_DOWN => Some(MenuKey::Down),
                    XK_LEFT => Some(MenuKey::Left),
                    XK_RIGHT => Some(MenuKey::Right),
                    _ => None,
                };
                match key {
                    Some(k) => om.menu.key(k, text),
                    None => Outcome::Nothing,
                }
            }
            _ => return false,
        };
        match outcome {
            Outcome::Nothing => self.sync_menu(),
            Outcome::Close => self.close_menu(),
            Outcome::Command(id) => {
                self.close_menu();
                self.core.command(id);
            }
        }
        true
    }

    // ---- effects ---------------------------------------------------------------------------------

    fn run_effects(&mut self) {
        for fx in self.core.take_effects() {
            match fx {
                Effect::ApplyStyles => {
                    self.transparent = self.core.click_through_now(self.drag.is_some());
                    self.input_rects = None;
                    self.bounding = None;
                    self.last_raise = 0.0;
                }
                Effect::Message { title, text, warning } => shell::message(&title, &text, warning),
                Effect::Upsell(what) => {
                    let text = format!(
                        "{what} is part of DeskFur Pro.\n\nPro is a one-time ₱199: all 11 pets, Now Playing headphones and every future pet.\n\nOpen the DeskFur website?"
                    );
                    std::thread::spawn(move || {
                        if shell::ask("DeskFur Pro", &text) {
                            shell::open(&format!("{WEBSITE}/#pricing"));
                        }
                    });
                }
                Effect::ImportSkin => {
                    let tx = self.tx.clone();
                    let dir = self.core.skins_dir.clone();
                    std::thread::spawn(move || match shell::pick_skin_file() {
                        shell::Picked::File(p) => {
                            let _ = tx.send(Msg::Import(p));
                        }
                        shell::Picked::Cancelled => {}
                        shell::Picked::NoPicker => {
                            if let Some(d) = dir {
                                let _ = std::fs::create_dir_all(&d);
                                shell::open_path(&d);
                            }
                            shell::message(
                                "Import skin",
                                "No file picker was found (install zenity or kdialog). The skins folder is open: copy your .toml skin there and pick it from the Pet menu.",
                                false,
                            );
                        }
                    });
                }
                Effect::OpenUrl(u) => shell::open(&u),
                Effect::OpenFolder(p) => shell::open_path(&p),
                Effect::ActivateFromClipboard => {
                    let a = &self.x.atoms;
                    let _ = self.x.conn.convert_selection(self.win, a.clipboard, a.utf8_string, a.deskfur_clip, CURRENT_TIME);
                    let _ = self.x.conn.flush();
                    self.clip_pending = Some(self.core.secs() + 2.0);
                }
                Effect::SetAutostart(on) => {
                    if !shell::set_autostart(on) {
                        shell::message("DeskFur", "Could not change the start-at-login setting.", true);
                    }
                    self.core.autostart = shell::autostart_enabled();
                }
                Effect::Media(c) => {
                    if let Some(m) = &self.media {
                        m.send(c);
                    }
                }
                Effect::MoveToDefault => {
                    let (w, h) = self.size;
                    let (x, y) = self.default_pos(w, h);
                    self.move_window(x, y);
                }
                Effect::RefreshTray => {
                    let name = self.core.tooltip();
                    let _ = self.x.conn.change_property8(PropMode::REPLACE, self.win, self.x.atoms.net_wm_name, self.x.atoms.utf8_string, name.as_bytes());
                }
                Effect::Quit => self.quit = true,
            }
        }
        if self.core.wants_music() && self.media.is_none() {
            self.media = Some(NowPlaying::start(self.tx.clone()));
        }
    }
}

fn wayland_session() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
        || std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v.eq_ignore_ascii_case("wayland"))
}

fn connect() -> Option<(X, usize)> {
    let (conn, screen_num) = x11rb::connect(None).ok()?;
    let conn = Arc::new(conn);
    let setup = conn.setup();
    let screen = setup.roots.get(screen_num)?.clone();
    let msb_first = setup.image_byte_order == ImageOrder::MSB_FIRST;
    let argb_visual = screen
        .allowed_depths
        .iter()
        .filter(|d| d.depth == 32)
        .flat_map(|d| d.visuals.iter())
        .find(|v| v.class == VisualClass::TRUE_COLOR)
        .map(|v| v.visual_id);
    let argb = argb_visual.and_then(|v| {
        let cmap = conn.generate_id().ok()?;
        conn.create_colormap(ColormapAlloc::NONE, cmap, screen.root, v).ok()?;
        Some((v, cmap))
    });
    let has_shape = conn.shape_query_version().ok().and_then(|c| c.reply().ok()).is_some();
    let atoms = Atoms {
        utf8_string: intern(&conn, "UTF8_STRING"),
        net_wm_name: intern(&conn, "_NET_WM_NAME"),
        net_wm_window_type: intern(&conn, "_NET_WM_WINDOW_TYPE"),
        net_wm_window_type_utility: intern(&conn, "_NET_WM_WINDOW_TYPE_UTILITY"),
        net_wm_window_type_popup_menu: intern(&conn, "_NET_WM_WINDOW_TYPE_POPUP_MENU"),
        net_workarea: intern(&conn, "_NET_WORKAREA"),
        cm_owner: intern(&conn, &format!("_NET_WM_CM_S{screen_num}")),
        clipboard: intern(&conn, "CLIPBOARD"),
        deskfur_clip: intern(&conn, "DESKFUR_CLIPBOARD"),
    };
    let x = X {
        conn,
        root: screen.root,
        root_visual: screen.root_visual,
        root_depth: screen.root_depth,
        black: screen.black_pixel,
        screen_w: screen.width_in_pixels,
        screen_h: screen.height_in_pixels,
        argb,
        msb_first,
        has_shape,
        atoms,
    };
    Some((x, screen_num))
}

/// Asks for raw key, button and motion events from every device, delivered to the root.
fn select_raw_input(x: &X) -> bool {
    let c = &*x.conn;
    if !c.xinput_xi_query_version(2, 0).ok().and_then(|c| c.reply().ok()).is_some_and(|r| r.major_version >= 2) {
        return false;
    }
    let mask = xinput::XIEventMask::RAW_KEY_PRESS
        | xinput::XIEventMask::RAW_KEY_RELEASE
        | xinput::XIEventMask::RAW_BUTTON_PRESS
        | xinput::XIEventMask::RAW_BUTTON_RELEASE
        | xinput::XIEventMask::RAW_MOTION;
    let masks = [xinput::EventMask { deviceid: xinput::Device::ALL_MASTER.into(), mask: vec![mask] }];
    c.xinput_xi_select_events(x.root, &masks).ok().and_then(|c| c.check().ok()).is_some()
}

pub fn run() -> i32 {
    let (tx, rx): (Sender<Msg>, Receiver<Msg>) = mpsc::channel();
    if !instance::acquire(&tx) {
        return 0;
    }
    let Some((x, _)) = connect() else {
        let text = if wayland_session() {
            "DeskFur needs XWayland to show its window. Install it (package xwayland) or log in to an X11 session."
        } else {
            "DeskFur could not open the X11 display. Is DISPLAY set?"
        };
        shell::message("DeskFur", text, true);
        instance::release();
        return 1;
    };
    let info = PlatformInfo {
        autostart_label: "Start at login",
        hotkey: "Ctrl+Alt+Shift+D",
        alt_key: "Alt",
        music_hint: "Works with Spotify, browsers and any MPRIS media player",
    };
    let core = AppCore::new(info);
    let scale = x.display_scale();
    let compositing = x.compositing();

    // The pet window starts at its saved place (if still on a screen) or the corner.
    let pet_events = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::BUTTON_MOTION | EventMask::EXPOSURE;
    let Some((win, gc)) = x.create_window(Bounds { x: 0, y: 0, w: 1, h: 1 }, pet_events, false) else {
        shell::message("DeskFur", "Could not create the pet window.", true);
        instance::release();
        return 1;
    };
    let (monitors, primary) = x.monitors();
    let workarea = x.workarea();
    let conn = x.conn.clone();
    let mut app = App {
        x,
        core,
        tx: tx.clone(),
        win,
        gc,
        pos: (0, 0),
        size: (0, 0),
        scale,
        buf: Vec::new(),
        alpha: Vec::new(),
        input_rects: None,
        bounding: None,
        bounding_set: false,
        compositing,
        transparent: false,
        drag: None,
        drag_velocity: Pt::ZERO,
        monitors,
        primary,
        workarea,
        last_monitors: 0.0,
        last_raise: 0.0,
        last_keycheck: 0.0,
        last_cm_check: 0.0,
        key_code: [0; KEY_COUNT],
        evdev: false,
        media: None,
        menu: None,
        text: Text::new(),
        clip_pending: None,
        quit: false,
    };
    let (w, h) = pixel_size(app.render_scale());
    let (w, h) = (w as i32, h as i32);
    app.pos = match app.core.settings.window_pos {
        Some((px, py)) if app.visible(px, py, w, h) => (px, py),
        _ => app.default_pos(w, h),
    };
    app.transparent = app.core.click_through_now(false);
    app.core.pet.update(0.0, &FrameInput::default(), &app.core.skin, &deskfur_core::mood_config(&app.core.settings));
    app.present();
    let _ = conn.map_window(win);
    let _ = conn.configure_window(win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
    let _ = conn.flush();

    // Input: XInput2 raw events, or the kernel's devices on Wayland (X only sees keys typed
    // into X windows there).
    let xi2 = select_raw_input(&app.x);
    if wayland_session() || !xi2 {
        app.evdev = evdev::start(&tx) > 0;
        if !app.evdev {
            shell::message(
                "DeskFur on Wayland",
                "Wayland keeps keys typed into other apps private, so your pet can only type along if DeskFur may read your keyboard.\n\nTo allow it, run this in a terminal, then log out and back in:\n\n    sudo usermod -aG input $USER\n\nDragging, the menu and everything else work without it.",
                false,
            );
        }
    }
    let _ = conn.flush();

    // X events arrive on their own thread.
    let xtx = tx.clone();
    let xconn = conn.clone();
    std::thread::spawn(move || loop {
        match xconn.wait_for_event() {
            Ok(e) => {
                if xtx.send(Msg::X(e)).is_err() {
                    return;
                }
            }
            Err(_) => {
                let _ = xtx.send(Msg::XClosed);
                return;
            }
        }
    });
    drop(tx);

    let mut next_frame = Instant::now();
    loop {
        let wait = next_frame.saturating_duration_since(Instant::now());
        match rx.recv_timeout(wait) {
            Ok(m) => {
                app.handle(m);
                while let Ok(m) = rx.try_recv() {
                    app.handle(m);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        app.run_effects();
        if app.quit {
            break;
        }
        if Instant::now() >= next_frame {
            app.frame();
            app.run_effects();
            let fps = app.core.target_fps(app.drag.is_some());
            // "Every refresh": X has no vsync for us here, so aim for 60.
            let fps = if fps.is_finite() { fps } else { 60.0 }.clamp(1.0, 240.0);
            next_frame = Instant::now() + Duration::from_secs_f32(1.0 / fps);
        }
        if app.quit {
            break;
        }
    }
    app.close_menu();
    app.core.save_now();
    let _ = conn.destroy_window(win);
    let _ = conn.flush();
    instance::release();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersect_rects() {
        let a = Bounds { x: 0, y: 0, w: 100, h: 100 };
        let b = Bounds { x: 50, y: 60, w: 100, h: 100 };
        assert_eq!(intersect(a, b), Some(Bounds { x: 50, y: 60, w: 50, h: 40 }));
        assert_eq!(intersect(a, Bounds { x: 200, y: 0, w: 5, h: 5 }), None);
    }
}
