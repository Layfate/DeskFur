//! Keys and clicks typed anywhere, from a listen-only Quartz event tap. Key events need the
//! Input Monitoring permission; without it only mouse events arrive. Nothing is changed or
//! blocked: the tap returns every event untouched.

use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::NonNull;

use objc2_core_foundation::{kCFRunLoopCommonModes, CFMachPort, CFRetained, CFRunLoop, CFRunLoopSource};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventMask, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventTapProxy, CGEventType,
};

/// What the tap saw, queued for the main loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TapEvent {
    Key { code: u16, down: bool },
    Button { button: u8, down: bool },
    Motion { dx: f32, dy: f32 },
    Wheel,
}

thread_local! {
    static QUEUE: RefCell<Vec<TapEvent>> = const { RefCell::new(Vec::new()) };
    static DISABLED: RefCell<bool> = const { RefCell::new(false) };
}

// CGEventType values (CGEventTypes.h).
const LEFT_DOWN: u32 = 1;
const LEFT_UP: u32 = 2;
const RIGHT_DOWN: u32 = 3;
const RIGHT_UP: u32 = 4;
const MOVED: u32 = 5;
const LEFT_DRAGGED: u32 = 6;
const RIGHT_DRAGGED: u32 = 7;
const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const FLAGS_CHANGED: u32 = 12;
const SCROLL: u32 = 22;
const OTHER_DOWN: u32 = 25;
const OTHER_UP: u32 = 26;
const OTHER_DRAGGED: u32 = 27;
const DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const DISABLED_BY_USER: u32 = 0xFFFF_FFFF;

// CGEventField values.
const FIELD_DELTA_X: u32 = 4;
const FIELD_DELTA_Y: u32 = 5;
const FIELD_KEYCODE: u32 = 9;

fn bit(t: u32) -> CGEventMask {
    1 << t
}

pub fn mouse_mask() -> CGEventMask {
    [LEFT_DOWN, LEFT_UP, RIGHT_DOWN, RIGHT_UP, MOVED, LEFT_DRAGGED, RIGHT_DRAGGED, SCROLL, OTHER_DOWN, OTHER_UP, OTHER_DRAGGED]
        .into_iter()
        .map(bit)
        .fold(0, |a, b| a | b)
}

pub fn key_mask() -> CGEventMask {
    bit(KEY_DOWN) | bit(KEY_UP) | bit(FLAGS_CHANGED)
}

/// Which device-dependent flag bit tells whether a modifier key is down (NX_DEVICE*KEYMASK).
fn modifier_bit(code: u16) -> Option<u64> {
    Some(match code {
        0x3B => 0x0000_0001, // left Control
        0x38 => 0x0000_0002, // left Shift
        0x3C => 0x0000_0004, // right Shift
        0x37 => 0x0000_0008, // left Command
        0x36 => 0x0000_0010, // right Command
        0x3A => 0x0000_0020, // left Option
        0x3D => 0x0000_0040, // right Option
        0x3E => 0x0000_2000, // right Control
        _ => return None,
    })
}

const CAPS_LOCK: u16 = 0x39;

/// Turns one tapped event into queue entries (a Caps Lock flag change becomes a full press).
pub fn decode(ty: u32, keycode: u16, flags: u64, dx: i64, dy: i64) -> Vec<TapEvent> {
    match ty {
        KEY_DOWN => vec![TapEvent::Key { code: keycode, down: true }],
        KEY_UP => vec![TapEvent::Key { code: keycode, down: false }],
        FLAGS_CHANGED if keycode == CAPS_LOCK => {
            vec![TapEvent::Key { code: keycode, down: true }, TapEvent::Key { code: keycode, down: false }]
        }
        FLAGS_CHANGED => match modifier_bit(keycode) {
            Some(b) => vec![TapEvent::Key { code: keycode, down: flags & b != 0 }],
            None => Vec::new(),
        },
        LEFT_DOWN => vec![TapEvent::Button { button: 0, down: true }],
        LEFT_UP => vec![TapEvent::Button { button: 0, down: false }],
        RIGHT_DOWN => vec![TapEvent::Button { button: 1, down: true }],
        RIGHT_UP => vec![TapEvent::Button { button: 1, down: false }],
        OTHER_DOWN => vec![TapEvent::Button { button: 2, down: true }],
        OTHER_UP => vec![TapEvent::Button { button: 2, down: false }],
        MOVED | LEFT_DRAGGED | RIGHT_DRAGGED | OTHER_DRAGGED => vec![TapEvent::Motion { dx: dx as f32, dy: dy as f32 }],
        SCROLL => vec![TapEvent::Wheel],
        _ => Vec::new(),
    }
}

unsafe extern "C-unwind" fn callback(_proxy: CGEventTapProxy, ty: CGEventType, event: NonNull<CGEvent>, _info: *mut c_void) -> *mut CGEvent {
    let ty = ty.0;
    if ty == DISABLED_BY_TIMEOUT || ty == DISABLED_BY_USER {
        DISABLED.with(|d| *d.borrow_mut() = true);
        return event.as_ptr();
    }
    let ev = Some(unsafe { event.as_ref() });
    let keycode = CGEvent::integer_value_field(ev, CGEventField(FIELD_KEYCODE)) as u16;
    let flags = CGEvent::flags(ev).0;
    let (dx, dy) = if matches!(ty, MOVED | LEFT_DRAGGED | RIGHT_DRAGGED | OTHER_DRAGGED) {
        (CGEvent::integer_value_field(ev, CGEventField(FIELD_DELTA_X)), CGEvent::integer_value_field(ev, CGEventField(FIELD_DELTA_Y)))
    } else {
        (0, 0)
    };
    let decoded = decode(ty, keycode, flags, dx, dy);
    QUEUE.with(|q| q.borrow_mut().extend(decoded));
    event.as_ptr()
}

pub struct Tap {
    port: CFRetained<CFMachPort>,
    source: CFRetained<CFRunLoopSource>,
    pub keys: bool,
}

impl Tap {
    /// Creates a tap for `mask` on the main run loop, or `None` if macOS refuses.
    pub fn new(mask: CGEventMask) -> Option<Tap> {
        let port = unsafe {
            CGEvent::tap_create(
                CGEventTapLocation::SessionEventTap,
                CGEventTapPlacement::TailAppendEventTap,
                CGEventTapOptions::ListenOnly,
                mask,
                Some(callback),
                std::ptr::null_mut(),
            )
        }?;
        let source = CFMachPort::new_run_loop_source(None, Some(&port), 0)?;
        let run_loop = CFRunLoop::main()?;
        run_loop.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
        CGEvent::tap_enable(&port, true);
        Some(Tap { port, source, keys: mask & key_mask() != 0 })
    }

    /// Re-enables the tap if macOS switched it off (it does when a callback is slow).
    pub fn keep_alive(&self) {
        if DISABLED.with(|d| std::mem::take(&mut *d.borrow_mut())) {
            CGEvent::tap_enable(&self.port, true);
        }
    }
}

impl Drop for Tap {
    fn drop(&mut self) {
        CGEvent::tap_enable(&self.port, false);
        CFMachPort::invalidate(&self.port);
        CFRunLoopSource::invalidate(&self.source);
    }
}

/// Everything tapped since the last call.
pub fn drain() -> Vec<TapEvent> {
    QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_use_their_own_flag_bits() {
        assert_eq!(decode(FLAGS_CHANGED, 0x38, 0x2, 0, 0), vec![TapEvent::Key { code: 0x38, down: true }]);
        assert_eq!(decode(FLAGS_CHANGED, 0x38, 0x4, 0, 0), vec![TapEvent::Key { code: 0x38, down: false }], "right Shift only");
        assert_eq!(decode(FLAGS_CHANGED, CAPS_LOCK, 0, 0, 0).len(), 2);
        assert_eq!(decode(KEY_DOWN, 0, 0, 0, 0), vec![TapEvent::Key { code: 0, down: true }]);
        assert_eq!(decode(MOVED, 0, 0, 3, -2), vec![TapEvent::Motion { dx: 3.0, dy: -2.0 }]);
    }

    #[test]
    fn masks_are_disjoint() {
        assert_eq!(mouse_mask() & key_mask(), 0);
    }
}
