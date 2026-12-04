//! The macOS app: a borderless, non-activating floating panel for the pet, a menu bar icon
//! with the settings menu, a listen-only event tap for keys and clicks typed anywhere, and
//! the shared [`AppCore`]. DeskFur runs its own loop: it pumps AppKit events until the next
//! frame is due, then draws.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use deskfur_core::app::{to_bgra, AppCore, Effect, MenuItem, PlatformInfo, STREAM_GREEN};
use deskfur_core::config::EyeColor;
use deskfur_core::geom::{pt, Pt};
use deskfur_core::keymap::{key_from_mac, label_from_mac, KEY_COUNT};
use deskfur_core::render::{pixel_size, render_icon};
use deskfur_core::{FrameInput, MouseButton, WEBSITE};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, sel, AllocAnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAlert, NSAlertStyle, NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSColor, NSControlStateValueOff,
    NSControlStateValueOn, NSEvent, NSEventMask, NSEventModifierFlags, NSEventType, NSImage, NSImageScaling, NSImageView, NSMenu,
    NSMenuItem, NSOpenPanel, NSPanel, NSPasteboard, NSPasteboardTypeString, NSScreen, NSStatusBar, NSStatusItem, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_core_foundation::{CFData, CFRetained};
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGEventSource, CGEventSourceStateID, CGImage,
    CGPreflightListenEventAccess, CGRequestListenEventAccess,
};
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString};

use crate::music::NowPlaying;
use crate::shell;
use crate::tap::{self, Tap, TapEvent};

thread_local! {
    /// The tag of the menu item the user picked (set by the handler during menu tracking).
    static CHOSEN: Cell<Option<u32>> = const { Cell::new(None) };
    static STATUS_CLICKED: Cell<bool> = const { Cell::new(false) };
}

define_class!(
    /// Target of the menu items and the menu bar button.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DeskFurHandler"]
    struct Handler;

    impl Handler {
        #[unsafe(method(menuItem:))]
        fn menu_item(&self, sender: &NSMenuItem) {
            CHOSEN.with(|c| c.set(Some(sender.tag() as u32)));
        }

        #[unsafe(method(statusClicked:))]
        fn status_clicked(&self, _sender: Option<&AnyObject>) {
            STATUS_CLICKED.with(|c| c.set(true));
        }
    }
);

impl Handler {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}

/// Premultiplied BGRA pixels as a Core Graphics image.
fn cg_image(bgra: &[u8], w: usize, h: usize) -> Option<CFRetained<CGImage>> {
    let data = unsafe { CFData::new(None, bgra.as_ptr(), bgra.len() as isize) }?;
    let provider = CGDataProvider::with_cf_data(Some(&data))?;
    let space = CGColorSpace::new_device_rgb()?;
    // kCGImageAlphaPremultipliedFirst | kCGBitmapByteOrder32Little: B, G, R, A in memory.
    let info = CGBitmapInfo(2 | (2 << 12));
    unsafe { CGImage::new(w, h, 8, 32, w * 4, Some(&space), info, Some(&provider), std::ptr::null(), false, CGColorRenderingIntent(0)) }
}

fn ns_image(bgra: &[u8], w: usize, h: usize, points: NSSize) -> Option<Retained<NSImage>> {
    let cg = cg_image(bgra, w, h)?;
    Some(NSImage::initWithCGImage_size(NSImage::alloc(), &cg, points))
}

/// Builds an `NSMenu` from the shared menu description.
fn build_menu(items: &[MenuItem], target: &AnyObject, mtm: MainThreadMarker) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);
    for it in items {
        match it {
            MenuItem::Separator => menu.addItem(&NSMenuItem::separatorItem(mtm)),
            MenuItem::Item { id, label, checked, enabled } => {
                let mi = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &ns(label), Some(sel!(menuItem:)), &ns("")) };
                unsafe { mi.setTarget(Some(target)) };
                mi.setTag(*id as isize);
                mi.setState(if *checked { NSControlStateValueOn } else { NSControlStateValueOff });
                mi.setEnabled(*enabled);
                menu.addItem(&mi);
            }
            MenuItem::Sub { label, items } => {
                let mi = NSMenuItem::new(mtm);
                mi.setTitle(&ns(label));
                let sub = build_menu(items, target, mtm);
                sub.setTitle(&ns(label));
                mi.setSubmenu(Some(&sub));
                menu.addItem(&mi);
            }
        }
    }
    menu
}

struct Drag {
    grab: (f64, f64),
    start: (f64, f64),
    moved: bool,
    on_head: bool,
    last: (f64, f64),
    last_t: Instant,
}

struct App {
    mtm: MainThreadMarker,
    ns_app: Retained<NSApplication>,
    core: AppCore,
    handler: Retained<Handler>,
    panel: Retained<NSPanel>,
    view: Retained<NSImageView>,
    status: Retained<NSStatusItem>,
    /// Top-left of the pet window in points, y down from the top of the main screen.
    pos: (f64, f64),
    /// Window size in pixels, and the pixels per point it was drawn at.
    px_size: (usize, usize),
    backing: f64,
    buf: Vec<u8>,
    alpha: Vec<u8>,
    ignoring: Option<bool>,
    drag: Option<Drag>,
    drag_velocity: Pt,
    tap: Option<Tap>,
    asked_permission: bool,
    last_tap_check: f64,
    last_keycheck: f64,
    key_code: [u16; KEY_COUNT],
    media: Option<NowPlaying>,
    wake: Arc<AtomicBool>,
    quit: bool,
}

/// Height of the main screen: Cocoa puts y = 0 at its bottom edge.
fn primary_height(mtm: MainThreadMarker) -> f64 {
    NSScreen::screens(mtm).firstObject().map(|s| s.frame().size.height).unwrap_or(900.0)
}

fn prompts_disabled() -> bool {
    std::env::var_os("DESKFUR_NO_PROMPTS").is_some()
}

impl App {
    fn ph(&self) -> f64 {
        primary_height(self.mtm)
    }

    /// The mouse in top-left points.
    fn mouse(&self) -> (f64, f64) {
        let m = NSEvent::mouseLocation();
        (m.x, self.ph() - m.y)
    }

    fn size_pt(&self) -> (f64, f64) {
        (self.px_size.0 as f64 / self.backing, self.px_size.1 as f64 / self.backing)
    }

    fn render_scale(&self) -> f32 {
        self.core.render_scale(self.backing as f32)
    }

    fn set_frame(&self) {
        let (w, h) = self.size_pt();
        let origin = NSPoint::new(self.pos.0, self.ph() - self.pos.1 - h);
        self.panel.setFrame_display(NSRect::new(origin, NSSize::new(w, h)), true);
    }

    fn move_to(&mut self, x: f64, y: f64) {
        self.pos = (x, y);
        let (_, h) = self.size_pt();
        self.panel.setFrameOrigin(NSPoint::new(x, self.ph() - y - h));
    }

    /// The main screen's usable area (minus menu bar and Dock), top-left points.
    fn default_pos(&self, w: f64, h: f64) -> (f64, f64) {
        let ph = self.ph();
        let vf = NSScreen::screens(self.mtm).firstObject().map(|s| s.visibleFrame()).unwrap_or(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1440.0, 900.0)));
        let x = vf.origin.x + vf.size.width - w - 12.0;
        let bottom = vf.origin.y - h / 40.0;
        (x, ph - bottom - h)
    }

    fn on_some_screen(&self, x: f64, y: f64, w: f64, h: f64) -> bool {
        let ph = self.ph();
        let (cx, cy) = (x + w / 2.0, ph - (y + h / 2.0));
        NSScreen::screens(self.mtm).iter().any(|s| {
            let f = s.frame();
            cx >= f.origin.x && cx < f.origin.x + f.size.width && cy >= f.origin.y && cy < f.origin.y + f.size.height
        })
    }

    fn alpha_at(&self, x: f64, y: f64) -> u8 {
        let lx = ((x - self.pos.0) * self.backing).floor() as i64;
        let ly = ((y - self.pos.1) * self.backing).floor() as i64;
        let (w, h) = (self.px_size.0 as i64, self.px_size.1 as i64);
        if lx < 0 || ly < 0 || lx >= w || ly >= h {
            return 0;
        }
        self.alpha.get((ly * w + lx) as usize).copied().unwrap_or(0)
    }

    fn option_held() -> bool {
        NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Option)
    }

    fn click_through_now(&self) -> bool {
        self.core.settings.full_click_through && !Self::option_held() && self.drag.is_none()
    }

    // ---- frames ----------------------------------------------------------------------------------

    fn frame(&mut self) {
        let t = self.core.secs();
        let backing = self.panel.backingScaleFactor().max(1.0);
        if (backing - self.backing).abs() > 0.01 {
            self.backing = backing;
        }
        let rs = self.render_scale() as f64;
        let mouse = self.mouse();
        let cursor = Some(pt(((mouse.0 - self.pos.0) * self.backing / rs) as f32, ((mouse.1 - self.pos.1) * self.backing / rs) as f32));
        let ph = self.ph();
        let cursor_screen = NSScreen::screens(self.mtm).iter().map(|s| s.frame()).find(|f| {
            let my = ph - mouse.1;
            mouse.0 >= f.origin.x && mouse.0 < f.origin.x + f.size.width && my >= f.origin.y && my < f.origin.y + f.size.height
        });
        let cursor_screen = cursor_screen.map(|f| {
            let top = ph - (f.origin.y + f.size.height);
            pt(((mouse.0 - f.origin.x) / (f.size.width - 1.0).max(1.0)) as f32, ((mouse.1 - top) / (f.size.height - 1.0).max(1.0)) as f32)
        });
        self.drag_velocity = self.drag_velocity * (-0.016f32 * 6.0).exp();

        // Clicks pass through see-through pixels (and everywhere in full click-through).
        let ignore = if self.drag.is_some() {
            false
        } else if self.click_through_now() {
            true
        } else {
            self.alpha_at(mouse.0, mouse.1) <= 24 && !self.core.settings.stream_mode
        };
        if self.ignoring != Some(ignore) {
            self.panel.setIgnoresMouseEvents(ignore);
            self.ignoring = Some(ignore);
        }
        if t - self.last_keycheck > 0.5 {
            self.last_keycheck = t;
            for id in self.core.stale_keys() {
                let code = self.key_code[id.0 as usize];
                self.core.confirm_key(id, CGEventSource::key_state(CGEventSourceStateID::CombinedSessionState, code));
            }
        }
        if t - self.last_tap_check > 5.0 {
            self.last_tap_check = t;
            self.ensure_tap();
        }
        if let Some(tap) = &self.tap {
            tap.keep_alive();
        }
        if let Some(m) = &self.media {
            if let Some(track) = m.latest() {
                if self.core.wants_music() {
                    self.core.set_track(track);
                }
            }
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
    }

    fn present(&mut self) {
        let rs = self.render_scale();
        let stream = self.core.settings.stream_mode;
        let pm = self.core.render(rs);
        let (w, h) = (pm.width() as usize, pm.height() as usize);
        self.buf.resize(w * h * 4, 0);
        self.alpha.resize(w * h, 0);
        to_bgra(pm.data(), &mut self.buf, stream.then_some(STREAM_GREEN));
        for (a, px) in self.alpha.iter_mut().zip(pm.data().chunks_exact(4)) {
            *a = px[3];
        }
        let size_pt = NSSize::new(w as f64 / self.backing, h as f64 / self.backing);
        if (w, h) != self.px_size {
            if self.px_size != (0, 0) {
                // Keep the pet's seat (bottom centre) in place when the size changes.
                let (ow, oh) = self.size_pt();
                self.pos = (self.pos.0 + (ow - size_pt.width) / 2.0, self.pos.1 + (oh - size_pt.height));
            }
            self.px_size = (w, h);
            self.set_frame();
            self.view.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size_pt));
        }
        if let Some(img) = ns_image(&self.buf, w, h, size_pt) {
            self.view.setImage(Some(&img));
        }
    }

    // ---- input -----------------------------------------------------------------------------------

    fn ensure_tap(&mut self) {
        let have_keys = self.tap.as_ref().is_some_and(|t| t.keys);
        if have_keys {
            return;
        }
        if self.tap.is_none() || CGPreflightListenEventAccess() {
            self.tap = None;
            self.tap = Tap::new(tap::mouse_mask() | tap::key_mask()).or_else(|| Tap::new(tap::mouse_mask()));
        }
        if !self.tap.as_ref().is_some_and(|t| t.keys) && !self.asked_permission {
            self.asked_permission = true;
            // Adds DeskFur to the Input Monitoring list (and shows macOS's own prompt once).
            let _ = CGRequestListenEventAccess();
            let answer = self.alert(
                "Let your pet see your keys",
                "DeskFur taps along with your keyboard, so macOS asks for Input Monitoring permission.\n\nOpen System Settings → Privacy & Security → Input Monitoring, switch DeskFur on, then quit and reopen DeskFur.\n\nDeskFur never records or sends what you type.",
                false,
                &["Open Settings", "Later"],
            );
            if answer == 0 {
                shell::open("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent");
            }
        }
    }

    fn on_tap(&mut self, e: TapEvent) {
        match e {
            TapEvent::Key { code, down } => {
                if let Some(id) = key_from_mac(code) {
                    self.key_code[id.0 as usize] = code;
                    self.core.key(id, down, label_from_mac(code));
                }
            }
            TapEvent::Button { button, down } => {
                let b = match button {
                    0 => MouseButton::Left,
                    1 => MouseButton::Right,
                    _ => MouseButton::Middle,
                };
                self.core.mouse_button(b, down);
                if b == MouseButton::Left && down && self.click_through_now() {
                    let m = self.mouse();
                    let on_pet = self.alpha_at(m.0, m.1) > 24;
                    let px = ((m.0 * self.backing) as i32, (m.1 * self.backing) as i32);
                    self.core.through_click(on_pet, px, NSEvent::doubleClickInterval().clamp(0.2, 1.0), (5.0 * self.backing) as i32);
                }
            }
            TapEvent::Motion { dx, dy } => self.core.mouse_move(dx, dy),
            TapEvent::Wheel => self.core.wheel(),
        }
    }

    /// Mouse events on the pet window: drag, boop, menu.
    fn on_event(&mut self, ev: &NSEvent) {
        if ev.windowNumber() != self.panel.windowNumber() {
            return;
        }
        let ty = ev.r#type();
        let m = self.mouse();
        let ctrl = ev.modifierFlags().contains(NSEventModifierFlags::Control);
        if ty == NSEventType::RightMouseDown || (ty == NSEventType::LeftMouseDown && ctrl) {
            self.drag = None;
            self.show_menu(false);
        } else if ty == NSEventType::LeftMouseDown {
            let rs = self.render_scale() as f64;
            let p = pt(((m.0 - self.pos.0) * self.backing / rs) as f32, ((m.1 - self.pos.1) * self.backing / rs) as f32);
            let on_head = self.core.head_hit(p);
            self.drag = Some(Drag { grab: (m.0 - self.pos.0, m.1 - self.pos.1), start: m, moved: false, on_head, last: m, last_t: Instant::now() });
        } else if ty == NSEventType::LeftMouseDragged {
            let lock = self.core.settings.lock_position;
            let rs = self.render_scale();
            let backing = self.backing as f32;
            let Some(d) = self.drag.as_mut() else { return };
            if !d.moved && !lock && (m.0 - d.start.0).abs() + (m.1 - d.start.1).abs() > 3.0 {
                d.moved = true;
            }
            if d.moved {
                let dt = d.last_t.elapsed().as_secs_f32();
                if dt > 0.004 {
                    let v = pt((m.0 - d.last.0) as f32, (m.1 - d.last.1) as f32) * (backing / (dt * rs));
                    self.drag_velocity = self.drag_velocity.lerp(v.clamp_len(4000.0), 0.5);
                    d.last = m;
                    d.last_t = Instant::now();
                }
                let to = (m.0 - d.grab.0, m.1 - d.grab.1);
                self.move_to(to.0, to.1);
            }
        } else if ty == NSEventType::LeftMouseUp {
            if let Some(d) = self.drag.take() {
                if d.moved {
                    self.core.remember_position(self.pos.0.round() as i32, self.pos.1.round() as i32);
                } else if d.on_head {
                    self.core.pet.boop();
                }
            }
        }
    }

    // ---- menus and dialogs -----------------------------------------------------------------------

    fn show_menu(&mut self, from_status: bool) {
        self.core.autostart = shell::autostart_enabled();
        let items = self.core.menu();
        let target: &AnyObject = &self.handler;
        let menu = build_menu(&items, target, self.mtm);
        CHOSEN.with(|c| c.set(None));
        if from_status {
            if let Some(button) = self.status.button(self.mtm) {
                self.status.setMenu(Some(&menu));
                unsafe { button.performClick(None) };
                self.status.setMenu(None);
            }
        } else {
            let at = NSEvent::mouseLocation();
            menu.popUpMenuPositioningItem_atLocation_inView(None, at, None);
        }
        if let Some(id) = CHOSEN.with(|c| c.take()) {
            self.core.command(id);
        }
    }

    /// A modal alert. Returns the index of the button pressed.
    fn alert(&self, title: &str, text: &str, warning: bool, buttons: &[&str]) -> usize {
        if prompts_disabled() {
            eprintln!("{title}: {text}");
            return buttons.len().saturating_sub(1);
        }
        #[allow(deprecated)]
        self.ns_app.activateIgnoringOtherApps(true);
        let a = NSAlert::new(self.mtm);
        a.setMessageText(&ns(title));
        a.setInformativeText(&ns(text));
        a.setAlertStyle(if warning { NSAlertStyle::Warning } else { NSAlertStyle::Informational });
        for b in buttons {
            a.addButtonWithTitle(&ns(b));
        }
        let r = a.runModal();
        (r - 1000).max(0) as usize
    }

    fn pick_skin_file(&self) -> Option<std::path::PathBuf> {
        if prompts_disabled() {
            return None;
        }
        #[allow(deprecated)]
        self.ns_app.activateIgnoringOtherApps(true);
        let panel = NSOpenPanel::openPanel(self.mtm);
        panel.setCanChooseFiles(true);
        panel.setCanChooseDirectories(false);
        panel.setAllowsMultipleSelection(false);
        panel.setMessage(Some(&ns("Choose a DeskFur skin (.toml)")));
        if panel.runModal() != 1 {
            return None;
        }
        let path = panel.URL()?.path()?;
        Some(std::path::PathBuf::from(path.to_string()))
    }

    fn refresh_status(&self) {
        let Some(button) = self.status.button(self.mtm) else { return };
        let px = 44usize;
        let icon = render_icon(&self.core.skin, px as u32, EyeColor::Brown);
        let mut bgra = vec![0u8; icon.data().len()];
        to_bgra(icon.data(), &mut bgra, None);
        if let Some(img) = ns_image(&bgra, px, px, NSSize::new(22.0, 22.0)) {
            button.setImage(Some(&img));
        }
        button.setToolTip(Some(&ns(&self.core.tooltip())));
    }

    fn run_effects(&mut self) {
        for fx in self.core.take_effects() {
            match fx {
                Effect::ApplyStyles => {
                    self.ignoring = None;
                    self.panel.setLevel(if self.core.settings.always_on_top { 3 } else { 0 });
                }
                Effect::Message { title, text, warning } => {
                    self.alert(&title, &text, warning, &["OK"]);
                }
                Effect::Upsell(what) => {
                    let text = format!("{what} is part of DeskFur Pro.\n\nPro is a one-time ₱199: all 11 pets, Now Playing headphones and every future pet.");
                    if self.alert("DeskFur Pro", &text, false, &["Open the website", "Not now"]) == 0 {
                        shell::open(&format!("{WEBSITE}/#pricing"));
                    }
                }
                Effect::ImportSkin => {
                    if let Some(p) = self.pick_skin_file() {
                        self.core.import_skin(&p);
                    }
                }
                Effect::OpenUrl(u) => shell::open(&u),
                Effect::OpenFolder(p) => shell::open_path(&p),
                Effect::ActivateFromClipboard => {
                    let text = NSPasteboard::generalPasteboard().stringForType(unsafe { NSPasteboardTypeString }).map(|s| s.to_string()).unwrap_or_default();
                    self.core.activate_text(&text);
                }
                Effect::SetAutostart(on) => {
                    if let Err(e) = shell::set_autostart(on) {
                        self.alert("Open at login", &e, true, &["OK"]);
                    }
                    self.core.autostart = shell::autostart_enabled();
                }
                Effect::Media(c) => {
                    if let Some(m) = &self.media {
                        m.send(c);
                    }
                }
                Effect::MoveToDefault => {
                    let (w, h) = self.size_pt();
                    let (x, y) = self.default_pos(w, h);
                    self.move_to(x, y);
                }
                Effect::RefreshTray => self.refresh_status(),
                Effect::Quit => self.quit = true,
            }
        }
        if self.core.wants_music() && self.media.is_none() {
            self.media = Some(NowPlaying::start());
        }
    }
}

pub fn run() -> i32 {
    let Some(mtm) = MainThreadMarker::new() else { return 1 };
    let Some(wake) = shell::acquire_instance() else { return 0 };
    let ns_app = NSApplication::sharedApplication(mtm);
    ns_app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    #[allow(deprecated)]
    ns_app.finishLaunching();

    let info = PlatformInfo {
        autostart_label: "Open at login",
        hotkey: "⌃⌥⇧D",
        alt_key: "Option (⌥)",
        music_hint: "Works with Spotify and Apple Music",
    };
    let core = AppCore::new(info);
    let handler = Handler::new(mtm);

    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0));
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(NSPanel::alloc(mtm), rect, style, NSBackingStoreType::Buffered, false);
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setLevel(if core.settings.always_on_top { 3 } else { 0 });
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    unsafe { panel.setReleasedWhenClosed(false) };
    let view = NSImageView::initWithFrame(NSImageView::alloc(mtm), rect);
    view.setImageScaling(NSImageScaling::ScaleAxesIndependently);
    panel.setContentView(Some(&view));

    let status = NSStatusBar::systemStatusBar().statusItemWithLength(-1.0);
    if let Some(button) = status.button(mtm) {
        let target: &AnyObject = &handler;
        unsafe {
            button.setTarget(Some(target));
            button.setAction(Some(sel!(statusClicked:)));
        }
    }

    let backing = panel.backingScaleFactor().max(1.0);
    let mut app = App {
        mtm,
        ns_app: ns_app.clone(),
        core,
        handler,
        panel,
        view,
        status,
        pos: (0.0, 0.0),
        px_size: (0, 0),
        backing,
        buf: Vec::new(),
        alpha: Vec::new(),
        ignoring: None,
        drag: None,
        drag_velocity: Pt::ZERO,
        tap: None,
        asked_permission: false,
        last_tap_check: 0.0,
        last_keycheck: 0.0,
        key_code: [0; KEY_COUNT],
        media: None,
        wake,
        quit: false,
    };
    let (w, h) = pixel_size(app.render_scale());
    let (wp, hp) = (w as f64 / backing, h as f64 / backing);
    app.pos = match app.core.settings.window_pos {
        Some((x, y)) if app.on_some_screen(x as f64, y as f64, wp, hp) => (x as f64, y as f64),
        _ => app.default_pos(wp, hp),
    };
    app.core.pet.update(0.0, &FrameInput::default(), &app.core.skin, &deskfur_core::mood_config(&app.core.settings));
    app.present();
    app.panel.orderFrontRegardless();
    if std::env::var_os("DESKFUR_DEBUG").is_some() {
        eprintln!("pet window {:.0} {:.0} {:.0} {:.0}", app.pos.0, app.pos.1, wp, hp);
    }
    app.refresh_status();
    app.ensure_tap();

    let mut next_frame = Instant::now();
    loop {
        // Pump AppKit events until the next frame is due.
        loop {
            let wait = next_frame.saturating_duration_since(Instant::now()).as_secs_f64();
            let until = NSDate::dateWithTimeIntervalSinceNow(wait);
            let ev = unsafe { app.ns_app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), NSDefaultRunLoopMode, true) };
            match ev {
                Some(ev) => {
                    app.on_event(&ev);
                    app.ns_app.sendEvent(&ev);
                }
                None => break,
            }
            if Instant::now() >= next_frame || app.quit {
                break;
            }
        }
        for e in tap::drain() {
            app.on_tap(e);
        }
        if STATUS_CLICKED.with(|c| c.replace(false)) {
            app.show_menu(true);
        }
        if app.wake.swap(false, Ordering::SeqCst) {
            app.core.wake();
            app.show_menu(false);
        }
        app.run_effects();
        if app.quit {
            break;
        }
        if Instant::now() >= next_frame {
            app.frame();
            app.run_effects();
            let fps = app.core.target_fps(app.drag.is_some());
            let fps = if fps.is_finite() { fps } else { 60.0 }.clamp(1.0, 240.0);
            next_frame = Instant::now() + Duration::from_secs_f32(1.0 / fps);
        }
        if app.quit {
            break;
        }
    }
    app.core.save_now();
    app.tap = None;
    NSStatusBar::systemStatusBar().removeStatusItem(&app.status);
    app.panel.orderOut(None);
    shell::release_instance();
    0
}
