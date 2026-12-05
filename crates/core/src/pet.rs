//! The dog's behaviour: turns input and the current mood into spring targets, steps the
//! springs and produces a `Pose` for the renderer.

use std::f32::consts::PI;

use crate::geom::{pt, smoothstep, Pt, Rng};
use crate::input::{wpm, InputEvent, MouseButton, RateCounter};
use crate::keymap::{KeyId, KEY_COUNT};
use crate::rig::Rig;
use crate::scene::{
    clamp_mouse, key_center, mouse_spot, paw_rest, preferred_side, side_sign, DOG_X, KB_TL, MOUSE_REST, MOUSE_SIDE, SEAT,
    WAVE_SIDE,
};
use crate::skin::Skin;
use crate::spring::{Spring, Spring2, MAX_DT};
use crate::state::{Mood, MoodConfig, MoodMachine, Signals};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PawPose {
    pub pos: Pt,
    /// 0 = resting, 1 = pushing a key down.
    pub press: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HindPose {
    pub pos: Pt,
    /// 0 = hidden behind the keyboard, 1 = fully raised onto a key.
    pub up: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleKind {
    Heart,
    Zzz,
    Star,
    /// The "?" of a puzzled head tilt.
    Question,
    /// A music note while the pet listens to music.
    Note,
}

/// The song bubble shown when the track changes (Now Playing). The text is kept only while
/// the bubble is on screen.
#[derive(Clone, Debug, PartialEq)]
pub struct SongBubble {
    /// Upper-case lines that the stroke font can draw: title, then artist (may be empty).
    pub title: String,
    pub artist: String,
    pub age: f32,
    pub life: f32,
}

/// How long the song bubble stays.
const SONG_LIFE: f32 = 4.0;
/// Longest bubble line, in characters.
const SONG_CHARS: usize = 22;

/// Upper-cases `s` and keeps what the stroke font can draw, cut to `SONG_CHARS` with "...".
fn bubble_line(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().flat_map(|c| c.to_uppercase()) {
        let c = match c {
            '\u{2019}' | '\u{2018}' | '`' => '\'',
            '\u{2013}' | '\u{2014}' => '-',
            c => c,
        };
        let drawable = c == ' ' || crate::glyphs::glyph(c).is_some();
        if drawable && !(c == ' ' && out.ends_with(' ')) {
            out.push(c);
        }
    }
    let out = out.trim().to_string();
    if out.chars().count() > SONG_CHARS {
        let cut: String = out.chars().take(SONG_CHARS - 3).collect();
        format!("{}...", cut.trim_end())
    } else {
        out
    }
}

/// A key the user just pressed, popping up from the dog's keyboard as a little keycap and
/// fading away. Only the label printed on the key is kept, and only for about a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyPopup {
    pub label: &'static str,
    /// Where it starts: the matching key on the dog's keyboard.
    pub from: Pt,
    pub age: f32,
    pub life: f32,
    /// Sideways drift and tilt, a little different for every pop-up.
    pub drift: f32,
    pub tilt: f32,
}

/// Closest the two front paws may come side by side (a paw is ~26 wide).
const PAW_GAP: f32 = 22.0;

/// Keeps the viewer-left paw to the left of the viewer-right paw so the arms never cross.
/// A paw that is only hovering or resting steps aside for one that is on a key or the
/// mouse; two pinned paws (keys stacked above each other) spread apart around their middle.
fn keep_paws_apart(targets: &mut [(Pt, f32); 2], pinned: [bool; 2]) {
    let (l, r) = (targets[0].0.x, targets[1].0.x);
    if l <= r - PAW_GAP {
        return;
    }
    match pinned {
        [true, false] => targets[1].0.x = l + PAW_GAP,
        [false, true] => targets[0].0.x = r - PAW_GAP,
        _ => {
            let mid = (l + r) / 2.0;
            targets[0].0.x = mid - PAW_GAP / 2.0;
            targets[1].0.x = mid + PAW_GAP / 2.0;
        }
    }
}

/// How long a key pop-up stays, and how many can be on screen at once.
pub const KEY_POPUP_LIFE: f32 = 1.1;
const MAX_KEY_POPUPS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub kind: ParticleKind,
    pub pos: Pt,
    pub vel: Pt,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    pub spin: f32,
}

/// Everything the renderer needs for one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub time: f32,
    pub mood: Mood,
    pub body_lift: f32,
    pub body_lean: f32,
    pub body_tilt: f32,
    pub body_squash: f32,
    /// Breathing, added to `body_squash` for the body but not for the front legs.
    pub body_breath: f32,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub head_tilt: f32,
    pub head_drop: f32,
    pub ear_perk: f32,
    pub ear_fold: f32,
    pub ear_twitch: [f32; 2],
    pub eye_open: f32,
    pub eye_happy: f32,
    pub gaze: Pt,
    pub pupil: f32,
    pub sparkle: f32,
    /// 0..1: the focused "in the zone" face while typing fast (slanted lids, ðŸ’¢ mark).
    pub focus: f32,
    pub mouth_open: f32,
    /// A big sleepy yawn (0..1): the mouth opens into a round "O".
    pub yawn: f32,
    pub tongue: f32,
    pub blush: f32,
    pub tail_wag: f32,
    pub paws: [PawPose; 2],
    pub hind: [HindPose; 2],
    /// Elbow of each front leg and knee of each back leg, solved by IK (NaN = not solved yet).
    pub elbows: [Pt; 2],
    pub knees: [Pt; 2],
    pub mouse_offset: Pt,
    /// Pressed amount of the user's left / right mouse button.
    pub mouse_buttons: [f32; 2],
    pub key_glow: [f32; KEY_COUNT],
    pub key_down: [bool; KEY_COUNT],
    pub marquee: f32,
    pub marquee_boost: f32,
    /// RGB backlight brightness (0 = off; fades in and out, dims and breathes during a nap)
    /// and where its rainbow has flowed to (0..1, wraps).
    pub rgb: f32,
    pub rgb_phase: f32,
    pub particles: Vec<Particle>,
    pub key_popups: Vec<KeyPopup>,
    /// The desk (keyboard, mouse and pad). Picked up, the dog drops it: it falls away and
    /// fades out; set down again, it pops back in with a bounce. `desk_shift` moves it down,
    /// `desk_rot` tips it, `desk_scale` grows it from its bottom edge, `desk_alpha` fades it.
    pub desk_shift: f32,
    pub desk_rot: f32,
    pub desk_scale: f32,
    pub desk_alpha: f32,
    /// Headphones on (0 = off, 1 = on); in between they slide on or off.
    pub headphones: f32,
    pub song: Option<SongBubble>,
}

impl Pose {
    pub fn neutral() -> Pose {
        Pose {
            time: 0.0,
            mood: Mood::Idle,
            body_lift: 0.0,
            body_lean: 0.0,
            body_tilt: 0.0,
            body_squash: 1.0,
            body_breath: 0.0,
            head_yaw: 0.0,
            head_pitch: 0.0,
            head_tilt: 0.0,
            head_drop: 0.0,
            ear_perk: 0.0,
            ear_fold: 0.0,
            ear_twitch: [0.0; 2],
            eye_open: 1.0,
            eye_happy: 0.0,
            gaze: Pt::ZERO,
            pupil: 1.0,
            sparkle: 0.0,
            focus: 0.0,
            mouth_open: 0.0,
            yawn: 0.0,
            tongue: 0.0,
            blush: 0.35,
            tail_wag: 0.0,
            paws: [PawPose { pos: paw_rest(0), press: 0.0 }, PawPose { pos: paw_rest(1), press: 0.0 }],
            hind: [HindPose { pos: SEAT, up: 0.0 }, HindPose { pos: SEAT, up: 0.0 }],
            elbows: [pt(f32::NAN, f32::NAN); 2],
            knees: [pt(f32::NAN, f32::NAN); 2],
            mouse_offset: Pt::ZERO,
            mouse_buttons: [0.0; 2],
            key_glow: [0.0; KEY_COUNT],
            key_down: [false; KEY_COUNT],
            marquee: 0.0,
            marquee_boost: 0.0,
            rgb: 0.0,
            rgb_phase: 0.0,
            particles: Vec::new(),
            key_popups: Vec::new(),
            desk_shift: 0.0,
            desk_rot: 0.0,
            desk_scale: 1.0,
            desk_alpha: 1.0,
            headphones: 0.0,
            song: None,
        }
    }
}

/// How long the desk takes to fall away when the dog is picked up.
const DESK_FALL_TIME: f32 = 0.36;
/// Set down again, the dog lands first, then the desk pops back in.
const DESK_BACK_DELAY: f32 = 0.16;
const DESK_POP_TIME: f32 = 0.42;

/// Desk placement `(shift, rot, scale, alpha)` `fall` seconds after it was dropped (while
/// held) or `back` seconds after the dog was set down.
fn desk_motion(held: bool, fall: f32, back: f32, spin: f32) -> (f32, f32, f32, f32) {
    if held {
        // A tiny hop as the paws let go, then gravity, tipping over and fading out.
        let t = fall.max(0.0);
        let shift = -90.0 * t + 900.0 * t * t;
        let rot = spin * 0.32 * smoothstep(0.0, DESK_FALL_TIME, t);
        let alpha = 1.0 - smoothstep(0.1, DESK_FALL_TIME, t);
        (shift, rot, 1.0, alpha)
    } else {
        let u = (back - DESK_BACK_DELAY) / DESK_POP_TIME;
        if u >= 1.0 || !u.is_finite() {
            return (0.0, 0.0, 1.0, 1.0);
        }
        let u = u.max(0.0);
        (0.0, 0.0, 0.5 + 0.5 * ease_out_back(u), smoothstep(0.0, 0.3, u))
    }
}

/// 0 → 1 with a springy overshoot near the end.
fn ease_out_back(x: f32) -> f32 {
    let c1 = 2.2;
    let c3 = c1 + 1.0;
    let x = x.clamp(0.0, 1.0) - 1.0;
    1.0 + c3 * x * x * x + c1 * x * x
}

/// Per-frame input from the platform layer.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameInput {
    /// Cursor position in canvas units (may be far outside the canvas).
    pub cursor: Option<Pt>,
    /// Cursor position on the monitor it is on, from (0, 0) top-left to (1, 1) bottom-right.
    /// The dog's mouse follows it around the pad.
    pub cursor_screen: Option<Pt>,
    /// The user is dragging the dog around.
    pub dragging: bool,
    /// Drag velocity in canvas units per second.
    pub drag_velocity: Pt,
    /// Music is playing and the pet should wear its headphones (Now Playing).
    pub music: bool,
}

const MAX_HELD: usize = 16;
/// How long a yawn takes.
const YAWN_TIME: f64 = 2.2;
/// Backspace presses within `HUH_WINDOW` seconds that make the dog tilt its head, puzzled.
const HUH_PRESSES: usize = 3;
const HUH_WINDOW: f64 = 1.6;
const HUH_TIME: f64 = 1.7;

/// 0 → 1 → 0 over a yawn: opens up, holds wide for a moment, closes.
fn yawn_curve(u: f32) -> f32 {
    if !(0.0..1.0).contains(&u) {
        return 0.0;
    }
    smoothstep(0.0, 0.32, u) * (1.0 - smoothstep(0.72, 1.0, u))
}
/// Canvas units the dog's mouse moves per raw mouse count, when only raw motion is known (a
/// game holding the cursor still, or the cursor stuck at a screen edge).
const MOUSE_RAW_GAIN: f32 = 0.025;
/// Where the paw holds the mouse, relative to the mouse's centre.
const MOUSE_GRIP: Pt = pt(2.0, -10.0);
/// Share of an arm's full reach it covers without the body leaning in.
const REACH_COMFORT: f32 = 0.86;
/// Furthest the body leans sideways, and dips, to bring a shoulder closer to a far target.
const MAX_REACH_LEAN: f32 = 16.0;
const MAX_REACH_DIP: f32 = 8.0;
/// Seconds the RGB backlight takes to fade in or out.
const RGB_FADE: f32 = 0.7;
const MAX_PARTICLES: usize = 48;
/// A key must be held this long before a back paw comes up for it. Normal fast typing
/// overlaps keys for a few dozen milliseconds; that must not summon extra paws.
pub const HIND_PAW_DELAY: f64 = 0.2;

fn soft_sat(x: f32) -> f32 {
    x / (1.0 + x * x).sqrt()
}

pub struct Pet {
    now: f64,
    rng: Rng,
    mood: MoodMachine,
    held: Vec<KeyId>,
    key_down: [bool; KEY_COUNT],
    key_glow: [f32; KEY_COUNT],
    key_presses: RateCounter,
    clicks: RateCounter,
    key_pressed_frame: bool,
    backspaces: RateCounter,
    mouse_events: bool,
    raw_mouse: Pt,
    buttons: [bool; 3],
    last_mouse: f64,
    last_key_down: f64,
    key_down_at: [f64; KEY_COUNT],
    prev_cursor: Option<Pt>,
    boops: f32,
    wpm: f32,
    pub keys_total: u64,
    pub clicks_total: u64,

    paw: [Spring2; 2],
    press: [Spring; 2],
    paw_key: [Option<KeyId>; 2],
    paw_release: [f64; 2],
    paw_last: [Pt; 2],
    hind: [Spring2; 2],
    hind_up: [Spring; 2],
    elbow: [Spring2; 2],
    knee: [Spring2; 2],
    joints_ready: bool,
    wave_until: f64,

    lift: Spring,
    lean: Spring,
    tilt: Spring,
    squash: Spring,
    yaw: Spring,
    pitch: Spring,
    head_tilt: Spring,
    drop: Spring,
    perk: Spring,
    fold: Spring,
    twitch: [Spring; 2],
    gaze: Spring2,
    pupil: Spring,
    sparkle: Spring,
    focus: Spring,
    happy: Spring,
    sleepy: Spring,
    mouth: Spring,
    tongue: Spring,
    blush: Spring,
    wag_speed: Spring,
    wag_amp: Spring,
    wag_phase: f32,
    mouse_off: Spring2,
    mouse_target: Pt,
    prev_screen: Option<Pt>,
    last_cursor_move: f64,
    /// 1 while the mouse paw holds the mouse: the paw is then glued to it exactly.
    grip: Spring,
    mouse_btn: [Spring; 2],

    next_blink: f64,
    blink_start: f64,
    next_twitch: f64,
    next_curious: f64,
    curious_until: f64,
    curious_dir: f32,
    next_blep: f64,
    blep_until: f64,
    next_heart: f64,
    headphones: Spring,
    next_note: f64,
    song: Option<SongBubble>,
    next_z: f64,
    yawn_start: f64,
    next_yawn: f64,
    pre_sleep_yawned: bool,
    huh_until: f64,
    huh_ready: f64,
    huh_dir: f32,
    next_hop: f64,
    hops_left: u8,
    breath_phase: f32,
    marquee: f32,
    /// RGB backlight: how far it has faded in (linear 0..1), its nap dimming, and its phase.
    rgb_on: f32,
    rgb_dim: f32,
    rgb_phase: f32,
    desk_fall_at: f64,
    desk_back_at: f64,
    desk_spin: f32,
    desk_sparkled: bool,
    landed_until: f64,
    particles: Vec<Particle>,
    popups: Vec<KeyPopup>,
    pose: Pose,
}

impl Pet {
    pub fn new(seed: u32) -> Pet {
        let rest = [paw_rest(0), paw_rest(1)];
        let paw_spring = |p: Pt| Spring2::new(p, 800.0, 42.0);
        Pet {
            now: 0.0,
            rng: Rng::new(seed ^ 0x9E37_79B9),
            mood: MoodMachine::new(0.0),
            held: Vec::with_capacity(MAX_HELD),
            key_down: [false; KEY_COUNT],
            key_glow: [0.0; KEY_COUNT],
            key_presses: RateCounter::default(),
            clicks: RateCounter::default(),
            key_pressed_frame: false,
            backspaces: RateCounter::default(),
            mouse_events: false,
            raw_mouse: Pt::ZERO,
            buttons: [false; 3],
            last_mouse: f64::NEG_INFINITY,
            last_key_down: f64::NEG_INFINITY,
            key_down_at: [0.0; KEY_COUNT],
            prev_cursor: None,
            boops: 0.0,
            wpm: 0.0,
            keys_total: 0,
            clicks_total: 0,
            paw: [paw_spring(rest[0]), paw_spring(rest[1])],
            press: [Spring::new(0.0, 1200.0, 50.0); 2],
            paw_key: [None; 2],
            paw_release: [f64::NEG_INFINITY; 2],
            paw_last: rest,
            hind: [Spring2::new(SEAT, 500.0, 34.0); 2],
            hind_up: [Spring::new(0.0, 380.0, 30.0); 2],
            elbow: [Spring2::new(Pt::ZERO, 900.0, 50.0); 2],
            knee: [Spring2::new(Pt::ZERO, 900.0, 50.0); 2],
            joints_ready: false,
            wave_until: f64::NEG_INFINITY,
            lift: Spring::bouncy(0.0),
            lean: Spring::soft(0.0),
            tilt: Spring::soft(0.0),
            squash: Spring::new(1.0, 200.0, 16.0),
            yaw: Spring::soft(0.0),
            pitch: Spring::soft(0.0),
            head_tilt: Spring::soft(0.0),
            drop: Spring::new(0.0, 90.0, 14.0),
            perk: Spring::new(0.0, 220.0, 16.0),
            fold: Spring::new(0.0, 160.0, 18.0),
            twitch: [Spring::new(0.0, 520.0, 13.0); 2],
            gaze: Spring2::new(Pt::ZERO, 320.0, 30.0),
            pupil: Spring::new(1.0, 260.0, 20.0),
            sparkle: Spring::soft(0.0),
            focus: Spring::soft(0.0),
            happy: Spring::new(0.0, 300.0, 26.0),
            sleepy: Spring::new(0.0, 60.0, 14.0),
            mouth: Spring::new(0.0, 300.0, 24.0),
            tongue: Spring::new(0.0, 200.0, 20.0),
            blush: Spring::soft(0.35),
            wag_speed: Spring::new(2.6, 40.0, 12.0),
            wag_amp: Spring::new(0.16, 40.0, 12.0),
            wag_phase: 0.0,
            // Stiff and critically damped: tracks the cursor closely, never overshoots.
            mouse_off: Spring2::new(Pt::ZERO, 900.0, 60.0),
            mouse_target: Pt::ZERO,
            prev_screen: None,
            last_cursor_move: f64::NEG_INFINITY,
            grip: Spring::new(0.0, 900.0, 60.0),
            mouse_btn: [Spring::new(0.0, 1200.0, 50.0); 2],
            next_blink: 1.5,
            blink_start: f64::NEG_INFINITY,
            next_twitch: 4.0,
            next_curious: 8.0,
            curious_until: f64::NEG_INFINITY,
            curious_dir: 1.0,
            next_blep: 20.0,
            blep_until: f64::NEG_INFINITY,
            next_heart: 0.0,
            headphones: Spring::new(0.0, 60.0, 11.0),
            next_note: 0.0,
            song: None,
            next_z: 0.0,
            yawn_start: f64::NEG_INFINITY,
            next_yawn: 30.0,
            pre_sleep_yawned: false,
            huh_until: f64::NEG_INFINITY,
            huh_ready: 0.0,
            huh_dir: 1.0,
            next_hop: 0.0,
            hops_left: 0,
            breath_phase: 0.0,
            marquee: 0.0,
            rgb_on: 0.0,
            rgb_dim: 1.0,
            rgb_phase: 0.0,
            desk_fall_at: f64::NEG_INFINITY,
            desk_back_at: f64::NEG_INFINITY,
            desk_spin: 1.0,
            desk_sparkled: true,
            landed_until: f64::NEG_INFINITY,
            particles: Vec::new(),
            popups: Vec::new(),
            pose: Pose::neutral(),
        }
    }

    pub fn pose(&self) -> &Pose {
        &self.pose
    }

    pub fn mood(&self) -> Mood {
        self.mood.mood
    }

    pub fn now(&self) -> f64 {
        self.now
    }

    pub fn seconds_since_input(&self) -> f64 {
        self.mood.seconds_since_input(self.now)
    }

    /// True while something is visibly moving fast enough to deserve the higher frame rate.
    pub fn is_lively(&self) -> bool {
        self.seconds_since_input() < 2.0
            || !self.particles.is_empty()
            || !self.popups.is_empty()
            || !matches!(self.mood.mood, Mood::Idle | Mood::Sleep)
            || !self.lift.is_settled()
            || self.now - self.yawn_start < YAWN_TIME
            || self.now < self.huh_until
            || self.now - self.desk_back_at < (DESK_BACK_DELAY + DESK_POP_TIME + 0.6) as f64
            || (self.rgb_on > 0.0 && self.rgb_on < 1.0)
    }

    pub fn rig(&self, skin: &Skin) -> Rig {
        Rig::new(&skin.shape, &self.pose)
    }

    /// Is this canvas point on the dog's head?
    pub fn head_hit(&self, p: Pt, skin: &Skin) -> bool {
        self.rig(skin).head_contains(p)
    }

    /// Waves hello with the viewer-right paw for a moment.
    pub fn wave(&mut self) {
        self.wave_until = self.now + 1.8;
    }

    /// A click on the head: counts as a big pat.
    pub fn boop(&mut self) {
        self.boops = (self.boops + 60.0).min(120.0);
    }

    pub fn handle(&mut self, ev: InputEvent) {
        match ev {
            InputEvent::KeyDown(k) => {
                let i = k.0 as usize;
                if i >= KEY_COUNT || self.key_down[i] {
                    return; // out of range or auto-repeat
                }
                self.key_down[i] = true;
                self.held.retain(|&h| h != k);
                if self.held.len() >= MAX_HELD {
                    let old = self.held.remove(0);
                    self.key_down[old.0 as usize] = false;
                }
                self.held.push(k);
                self.key_presses.push(self.now);
                if k == crate::keymap::key(0, 13) {
                    // Backspace
                    self.backspaces.push(self.now);
                }
                self.key_pressed_frame = true;
                self.key_down_at[i] = self.now;
                self.last_key_down = self.now;
                self.keys_total += 1;
                self.key_glow[i] = 1.0;
            }
            InputEvent::KeyUp(k) => {
                let i = k.0 as usize;
                if i < KEY_COUNT {
                    self.key_down[i] = false;
                }
                self.held.retain(|&h| h != k);
            }
            InputEvent::MouseMove { dx, dy } => {
                if dx.is_finite() && dy.is_finite() {
                    self.raw_mouse += pt(dx, dy);
                }
            }
            InputEvent::MouseButton { button, down } => {
                let i = match button {
                    MouseButton::Left => 0,
                    MouseButton::Right => 1,
                    MouseButton::Middle => 2,
                };
                if down && !self.buttons[i] {
                    self.clicks.push(self.now);
                    self.clicks_total += 1;
                }
                self.buttons[i] = down;
                self.mouse_events = true;
            }
            InputEvent::Wheel(_) => self.mouse_events = true,
            InputEvent::ReleaseAll => {
                self.held.clear();
                self.key_down = [false; KEY_COUNT];
                self.buttons = [false; 3];
            }
        }
    }

    /// Front paws [viewer-left, viewer-right] and back paws for the keys being held.
    fn assign_keys(&self, mousing: bool, waving: bool, now: f64) -> ([Option<KeyId>; 2], [Option<KeyId>; 2]) {
        let mut front = [None; 2];
        let mut hind = [None; 2];
        let mut free = [true; 2];
        free[MOUSE_SIDE] &= !mousing;
        free[WAVE_SIDE] &= !waving;
        for &k in self.held.iter().rev() {
            let p = preferred_side(k);
            let o = 1 - p;
            if free[p] && front[p].is_none() {
                front[p] = Some(k);
            } else if free[o] && front[o].is_none() {
                front[o] = Some(k);
            } else if now - self.key_down_at[k.0 as usize] < HIND_PAW_DELAY {
                // A quick overlap while typing: no extra paw.
            } else if hind[p].is_none() {
                hind[p] = Some(k);
            } else if hind[o].is_none() {
                hind[o] = Some(k);
            }
        }
        // Never cross the arms: with a key under each paw, the viewer-left paw takes the
        // key further left.
        if let (Some(a), Some(b)) = (front[0], front[1]) {
            if free[0] && free[1] && key_center(a).x > key_center(b).x {
                front = [Some(b), Some(a)];
            }
        }
        (front, hind)
    }

    /// Shows a pressed key as a keycap popping up from key `id` with `label` printed on it.
    /// The platform layer calls this on a fresh key press (not on auto-repeat), and only when
    /// the user has key pop-ups turned on.
    pub fn show_key(&mut self, id: KeyId, label: &'static str) {
        // No keyboard to pop out of while the dog is held up.
        if self.mood.mood == Mood::Scruff {
            return;
        }
        if self.popups.len() >= MAX_KEY_POPUPS {
            self.popups.remove(0);
        }
        let drift = self.rng.range(-7.0, 7.0);
        let tilt = self.rng.range(-0.14, 0.14);
        self.popups.push(KeyPopup { label, from: key_center(id), age: 0.0, life: KEY_POPUP_LIFE, drift, tilt });
    }

    /// Shows the song bubble for a new track. Titles in scripts the stroke font cannot draw
    /// show as a plain "NOW PLAYING".
    pub fn show_song(&mut self, title: &str, artist: &str) {
        let mut t = bubble_line(title);
        let mut a = bubble_line(artist);
        if t.chars().filter(|c| c.is_ascii_alphanumeric()).count() < 2 {
            t = "NOW PLAYING".into();
            a.clear();
        }
        if a.chars().filter(|c| c.is_ascii_alphanumeric()).count() < 2 {
            a.clear();
        }
        self.song = Some(SongBubble { title: t, artist: a, age: 0.0, life: SONG_LIFE });
    }

    /// Hides the song bubble right away.
    pub fn hide_song(&mut self) {
        self.song = None;
    }

    fn spawn(&mut self, kind: ParticleKind, pos: Pt, vel: Pt, life: f32, size: f32) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
        }
        let spin = self.rng.range(-1.5, 1.5);
        self.particles.push(Particle { kind, pos, vel, age: 0.0, life, size, spin });
    }

    fn on_enter(&mut self, mood: Mood, prev: Mood, rig: &Rig) {
        match mood {
            Mood::Zoomies => {
                self.hops_left = 3;
                self.next_hop = self.now;
                let c = rig.body.map(pt(0.0, -80.0));
                for i in 0..8 {
                    let a = i as f32 / 8.0 * 2.0 * PI + self.rng.range(-0.2, 0.2);
                    let v = pt(a.cos(), a.sin()) * self.rng.range(70.0, 110.0);
                    let size = self.rng.range(4.0, 6.5);
                    self.spawn(ParticleKind::Star, c + v * 0.3, v, 0.8, size);
                }
            }
            Mood::Pat => self.next_heart = self.now,
            Mood::Sleep => self.next_z = self.now + 0.8,
            Mood::Scruff => {
                // Picked up: the dog lets go of its desk and it drops away.
                self.desk_fall_at = self.now;
                self.popups.clear();
            }
            _ => {}
        }
        if prev == Mood::Scruff {
            // Set down: a soft landing (lift and stretch spring back with a little bounce),
            // a happy squint, then the desk pops back in.
            self.desk_back_at = self.now;
            self.desk_sparkled = false;
            self.lift.kick(60.0);
            self.landed_until = self.now + 0.9;
        }
        if prev == Mood::Sleep {
            self.wave_until = self.now + 1.8;
            // Waking up: a quick double blink.
            self.blink_start = self.now + 0.12;
            self.next_blink = self.now + 0.5;
        }
    }

    pub fn update(&mut self, dt: f32, input: &FrameInput, skin: &Skin, cfg: &MoodConfig) {
        let dt = if dt.is_finite() { dt.clamp(0.0, MAX_DT) } else { 0.0 };
        self.now += dt as f64;
        let now = self.now;
        let t = now as f32;
        let rig = self.rig(skin);

        // ---- signals -------------------------------------------------------------------
        let mut cursor_speed = 0.0;
        let mut stroke = 0.0;
        let mut cursor_moved = false;
        if let (Some(c), Some(p)) = (input.cursor, self.prev_cursor) {
            let d = (c - p).len();
            if d.is_finite() {
                cursor_moved = d > 0.3;
                if dt > 0.0 {
                    cursor_speed = d / dt;
                }
                if !input.dragging && rig.head_contains(c) && rig.head_contains(p) {
                    stroke = d.min(40.0);
                }
            }
        }
        self.prev_cursor = input.cursor.filter(|c| c.is_finite());
        stroke += std::mem::take(&mut self.boops);
        let raw = std::mem::take(&mut self.raw_mouse);
        let screen = input.cursor_screen.filter(|s| s.is_finite());
        let screen_moved = match (screen, self.prev_screen) {
            (Some(a), Some(b)) => (a - b).len() > 1e-5,
            (Some(_), None) => true,
            _ => false,
        };
        self.prev_screen = screen;
        let mouse_active = cursor_moved || screen_moved || raw.len() > 0.5 || self.mouse_events;
        if mouse_active {
            self.last_mouse = now;
        }
        let wpm_now = wpm(&self.key_presses, now);
        self.wpm += (wpm_now - self.wpm) * (1.0 - (-dt * 3.0).exp());
        let signals = Signals {
            key_pressed: self.key_pressed_frame,
            mouse_active,
            wpm: self.wpm,
            cursor_speed,
            click_burst: self.clicks.count_since(now - 1.2) >= 8,
            stroke,
            dragging: input.dragging,
        };
        self.key_pressed_frame = false;
        self.mouse_events = false;

        // ---- mouse on its pad ----------------------------------------------------------
        // The mouse sits where the cursor is on its screen, so it moves exactly as much as
        // the real one. When only raw motion arrives (a game holds the cursor still, or the
        // cursor is pinned at a screen edge), it is moved by that motion instead and slides
        // back to the cursor's spot once the motion stops.
        let home = screen.map(mouse_spot).unwrap_or(Pt::ZERO);
        if screen_moved {
            self.mouse_target = home;
            self.last_cursor_move = now;
        } else {
            if raw.len() > 0.5 && now - self.last_cursor_move > 0.1 {
                self.mouse_target = clamp_mouse(self.mouse_target + raw * MOUSE_RAW_GAIN);
            }
            self.mouse_target = home + (self.mouse_target - home) * (-dt * 1.2).exp();
        }
        self.mouse_off.set_target(self.mouse_target);
        for i in 0..2 {
            self.mouse_btn[i].target = if self.buttons[i] { 1.0 } else { 0.0 };
        }

        let prev = self.mood.mood;
        let mood = self.mood.update(now, dt, &signals, cfg);
        if mood != prev {
            self.on_enter(mood, prev, &rig);
            if mood == Mood::Scruff {
                // The desk tips the way it was jerked.
                let vx = if input.drag_velocity.x.is_finite() { input.drag_velocity.x } else { 0.0 };
                self.desk_spin = if vx < 0.0 { 1.0 } else { -1.0 };
            }
        }

        // ---- yawning -------------------------------------------------------------------
        // Every so often while idle, and once just before dozing off, a big sleepy yawn.
        // Any input (a mood other than idle) cuts it short.
        let idle_for = self.seconds_since_input();
        if mood != Mood::Idle || !cfg.yawn {
            self.yawn_start = f64::NEG_INFINITY;
        }
        if idle_for < 1.0 {
            self.pre_sleep_yawned = false;
        }
        if cfg.yawn && mood == Mood::Idle && now - self.yawn_start >= YAWN_TIME {
            let pre_sleep = cfg.sleep && !self.pre_sleep_yawned && idle_for >= cfg.sleep_after - 3.0;
            if pre_sleep || (idle_for > 15.0 && now >= self.next_yawn) {
                self.yawn_start = now;
                self.pre_sleep_yawned |= pre_sleep;
                self.next_yawn = now + self.rng.range(40.0, 80.0) as f64;
            }
        }
        let yawn = yawn_curve(((now - self.yawn_start) / YAWN_TIME) as f32);

        // ---- "huh?" ----------------------------------------------------------------------
        // A few quick Backspaces: the dog tilts its head, puzzled, and a "?" pops up.
        let calm = matches!(mood, Mood::Idle | Mood::Typing | Mood::Excited);
        if cfg.huh && calm && now >= self.huh_ready && self.backspaces.count_since(now - HUH_WINDOW) >= HUH_PRESSES {
            self.huh_until = now + HUH_TIME;
            self.huh_ready = now + HUH_TIME + 3.0;
            self.huh_dir = if self.rng.f32() < 0.5 { -1.0 } else { 1.0 };
            let side = self.huh_dir;
            let at = rig.head.center + pt(side * 94.0, -14.0);
            self.spawn(ParticleKind::Question, at, pt(side * 5.0, -15.0), 1.6, 13.0);
            let ear = if side < 0.0 { 0 } else { 1 };
            self.twitch[ear].kick(6.0);
        }
        if !calm || !cfg.huh {
            self.huh_until = self.huh_until.min(now);
        }
        let huh = if now < self.huh_until {
            let u = ((self.huh_until - now) / HUH_TIME) as f32;
            smoothstep(0.0, 0.25, u) * smoothstep(1.0, 0.85, u)
        } else {
            0.0
        };

        // ---- head look -----------------------------------------------------------------
        let head_c = rig.head.center;
        let (mut yaw_t, mut pitch_t, mut gaze_t) = (0.0, 0.0, Pt::ZERO);
        if let Some(c) = input.cursor.filter(|c| c.is_finite()) {
            let d = c - head_c;
            yaw_t = 0.42 * soft_sat(d.x / 240.0);
            pitch_t = 0.24 * soft_sat(d.y / 280.0);
            gaze_t = (d * (1.0 / 150.0)).clamp_len(1.0);
            if self.seconds_since_input() > 8.0 {
                yaw_t *= 0.5;
                pitch_t *= 0.5;
                gaze_t = gaze_t * 0.5;
            }
        }
        let drag_v = if input.drag_velocity.is_finite() { input.drag_velocity } else { Pt::ZERO };
        match mood {
            Mood::Sleep => {
                yaw_t = 0.0;
                pitch_t = 0.3;
                gaze_t = Pt::ZERO;
            }
            Mood::Pat => {
                yaw_t *= 0.25;
                pitch_t = -0.06;
            }
            Mood::Scruff => {
                yaw_t = (-drag_v.x * 0.0006).clamp(-0.3, 0.3);
                pitch_t = 0.05;
                gaze_t = pt((-drag_v.x * 0.003).clamp(-1.0, 1.0), 0.3);
            }
            _ => {}
        }
        self.yaw.target = yaw_t * (1.0 - 0.6 * huh);
        // A yawn tips the head back; a puzzled tilt looks straight at you.
        self.pitch.target = pitch_t - 0.16 * yawn;
        self.gaze.set_target(gaze_t);

        if mood == Mood::Idle && now >= self.next_curious {
            self.curious_until = now + self.rng.range(1.2, 2.2) as f64;
            self.curious_dir = if self.rng.f32() < 0.5 { -1.0 } else { 1.0 };
            self.next_curious = now + self.rng.range(7.0, 14.0) as f64;
        }
        self.head_tilt.target = match mood {
            Mood::Idle if now < self.curious_until => 0.14 * self.curious_dir,
            Mood::Pat => 0.1 * (t * 3.5).sin(),
            Mood::Sleep => 0.1,
            Mood::Scruff => (drag_v.x * 0.0004).clamp(-0.2, 0.2),
            Mood::Zoomies => 0.12 * (t * 9.0).sin(),
            _ => 0.0,
        } + 0.3 * self.huh_dir * huh;
        self.drop.target = match mood {
            Mood::Sleep => 18.0,
            Mood::Chase => 6.0,
            Mood::Pat => 2.0,
            _ => 0.0,
        };

        // ---- music -----------------------------------------------------------------------
        // Headphones on while music plays; the head sways and nods to a relaxed 104 bpm, and
        // a note floats up now and then.
        self.headphones.target = if input.music { 1.0 } else { 0.0 };
        let grooving = input.music && matches!(mood, Mood::Idle | Mood::Typing | Mood::Excited | Mood::Pat);
        if grooving {
            let beat = (now * 104.0 / 60.0) as f32;
            self.head_tilt.target += 0.06 * (PI * beat).sin();
            self.drop.target += 2.6 * (PI * beat).sin().abs();
            if now >= self.next_note {
                let s = if self.rng.f32() < 0.5 { -1.0 } else { 1.0 };
                let c = rig.head.center + pt(s * self.rng.range(44.0, 62.0), self.rng.range(-50.0, -30.0));
                let v = pt(s * self.rng.range(6.0, 16.0), self.rng.range(-42.0, -30.0));
                let size = self.rng.range(8.0, 11.0);
                self.spawn(ParticleKind::Note, c, v, 2.2, size);
                self.next_note = now + self.rng.range(1.3, 2.6) as f64;
            }
        }

        // ---- paws ----------------------------------------------------------------------
        // Once the mouse is used, the mouse paw stays resting on it (it doesn't hop back to the
        // keys after a pause); as soon as you type, both front paws go back to the keys.
        let mousing = self.last_mouse > self.last_key_down
            && matches!(mood, Mood::Idle | Mood::Typing | Mood::Excited | Mood::Chase | Mood::Pat);
        let waving = now < self.wave_until && matches!(mood, Mood::Idle | Mood::Typing | Mood::Excited);
        let (front, hind) = self.assign_keys(mousing, waving, now);
        // The paw heads for where the mouse is going; once it holds the mouse it is glued to it.
        let mouse_pos = MOUSE_REST + self.mouse_target;
        let mut holding_mouse = false;
        let swing = pt((-drag_v.x * 0.03).clamp(-16.0, 16.0), (-drag_v.y * 0.02).clamp(-10.0, 10.0));
        let mut targets = [(Pt::ZERO, 0.0f32); 2];
        // Whether each paw is pinned to something (a key or the mouse) rather than hovering.
        let mut pinned = [false; 2];
        for side in 0..2 {
            let s = side_sign(side);
            // Remember where a paw let go of a key so it can hover there for a moment.
            if let (Some(prev_key), None) = (self.paw_key[side], front[side]) {
                self.paw_release[side] = now;
                self.paw_last[side] = key_center(prev_key);
            }
            self.paw_key[side] = front[side];
            let rest = paw_rest(side);
            let (target, press) = match mood {
                // Held up: the front legs hang down limp, swinging a little.
                Mood::Scruff => (rig.shoulder(side) + pt(s * 4.0, 62.0) + swing, 0.0),
                Mood::Zoomies => {
                    let wave = (t * 16.0 + side as f32 * PI).sin() * 10.0;
                    (rig.shoulder(side) + pt(s * 22.0, 30.0 + wave), 0.0)
                }
                Mood::Sleep => (rest + pt(-s * 7.0, 3.0), 0.0),
                _ if waving && side == WAVE_SIDE => {
                    // Paw raised beside the cheek, swaying side to side.
                    (rig.shoulder(side) + pt(s * (46.0 + (t * 12.0).sin() * 8.0), -44.0 + (t * 24.0).sin() * 2.0), 0.0)
                }
                _ => {
                    if side == MOUSE_SIDE && mousing {
                        let b = self.mouse_btn[0].value.max(self.mouse_btn[1].value);
                        pinned[side] = true;
                        holding_mouse = true;
                        (mouse_pos + MOUSE_GRIP, b)
                    } else if let Some(k) = front[side] {
                        pinned[side] = true;
                        (key_center(k) + pt(0.0, -2.0), 1.0)
                    } else if now - self.paw_release[side] < 0.28 {
                        (self.paw_last[side] + pt(0.0, -6.0), 0.0)
                    } else {
                        (rest, 0.0)
                    }
                }
            };
            targets[side] = (target, press);

            let hind_key = if matches!(mood, Mood::Scruff | Mood::Zoomies | Mood::Sleep) { None } else { hind[side] };
            match hind_key {
                // Held up: the back legs dangle under the belly, toe beans showing.
                None if mood == Mood::Scruff => {
                    self.hind[side].set_target(rig.hip(side) + pt(-s * 5.0, 54.0) + swing * 0.8);
                    self.hind_up[side].target = 1.0;
                }
                Some(k) => {
                    self.hind[side].set_target(key_center(k) + pt(0.0, -1.0));
                    self.hind_up[side].target = 1.0;
                }
                None => {
                    self.hind[side].set_target(rig.hip(side));
                    self.hind_up[side].target = 0.0;
                }
            }
        }

        if matches!(mood, Mood::Idle | Mood::Typing | Mood::Excited | Mood::Chase | Mood::Pat) && !waving {
            keep_paws_apart(&mut targets, pinned);
        }
        for side in 0..2 {
            self.paw[side].set_target(targets[side].0);
            self.press[side].target = targets[side].1;
        }

        self.grip.target = if holding_mouse { 1.0 } else { 0.0 };

        // ---- body ----------------------------------------------------------------------
        // Arms have rigid bones, so a paw going for a far key or the mouse can't just stretch:
        // the body leans towards it (and dips a little for the far rows), like reaching across
        // a desk. Measured from where the shoulders are when sitting straight, so the lean
        // doesn't feed back into itself.
        let reach = {
            let sit = Rig::new(&skin.shape, &Pose::neutral());
            let (upper, lower) = sit.arm_bones();
            let comfortable = REACH_COMFORT * (upper + lower);
            let mut push = Pt::ZERO;
            for side in 0..2 {
                if pinned[side] {
                    let v = targets[side].0 - sit.shoulder(side);
                    push += v.normalized() * (v.len() - comfortable).max(0.0);
                }
            }
            push
        };
        self.lean.target = match mood {
            Mood::Scruff => (-drag_v.x * 0.01).clamp(-6.0, 6.0),
            Mood::Idle | Mood::Typing | Mood::Excited | Mood::Chase | Mood::Pat => (reach.x * 0.75).clamp(-MAX_REACH_LEAN, MAX_REACH_LEAN),
            _ => 0.0,
        };
        self.tilt.target = match mood {
            // Dangling: a gentle pendulum sway on top of the swing from the drag.
            Mood::Scruff => (drag_v.x * 0.00025).clamp(-0.15, 0.15) + 0.035 * (t * 2.6).sin(),
            // Reaching: the top of the body tips a little further than the seat.
            Mood::Idle | Mood::Typing | Mood::Excited | Mood::Chase | Mood::Pat => self.lean.target * 0.004,
            _ => 0.0,
        };
        // It hangs down from where it is held, so the head stays put and the body drops into the
        // space the desk left. Reaching for the far rows dips the body towards them.
        self.lift.target = match mood {
            Mood::Scruff => 18.0,
            Mood::Idle | Mood::Typing | Mood::Excited | Mood::Chase | Mood::Pat => (reach.y * 0.45).clamp(0.0, MAX_REACH_DIP),
            _ => 0.0,
        };
        // Held up, the dog hangs long like a noodle. A yawn stretches it a little taller.
        self.squash.target = if mood == Mood::Scruff { 1.22 } else { 1.0 + 0.05 * yawn };
        if mood == Mood::Zoomies && self.hops_left > 0 && now >= self.next_hop {
            self.lift.kick(-300.0);
            self.squash.kick(1.6);
            self.hops_left -= 1;
            self.next_hop = now + 0.38;
        }

        // ---- ears ----------------------------------------------------------------------
        self.perk.target = match mood {
            Mood::Excited | Mood::Chase | Mood::Scruff | Mood::Zoomies => 1.0,
            Mood::Typing => 0.35,
            _ => 0.0f32,
        }
        .max(0.7 * huh);
        self.fold.target = match mood {
            Mood::Pat => 0.85,
            Mood::Sleep => 0.5,
            _ => 0.0f32,
        }
        .max(0.45 * yawn);
        if matches!(mood, Mood::Idle | Mood::Typing) && now >= self.next_twitch {
            let side = (self.rng.next_u32() % 2) as usize;
            let kick = self.rng.range(4.0, 7.0);
            self.twitch[side].kick(kick);
            self.next_twitch = now + self.rng.range(4.0, 10.0) as f64;
        }

        // ---- eyes & face ---------------------------------------------------------------
        if mood != Mood::Sleep && now >= self.next_blink {
            self.blink_start = now;
            let double = self.rng.f32() < 0.2;
            self.next_blink = now + if double { 0.3 } else { self.rng.range(2.4, 6.0) as f64 };
        }
        let landed = now < self.landed_until;
        self.happy.target = if matches!(mood, Mood::Pat | Mood::Zoomies) || landed { 1.0 } else { 0.0 };
        self.sleepy.target = if mood == Mood::Sleep { 1.0 } else { 0.0 };
        self.pupil.target = match mood {
            Mood::Chase => 1.38,
            Mood::Zoomies => 1.2,
            // Typing fast: concentrating, pupils a little tighter.
            Mood::Excited => 0.9,
            Mood::Scruff => 0.92,
            // Puzzled: big round curious eyes.
            _ => 1.0 + 0.22 * huh,
        };
        self.sparkle.target = if matches!(mood, Mood::Chase | Mood::Zoomies) { 1.0 } else { 0.0 };
        self.focus.target = if mood == Mood::Excited { 1.0 } else { 0.0 };
        if mood == Mood::Idle && now >= self.next_blep {
            self.blep_until = now + 1.6;
            self.next_blep = now + self.rng.range(14.0, 30.0) as f64;
        }
        self.mouth.target = match mood {
            Mood::Zoomies => 1.0,
            Mood::Chase => 0.85,
            Mood::Pat => 0.75,
            Mood::Scruff => 0.4,
            _ => 0.0,
        };
        self.tongue.target = match mood {
            Mood::Zoomies | Mood::Chase | Mood::Pat => 1.0,
            // Concentration tongue: a little blep while typing hard.
            Mood::Excited => 0.55,
            Mood::Idle if now < self.blep_until => 0.6,
            _ => 0.0,
        };
        self.blush.target = match mood {
            Mood::Pat => 1.0,
            Mood::Zoomies => 0.8,
            Mood::Scruff => 0.6,
            Mood::Excited => 0.55,
            Mood::Sleep => 0.25,
            _ => 0.35,
        };

        // ---- tail: wag speed follows typing speed -------------------------------------
        let (speed, amp) = match mood {
            Mood::Sleep => (0.9, 0.04),
            Mood::Idle => (2.6, 0.16),
            Mood::Typing => (3.5 + self.wpm * 0.09, 0.27),
            Mood::Excited => (10.0 + self.wpm * 0.03, 0.36),
            Mood::Chase | Mood::Pat | Mood::Zoomies => (15.0, 0.46),
            Mood::Scruff => (7.0, 0.3),
        };
        self.wag_speed.target = speed.min(17.0);
        self.wag_amp.target = amp;

        // ---- step ----------------------------------------------------------------------
        for s in self.paw.iter_mut().chain(self.hind.iter_mut()) {
            s.step(dt);
        }
        self.mouse_off.step(dt);
        self.grip.step(dt);
        // The paw holding the mouse rides on it, so the two move as one.
        let grip_pt = MOUSE_REST + self.mouse_off.value() + MOUSE_GRIP;
        let grip = self.grip.value.clamp(0.0, 1.0);
        let paws = [0, 1].map(|side| {
            let p = self.paw[side].value();
            if side == MOUSE_SIDE {
                p.lerp(grip_pt, grip)
            } else {
                p
            }
        });
        // Inverse kinematics: elbows and knees follow the paws. A stiff spring on top smooths
        // the rare moment where the bend flips sides, so limbs never snap.
        let (upper, lower) = rig.arm_bones();
        let (thigh, shin) = rig.leg_bones();
        for side in 0..2 {
            let s = side_sign(side);
            // A waving arm folds out and down beside the cheek.
            let prefer = if waving && side == WAVE_SIDE { [s * 0.6, 1.0, 0.4] } else { crate::limb::front_bend(s) };
            let elbow = crate::limb::solve_arm(rig.shoulder(side), paws[side], upper, lower, prefer);
            let hip = rig.hip(side);
            let foot = hip.lerp(self.hind[side].value(), self.hind_up[side].value.clamp(0.0, 1.0));
            let knee = crate::limb::solve_elbow(hip, foot, thigh, shin, pt(s, 0.2));
            if self.joints_ready {
                self.elbow[side].set_target(elbow);
                self.knee[side].set_target(knee);
                self.elbow[side].step(dt);
                self.knee[side].step(dt);
            } else {
                self.elbow[side].snap(elbow);
                self.knee[side].snap(knee);
            }
        }
        self.joints_ready = true;
        self.gaze.step(dt);
        let paired = self
            .press
            .iter_mut()
            .chain(self.hind_up.iter_mut())
            .chain(self.twitch.iter_mut())
            .chain(self.mouse_btn.iter_mut());
        for s in paired.chain([
            &mut self.lift,
            &mut self.lean,
            &mut self.tilt,
            &mut self.squash,
            &mut self.yaw,
            &mut self.pitch,
            &mut self.head_tilt,
            &mut self.drop,
            &mut self.headphones,
            &mut self.perk,
            &mut self.fold,
            &mut self.pupil,
            &mut self.sparkle,
            &mut self.focus,
            &mut self.happy,
            &mut self.sleepy,
            &mut self.mouth,
            &mut self.tongue,
            &mut self.blush,
            &mut self.wag_speed,
            &mut self.wag_amp,
        ]) {
            s.step(dt);
        }
        self.wag_phase = (self.wag_phase + self.wag_speed.value * dt) % (2.0 * PI);
        let sleeping = mood == Mood::Sleep;
        self.breath_phase = (self.breath_phase + dt * if sleeping { 1.3 } else { 2.2 }) % (2.0 * PI);

        for i in 0..KEY_COUNT {
            self.key_glow[i] = if self.key_down[i] { 1.0 } else { (self.key_glow[i] - dt * 3.5).max(0.0) };
        }
        let boost = (self.held.len() as f32 / 4.0 + self.wpm / 140.0).clamp(0.0, 1.0);
        self.marquee = (self.marquee + dt * (0.22 + 0.5 * boost)).fract();
        // RGB backlight: fades over RGB_FADE seconds, flows a little faster while typing, and
        // during a nap dims to a slow breathing glow.
        let step = dt / RGB_FADE;
        self.rgb_on = if cfg.rgb { (self.rgb_on + step).min(1.0) } else { (self.rgb_on - step).max(0.0) };
        let dim = if sleeping { 0.42 + 0.14 * (self.now as f32 * 1.1).sin() } else { 1.0 };
        self.rgb_dim += (dim - self.rgb_dim) * (1.0 - (-dt * 2.5).exp());
        if self.rgb_on > 0.0 {
            self.rgb_phase = (self.rgb_phase + dt * (0.09 + 0.22 * boost)).fract();
        }

        // ---- particles -----------------------------------------------------------------
        // The desk pops back in with a little burst of stars.
        if !self.desk_sparkled && mood != Mood::Scruff && now - self.desk_back_at >= (DESK_BACK_DELAY + 0.1) as f64 {
            self.desk_sparkled = true;
            for (x, y, vx) in [(-95.0, 6.0, -55.0), (-40.0, -8.0, -20.0), (40.0, -8.0, 20.0), (95.0, 6.0, 55.0)] {
                let at = pt(DOG_X - 30.0 + x, KB_TL.y + 14.0 + y);
                let size = self.rng.range(4.0, 6.0);
                self.spawn(ParticleKind::Star, at, pt(vx, -60.0 + y * 2.0), 0.7, size);
            }
        }
        if mood == Mood::Pat && now >= self.next_heart {
            let p = head_c + pt(self.rng.range(-34.0, 34.0), -46.0);
            let v = pt(self.rng.range(-12.0, 12.0), -46.0);
            let size = self.rng.range(5.0, 7.0);
            self.spawn(ParticleKind::Heart, p, v, 1.3, size);
            self.next_heart = now + 0.3;
        }
        if sleeping && now >= self.next_z {
            self.spawn(ParticleKind::Zzz, head_c + pt(44.0, -40.0), pt(10.0, -16.0), 2.8, 5.0);
            self.next_z = now + 1.7;
        }
        if mood == Mood::Zoomies && now >= self.next_heart {
            let p = rig.body.map(pt(self.rng.range(-50.0, 50.0), -90.0));
            let v = pt(self.rng.range(-40.0, 40.0), -50.0);
            let size = self.rng.range(3.5, 5.5);
            self.spawn(ParticleKind::Star, p, v, 0.7, size);
            self.next_heart = now + 0.12;
        }
        for p in &mut self.particles {
            p.age += dt;
            p.pos += p.vel * dt;
            p.vel.x *= 1.0 - dt * 0.8;
            if p.kind == ParticleKind::Zzz {
                p.size += dt * 1.6;
            }
        }
        self.particles.retain(|p| p.age < p.life);
        for k in &mut self.popups {
            k.age += dt;
        }
        self.popups.retain(|k| k.age < k.life);
        if let Some(s) = &mut self.song {
            s.age += dt;
            if s.age >= s.life {
                self.song = None;
            }
        }

        // ---- pose ----------------------------------------------------------------------
        let blink_t = ((now - self.blink_start) / 0.16) as f32;
        let blink_open = if (0.0..1.0).contains(&blink_t) { 1.0 - (PI * blink_t).sin() } else { 1.0 };
        let breath = self.breath_phase.sin() * if sleeping { 0.022 } else { 0.012 };
        let wag = self.wag_phase.sin() * self.wag_amp.value;
        let p = &mut self.pose;
        p.time = t;
        p.mood = mood;
        let (fall, back) = ((now - self.desk_fall_at) as f32, (now - self.desk_back_at) as f32);
        (p.desk_shift, p.desk_rot, p.desk_scale, p.desk_alpha) = desk_motion(mood == Mood::Scruff, fall, back, self.desk_spin);
        p.body_lift = self.lift.value;
        p.body_lean = self.lean.value;
        p.body_tilt = self.tilt.value;
        p.body_squash = self.squash.value;
        p.body_breath = breath;
        p.head_yaw = self.yaw.value;
        p.head_pitch = self.pitch.value;
        p.head_tilt = self.head_tilt.value;
        p.head_drop = self.drop.value - breath * 40.0;
        p.ear_perk = self.perk.value;
        p.ear_fold = self.fold.value;
        p.ear_twitch = [self.twitch[0].value * 0.04, self.twitch[1].value * 0.04];
        // Eyes squeeze shut through the widest part of a yawn.
        p.eye_open = (blink_open * (1.0 - self.sleepy.value) * (1.0 - smoothstep(0.35, 0.8, yawn))).clamp(0.0, 1.0);
        p.yawn = yawn;
        p.eye_happy = self.happy.value.clamp(0.0, 1.0);
        p.gaze = self.gaze.value();
        p.pupil = self.pupil.value;
        p.sparkle = self.sparkle.value.clamp(0.0, 1.0);
        p.focus = self.focus.value.clamp(0.0, 1.0);
        p.mouth_open = self.mouth.value.clamp(0.0, 1.0);
        p.tongue = self.tongue.value.clamp(0.0, 1.0);
        p.blush = self.blush.value.clamp(0.0, 1.0);
        p.tail_wag = wag;
        p.headphones = self.headphones.value.clamp(0.0, 1.1);
        p.song = self.song.clone();
        for side in 0..2 {
            p.paws[side] = PawPose { pos: paws[side], press:self.press[side].value.clamp(0.0, 1.2) };
            p.hind[side] = HindPose { pos: self.hind[side].value(), up: self.hind_up[side].value.clamp(0.0, 1.1) };
            p.elbows[side] = self.elbow[side].value();
            p.knees[side] = self.knee[side].value();
        }
        p.mouse_offset = self.mouse_off.value();
        p.mouse_buttons = [self.mouse_btn[0].value, self.mouse_btn[1].value];
        p.key_glow = self.key_glow;
        p.key_down = self.key_down;
        p.marquee = self.marquee;
        p.marquee_boost = boost;
        p.rgb = smoothstep(0.0, 1.0, self.rgb_on) * self.rgb_dim;
        p.rgb_phase = self.rgb_phase;
        p.particles.clear();
        p.particles.extend_from_slice(&self.particles);
        p.key_popups.clear();
        p.key_popups.extend_from_slice(&self.popups);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::key;
    use crate::skin::corgi;

    fn step(pet: &mut Pet, skin: &Skin, secs: f32, input: FrameInput) {
        let n = (secs * 30.0).round().max(1.0) as usize;
        for _ in 0..n {
            pet.update(1.0 / 30.0, &input, skin, &MoodConfig::default());
        }
    }

    #[test]
    fn paw_reaches_pressed_key() {
        let skin = corgi();
        let mut pet = Pet::new(1);
        let q = key(1, 1); // user's Q: viewer's right
        pet.handle(InputEvent::KeyDown(q));
        step(&mut pet, &skin, 0.3, FrameInput::default());
        let paw = pet.pose().paws[1].pos;
        assert!((paw - (key_center(q) + pt(0.0, -2.0))).len() < 1.0, "{paw:?}");
        assert!(pet.pose().paws[1].press > 0.9);
        assert!(pet.pose().key_down[q.0 as usize]);
        pet.handle(InputEvent::KeyUp(q));
        step(&mut pet, &skin, 1.0, FrameInput::default());
        assert!((pet.pose().paws[1].pos - paw_rest(1)).len() < 1.0);
        assert_eq!(pet.keys_total, 1);
    }

    #[test]
    fn third_held_key_raises_a_back_paw() {
        let skin = corgi();
        let mut pet = Pet::new(2);
        for k in [key(2, 1), key(2, 2), key(2, 3)] {
            pet.handle(InputEvent::KeyDown(k));
        }
        step(&mut pet, &skin, 0.5, FrameInput::default());
        let up = pet.pose().hind[0].up.max(pet.pose().hind[1].up);
        assert!(up > 0.9, "{:?}", pet.pose().hind);
        pet.handle(InputEvent::ReleaseAll);
        step(&mut pet, &skin, 1.0, FrameInput::default());
        assert!(pet.pose().hind.iter().all(|h| h.up < 0.05));
    }

    #[test]
    fn fast_typing_never_shows_back_paws() {
        // Rolling over keys: each key goes down before the previous two are released.
        let skin = corgi();
        let mut pet = Pet::new(9);
        let keys = [key(2, 1), key(2, 2), key(2, 3), key(2, 4), key(1, 5), key(1, 6), key(2, 7)];
        let mut max_up: f32 = 0.0;
        for i in 0..90 {
            let k = keys[i % keys.len()];
            pet.handle(InputEvent::KeyDown(k));
            if i >= 2 {
                pet.handle(InputEvent::KeyUp(keys[(i - 2) % keys.len()]));
            }
            // A little mouse jiggle while typing must not steal a front paw either.
            if i % 10 == 0 {
                pet.handle(InputEvent::MouseMove { dx: 3.0, dy: 0.0 });
            }
            step(&mut pet, &skin, 1.0 / 30.0, FrameInput::default());
            step(&mut pet, &skin, 1.0 / 30.0, FrameInput::default());
            max_up = max_up.max(pet.pose().hind[0].up).max(pet.pose().hind[1].up);
        }
        assert!(max_up < 0.05, "back paw came up while typing: {max_up}");
    }

    #[test]
    fn typing_takes_the_paw_off_the_mouse() {
        let skin = corgi();
        let mut pet = Pet::new(10);
        for _ in 0..10 {
            pet.handle(InputEvent::MouseMove { dx: 20.0, dy: 0.0 });
            step(&mut pet, &skin, 1.0 / 30.0, FrameInput::default());
        }
        let p = key(2, 10); // a key on the viewer's left, the mouse paw's side
        assert_eq!(preferred_side(p), MOUSE_SIDE);
        pet.handle(InputEvent::KeyDown(p));
        step(&mut pet, &skin, 0.3, FrameInput::default());
        let paw = pet.pose().paws[MOUSE_SIDE].pos;
        assert!((paw - (key_center(p) + pt(0.0, -2.0))).len() < 2.0, "{paw:?}");
        assert!(pet.pose().hind.iter().all(|h| h.up < 0.05));
    }

    #[test]
    fn auto_repeat_does_not_count() {
        let mut pet = Pet::new(3);
        for _ in 0..10 {
            pet.handle(InputEvent::KeyDown(key(4, 3)));
        }
        assert_eq!(pet.keys_total, 1);
    }

    #[test]
    fn petting_makes_happy_eyes_and_hearts() {
        let skin = corgi();
        let mut pet = Pet::new(4);
        step(&mut pet, &skin, 0.1, FrameInput::default());
        let c = pet.rig(&skin).head.center;
        for i in 0..60 {
            let x = c.x + ((i as f32) * 0.8).sin() * 30.0;
            step(&mut pet, &skin, 1.0 / 30.0, FrameInput { cursor: Some(pt(x, c.y - 10.0)), ..Default::default() });
        }
        assert_eq!(pet.mood(), Mood::Pat);
        assert!(pet.pose().eye_happy > 0.8);
        assert!(pet.pose().particles.iter().any(|p| p.kind == ParticleKind::Heart));
    }

    #[test]
    fn sleeps_and_stays_finite_for_a_long_time() {
        let skin = corgi();
        let mut pet = Pet::new(5);
        let cfg = MoodConfig { sleep_after: 5.0, ..Default::default() };
        for _ in 0..(30 * 20) {
            pet.update(1.0 / 30.0, &FrameInput::default(), &skin, &cfg);
        }
        assert_eq!(pet.mood(), Mood::Sleep);
        let p = pet.pose();
        assert!(p.eye_open < 0.1);
        assert!(p.head_drop.is_finite() && p.body_squash.is_finite());
        assert!(p.particles.iter().any(|p| p.kind == ParticleKind::Zzz));
    }

    /// Fast two-handed typing: overlapping presses on both sides, in every order, must never
    /// put the viewer-left paw to the right of the viewer-right paw.
    #[test]
    fn typing_never_crosses_the_arms() {
        let skin = corgi();
        let keys = [key(2, 8), key(2, 9), key(1, 8), key(2, 2), key(2, 3), key(1, 3), key(3, 7), key(3, 2), key(2, 5), key(2, 6)];
        for seed in 0..4u32 {
            let mut pet = Pet::new(seed);
            let mut held: Vec<KeyId> = Vec::new();
            for i in 0..240usize {
                let k = keys[(i * 7 + seed as usize * 3) % keys.len()];
                if i % 3 == 0 && !held.contains(&k) {
                    pet.handle(InputEvent::KeyDown(k));
                    held.push(k);
                }
                if held.len() > 2 || (i % 5 == 0 && !held.is_empty()) {
                    let up = held.remove(0);
                    pet.handle(InputEvent::KeyUp(up));
                }
                step(&mut pet, &skin, 1.0 / 60.0, FrameInput::default());
                let p = pet.pose();
                assert!(p.paws[0].pos.x < p.paws[1].pos.x, "seed {seed}, frame {i}: arms crossed {:?} / {:?}", p.paws[0].pos, p.paws[1].pos);
            }
        }
    }

    /// Typing fast puts on the focused face (and takes off the sparkly one); it fades again
    /// when typing stops.
    #[test]
    fn fast_typing_makes_the_dog_focus() {
        let skin = corgi();
        let mut pet = Pet::new(8);
        for i in 0..150usize {
            let k = key(1 + i % 3, 1 + (i * 5) % 9);
            pet.handle(InputEvent::KeyDown(k));
            step(&mut pet, &skin, 1.0 / 60.0, FrameInput::default());
            pet.handle(InputEvent::KeyUp(k));
            step(&mut pet, &skin, 1.0 / 60.0, FrameInput::default());
        }
        assert_eq!(pet.mood(), Mood::Excited);
        assert!(pet.pose().focus > 0.8, "focus {}", pet.pose().focus);
        assert!(pet.pose().sparkle < 0.2);
        step(&mut pet, &skin, 6.0, FrameInput::default());
        assert!(pet.pose().focus < 0.1, "focus stays after typing stopped: {}", pet.pose().focus);
    }

    #[test]
    fn key_popups_rise_and_go_away() {
        let skin = corgi();
        let mut pet = Pet::new(3);
        for i in 0..9 {
            pet.show_key(key(2, 1 + i), "K");
        }
        // Capped, and gone after their life.
        assert_eq!(pet.pose().key_popups.len(), 0);
        step(&mut pet, &skin, 0.1, FrameInput::default());
        assert_eq!(pet.pose().key_popups.len(), MAX_KEY_POPUPS);
        assert!(pet.is_lively());
        step(&mut pet, &skin, KEY_POPUP_LIFE + 0.2, FrameInput::default());
        assert!(pet.pose().key_popups.is_empty());
    }

    #[test]
    fn mouse_paw_goes_to_the_mouse() {
        let skin = corgi();
        let mut pet = Pet::new(6);
        for _ in 0..15 {
            pet.handle(InputEvent::MouseMove { dx: 30.0, dy: 0.0 });
            step(&mut pet, &skin, 1.0 / 30.0, FrameInput::default());
        }
        let paw = pet.pose().paws[MOUSE_SIDE].pos;
        let mouse = MOUSE_REST + pet.pose().mouse_offset;
        assert!(mouse.x < crate::scene::DOG_X, "the mouse is on the viewer's left");
        assert!((paw - mouse).len() < 16.0, "{paw:?} vs {mouse:?}");
    }

    #[test]
    fn arms_keep_their_bones_and_the_body_leans_to_reach() {
        let skin = corgi();
        let mut pet = Pet::new(6);
        for _ in 0..30 {
            pet.handle(InputEvent::MouseMove { dx: 30.0, dy: 0.0 });
            step(&mut pet, &skin, 1.0 / 30.0, FrameInput::default());
        }
        step(&mut pet, &skin, 1.0, FrameInput::default());
        let p = pet.pose().clone();
        // The mouse is far to the viewer's left: the body leans that way instead of the arm
        // stretching.
        assert!(p.body_lean < -6.0, "lean {}", p.body_lean);
        let rig = pet.rig(&skin);
        let (upper, lower) = rig.arm_bones();
        let side = MOUSE_SIDE;
        let shoulder = rig.shoulder(side);
        // Projected bones are never longer than the bones (no stretching beyond a sliver),
        // and the elbow sits off the shoulder-paw line, so the arm visibly bends.
        let up = (p.elbows[side] - shoulder).len();
        let fore = (p.paws[side].pos - p.elbows[side]).len();
        assert!(up <= upper * 1.12 && fore <= lower * 1.12, "{up} {fore} vs {upper} {lower}");
        let line = (p.paws[side].pos - shoulder).normalized();
        let off = (p.elbows[side] - shoulder).x * line.y - (p.elbows[side] - shoulder).y * line.x;
        assert!(off.abs() > 1.0, "elbow is on the line: {off}");
    }

    #[test]
    fn rgb_lighting_fades_in_and_out() {
        let skin = corgi();
        let mut pet = Pet::new(3);
        let on = MoodConfig { rgb: true, ..Default::default() };
        let off = MoodConfig { rgb: false, ..Default::default() };
        let run = |pet: &mut Pet, cfg: &MoodConfig, secs: f32| {
            for _ in 0..(secs * 30.0) as usize {
                pet.update(1.0 / 30.0, &FrameInput::default(), &skin, cfg);
            }
        };
        assert_eq!(pet.pose().rgb, 0.0);
        run(&mut pet, &on, 0.3);
        let mid = pet.pose().rgb;
        assert!(mid > 0.05 && mid < 0.95, "fading in, not switched: {mid}");
        assert!(pet.is_lively(), "a fade animates at the full frame rate");
        let p0 = pet.pose().rgb_phase;
        run(&mut pet, &on, 1.0);
        assert!(pet.pose().rgb > 0.99);
        assert!(pet.pose().rgb_phase != p0, "the rainbow flows");
        run(&mut pet, &off, 0.3);
        assert!(pet.pose().rgb > 0.05 && pet.pose().rgb < 0.95);
        run(&mut pet, &off, 1.0);
        assert_eq!(pet.pose().rgb, 0.0);
    }

    /// Where the mouse and the mouse paw are after holding the cursor at `screen` for a moment.
    fn mouse_at(pet: &mut Pet, skin: &Skin, screen: Pt) -> (Pt, Pt, Pt) {
        let input = FrameInput { cursor_screen: Some(screen), ..Default::default() };
        // Wiggle the cursor a hair so the paw goes to the mouse, then hold still.
        let nudge = FrameInput { cursor_screen: Some(screen + pt(1e-3, 0.0)), ..Default::default() };
        step(pet, skin, 1.0 / 30.0, nudge);
        step(pet, skin, 0.6, input);
        let p = pet.pose();
        (MOUSE_REST + p.mouse_offset, p.paws[MOUSE_SIDE].pos, p.elbows[MOUSE_SIDE])
    }

    #[test]
    fn mouse_follows_the_cursor_and_the_arm_follows_the_mouse() {
        let skin = corgi();
        let mut pet = Pet::new(7);
        let (mid, mid_paw, mid_elbow) = mouse_at(&mut pet, &skin, pt(0.5, 0.5));
        assert!((mid - MOUSE_REST).len() < 0.1, "{mid:?}");
        // The paw holds the mouse exactly.
        assert!((mid_paw - (mid + MOUSE_GRIP)).len() < 0.1, "{mid_paw:?} vs {mid:?}");

        // Cursor to the right of the screen: the mouse (and the paw on it) goes right.
        let (right, right_paw, right_elbow) = mouse_at(&mut pet, &skin, pt(1.0, 0.5));
        assert!(right.x - mid.x > 15.0, "{right:?}");
        assert!((right_paw - (right + MOUSE_GRIP)).len() < 0.1);
        assert!((right_elbow - mid_elbow).len() > 1.0, "the arm moves with the paw");
        // Left and up.
        let (left, ..) = mouse_at(&mut pet, &skin, pt(0.0, 0.0));
        assert!(mid.x - left.x > 15.0 && mid.y - left.y > 5.0, "{left:?}");
        // It never leaves its pad.
        for p in [right, left] {
            assert!((p.x - crate::scene::PAD_CENTER.x).abs() + 13.5 <= crate::scene::PAD_W / 2.0);
        }

        // Moving the cursor tracks closely: a short time later the mouse is nearly there.
        let input = FrameInput { cursor_screen: Some(pt(0.75, 0.5)), ..Default::default() };
        step(&mut pet, &skin, 0.15, input);
        let m = MOUSE_REST + pet.pose().mouse_offset;
        let want = MOUSE_REST + mouse_spot(pt(0.75, 0.5));
        assert!((m - want).len() < 1.5, "{m:?} vs {want:?}");
    }

    #[test]
    fn picked_up_dog_drops_its_desk_and_gets_it_back_when_set_down() {
        let skin = corgi();
        let mut pet = Pet::new(5);
        step(&mut pet, &skin, 0.5, FrameInput::default());
        assert_eq!(pet.pose().desk_alpha, 1.0);
        let held = FrameInput { dragging: true, drag_velocity: pt(400.0, 0.0), ..Default::default() };
        step(&mut pet, &skin, 0.2, held);
        let p = pet.pose();
        assert!(p.desk_shift > 0.0 && p.desk_rot != 0.0, "the desk falls and tips: {} {}", p.desk_shift, p.desk_rot);
        step(&mut pet, &skin, 0.5, held);
        assert_eq!(pet.pose().desk_alpha, 0.0, "gone while held");
        assert!(pet.pose().hind.iter().all(|h| h.up > 0.9), "back legs dangle");
        // No key pop-ups without a keyboard.
        pet.show_key(key(2, 1), "A");
        assert!(pet.pose().key_popups.is_empty());

        step(&mut pet, &skin, 0.1, FrameInput::default());
        assert!(pet.pose().desk_alpha < 1.0, "lands first");
        assert!(pet.is_lively());
        step(&mut pet, &skin, 0.2, FrameInput::default());
        let p = pet.pose();
        assert!(p.desk_alpha > 0.0 && p.desk_scale < 1.2, "pops back in: {} {}", p.desk_alpha, p.desk_scale);
        step(&mut pet, &skin, 0.6, FrameInput::default());
        let p = pet.pose();
        assert_eq!((p.desk_shift, p.desk_rot, p.desk_scale, p.desk_alpha), (0.0, 0.0, 1.0, 1.0));
    }

    #[test]
    fn raw_motion_moves_the_mouse_when_the_cursor_is_held_still() {
        // A game locks the cursor in the middle of the screen; only raw motion arrives.
        let skin = corgi();
        let mut pet = Pet::new(8);
        let input = FrameInput { cursor_screen: Some(pt(0.5, 0.5)), ..Default::default() };
        step(&mut pet, &skin, 0.5, input);
        for _ in 0..10 {
            pet.handle(InputEvent::MouseMove { dx: 40.0, dy: 0.0 });
            step(&mut pet, &skin, 1.0 / 30.0, input);
        }
        assert!(pet.pose().mouse_offset.x > 4.0, "{:?}", pet.pose().mouse_offset);
        // Then it slides back to the middle.
        step(&mut pet, &skin, 5.0, input);
        assert!(pet.pose().mouse_offset.len() < 0.5, "{:?}", pet.pose().mouse_offset);
    }
    fn run_cfg(pet: &mut Pet, skin: &Skin, secs: f32, cfg: &MoodConfig, mut each: impl FnMut(&Pose)) {
        for _ in 0..(secs * 30.0).round() as usize {
            pet.update(1.0 / 30.0, &FrameInput::default(), skin, cfg);
            each(pet.pose());
        }
    }

    #[test]
    fn yawns_before_a_nap() {
        let skin = corgi();
        let cfg = MoodConfig { sleep_after: 12.0, ..Default::default() };
        let mut pet = Pet::new(11);
        let (mut peak, mut shut) = (0.0f32, false);
        run_cfg(&mut pet, &skin, 11.5, &cfg, |p| {
            peak = peak.max(p.yawn);
            shut |= p.yawn > 0.9 && p.eye_open < 0.22;
        });
        assert!(peak > 0.95, "no yawn before the nap: {peak}");
        assert!(shut, "the eyes squeeze shut during a yawn");
        // Off in the menu: no yawning at all.
        let cfg = MoodConfig { yawn: false, ..cfg };
        let mut pet = Pet::new(11);
        run_cfg(&mut pet, &skin, 11.5, &cfg, |p| assert!(p.yawn == 0.0));
    }

    #[test]
    fn typing_stops_a_yawn() {
        let skin = corgi();
        let cfg = MoodConfig { sleep_after: 12.0, ..Default::default() };
        let mut pet = Pet::new(12);
        run_cfg(&mut pet, &skin, 9.6, &cfg, |_| {});
        assert!(pet.pose().yawn > 0.0, "{}", pet.pose().yawn);
        pet.handle(InputEvent::KeyDown(key(2, 3)));
        run_cfg(&mut pet, &skin, 0.1, &cfg, |_| {});
        assert_eq!(pet.pose().yawn, 0.0);
    }

    #[test]
    fn backspace_spam_gets_a_puzzled_head_tilt() {
        let skin = corgi();
        let backspace = key(0, 13);
        for (huh, presses) in [(true, 3), (true, 1), (false, 3)] {
            let cfg = MoodConfig { huh, ..Default::default() };
            let mut pet = Pet::new(13);
            run_cfg(&mut pet, &skin, 0.5, &cfg, |_| {});
            for _ in 0..presses {
                pet.handle(InputEvent::KeyDown(backspace));
                run_cfg(&mut pet, &skin, 0.1, &cfg, |_| {});
                pet.handle(InputEvent::KeyUp(backspace));
                run_cfg(&mut pet, &skin, 0.1, &cfg, |_| {});
            }
            let (mut tilt, mut question) = (0.0f32, false);
            run_cfg(&mut pet, &skin, 0.8, &cfg, |p| {
                tilt = tilt.max(p.head_tilt.abs());
                question |= p.particles.iter().any(|q| q.kind == ParticleKind::Question);
            });
            let expect = huh && presses >= HUH_PRESSES;
            assert_eq!(question, expect, "huh={huh} presses={presses}");
            assert_eq!(tilt > 0.2, expect, "huh={huh} presses={presses} tilt={tilt}");
        }
    }

}
