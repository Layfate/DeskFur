//! Physical keys and the dog's mini keyboard.
//!
//! The mini keyboard is a 61-key (60%) layout. Every real key maps to one cell on it.
//! Key codes are only used to pick a cell (which paw, which key lights up) and are
//! never stored.

/// Index of a cell on the mini keyboard (0..KEY_COUNT).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyId(pub u8);

pub const KEY_COUNT: usize = 61;
pub const ROWS: usize = 5;
/// Every row is this many key-units wide.
pub const ROW_UNITS: f32 = 15.0;

/// Key widths per row, from the user's point of view (row 0 = number row, left to right).
const ROW_WIDTHS: [&[f32]; ROWS] = [
    // ` 1 2 3 4 5 6 7 8 9 0 - = Backspace
    &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0],
    // Tab Q W E R T Y U I O P [ ] \
    &[1.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.5],
    // Caps A S D F G H J K L ; ' Enter
    &[1.75, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.25],
    // Shift Z X C V B N M , . / Shift
    &[2.25, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.75],
    // Ctrl Win Alt Space Alt Fn Menu Ctrl
    &[1.25, 1.25, 1.25, 6.25, 1.25, 1.25, 1.25, 1.25],
];

const ROW_START: [u8; ROWS] = [0, 14, 28, 41, 53];

/// A cell in user-facing layout coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyCell {
    pub row: u8,
    /// Left edge in key units (0..15) as the user sees their keyboard.
    pub x0: f32,
    pub width: f32,
}

pub fn key(row: usize, index: usize) -> KeyId {
    debug_assert!(row < ROWS && index < ROW_WIDTHS[row].len());
    KeyId(ROW_START[row] + index as u8)
}

pub fn cell(id: KeyId) -> KeyCell {
    let i = id.0 as usize;
    let mut row = ROWS - 1;
    for r in 0..ROWS {
        let start = ROW_START[r] as usize;
        if i >= start && i < start + ROW_WIDTHS[r].len() {
            row = r;
            break;
        }
    }
    let idx = i - ROW_START[row] as usize;
    let widths = ROW_WIDTHS[row];
    let x0: f32 = widths[..idx.min(widths.len())].iter().sum();
    KeyCell { row: row as u8, x0, width: widths[idx.min(widths.len() - 1)] }
}

/// Which keycap colour a key gets, like a two-tone keycap set with a few accent keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    /// Letters, digits and punctuation.
    Alpha,
    /// Tab, Caps, Shift, Ctrl, Win, Alt, Fn, Menu, Backspace.
    Modifier,
    /// Esc and Enter: the bright accent keys.
    Accent,
    Space,
}

pub fn key_kind(id: KeyId) -> KeyKind {
    let c = cell(id);
    let last = |row: usize| ROW_WIDTHS[row].len() - 1;
    let idx = id.0 as usize - ROW_START[c.row as usize] as usize;
    match (c.row as usize, idx) {
        (0, 0) | (2, 12) => KeyKind::Accent,
        (4, 3) => KeyKind::Space,
        (0, i) if i == last(0) => KeyKind::Modifier,
        (1, 0) | (2, 0) | (3, 0) => KeyKind::Modifier,
        (3, i) if i == last(3) => KeyKind::Modifier,
        (4, _) => KeyKind::Modifier,
        _ => KeyKind::Alpha,
    }
}

pub fn all_keys() -> impl Iterator<Item = KeyId> {
    (0..KEY_COUNT as u8).map(KeyId)
}

/// Maps a PC/AT "set 1" make code (what Windows Raw Input reports) to a mini-keyboard key.
/// `e0` is the extended-key prefix flag.
pub fn key_from_set1(make: u16, e0: bool) -> Option<KeyId> {
    let k = |r: usize, i: usize| Some(key(r, i));
    if e0 {
        return match make {
            0x1C => k(2, 12),           // numpad Enter
            0x1D => k(4, 7),            // right Ctrl
            0x35 => k(3, 10),           // numpad /
            0x37 => k(0, 13),           // Print Screen
            0x38 => k(4, 4),            // right Alt
            0x47 | 0x49 | 0x52 | 0x53 => k(0, 13), // Home, PgUp, Insert, Delete
            0x4F | 0x51 => k(1, 13),    // End, PgDn
            0x48 => k(3, 11),           // Up
            0x4B => k(4, 5),            // Left
            0x50 => k(4, 6),            // Down
            0x4D => k(4, 7),            // Right
            0x5B => k(4, 1),            // left Windows
            0x5C => k(4, 5),            // right Windows
            0x5D => k(4, 6),            // Menu
            _ => None,
        };
    }
    match make {
        0x01 | 0x29 => k(0, 0),                              // Esc, `
        0x02..=0x0B => k(0, (make - 0x01) as usize),          // 1..0
        0x0C => k(0, 11),
        0x0D => k(0, 12),
        0x0E => k(0, 13),                                    // Backspace
        0x0F => k(1, 0),                                     // Tab
        0x10..=0x19 => k(1, (make - 0x0F) as usize),          // Q..P
        0x1A => k(1, 11),
        0x1B => k(1, 12),
        0x2B => k(1, 13),                                    // backslash
        0x3A => k(2, 0),                                     // Caps Lock
        0x1E..=0x26 => k(2, (make - 0x1D) as usize),          // A..L
        0x27 => k(2, 10),
        0x28 => k(2, 11),
        0x1C => k(2, 12),                                    // Enter
        0x2A | 0x56 => k(3, 0),                              // left Shift, ISO key
        0x2C..=0x32 => k(3, (make - 0x2B) as usize),          // Z..M
        0x33 => k(3, 8),
        0x34 => k(3, 9),
        0x35 => k(3, 10),
        0x36 => k(3, 11),                                    // right Shift
        0x1D => k(4, 0),                                     // left Ctrl
        0x38 => k(4, 2),                                     // left Alt
        0x39 => k(4, 3),                                     // Space
        0x3B..=0x44 => k(0, (make - 0x3A) as usize),          // F1..F10
        0x57 => k(0, 11),                                    // F11
        0x58 => k(0, 12),                                    // F12
        // Numpad (NumLock on or off, without the E0 prefix)
        0x47 => k(0, 7),
        0x48 => k(0, 8),
        0x49 => k(0, 9),
        0x4A => k(0, 11),
        0x4B => k(0, 4),
        0x4C => k(0, 5),
        0x4D => k(0, 6),
        0x4E => k(0, 12),
        0x4F => k(0, 1),
        0x50 => k(0, 2),
        0x51 => k(0, 3),
        0x52 => k(0, 10),
        0x53 => k(3, 9),
        0x37 => k(0, 8),                                     // numpad *
        0x45 | 0x46 => k(0, 13),                             // Num Lock, Scroll Lock
        _ => None,
    }
}

/// What is printed on the real key with this PC/AT "set 1" make code, for the key pop-ups
/// (US layout). Letters, digits and punctuation are the character itself; other keys are a
/// short token such as `SHIFT`, `ENTER`, `LEFT` or `F5` (see `glyphs::layout`).
pub fn label_from_set1(make: u16, e0: bool) -> Option<&'static str> {
    const ROW1: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="];
    const QWERTY: [&str; 12] = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]"];
    const HOME: [&str; 11] = ["A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'"];
    const BOTTOM: [&str; 10] = ["Z", "X", "C", "V", "B", "N", "M", ",", ".", "/"];
    const FKEYS: [&str; 10] = ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10"];
    if e0 {
        return Some(match make {
            0x1C => "ENTER",
            0x1D => "CTRL",
            0x35 => "/",
            0x37 => "PRT",
            0x38 => "ALT",
            0x47 => "HOME",
            0x48 => "UP",
            0x49 => "PGUP",
            0x4B => "LEFT",
            0x4D => "RIGHT",
            0x4F => "END",
            0x50 => "DOWN",
            0x51 => "PGDN",
            0x52 => "INS",
            0x53 => "DEL",
            0x5B | 0x5C => "WIN",
            0x5D => "MENU",
            _ => return None,
        });
    }
    Some(match make {
        0x01 => "ESC",
        0x02..=0x0D => ROW1[(make - 0x02) as usize],
        0x0E => "BKSP",
        0x0F => "TAB",
        0x10..=0x1B => QWERTY[(make - 0x10) as usize],
        0x1C => "ENTER",
        0x1D => "CTRL",
        0x1E..=0x28 => HOME[(make - 0x1E) as usize],
        0x29 => "`",
        0x2A | 0x36 => "SHIFT",
        0x2B | 0x56 => "\\",
        0x2C..=0x35 => BOTTOM[(make - 0x2C) as usize],
        0x37 => "*",
        0x38 => "ALT",
        0x39 => "SPACE",
        0x3A => "CAPS",
        0x3B..=0x44 => FKEYS[(make - 0x3B) as usize],
        0x45 => "NUM",
        0x46 => "SCRL",
        // Numpad without the E0 prefix: digits (NumLock on) and operators.
        0x47 => "7",
        0x48 => "8",
        0x49 => "9",
        0x4A => "-",
        0x4B => "4",
        0x4C => "5",
        0x4D => "6",
        0x4E => "+",
        0x4F => "1",
        0x50 => "2",
        0x51 => "3",
        0x52 => "0",
        0x53 => ".",
        0x57 => "F11",
        0x58 => "F12",
        _ => return None,
    })
}

/// The PC/AT "set 1" make code (and E0 flag) of a Linux evdev key code (`KEY_*`). Pause is
/// returned as the E1 key, `(0x45, true)` with a special case in the callers below.
fn linux_to_set1(code: u16) -> Option<(u16, bool)> {
    Some(match code {
        // Codes 1..=88 are identical to set-1 make codes.
        1..=88 => (code, false),
        96 => (0x1C, true),  // KEY_KPENTER
        97 => (0x1D, true),  // KEY_RIGHTCTRL
        98 => (0x35, true),  // KEY_KPSLASH
        99 => (0x37, true),  // KEY_SYSRQ
        100 => (0x38, true), // KEY_RIGHTALT
        102 => (0x47, true), // KEY_HOME
        103 => (0x48, true), // KEY_UP
        104 => (0x49, true), // KEY_PAGEUP
        105 => (0x4B, true), // KEY_LEFT
        106 => (0x4D, true), // KEY_RIGHT
        107 => (0x4F, true), // KEY_END
        108 => (0x50, true), // KEY_DOWN
        109 => (0x51, true), // KEY_PAGEDOWN
        110 => (0x52, true), // KEY_INSERT
        111 => (0x53, true), // KEY_DELETE
        125 => (0x5B, true), // KEY_LEFTMETA
        126 => (0x5C, true), // KEY_RIGHTMETA
        127 => (0x5D, true), // KEY_COMPOSE
        _ => return None,
    })
}

const LINUX_KEY_PAUSE: u16 = 119;

/// Maps a Linux evdev key code (`KEY_*`) to a mini-keyboard key. X11 key codes are these
/// plus 8.
pub fn key_from_linux(code: u16) -> Option<KeyId> {
    if code == LINUX_KEY_PAUSE {
        return Some(key(0, 13));
    }
    let (make, e0) = linux_to_set1(code)?;
    key_from_set1(make, e0)
}

/// The key pop-up label for a Linux evdev key code (US layout, like [`label_from_set1`]).
pub fn label_from_linux(code: u16) -> Option<&'static str> {
    if code == LINUX_KEY_PAUSE {
        return Some("PAUSE");
    }
    let (make, e0) = linux_to_set1(code)?;
    label_from_set1(make, e0)
}

/// The set-1 make code (and E0 flag) of a macOS virtual key code (`kVK_*`, which follow the
/// physical position on an ANSI keyboard).
fn mac_to_set1(code: u16) -> Option<(u16, bool)> {
    Some(match code {
        0x00 => (0x1E, false), // A
        0x01 => (0x1F, false), // S
        0x02 => (0x20, false), // D
        0x03 => (0x21, false), // F
        0x04 => (0x23, false), // H
        0x05 => (0x22, false), // G
        0x06 => (0x2C, false), // Z
        0x07 => (0x2D, false), // X
        0x08 => (0x2E, false), // C
        0x09 => (0x2F, false), // V
        0x0A => (0x56, false), // ISO section key
        0x0B => (0x30, false), // B
        0x0C => (0x10, false), // Q
        0x0D => (0x11, false), // W
        0x0E => (0x12, false), // E
        0x0F => (0x13, false), // R
        0x10 => (0x15, false), // Y
        0x11 => (0x14, false), // T
        0x12 => (0x02, false), // 1
        0x13 => (0x03, false), // 2
        0x14 => (0x04, false), // 3
        0x15 => (0x05, false), // 4
        0x16 => (0x07, false), // 6
        0x17 => (0x06, false), // 5
        0x18 => (0x0D, false), // =
        0x19 => (0x0A, false), // 9
        0x1A => (0x08, false), // 7
        0x1B => (0x0C, false), // -
        0x1C => (0x09, false), // 8
        0x1D => (0x0B, false), // 0
        0x1E => (0x1B, false), // ]
        0x1F => (0x18, false), // O
        0x20 => (0x16, false), // U
        0x21 => (0x1A, false), // [
        0x22 => (0x17, false), // I
        0x23 => (0x19, false), // P
        0x24 => (0x1C, false), // Return
        0x25 => (0x26, false), // L
        0x26 => (0x24, false), // J
        0x27 => (0x28, false), // '
        0x28 => (0x25, false), // K
        0x29 => (0x27, false), // ;
        0x2A => (0x2B, false), // backslash
        0x2B => (0x33, false), // ,
        0x2C => (0x35, false), // /
        0x2D => (0x31, false), // N
        0x2E => (0x32, false), // M
        0x2F => (0x34, false), // .
        0x30 => (0x0F, false), // Tab
        0x31 => (0x39, false), // Space
        0x32 => (0x29, false), // `
        0x33 => (0x0E, false), // Delete (Backspace)
        0x35 => (0x01, false), // Escape
        0x36 => (0x5C, true),  // right Command
        0x37 => (0x5B, true),  // left Command
        0x38 => (0x2A, false), // left Shift
        0x39 => (0x3A, false), // Caps Lock
        0x3A => (0x38, false), // left Option
        0x3B => (0x1D, false), // left Control
        0x3C => (0x36, false), // right Shift
        0x3D => (0x38, true),  // right Option
        0x3E => (0x1D, true),  // right Control
        0x41 => (0x53, false), // keypad .
        0x43 => (0x37, false), // keypad *
        0x45 => (0x4E, false), // keypad +
        0x47 => (0x45, false), // keypad Clear (Num Lock position)
        0x4B => (0x35, true),  // keypad /
        0x4C => (0x1C, true),  // keypad Enter
        0x4E => (0x4A, false), // keypad -
        0x52 => (0x52, false), // keypad 0
        0x53 => (0x4F, false), // keypad 1
        0x54 => (0x50, false), // keypad 2
        0x55 => (0x51, false), // keypad 3
        0x56 => (0x4B, false), // keypad 4
        0x57 => (0x4C, false), // keypad 5
        0x58 => (0x4D, false), // keypad 6
        0x59 => (0x47, false), // keypad 7
        0x5B => (0x48, false), // keypad 8
        0x5C => (0x49, false), // keypad 9
        0x60 => (0x3F, false), // F5
        0x61 => (0x40, false), // F6
        0x62 => (0x41, false), // F7
        0x63 => (0x3D, false), // F3
        0x64 => (0x42, false), // F8
        0x65 => (0x43, false), // F9
        0x67 => (0x57, false), // F11
        0x6D => (0x44, false), // F10
        0x6F => (0x58, false), // F12
        0x72 => (0x52, true),  // Help / Insert
        0x73 => (0x47, true),  // Home
        0x74 => (0x49, true),  // Page Up
        0x75 => (0x53, true),  // Forward Delete
        0x76 => (0x3E, false), // F4
        0x77 => (0x4F, true),  // End
        0x78 => (0x3C, false), // F2
        0x79 => (0x51, true),  // Page Down
        0x7A => (0x3B, false), // F1
        0x7B => (0x4B, true),  // Left
        0x7C => (0x4D, true),  // Right
        0x7D => (0x50, true),  // Down
        0x7E => (0x48, true),  // Up
        _ => return None,
    })
}

/// Maps a macOS virtual key code (`kVK_*`) to a mini-keyboard key.
pub fn key_from_mac(code: u16) -> Option<KeyId> {
    let (make, e0) = mac_to_set1(code)?;
    key_from_set1(make, e0)
}

/// The key pop-up label for a macOS virtual key code (US layout).
pub fn label_from_mac(code: u16) -> Option<&'static str> {
    let (make, e0) = mac_to_set1(code)?;
    label_from_set1(make, e0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_full_width_and_count_matches() {
        let mut total = 0;
        for (r, widths) in ROW_WIDTHS.iter().enumerate() {
            let sum: f32 = widths.iter().sum();
            assert!((sum - ROW_UNITS).abs() < 1e-4, "row {r} is {sum} units");
            assert_eq!(ROW_START[r] as usize, total, "row {r} start");
            total += widths.len();
        }
        assert_eq!(total, KEY_COUNT);
    }

    #[test]
    fn cells_round_trip() {
        for id in all_keys() {
            let c = cell(id);
            let r = c.row as usize;
            let idx = id.0 as usize - ROW_START[r] as usize;
            assert_eq!(key(r, idx), id);
            assert!(c.x0 + c.width <= ROW_UNITS + 1e-4);
        }
    }

    #[test]
    fn letters_land_on_expected_cells() {
        assert_eq!(key_from_set1(0x10, false), Some(key(1, 1))); // Q
        assert_eq!(key_from_set1(0x19, false), Some(key(1, 10))); // P
        assert_eq!(key_from_set1(0x1E, false), Some(key(2, 1))); // A
        assert_eq!(key_from_set1(0x26, false), Some(key(2, 9))); // L
        assert_eq!(key_from_set1(0x2C, false), Some(key(3, 1))); // Z
        assert_eq!(key_from_set1(0x32, false), Some(key(3, 7))); // M
        assert_eq!(key_from_set1(0x02, false), Some(key(0, 1))); // 1
        assert_eq!(key_from_set1(0x0B, false), Some(key(0, 10))); // 0
        assert_eq!(key_from_set1(0x39, false), Some(key(4, 3))); // Space
        assert_eq!(key_from_set1(0x1D, true), Some(key(4, 7))); // right Ctrl
    }

    #[test]
    fn every_set1_mapping_is_in_range() {
        for make in 0..0x100u16 {
            for e0 in [false, true] {
                if let Some(id) = key_from_set1(make, e0) {
                    assert!((id.0 as usize) < KEY_COUNT, "{make:#x} e0={e0}");
                }
            }
        }
        for code in 0..300u16 {
            if let Some(id) = key_from_linux(code) {
                assert!((id.0 as usize) < KEY_COUNT);
            }
            if let Some(id) = key_from_mac(code) {
                assert!((id.0 as usize) < KEY_COUNT);
            }
        }
    }

    #[test]
    fn linux_and_mac_codes_match_set1() {
        // evdev KEY_A = 30, X11 keycode 38; kVK_ANSI_A = 0x00.
        assert_eq!(key_from_linux(30), key_from_set1(0x1E, false));
        assert_eq!(label_from_linux(30), Some("A"));
        assert_eq!(key_from_mac(0x00), key_from_set1(0x1E, false));
        assert_eq!(label_from_mac(0x00), Some("A"));
        // Arrows and modifiers.
        assert_eq!(key_from_linux(103), key_from_set1(0x48, true));
        assert_eq!(key_from_mac(0x7E), key_from_set1(0x48, true));
        assert_eq!(key_from_mac(0x3A), key_from_set1(0x38, false)); // left Option = left Alt
        assert_eq!(label_from_mac(0x31), label_from_set1(0x39, false)); // Space
        assert_eq!(label_from_linux(119), Some("PAUSE"));
    }
}
