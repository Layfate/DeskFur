//! Opening links and folders, start at login (a LaunchAgent) and the single-instance socket.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub fn open(target: &str) {
    let _ = std::process::Command::new("/usr/bin/open").arg(target).spawn().map(|mut c| {
        std::thread::spawn(move || {
            let _ = c.wait();
        })
    });
}

pub fn open_path(p: &Path) {
    open(&p.to_string_lossy());
}

// ---- start at login ----------------------------------------------------------------------------

const AGENT_LABEL: &str = "io.github.layfate.deskfur";

fn agent_file() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/LaunchAgents").join(format!("{AGENT_LABEL}.plist")))
}

pub fn autostart_enabled() -> bool {
    agent_file().is_some_and(|p| p.exists())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The app is running from a randomised read-only copy (Gatekeeper "App Translocation"),
/// which happens until it is moved out of Downloads. A login item would point nowhere.
pub fn translocated() -> bool {
    std::env::current_exe().is_ok_and(|p| p.to_string_lossy().contains("/AppTranslocation/"))
}

pub fn set_autostart(on: bool) -> Result<(), String> {
    let file = agent_file().ok_or("No home folder.")?;
    if !on {
        return match std::fs::remove_file(&file) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    }
    if translocated() {
        return Err("Move DeskFur.app to your Applications folder first, open it from there, then turn this on again.".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>Label</key><string>{AGENT_LABEL}</string>\n  <key>ProgramArguments</key><array><string>{}</string></array>\n  <key>RunAtLoad</key><true/>\n  <key>ProcessType</key><string>Interactive</string>\n</dict>\n</plist>\n",
        xml_escape(&exe.to_string_lossy())
    );
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, plist).map_err(|e| e.to_string())
}

// ---- one copy at a time ----------------------------------------------------------------------

fn socket_path() -> PathBuf {
    std::env::temp_dir().join("deskfur.sock")
}

/// Returns `None` if another copy is running (it has been told to wake up), else a flag the
/// main loop polls: set when a later copy asks this one to wake up.
pub fn acquire_instance() -> Option<Arc<AtomicBool>> {
    let path = socket_path();
    if let Ok(mut s) = UnixStream::connect(&path) {
        let _ = s.write_all(b"wake");
        return None;
    }
    let _ = std::fs::remove_file(&path);
    let wake = Arc::new(AtomicBool::new(false));
    if let Ok(listener) = UnixListener::bind(&path) {
        let flag = wake.clone();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut buf = [0u8; 16];
                let n = stream.read(&mut buf).unwrap_or(0);
                if &buf[..n] == b"wake" {
                    flag.store(true, Ordering::SeqCst);
                }
            }
        });
    }
    Some(wake)
}

pub fn release_instance() {
    let _ = std::fs::remove_file(socket_path());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_paths_for_the_plist() {
        assert_eq!(xml_escape("/A & B/<x>"), "/A &amp; B/&lt;x&gt;");
    }
}
