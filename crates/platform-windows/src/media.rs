//! Now Playing: what the Windows media session says is playing.
//!
//! Windows keeps one media session per app that plays audio and shows it in the volume flyout
//! (Spotify, Apple Music, YouTube Music, VLC, browser tabs…). A background thread polls the
//! session manager once a second and runs the play/pause/skip commands, so nothing here ever
//! blocks the window thread. Everything stays on this computer: no network, no accounts.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

/// What is playing right now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub playing: bool,
    pub title: String,
    pub artist: String,
    /// The player, e.g. "Spotify".
    pub app: String,
}

#[derive(Clone, Copy, Debug)]
pub enum Command {
    PlayPause,
    Next,
    Previous,
}

/// The polling thread's handle: the latest track and a channel for commands.
pub struct NowPlaying {
    state: Arc<Mutex<Option<Track>>>,
    commands: Sender<Command>,
}

impl NowPlaying {
    /// Starts the background thread.
    pub fn start() -> NowPlaying {
        let state = Arc::new(Mutex::new(None));
        let (tx, rx) = mpsc::channel();
        let shared = state.clone();
        let _ = std::thread::Builder::new().name("now-playing".into()).spawn(move || run(shared, rx));
        NowPlaying { state, commands: tx }
    }

    /// The current track, if any player has a media session.
    pub fn track(&self) -> Option<Track> {
        self.state.lock().ok().and_then(|s| s.clone())
    }

    pub fn send(&self, c: Command) {
        let _ = self.commands.send(c);
    }
}

fn run(state: Arc<Mutex<Option<Track>>>, rx: Receiver<Command>) {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let mut manager: Option<Manager> = None;
    loop {
        let cmd = match rx.recv_timeout(Duration::from_millis(1000)) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        if manager.is_none() {
            manager = Manager::RequestAsync().and_then(|op| op.get()).ok();
        }
        let Some(m) = &manager else {
            set(&state, None);
            continue;
        };
        let session = pick_session(m);
        if let (Some(c), Some(s)) = (cmd, &session) {
            let _ = match c {
                Command::PlayPause => s.TryTogglePlayPauseAsync().and_then(|op| op.get()),
                Command::Next => s.TrySkipNextAsync().and_then(|op| op.get()),
                Command::Previous => s.TrySkipPreviousAsync().and_then(|op| op.get()),
            };
            // Give the player a moment before reading its new state.
            std::thread::sleep(Duration::from_millis(250));
        }
        let track = session.as_ref().and_then(read_track);
        if track.is_none() && session.is_none() {
            // The manager can go stale (e.g. after Explorer restarts); ask for a new one.
            manager = None;
        }
        set(&state, track);
    }
}

fn set(state: &Arc<Mutex<Option<Track>>>, t: Option<Track>) {
    if let Ok(mut s) = state.lock() {
        *s = t;
    }
}

fn is_playing(s: &Session) -> bool {
    s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|st| st == Status::Playing)
}

/// The session that is playing (the current one first), else the current one.
fn pick_session(m: &Manager) -> Option<Session> {
    let current = m.GetCurrentSession().ok();
    if current.as_ref().is_some_and(is_playing) {
        return current;
    }
    if let Ok(list) = m.GetSessions() {
        for s in list {
            if is_playing(&s) {
                return Some(s);
            }
        }
    }
    current
}

fn read_track(s: &Session) -> Option<Track> {
    let props = s.TryGetMediaPropertiesAsync().and_then(|op| op.get()).ok()?;
    let title = props.Title().map(|t| t.to_string()).unwrap_or_default();
    let artist = props.Artist().map(|t| t.to_string()).unwrap_or_default();
    let app = s.SourceAppUserModelId().map(|t| app_name(&t.to_string())).unwrap_or_default();
    Some(Track { playing: is_playing(s), title, artist, app })
}

/// A readable player name from an app id like `Spotify.exe` or
/// `AppleInc.AppleMusicWin_nzyj5cx40ttqa!App`.
fn app_name(id: &str) -> String {
    let lower = id.to_ascii_lowercase();
    for (needle, name) in [
        ("spotify", "Spotify"),
        ("applemusic", "Apple Music"),
        ("itunes", "iTunes"),
        ("youtube", "YouTube Music"),
        ("tidal", "Tidal"),
        ("deezer", "Deezer"),
        ("amazonmusic", "Amazon Music"),
        ("vlc", "VLC"),
        ("chrome", "Chrome"),
        ("msedge", "Edge"),
        ("firefox", "Firefox"),
        ("zunemusic", "Media Player"),
    ] {
        if lower.contains(needle) {
            return name.into();
        }
    }
    let base = id.rsplit(['\\', '/']).next().unwrap_or(id);
    let base = base.split('!').next().unwrap_or(base);
    base.trim_end_matches(".exe").split('_').next().unwrap_or(base).to_string()
}

#[cfg(test)]
mod tests {
    use super::app_name;

    /// Prints what Windows says is playing. Run by hand:
    /// `cargo test -p deskfur-windows media -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn prints_the_current_track() {
        let np = super::NowPlaying::start();
        std::thread::sleep(std::time::Duration::from_millis(2500));
        println!("track: {:?}", np.track());
    }

    #[test]
    fn names_common_players() {
        assert_eq!(app_name("Spotify.exe"), "Spotify");
        assert_eq!(app_name("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"), "Apple Music");
        assert_eq!(app_name("C:\\Tools\\foobar2000.exe"), "foobar2000");
    }
}
