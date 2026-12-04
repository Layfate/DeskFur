//! Now Playing on macOS: asks Spotify and Apple Music (only when they are already running)
//! what is playing, with AppleScript, and sends play/pause, next and previous. macOS asks
//! once for permission to control each app. Runs on its own thread.

use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use deskfur_core::app::{MediaCommand, Track};

/// (process name, application name) of the players we can ask.
const PLAYERS: [(&str, &str); 2] = [("Spotify", "Spotify"), ("Music", "Music")];

pub struct NowPlaying {
    commands: Sender<MediaCommand>,
    tracks: Receiver<Option<Track>>,
}

impl NowPlaying {
    pub fn start() -> NowPlaying {
        let (commands, crx) = mpsc::channel();
        let (ttx, tracks) = mpsc::channel();
        std::thread::spawn(move || worker(ttx, crx));
        NowPlaying { commands, tracks }
    }

    pub fn send(&self, c: MediaCommand) {
        let _ = self.commands.send(c);
    }

    /// The newest reading since the last call, if any.
    pub fn latest(&self) -> Option<Option<Track>> {
        let mut last = None;
        while let Ok(t) = self.tracks.try_recv() {
            last = Some(t);
        }
        last
    }
}

fn running(process: &str) -> bool {
    Command::new("/usr/bin/pgrep")
        .args(["-x", process])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn osascript(script: &str) -> Option<String> {
    let out = Command::new("/usr/bin/osascript").args(["-e", script]).stderr(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

/// Parses "state\ntitle\nartist" from the script below.
fn parse(out: &str, app: &str) -> Option<Track> {
    let mut lines = out.lines();
    let state = lines.next()?.trim();
    if state != "playing" && state != "paused" {
        return None;
    }
    let title = lines.next().unwrap_or("").to_string();
    let artist = lines.next().unwrap_or("").to_string();
    Some(Track { title, artist, app: app.to_string(), playing: state == "playing" })
}

fn read(app: &str) -> Option<Track> {
    let script = format!(
        "tell application \"{app}\"\n\
         if player state is stopped then return \"stopped\"\n\
         return (player state as text) & linefeed & (name of current track) & linefeed & (artist of current track)\n\
         end tell"
    );
    parse(&osascript(&script)?, app)
}

/// The track to show: a playing one wins over a paused one.
fn current() -> Option<(&'static str, Track)> {
    let mut paused = None;
    for (process, app) in PLAYERS {
        if !running(process) {
            continue;
        }
        if let Some(t) = read(app) {
            if t.playing {
                return Some((app, t));
            }
            paused.get_or_insert((app, t));
        }
    }
    paused
}

fn worker(tx: Sender<Option<Track>>, rx: Receiver<MediaCommand>) {
    let mut player: Option<&'static str> = None;
    loop {
        let now = current();
        player = now.as_ref().map(|(a, _)| *a).or(player);
        if tx.send(now.map(|(_, t)| t)).is_err() {
            return;
        }
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(cmd) => {
                if let Some(app) = player {
                    let verb = match cmd {
                        MediaCommand::Previous => "previous track",
                        MediaCommand::PlayPause => "playpause",
                        MediaCommand::Next => "next track",
                    };
                    let _ = osascript(&format!("tell application \"{app}\" to {verb}"));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_script_output() {
        let t = parse("playing\nSong\nArtist", "Spotify").unwrap();
        assert!(t.playing && t.title == "Song" && t.artist == "Artist" && t.app == "Spotify");
        assert!(!parse("paused\nSong\n", "Music").unwrap().playing);
        assert!(parse("stopped", "Music").is_none());
    }
}
