//! Now Playing on Linux: reads the current song from any MPRIS player (Spotify, Firefox and
//! Chrome tabs, VLC, Rhythmbox, Elisa…) over the session D-Bus, and sends play/pause, next
//! and previous. Runs on its own thread; nothing leaves this computer.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use deskfur_core::app::{MediaCommand, Track};
use zbus::blocking::{fdo::DBusProxy, Connection, Proxy};
use zbus::zvariant::OwnedValue;

use crate::app::Msg;

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

pub struct NowPlaying {
    commands: Sender<MediaCommand>,
}

impl NowPlaying {
    pub fn start(tx: Sender<Msg>) -> NowPlaying {
        let (commands, rx) = mpsc::channel();
        std::thread::spawn(move || worker(tx, rx));
        NowPlaying { commands }
    }

    pub fn send(&self, c: MediaCommand) {
        let _ = self.commands.send(c);
    }
}

fn proxy<'a>(conn: &'a Connection, name: &'a str, iface: &'a str) -> Option<Proxy<'a>> {
    zbus::blocking::proxy::Builder::new(conn)
        .destination(name)
        .ok()?
        .path(PATH)
        .ok()?
        .interface(iface)
        .ok()?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .ok()
}

/// The player to show: the first one playing, else the first paused one.
fn current(conn: &Connection) -> Option<(String, Track)> {
    let names = DBusProxy::new(conn).ok()?.list_names().ok()?;
    let mut best: Option<(String, Track)> = None;
    for name in names.iter().map(|n| n.to_string()).filter(|n| n.starts_with(PREFIX)) {
        let Some(p) = proxy(conn, &name, PLAYER) else { continue };
        let Ok(status) = p.get_property::<String>("PlaybackStatus") else { continue };
        if status == "Stopped" {
            continue;
        }
        let playing = status == "Playing";
        if best.as_ref().is_some_and(|(_, t)| t.playing || !playing) {
            continue;
        }
        let mut meta: HashMap<String, OwnedValue> = p.get_property("Metadata").unwrap_or_default();
        let title = meta.remove("xesam:title").and_then(|v| String::try_from(v).ok()).unwrap_or_default();
        let artist = meta
            .remove("xesam:artist")
            .and_then(|v| Vec::<String>::try_from(v).ok())
            .map(|a| a.join(", "))
            .unwrap_or_default();
        let app = proxy(conn, &name, "org.mpris.MediaPlayer2")
            .and_then(|p| p.get_property::<String>("Identity").ok())
            .unwrap_or_else(|| name[PREFIX.len()..].split('.').next().unwrap_or("").to_string());
        best = Some((name.clone(), Track { title, artist, app, playing }));
    }
    best
}

fn worker(tx: Sender<Msg>, rx: Receiver<MediaCommand>) {
    let mut conn: Option<Connection> = None;
    let mut player: Option<String> = None;
    loop {
        if conn.is_none() {
            conn = Connection::session().ok();
        }
        if let Some(c) = &conn {
            let now = current(c);
            player = now.as_ref().map(|(n, _)| n.clone());
            if tx.send(Msg::Track(now.map(|(_, t)| t))).is_err() {
                return;
            }
        }
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(cmd) => {
                if let (Some(c), Some(name)) = (&conn, &player) {
                    let method = match cmd {
                        MediaCommand::Previous => "Previous",
                        MediaCommand::PlayPause => "PlayPause",
                        MediaCommand::Next => "Next",
                    };
                    if let Some(p) = proxy(c, name, PLAYER) {
                        let _ = p.call_method(method, &());
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
