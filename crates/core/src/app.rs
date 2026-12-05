//! The app logic shared by the Linux and macOS layers: settings, the pet, the renderer, the
//! settings menu (as plain data) and what each menu command does.
//!
//! A platform layer owns the window, the input hooks and the native UI. Every frame it feeds
//! input in and calls [`AppCore::frame`] and [`AppCore::render`]. When the user picks a menu
//! item it calls [`AppCore::command`]; anything that needs the platform (a dialog, a file
//! picker, a window style change) comes back as an [`Effect`] from [`AppCore::take_effects`],
//! so the platform never has to re-enter the core while a modal dialog runs.

use std::path::{Path, PathBuf};
use std::time::Instant;

use tiny_skia::Pixmap;

use crate::config::{self, FrameRate, KeyboardTheme, Settings, NAP_MINUTES, SIZE_NAMES, SIZE_SCALES};
use crate::geom::Pt;
use crate::keymap::{key_from_set1, KeyId, KEY_COUNT};
use crate::skin::{self, Skin, SkinEntry, BUILTINS, BUILTIN_CORGI};
use crate::species::{self, Species};
use crate::{license, mood_config, FrameInput, InputEvent, Mood, MouseButton, Pet, RenderOptions, Renderer, WEBSITE};

/// How long the headphones stay on after the music pauses.
const HEADPHONES_LINGER: f64 = 10.0;
const MAX_LISTED_SKINS: usize = 40;

// Menu command ids (the same numbers the Windows layer uses).
const ID_SKIN_BUILTIN: u32 = 1000;
const ID_SKIN_IMPORT: u32 = 116;
const ID_SKIN_FOLDER: u32 = 117;
const ID_SKIN_IMPORTED: u32 = 120;
const ID_SKIN_DELETE: u32 = 170;
const ID_PET: u32 = 220;
const ID_MEDIA_PREV: u32 = 240;
const ID_MEDIA_PLAY: u32 = 241;
const ID_MEDIA_NEXT: u32 = 242;
const ID_NOW_PLAYING: u32 = 243;
const ID_SONG_TITLES: u32 = 244;
const ID_PRO_ACTIVATE: u32 = 250;
const ID_PRO_GET: u32 = 251;
const ID_SIZE: u32 = 300;
const ID_KEYBOARD: u32 = 340;
const ID_KEY_GLOW: u32 = 350;
const ID_SHOW_KEYS: u32 = 351;
const ID_RGB: u32 = 352;
const ID_CHASE: u32 = 400;
const ID_ZOOMIES: u32 = 401;
const ID_SLEEP: u32 = 402;
const ID_COUNT_KEYS: u32 = 403;
const ID_YAWN: u32 = 404;
const ID_HUH: u32 = 405;
const ID_FRAME_RATE: u32 = 410;
const ID_NAP: u32 = 420;
const ID_CLICK_THROUGH: u32 = 500;
const ID_LOCK: u32 = 501;
const ID_TOP: u32 = 502;
const ID_STREAM: u32 = 503;
const ID_AUTOSTART: u32 = 504;
const ID_RESET_POS: u32 = 506;
const ID_INFO: u32 = 600;
const ID_QUIT: u32 = 900;

/// The song playing in a media app, as the platform's Now Playing reader sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    /// The player, e.g. "Spotify".
    pub app: String,
    pub playing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaCommand {
    Previous,
    PlayPause,
    Next,
}

/// One entry of the settings menu.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuItem {
    Item { id: u32, label: String, checked: bool, enabled: bool },
    Sub { label: String, items: Vec<MenuItem> },
    Separator,
}

impl MenuItem {
    fn item(id: u32, label: impl Into<String>, checked: bool) -> MenuItem {
        MenuItem::Item { id, label: label.into(), checked, enabled: true }
    }

    fn info(label: impl Into<String>) -> MenuItem {
        MenuItem::Item { id: ID_INFO, label: label.into(), checked: false, enabled: false }
    }

    fn grayed(id: u32, label: impl Into<String>, enabled: bool) -> MenuItem {
        MenuItem::Item { id, label: label.into(), checked: false, enabled }
    }
}

/// Something only the platform can do, asked for by a menu command or an input event.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Click-through, always on top or stream mode changed: update the window.
    ApplyStyles,
    Message { title: String, text: String, warning: bool },
    /// "<pet / feature> is part of DeskFur Pro": offer to open the website.
    Upsell(String),
    /// Show a file picker for a skin file, then call [`AppCore::import_skin`].
    ImportSkin,
    OpenUrl(String),
    OpenFolder(PathBuf),
    /// Read the clipboard, then call [`AppCore::activate_text`].
    ActivateFromClipboard,
    /// Turn start-at-login on or off (the menu shows [`AppCore::autostart`]).
    SetAutostart(bool),
    Media(MediaCommand),
    /// Move the pet back to its default corner.
    MoveToDefault,
    /// The pet changed (skin or now-playing state): refresh the tray icon or tooltip.
    RefreshTray,
    Quit,
}

/// Wording and features that differ between platforms.
#[derive(Clone, Debug)]
pub struct PlatformInfo {
    /// "Start at login".
    pub autostart_label: &'static str,
    /// The full click-through shortcut as the platform writes it.
    pub hotkey: &'static str,
    /// The key that lets clicks reach the pet while click-through is on ("Alt", "Option").
    pub alt_key: &'static str,
    /// Which players Now Playing works with.
    pub music_hint: &'static str,
}

pub struct AppCore {
    pub settings: Settings,
    pub skin: Skin,
    pub skins_dir: Option<PathBuf>,
    imported: Vec<SkinEntry>,
    pub pet: Pet,
    pub renderer: Renderer,
    pub info: PlatformInfo,
    /// Whether start-at-login is on (the platform refreshes this before showing the menu).
    pub autostart: bool,
    pub track: Option<Track>,
    last_song: Option<(String, String)>,
    last_playing_at: f64,
    save_due: Option<f64>,
    start: Instant,
    last_tick: Instant,
    key_held: [bool; KEY_COUNT],
    key_seen: [f64; KEY_COUNT],
    last_through_click: Option<(f64, (i32, i32))>,
    effects: Vec<Effect>,
    pub fps: f32,
    pub display_hz: f32,
    fps_frames: u32,
    fps_since: f64,
}

impl AppCore {
    /// Loads the settings and the saved pet (falling back to the corgi).
    pub fn new(info: PlatformInfo) -> AppCore {
        if config::data_dir_override().is_none() {
            config::migrate_legacy_dir();
        }
        let mut settings = Settings::load();
        let skins_dir = config::skins_dir();
        let loaded = skins_dir.as_deref().and_then(|d| skin::load(&settings.skin, d)).or_else(|| skin::builtin(&settings.skin));
        let skin = match loaded {
            Some(s) if !(s.species.pro() && !settings.pro()) => s,
            _ => {
                settings.skin = BUILTIN_CORGI.into();
                skin::corgi()
            }
        };
        AppCore::with(settings, skin, skins_dir, info)
    }

    /// An app with the given settings and pet, nothing loaded from disk (tests, previews).
    pub fn with(settings: Settings, skin: Skin, skins_dir: Option<PathBuf>, info: PlatformInfo) -> AppCore {
        let now = Instant::now();
        AppCore {
            renderer: Renderer::new(settings.scale()),
            settings,
            skin,
            skins_dir,
            imported: Vec::new(),
            pet: Pet::new(std::process::id()),
            info,
            autostart: false,
            track: None,
            last_song: None,
            last_playing_at: 0.0,
            save_due: None,
            start: now,
            last_tick: now,
            key_held: [false; KEY_COUNT],
            key_seen: [0.0; KEY_COUNT],
            last_through_click: None,
            effects: Vec::new(),
            fps: 0.0,
            display_hz: 60.0,
            fps_frames: 0,
            fps_since: 0.0,
        }
    }

    /// Seconds since the app started.
    pub fn secs(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    fn push(&mut self, e: Effect) {
        self.effects.push(e);
    }

    pub fn mark_dirty(&mut self) {
        self.save_due = Some(self.secs() + 1.5);
    }

    pub fn save_now(&mut self) {
        self.save_due = None;
        let _ = self.settings.save();
    }

    /// Pixels per canvas unit for a display with this many pixels per point / logical pixel.
    pub fn render_scale(&self, display_scale: f32) -> f32 {
        self.settings.scale() * display_scale.max(0.5)
    }

    // ---- input ---------------------------------------------------------------------------------

    /// A key went down or up. `label` is what is printed on it (for the key pop-up).
    pub fn key(&mut self, id: KeyId, down: bool, label: Option<&'static str>) {
        let i = id.0 as usize;
        if i >= KEY_COUNT {
            return;
        }
        let t = self.secs();
        if down {
            let fresh = !self.key_held[i];
            if fresh && self.settings.show_keys {
                if let Some(label) = label {
                    self.pet.show_key(id, label);
                }
            }
            self.key_held[i] = true;
            self.key_seen[i] = t;
            self.pet.handle(InputEvent::KeyDown(id));
            if fresh && self.hotkey_pressed(id) {
                self.toggle_click_through();
            }
        } else {
            self.key_held[i] = false;
            self.pet.handle(InputEvent::KeyUp(id));
        }
    }

    fn held_set1(&self, make: u16, e0: bool) -> bool {
        key_from_set1(make, e0).is_some_and(|k| self.key_held[k.0 as usize])
    }

    /// Ctrl+Alt+Shift+D, seen from the raw key stream (no global hotkey needed).
    fn hotkey_pressed(&self, id: KeyId) -> bool {
        key_from_set1(0x20, false) == Some(id)
            && (self.held_set1(0x1D, false) || self.held_set1(0x1D, true))
            && self.alt_held()
            && (self.held_set1(0x2A, false) || self.held_set1(0x36, false))
    }

    /// Alt (Option on a Mac) is held: clicks reach the pet even in full click-through.
    pub fn alt_held(&self) -> bool {
        self.held_set1(0x38, false) || self.held_set1(0x38, true)
    }

    /// Keys held for a while without a repeat: the platform should check whether they are
    /// still down (their key-up may have been lost to a lock screen or a grab).
    pub fn stale_keys(&self) -> Vec<KeyId> {
        let t = self.secs();
        (0..KEY_COUNT).filter(|&i| self.key_held[i] && t - self.key_seen[i] > 1.5).map(|i| KeyId(i as u8)).collect()
    }

    /// The platform checked a stale key: still down (keep it) or up (release it).
    pub fn confirm_key(&mut self, id: KeyId, down: bool) {
        let i = id.0 as usize;
        if i >= KEY_COUNT || !self.key_held[i] {
            return;
        }
        if down {
            self.key_seen[i] = self.secs();
        } else {
            self.key_held[i] = false;
            self.pet.handle(InputEvent::KeyUp(id));
        }
    }

    pub fn release_all(&mut self) {
        self.key_held = [false; KEY_COUNT];
        self.pet.handle(InputEvent::ReleaseAll);
    }

    pub fn mouse_button(&mut self, button: MouseButton, down: bool) {
        self.pet.handle(InputEvent::MouseButton { button, down });
    }

    pub fn mouse_move(&mut self, dx: f32, dy: f32) {
        if dx != 0.0 || dy != 0.0 {
            self.pet.handle(InputEvent::MouseMove { dx, dy });
        }
    }

    pub fn wheel(&mut self) {
        self.pet.handle(InputEvent::Wheel(1.0));
    }

    // ---- click-through -------------------------------------------------------------------------

    /// Whether clicks should pass through the pet window right now.
    pub fn click_through_now(&self, dragging: bool) -> bool {
        self.settings.full_click_through && !self.alt_held() && !dragging
    }

    fn toggle_click_through(&mut self) {
        self.settings.full_click_through = !self.settings.full_click_through;
        self.mark_dirty();
        self.push(Effect::ApplyStyles);
    }

    /// A left click seen globally while full click-through is on. `on_pet` is whether it
    /// landed on a drawn pixel of the pet; `at` is where, in screen pixels. Two quick clicks
    /// on the pet turn click-through off, so a pet set to click-through by accident can be
    /// reached again. `max_dt` and `slop` are the system's double-click time and distance.
    /// Returns true when click-through was turned off.
    pub fn through_click(&mut self, on_pet: bool, at: (i32, i32), max_dt: f64, slop: i32) -> bool {
        if !self.settings.full_click_through || !on_pet {
            self.last_through_click = None;
            return false;
        }
        let t = self.secs();
        let double = self
            .last_through_click
            .is_some_and(|(t0, p)| t - t0 <= max_dt && (at.0 - p.0).abs() <= slop && (at.1 - p.1).abs() <= slop);
        if !double {
            self.last_through_click = Some((t, at));
            return false;
        }
        self.last_through_click = None;
        self.settings.full_click_through = false;
        self.mark_dirty();
        self.push(Effect::ApplyStyles);
        self.pet.boop();
        true
    }

    /// A second copy of DeskFur was started: make the pet reachable again. The platform
    /// then opens the menu.
    pub fn wake(&mut self) {
        if self.settings.full_click_through {
            self.settings.full_click_through = false;
            self.mark_dirty();
            self.push(Effect::ApplyStyles);
        }
    }

    // ---- frames --------------------------------------------------------------------------------

    /// Advances the pet. `input.music` is filled in from the current [`Track`].
    pub fn frame(&mut self, mut input: FrameInput) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;
        let t = self.secs();
        input.music = self.music_on(t);
        let cfg = mood_config(&self.settings);
        self.pet.update(dt, &input, &self.skin, &cfg);
        if self.save_due.is_some_and(|due| t >= due) {
            self.save_now();
        }
        self.fps_frames += 1;
        if t - self.fps_since >= 1.0 {
            self.fps = (self.fps_frames as f64 / (t - self.fps_since)) as f32;
            self.fps_frames = 0;
            self.fps_since = t;
        }
    }

    /// Draws the pet at `scale` pixels per canvas unit (premultiplied RGBA).
    pub fn render(&mut self, scale: f32) -> &Pixmap {
        let opts = RenderOptions { scale, keyboard: self.settings.keyboard, key_glow: self.settings.key_glow, ..Default::default() };
        self.renderer.render(self.pet.pose(), &self.skin, &opts)
    }

    /// Frames per second wanted right now: the full rate while the pet is moving, less when
    /// idle, even less while it sleeps.
    pub fn target_fps(&self, dragging: bool) -> f32 {
        let (active, idle, asleep) = self.settings.frame_rate.targets();
        if self.pet.mood() == Mood::Sleep && !dragging {
            asleep
        } else if self.pet.is_lively() || dragging {
            active
        } else {
            idle
        }
    }

    // ---- Now Playing ---------------------------------------------------------------------------

    /// Whether the platform should be reading Now Playing at all.
    pub fn wants_music(&self) -> bool {
        self.settings.now_playing && self.settings.pro()
    }

    /// The latest track from the platform's Now Playing reader.
    pub fn set_track(&mut self, track: Option<Track>) {
        if track != self.track {
            self.track = track;
            self.push(Effect::RefreshTray);
        }
        let Some(tr) = &self.track else { return };
        if tr.playing {
            self.last_playing_at = self.secs();
            let key = (tr.title.clone(), tr.artist.clone());
            if !tr.title.is_empty() && self.last_song.as_ref() != Some(&key) {
                if self.settings.song_titles {
                    self.pet.show_song(&tr.title, &tr.artist);
                }
                self.last_song = Some(key);
            }
        }
    }

    fn music_on(&mut self, t: f64) -> bool {
        if !self.wants_music() {
            if self.track.take().is_some() {
                self.push(Effect::RefreshTray);
            }
            return false;
        }
        let playing = self.track.as_ref().is_some_and(|tr| tr.playing);
        playing || (self.last_playing_at > 0.0 && t - self.last_playing_at < HEADPHONES_LINGER)
    }

    /// The tray tooltip: the pet's name, plus the song while one plays.
    pub fn tooltip(&self) -> String {
        match self.track.as_ref().filter(|tr| tr.playing && !tr.title.is_empty()) {
            Some(tr) if self.settings.song_titles => format!("DeskFur · {} · ♪ {}", self.skin.name, tr.title),
            _ => format!("DeskFur · {}", self.skin.name),
        }
    }

    // ---- skins & Pro ---------------------------------------------------------------------------

    pub fn set_skin(&mut self, id: &str) {
        let loaded = match &self.skins_dir {
            Some(dir) => skin::load(id, dir),
            None => skin::builtin(id),
        };
        if let Some(s) = &loaded {
            if s.species.pro() && !self.settings.pro() {
                self.push(Effect::Upsell(format!("The {}", s.species.name())));
                return;
            }
        }
        match loaded {
            Some(s) => {
                self.skin = s;
                self.settings.skin = id.to_string();
            }
            None => {
                self.skin = skin::corgi();
                self.settings.skin = BUILTIN_CORGI.into();
            }
        }
        self.push(Effect::RefreshTray);
        self.mark_dirty();
    }

    pub fn import_skin(&mut self, path: &Path) {
        let Some(dir) = self.skins_dir.clone() else {
            self.push(Effect::Message { title: "DeskFur".into(), text: "Could not find the settings folder.".into(), warning: true });
            return;
        };
        match skin::import_file(path, &dir) {
            Ok(entry) => self.set_skin(&entry.id),
            Err(e) => self.push(Effect::Message { title: "Could not import this skin".into(), text: e, warning: true }),
        }
    }

    /// Saves the Pro key found in `text` (the clipboard). Returns whether there was one.
    pub fn activate_text(&mut self, text: &str) -> bool {
        let Some((key, _)) = license::find_in(text) else {
            self.push(Effect::Message {
                title: "Activate DeskFur Pro".into(),
                text: "Copy your DeskFur Pro key first (it starts with DF1-), then choose Activate Pro again.\n\nYour key is on the page you saw after paying, and in the email from DeskFur.".into(),
                warning: false,
            });
            return false;
        };
        self.settings.license = Some(key);
        let _ = self.settings.save();
        self.push(Effect::Message {
            title: "DeskFur Pro".into(),
            text: "DeskFur Pro is unlocked: every pet and Now Playing are yours. Thank you for supporting DeskFur!".into(),
            warning: false,
        });
        true
    }

    // ---- menu ----------------------------------------------------------------------------------

    /// The settings menu as it should look right now.
    pub fn menu(&mut self) -> Vec<MenuItem> {
        use MenuItem as M;
        self.imported = self.skins_dir.as_deref().map(skin::list_imported).unwrap_or_default();
        self.imported.truncate(MAX_LISTED_SKINS);
        let s = &self.settings;
        let pro = s.pro();
        let mut menu = vec![M::info(format!("DeskFur {} · {}", env!("CARGO_PKG_VERSION"), if pro { "Pro" } else { "Free" })), M::Separator];

        let mut pets = Vec::new();
        let current = self.skin.species;
        for (i, sp) in species::ALL.iter().enumerate() {
            if i == 3 {
                pets.push(M::Separator);
            }
            let label = if sp.pro() && !pro { format!("{}  · Pro", sp.name()) } else { sp.name().to_string() };
            pets.push(M::item(ID_PET + i as u32, label, current == *sp));
        }
        let coats: Vec<(usize, &str)> =
            BUILTINS.iter().enumerate().filter(|(_, (_, f))| f().species == current).map(|(i, (id, _))| (i, *id)).collect();
        if coats.len() > 1 {
            let items = coats.iter().map(|(i, id)| M::item(ID_SKIN_BUILTIN + *i as u32, BUILTINS[*i].1().name, s.skin == *id)).collect();
            pets.push(M::Separator);
            pets.push(M::Sub { label: format!("{} coat", current.name()), items });
        }
        if !self.imported.is_empty() {
            pets.push(M::Separator);
            for (i, e) in self.imported.iter().enumerate() {
                pets.push(M::item(ID_SKIN_IMPORTED + i as u32, e.name.clone(), s.skin == e.id));
            }
        }
        pets.push(M::Separator);
        pets.push(M::item(ID_SKIN_IMPORT, "Import skin…", false));
        pets.push(M::item(ID_SKIN_FOLDER, "Open skins folder", false));
        if !self.imported.is_empty() {
            let items = self.imported.iter().enumerate().map(|(i, e)| M::item(ID_SKIN_DELETE + i as u32, e.name.clone(), false)).collect();
            pets.push(M::Sub { label: "Delete imported skin".into(), items });
        }
        menu.push(M::Sub { label: "Pet".into(), items: pets });

        let mut music = Vec::new();
        if pro {
            let now = match self.track.as_ref().filter(|tr| !tr.title.is_empty()) {
                Some(tr) => {
                    let by = if tr.artist.is_empty() { String::new() } else { format!(" — {}", tr.artist) };
                    let from = if tr.app.is_empty() { String::new() } else { format!("  ({})", tr.app) };
                    format!("{} {}{by}{from}", if tr.playing { "♪" } else { "⏸" }, tr.title)
                }
                None if s.now_playing => "Nothing playing".to_string(),
                None => "Now Playing is off".to_string(),
            };
            music.push(M::info(now.chars().take(80).collect::<String>()));
            music.push(M::Separator);
            let has = self.track.is_some();
            let playing = self.track.as_ref().is_some_and(|tr| tr.playing);
            music.push(M::grayed(ID_MEDIA_PREV, "⏮  Previous", has));
            music.push(M::grayed(ID_MEDIA_PLAY, if playing { "⏸  Pause" } else { "▶  Play" }, has));
            music.push(M::grayed(ID_MEDIA_NEXT, "⏭  Next", has));
            music.push(M::Separator);
            music.push(M::item(ID_NOW_PLAYING, "Headphones when music plays", s.now_playing));
            music.push(M::item(ID_SONG_TITLES, "Show song titles", s.song_titles));
            music.push(M::Separator);
            music.push(M::info(self.info.music_hint));
        } else {
            music.push(M::info("Now Playing is part of DeskFur Pro:"));
            music.push(M::info("headphones and music controls for any player"));
            music.push(M::Separator);
            music.push(M::item(ID_PRO_GET, "Get DeskFur Pro…", false));
        }
        menu.push(M::Sub { label: "Music".into(), items: music });

        let size = SIZE_NAMES.iter().enumerate().take(SIZE_SCALES.len()).map(|(i, n)| M::item(ID_SIZE + i as u32, *n, s.size == i)).collect();
        menu.push(M::Sub { label: "Size".into(), items: size });

        let mut kb: Vec<M> = KeyboardTheme::ALL.iter().enumerate().map(|(i, k)| M::item(ID_KEYBOARD + i as u32, k.name(), s.keyboard == *k)).collect();
        kb.push(M::Separator);
        kb.push(M::item(ID_RGB, "RGB lighting", s.rgb_lighting));
        kb.push(M::item(ID_KEY_GLOW, "Rainbow key sweep", s.key_glow));
        kb.push(M::item(ID_SHOW_KEYS, "Show typed keys", s.show_keys));
        menu.push(M::Sub { label: "Keyboard".into(), items: kb });

        let mut nap: Vec<M> = NAP_MINUTES
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let label = if *m == 1 { "After 1 idle minute".to_string() } else { format!("After {m} idle minutes") };
                M::item(ID_NAP + i as u32, label, s.sleep && s.nap_minutes == *m)
            })
            .collect();
        nap.push(M::Separator);
        nap.push(M::item(ID_SLEEP, "Never", !s.sleep));
        let fun = vec![
            M::item(ID_CHASE, "Chase a shaking cursor", s.chase),
            M::item(ID_ZOOMIES, "Zoomies on click spam", s.zoomies),
            M::item(ID_YAWN, "Yawn when idle", s.yawn),
            M::item(ID_HUH, "Tilt head at Backspace spam", s.huh),
            M::Sub { label: "Nap".into(), items: nap },
        ];
        menu.push(M::Sub { label: "Behaviour".into(), items: fun });

        let mut fps: Vec<M> = FrameRate::ALL.iter().enumerate().map(|(i, f)| M::item(ID_FRAME_RATE + i as u32, f.label(), s.frame_rate == *f)).collect();
        fps.push(M::Separator);
        fps.push(M::info(format!("Now: {:.0} fps · display {:.0} Hz", self.fps, self.display_hz)));
        menu.push(M::Sub { label: "Frame rate".into(), items: fps });

        menu.push(M::Separator);
        menu.push(M::item(ID_CLICK_THROUGH, format!("Full click-through  ({})", self.info.hotkey), s.full_click_through));
        menu.push(M::item(ID_LOCK, "Lock position", s.lock_position));
        menu.push(M::item(ID_TOP, "Always on top", s.always_on_top));
        menu.push(M::item(ID_STREAM, "Stream mode (green screen)", s.stream_mode));
        menu.push(M::item(ID_RESET_POS, "Move back to the corner", false));
        menu.push(M::Separator);
        menu.push(M::item(ID_AUTOSTART, self.info.autostart_label, self.autostart));
        menu.push(M::Separator);
        if s.count_keys {
            menu.push(M::info(format!("Keys this session: {}", self.pet.keys_total)));
        }
        menu.push(M::item(ID_COUNT_KEYS, "Count keys (this session only)", s.count_keys));
        if !pro {
            menu.push(M::Separator);
            menu.push(M::item(ID_PRO_GET, "Get DeskFur Pro (₱199, one time)…", false));
            menu.push(M::item(ID_PRO_ACTIVATE, "Activate Pro (paste key)", false));
        }
        menu.push(M::item(ID_QUIT, "Quit", false));
        menu
    }

    fn toggle(&mut self, field: impl FnOnce(&mut Settings) -> &mut bool) {
        let f = field(&mut self.settings);
        *f = !*f;
        self.mark_dirty();
    }

    /// Runs the menu command `id` (from [`AppCore::menu`]).
    pub fn command(&mut self, id: u32) {
        let in_range = |base: u32, n: usize| id >= base && id < base + n as u32;
        match id {
            _ if in_range(ID_SKIN_BUILTIN, BUILTINS.len()) => self.set_skin(BUILTINS[(id - ID_SKIN_BUILTIN) as usize].0),
            _ if in_range(ID_PET, species::ALL.len()) => {
                let sp: Species = species::ALL[(id - ID_PET) as usize];
                self.set_skin(sp.id());
            }
            ID_MEDIA_PREV => self.push(Effect::Media(MediaCommand::Previous)),
            ID_MEDIA_PLAY => self.push(Effect::Media(MediaCommand::PlayPause)),
            ID_MEDIA_NEXT => self.push(Effect::Media(MediaCommand::Next)),
            ID_NOW_PLAYING => self.toggle(|s| &mut s.now_playing),
            ID_SONG_TITLES => {
                self.toggle(|s| &mut s.song_titles);
                if !self.settings.song_titles {
                    self.pet.hide_song();
                }
                self.push(Effect::RefreshTray);
            }
            ID_PRO_GET => self.push(Effect::OpenUrl(format!("{WEBSITE}/#pricing"))),
            ID_PRO_ACTIVATE => self.push(Effect::ActivateFromClipboard),
            ID_SKIN_IMPORT => self.push(Effect::ImportSkin),
            ID_SKIN_FOLDER => {
                if let Some(dir) = self.skins_dir.clone() {
                    let _ = std::fs::create_dir_all(&dir);
                    self.push(Effect::OpenFolder(dir));
                }
            }
            _ if in_range(ID_SKIN_IMPORTED, self.imported.len()) => {
                let e = self.imported[(id - ID_SKIN_IMPORTED) as usize].clone();
                self.set_skin(&e.id);
            }
            _ if in_range(ID_SKIN_DELETE, self.imported.len()) => {
                let e = self.imported[(id - ID_SKIN_DELETE) as usize].clone();
                if let Some(dir) = &self.skins_dir {
                    if let Err(err) = skin::delete_imported(&e.id, dir) {
                        self.push(Effect::Message { title: "DeskFur".into(), text: err, warning: true });
                    }
                }
                if self.settings.skin == e.id {
                    self.set_skin(BUILTIN_CORGI);
                }
            }
            _ if in_range(ID_SIZE, SIZE_SCALES.len()) => {
                self.settings.size = (id - ID_SIZE) as usize;
                self.mark_dirty();
            }
            _ if in_range(ID_KEYBOARD, KeyboardTheme::ALL.len()) => {
                self.settings.keyboard = KeyboardTheme::ALL[(id - ID_KEYBOARD) as usize];
                self.mark_dirty();
            }
            ID_KEY_GLOW => self.toggle(|s| &mut s.key_glow),
            ID_RGB => self.toggle(|s| &mut s.rgb_lighting),
            ID_SHOW_KEYS => self.toggle(|s| &mut s.show_keys),
            ID_CHASE => self.toggle(|s| &mut s.chase),
            ID_ZOOMIES => self.toggle(|s| &mut s.zoomies),
            ID_SLEEP => {
                self.settings.sleep = false;
                self.mark_dirty();
            }
            _ if in_range(ID_NAP, NAP_MINUTES.len()) => {
                self.settings.sleep = true;
                self.settings.nap_minutes = NAP_MINUTES[(id - ID_NAP) as usize];
                self.mark_dirty();
            }
            ID_YAWN => self.toggle(|s| &mut s.yawn),
            ID_HUH => self.toggle(|s| &mut s.huh),
            _ if in_range(ID_FRAME_RATE, FrameRate::ALL.len()) => {
                self.settings.frame_rate = FrameRate::ALL[(id - ID_FRAME_RATE) as usize];
                self.mark_dirty();
            }
            ID_COUNT_KEYS => self.toggle(|s| &mut s.count_keys),
            ID_LOCK => self.toggle(|s| &mut s.lock_position),
            ID_CLICK_THROUGH => {
                self.toggle(|s| &mut s.full_click_through);
                self.push(Effect::ApplyStyles);
                if self.settings.full_click_through {
                    let text = format!(
                        "Clicks now go straight through your pet, so it can't be dragged or right-clicked.\n\nTo turn this off again, double-click your pet, press {}, or use the menu bar / tray icon. Holding {} also lets you reach it.",
                        self.info.hotkey, self.info.alt_key
                    );
                    self.push(Effect::Message { title: "Full click-through".into(), text, warning: false });
                }
            }
            ID_TOP => {
                self.toggle(|s| &mut s.always_on_top);
                self.push(Effect::ApplyStyles);
            }
            ID_STREAM => {
                self.toggle(|s| &mut s.stream_mode);
                self.push(Effect::ApplyStyles);
            }
            ID_RESET_POS => {
                self.settings.window_pos = None;
                self.mark_dirty();
                self.push(Effect::MoveToDefault);
            }
            ID_AUTOSTART => self.push(Effect::SetAutostart(!self.autostart)),
            ID_QUIT => self.push(Effect::Quit),
            _ => {}
        }
    }

    /// The pet was dropped at a new place (screen pixels): remember it.
    pub fn remember_position(&mut self, x: i32, y: i32) {
        self.settings.window_pos = Some((x, y));
        self.mark_dirty();
    }

    /// Whether the cursor at `p` (canvas units) is over the pet's head (a click there boops).
    pub fn head_hit(&self, p: Pt) -> bool {
        self.pet.head_hit(p, &self.skin)
    }
}

/// Background colour of stream mode (chroma-key green).
pub const STREAM_GREEN: [u8; 3] = [0, 255, 0];

/// Copies premultiplied RGBA into premultiplied BGRA (what X11 and Core Graphics want on
/// little-endian machines). With `background`, composites onto that solid colour and makes
/// every pixel opaque (stream mode).
pub fn to_bgra(src: &[u8], dst: &mut [u8], background: Option<[u8; 3]>) {
    for (sp, dp) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
        let (r, g, b, a) = (sp[0] as u32, sp[1] as u32, sp[2] as u32, sp[3] as u32);
        match background {
            None => dp.copy_from_slice(&[b as u8, g as u8, r as u8, a as u8]),
            Some([br, bg, bb]) => {
                let inv = 255 - a;
                dp[0] = (b + (bb as u32 * inv + 127) / 255).min(255) as u8;
                dp[1] = (g + (bg as u32 * inv + 127) / 255).min(255) as u8;
                dp[2] = (r + (br as u32 * inv + 127) / 255).min(255) as u8;
                dp[3] = 255;
            }
        }
    }
}

/// Opaque spans of an alpha mask as rectangles `(x, y, w, h)`, with identical runs on
/// neighbouring rows merged. Used for X11 input and bounding shapes.
pub fn opaque_rects(alpha: impl Fn(usize, usize) -> u8, width: usize, height: usize, threshold: u8) -> Vec<(i16, i16, u16, u16)> {
    let mut out: Vec<(i16, i16, u16, u16)> = Vec::new();
    // Rectangles that end on the previous row, by (x, w), so a run can grow them downwards.
    let mut open: Vec<usize> = Vec::new();
    for y in 0..height {
        let mut runs = Vec::new();
        let mut x = 0;
        while x < width {
            if alpha(x, y) > threshold {
                let x0 = x;
                while x < width && alpha(x, y) > threshold {
                    x += 1;
                }
                runs.push((x0, x - x0));
            } else {
                x += 1;
            }
        }
        let mut next_open = Vec::with_capacity(runs.len());
        for (x0, w) in runs {
            let grown = open.iter().copied().find(|&i| {
                let r = out[i];
                r.0 as usize == x0 && r.2 as usize == w && (r.1 as usize + r.3 as usize) == y
            });
            match grown {
                Some(i) => {
                    out[i].3 += 1;
                    next_open.push(i);
                }
                None => {
                    out.push((x0 as i16, y as i16, w as u16, 1));
                    next_open.push(out.len() - 1);
                }
            }
        }
        open = next_open;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn core() -> AppCore {
        let info = PlatformInfo { autostart_label: "Start at login", hotkey: "Ctrl+Alt+Shift+D", alt_key: "Alt", music_hint: "test" };
        AppCore::with(Settings::default(), skin::corgi(), None, info)
    }

    fn find(items: &[MenuItem], label: &str) -> Option<MenuItem> {
        for it in items {
            match it {
                MenuItem::Item { label: l, .. } if l.starts_with(label) => return Some(it.clone()),
                MenuItem::Sub { label: l, items } => {
                    if l == label {
                        return Some(it.clone());
                    }
                    if let Some(found) = find(items, label) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        None
    }

    #[test]
    fn menu_has_the_main_sections_and_commands_work() {
        let mut app = core();
        let menu = app.menu();
        for label in ["Pet", "Music", "Size", "Keyboard", "Behaviour", "Frame rate", "Full click-through", "Quit"] {
            assert!(find(&menu, label).is_some(), "{label} missing");
        }
        let Some(MenuItem::Item { id, checked, .. }) = find(&menu, "Lock position") else { panic!() };
        assert!(!checked);
        app.command(id);
        assert!(app.settings.lock_position);
        let Some(MenuItem::Item { id, .. }) = find(&menu, "Quit") else { panic!() };
        app.command(id);
        assert_eq!(app.take_effects(), vec![Effect::Quit]);
    }

    #[test]
    fn pro_pets_upsell_without_a_key() {
        let mut app = core();
        let fox = species::ALL.iter().position(|s| s.pro()).unwrap();
        app.command(ID_PET + fox as u32);
        assert!(matches!(app.take_effects().as_slice(), [Effect::Upsell(_)]));
        assert_eq!(app.settings.skin, BUILTIN_CORGI);
    }

    #[test]
    fn click_through_menu_item_explains_the_way_back() {
        let mut app = core();
        app.command(ID_CLICK_THROUGH);
        assert!(app.settings.full_click_through);
        let fx = app.take_effects();
        assert_eq!(fx[0], Effect::ApplyStyles);
        assert!(matches!(&fx[1], Effect::Message { text, .. } if text.contains("double-click")));
    }

    #[test]
    fn double_click_on_the_pet_leaves_click_through() {
        let mut app = core();
        app.settings.full_click_through = true;
        assert!(!app.through_click(true, (10, 10), 0.5, 4));
        assert!(app.through_click(true, (12, 11), 0.5, 4));
        assert!(!app.settings.full_click_through);
        // Clicks off the pet, or far apart, don't count.
        app.settings.full_click_through = true;
        assert!(!app.through_click(true, (10, 10), 0.5, 4));
        assert!(!app.through_click(true, (40, 10), 0.5, 4));
        assert!(!app.through_click(false, (40, 10), 0.5, 4));
        assert!(app.settings.full_click_through);
    }

    #[test]
    fn ctrl_alt_shift_d_toggles_click_through() {
        let mut app = core();
        let k = |make, e0| key_from_set1(make, e0).unwrap();
        app.key(k(0x1D, false), true, None);
        app.key(k(0x38, false), true, None);
        assert!(app.alt_held());
        app.key(k(0x2A, false), true, None);
        app.key(k(0x20, false), true, Some("D"));
        assert!(app.settings.full_click_through);
        assert!(app.take_effects().contains(&Effect::ApplyStyles));
        assert!(!app.click_through_now(false), "Alt is still held");
    }

    #[test]
    fn opaque_rects_cover_exactly_the_opaque_pixels() {
        let (w, h) = (7, 5);
        let mask = |x: usize, y: usize| if (1..4).contains(&x) && y < 3 || x == 6 { 255 } else { 0 };
        let rects = opaque_rects(mask, w, h, 24);
        let mut covered = vec![false; w * h];
        for (x, y, rw, rh) in &rects {
            for yy in *y as usize..(*y as usize + *rh as usize) {
                for xx in *x as usize..(*x as usize + *rw as usize) {
                    assert!(!covered[yy * w + xx], "overlap");
                    covered[yy * w + xx] = true;
                }
            }
        }
        for y in 0..h {
            for x in 0..w {
                assert_eq!(covered[y * w + x], mask(x, y) > 24, "({x}, {y})");
            }
        }
        assert_eq!(rects.len(), 2, "rows merged: {rects:?}");
    }

    #[test]
    fn bgra_swaps_and_composites() {
        let mut out = [0u8; 8];
        to_bgra(&[10, 20, 30, 255, 0, 0, 0, 0], &mut out, None);
        assert_eq!(out, [30, 20, 10, 255, 0, 0, 0, 0]);
        to_bgra(&[10, 20, 30, 255, 0, 0, 0, 0], &mut out, Some(STREAM_GREEN));
        assert_eq!(out, [30, 20, 10, 255, 0, 255, 0, 255]);
    }
}
