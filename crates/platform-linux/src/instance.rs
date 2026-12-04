//! One DeskFur at a time. The first copy listens on a Unix socket; a second copy connects,
//! says "wake" (turn click-through off and open the menu) and quits.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::mpsc::Sender;

use crate::app::Msg;

fn socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()).map(PathBuf::from);
    match dir {
        Some(d) => d.join("deskfur.sock"),
        None => {
            let user = std::env::var("USER").unwrap_or_else(|_| "user".into());
            std::env::temp_dir().join(format!("deskfur-{user}.sock"))
        }
    }
}

/// Returns false if another copy is running (it has been told to wake up).
pub fn acquire(tx: &Sender<Msg>) -> bool {
    let path = socket_path();
    if let Ok(mut s) = UnixStream::connect(&path) {
        let _ = s.write_all(b"wake");
        return false;
    }
    // Nobody answered: the file (if any) is left over from a crash.
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else { return true };
    let tx = tx.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 16];
            let n = stream.read(&mut buf).unwrap_or(0);
            if &buf[..n] == b"wake" && tx.send(Msg::Wake).is_err() {
                return;
            }
        }
    });
    true
}

pub fn release() {
    let _ = std::fs::remove_file(socket_path());
}
