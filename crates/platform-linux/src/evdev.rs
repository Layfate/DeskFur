//! Input straight from the kernel (`/dev/input/event*`). Wayland does not let normal apps
//! see keys typed into other windows, so on Wayland this is the only way for the pet to type
//! along. It needs read access to the input devices: the user must be in the `input` group
//! (`sudo usermod -aG input $USER`, then log out and back in). Read-only; nothing is grabbed.

use std::io::Read;
use std::sync::mpsc::Sender;

use deskfur_core::MouseButton;

use crate::app::Msg;

const EV_KEY: u16 = 1;
const EV_REL: u16 = 2;
const REL_X: u16 = 0;
const REL_Y: u16 = 1;
const REL_HWHEEL: u16 = 6;
const REL_WHEEL: u16 = 8;
const BTN_LEFT: u16 = 0x110;
const BTN_RIGHT: u16 = 0x111;
const BTN_MIDDLE: u16 = 0x112;

/// `struct input_event`: a `timeval` (two longs), then type, code and value.
const TIME_BYTES: usize = 2 * std::mem::size_of::<usize>();
const EVENT_BYTES: usize = TIME_BYTES + 8;

/// One decoded event, or `None` for events the pet doesn't use (sync, LEDs, repeats…).
fn decode(ev: &[u8]) -> Option<Msg> {
    let ty = u16::from_ne_bytes([ev[TIME_BYTES], ev[TIME_BYTES + 1]]);
    let code = u16::from_ne_bytes([ev[TIME_BYTES + 2], ev[TIME_BYTES + 3]]);
    let value = i32::from_ne_bytes([ev[TIME_BYTES + 4], ev[TIME_BYTES + 5], ev[TIME_BYTES + 6], ev[TIME_BYTES + 7]]);
    match (ty, code) {
        (EV_KEY, BTN_LEFT | BTN_RIGHT | BTN_MIDDLE) if value != 2 => {
            let button = match code {
                BTN_LEFT => MouseButton::Left,
                BTN_RIGHT => MouseButton::Right,
                _ => MouseButton::Middle,
            };
            Some(Msg::Button { button, down: value == 1 })
        }
        // value 2 is auto-repeat: the key is already down.
        (EV_KEY, c) if c < 0x100 && value != 2 => Some(Msg::Key { code: c, down: value == 1 }),
        (EV_REL, REL_X) => Some(Msg::Motion { dx: value as f32, dy: 0.0 }),
        (EV_REL, REL_Y) => Some(Msg::Motion { dx: 0.0, dy: value as f32 }),
        (EV_REL, REL_WHEEL | REL_HWHEEL) => Some(Msg::Wheel),
        _ => None,
    }
}

/// Starts one reader thread per input device we may read. Returns how many were opened.
pub fn start(tx: &Sender<Msg>) -> usize {
    let Ok(dir) = std::fs::read_dir("/dev/input") else { return 0 };
    let mut opened = 0;
    for entry in dir.flatten() {
        if !entry.file_name().to_string_lossy().starts_with("event") {
            continue;
        }
        let Ok(mut file) = std::fs::File::open(entry.path()) else { continue };
        opened += 1;
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; EVENT_BYTES * 32];
            loop {
                let n = match file.read(&mut buf) {
                    Ok(0) | Err(_) => return, // device unplugged
                    Ok(n) => n,
                };
                for ev in buf[..n - n % EVENT_BYTES].chunks_exact(EVENT_BYTES) {
                    if let Some(msg) = decode(ev) {
                        if tx.send(msg).is_err() {
                            return;
                        }
                    }
                }
            }
        });
    }
    opened
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(ty: u16, code: u16, value: i32) -> Vec<u8> {
        let mut v = vec![0u8; TIME_BYTES];
        v.extend_from_slice(&ty.to_ne_bytes());
        v.extend_from_slice(&code.to_ne_bytes());
        v.extend_from_slice(&value.to_ne_bytes());
        v
    }

    #[test]
    fn decodes_keys_buttons_and_motion() {
        assert!(matches!(decode(&event(EV_KEY, 30, 1)), Some(Msg::Key { code: 30, down: true })));
        assert!(matches!(decode(&event(EV_KEY, 30, 0)), Some(Msg::Key { code: 30, down: false })));
        assert!(decode(&event(EV_KEY, 30, 2)).is_none());
        assert!(matches!(decode(&event(EV_KEY, BTN_LEFT, 1)), Some(Msg::Button { button: MouseButton::Left, down: true })));
        assert!(matches!(decode(&event(EV_REL, REL_Y, -3)), Some(Msg::Motion { dy, .. }) if dy == -3.0));
        assert!(decode(&event(0, 0, 0)).is_none());
    }
}
