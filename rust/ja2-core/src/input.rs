//! Keyboard, mouse, and event queue transitions for the desktop game.

pub mod buttons;
pub mod clip;
pub mod confine;
pub mod coords;
pub mod focus;
pub mod help;
pub mod keyboard;
pub mod layout;
pub mod mouse;
pub mod pick;
pub mod queue;
pub mod region;
pub mod registry;

const SHIFT_DOWN: u16 = 1;
const CTRL_DOWN: u16 = 2;
const ALT_DOWN: u16 = 4;

const KEY_DOWN: u32 = 1;
const KEY_UP: u32 = 2;
const KEY_REPEAT: u32 = 4;

/// Physical side keys and normalized game keys are disjoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputKey {
    Ignored,
    Modifier(u8),
    Key(u8),
}

/// Updated scan and key state, with zero indicating no event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InputStep {
    pub held: i32,
    pub count: u32,
    pub pressed: u32,
    pub event: u32,
}

/// Resolve a scancode, keeping its held key even if Num Lock changed.
pub fn decode(scan: i32, num: bool, held: i32) -> InputKey {
    let side = match scan {
        225 => 0,
        229 => 1,
        224 => 2,
        228 => 3,
        226 => 4,
        230 => 5,
        0..=511 => {
            return match held {
                0 => normalize(scan, num).map_or(InputKey::Ignored, InputKey::Key),
                1..=256 => InputKey::Key((held - 1) as u8),
                _ => InputKey::Ignored,
            }
        }
        _ => return InputKey::Ignored,
    };
    InputKey::Modifier(side)
}

// SDL3 uses USB scancode values. The native adapter verifies the identifiers at compile time.
fn normalize(scan: i32, num: bool) -> Option<u8> {
    let bank = if num { 0 } else { 11 };
    let key = match scan {
        4..=29 => 65 + (scan - 4),
        30..=38 => 49 + (scan - 30),
        39 => 48,
        58..=69 => 112 + (scan - 58),
        89..=97 => 225 + bank + (scan - 89),
        98 => 223 + bank,
        99 => 224 + bank,
        41 => 27,
        40 | 88 => 13,
        43 => 9,
        42 => 8,
        44 => 32,
        73 => 245,
        76 => 246,
        77 => 247,
        81 => 248,
        78 => 249,
        80 => 250,
        79 => 251,
        74 => 252,
        82 => 253,
        75 => 254,
        85 => 106,
        87 => 107,
        86 => 109,
        84 => 111,
        51 => 186,
        46 => 187,
        54 => 188,
        45 => 189,
        55 => 190,
        56 => 191,
        53 => 192,
        47 => 219,
        49 => 220,
        48 => 221,
        52 => 222,
        57 => 20,
        83 => 144,
        71 => 145,
        72 => 19,
        _ => return None,
    };
    u8::try_from(key).ok()
}

/// Collapse left and right modifier sides into Shift, Ctrl, and Alt flags.
pub fn modifiers(sides: u8) -> u16 {
    let shift = if sides & 0x03 != 0 { SHIFT_DOWN } else { 0 };
    let ctrl = if sides & 0x0c != 0 { CTRL_DOWN } else { 0 };
    let alt = if sides & 0x30 != 0 { ALT_DOWN } else { 0 };
    shift | ctrl | alt
}

/// Apply a transition after decoding a valid key. Held state is per scan;
/// count and pressed state are shared by all scans resolving to the key.
pub fn step(key: u8, held: i32, count: u32, pressed: u8, down: bool) -> InputStep {
    let mut state = InputStep {
        held,
        count,
        pressed: u32::from(pressed),
        event: 0,
    };
    if down {
        if held == 0 {
            state.held = i32::from(key) + 1;
            state.count = count.wrapping_add(1);
        }
        state.pressed = 1;
        state.event = if pressed == 0 { KEY_DOWN } else { KEY_REPEAT };
    } else if held != 0 {
        state.held = 0;
        state.count = count.saturating_sub(1);
        if state.count == 0 {
            state.pressed = 0;
            state.event = KEY_UP;
        }
    }
    state
}

/// Return a mouse or modifier state, or `None` to search normal bindings.
pub fn direct(code: u8, buttons: u8, sides: u8) -> Option<bool> {
    let active = match code {
        0x01 => buttons & 0x01,
        0x02 => buttons & 0x02,
        0x04 => buttons & 0x04,
        0x05 => buttons & 0x08,
        0x06 => buttons & 0x10,
        0x10 => sides & 0x03,
        0x11 => sides & 0x0c,
        0x12 => sides & 0x30,
        0xa0..=0xa5 => sides & (1 << (code - 0xa0)),
        _ => return None,
    };
    Some(active != 0)
}

/// Map a normalized held key to its native binding code.
pub fn binding(key: u8) -> u8 {
    const NAVIGATION: [u8; 10] = [0x2d, 0x2e, 0x23, 0x28, 0x22, 0x25, 0x27, 0x24, 0x26, 0x21];
    const KEYPAD_NAVIGATION: [u8; 9] = [0x23, 0x28, 0x22, 0x25, 0x0c, 0x27, 0x24, 0x26, 0x21];

    match key {
        223 => 0x60,
        224 => 0x6e,
        225..=233 => 0x61 + (key - 225),
        234 => 0x2d,
        235 => 0x2e,
        236..=244 => KEYPAD_NAVIGATION[usize::from(key - 236)],
        245..=254 => NAVIGATION[usize::from(key - 245)],
        _ => key,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_precedence() {
        let ignored = InputKey::Ignored;
        for scan in [i32::MIN, -1, 512, i32::MAX] {
            assert_eq!(decode(scan, false, 1), ignored);
        }
        for (scan, side) in [(225, 0), (229, 1), (224, 2), (228, 3), (226, 4), (230, 5)] {
            for held in [0, 256, -1] {
                assert_eq!(decode(scan, false, held), InputKey::Modifier(side));
            }
        }
        for held in [i32::MIN, -1, 257, i32::MAX] {
            assert_eq!(decode(4, false, held), ignored);
        }
        assert_eq!(decode(511, false, 0), ignored);
        assert_eq!(decode(511, false, 1), InputKey::Key(0));
        assert_eq!(decode(0, false, 256), InputKey::Key(255));
        assert_eq!(decode(89, false, 226), InputKey::Key(225));
        assert_eq!(decode(89, true, 237), InputKey::Key(236));
    }

    #[test]
    fn normalized_families() {
        for (scans, keys) in [(4..=29, 65..=90), (30..=38, 49..=57), (58..=69, 112..=123)] {
            for (scan, key) in scans.zip(keys) {
                assert_eq!(decode(scan, false, 0), InputKey::Key(key));
            }
        }
        for (scan, key) in (89..=97).zip(225..=233).chain([(98, 223), (99, 224)]) {
            assert_eq!(decode(scan, true, 0), InputKey::Key(key));
            assert_eq!(decode(scan, false, 0), InputKey::Key(key + 11));
        }
        for (scan, key) in [
            (39, 48),
            (41, 27),
            (40, 13),
            (88, 13),
            (43, 9),
            (42, 8),
            (44, 32),
            (73, 245),
            (76, 246),
            (77, 247),
            (81, 248),
            (78, 249),
            (80, 250),
            (79, 251),
            (74, 252),
            (82, 253),
            (75, 254),
            (85, 106),
            (87, 107),
            (86, 109),
            (84, 111),
            (51, 186),
            (46, 187),
            (54, 188),
            (45, 189),
            (55, 190),
            (56, 191),
            (53, 192),
            (47, 219),
            (49, 220),
            (48, 221),
            (52, 222),
            (57, 20),
            (83, 144),
            (71, 145),
            (72, 19),
        ] {
            assert_eq!(decode(scan, false, 0), InputKey::Key(key));
        }
    }

    #[test]
    fn shared_return_and_repeat() {
        let key = 13;
        assert_eq!(decode(40, false, 0), InputKey::Key(key));
        assert_eq!(decode(88, false, 0), InputKey::Key(key));
        for (held, count, pressed, down, expected) in [
            (0, 0, 0, 1, (14, 1, 1, KEY_DOWN)),
            (14, 1, 1, 2, (14, 1, 1, KEY_REPEAT)),
            (0, 1, 1, 1, (14, 2, 1, KEY_REPEAT)),
            (14, 2, 7, 0, (0, 1, 7, 0)),
            (14, 1, 7, 0, (0, 0, 0, KEY_UP)),
            (0, 1, 7, 0, (0, 1, 7, 0)),
            (14, 0, 1, 0, (0, 0, 0, KEY_UP)),
            (0, u32::MAX, 1, 1, (14, 0, 1, KEY_REPEAT)),
        ] {
            let state = step(key, held, count, pressed, down != 0);
            assert_eq!(
                (state.held, state.count, state.pressed, state.event),
                expected
            );
        }
        assert_eq!(step(255, 0, 0, 0, true).held, 256);
    }

    #[test]
    fn modifier_and_direct_bindings() {
        assert_eq!(modifiers(0xc0), 0);
        assert_eq!(modifiers(0x3f), 7);
        for (side, flag) in (0..6).zip([1, 1, 2, 2, 4, 4]) {
            let mask = 1 << side;
            let combined = 0x10 + side / 2;
            let exact = 0xa0 + side;
            assert_eq!(modifiers(mask), flag);
            assert_eq!(direct(combined, 0, mask), Some(true));
            assert_eq!(direct(combined, 0, 0xc0), Some(false));
            assert_eq!(direct(exact, 0, mask), Some(true));
            assert_eq!(direct(exact, 0, !mask), Some(false));
        }
        for (bit, code) in (0..5).zip([0x01, 0x02, 0x04, 0x05, 0x06]) {
            let mask = 1 << bit;
            assert_eq!(direct(code, mask, 0), Some(true));
            assert_eq!(direct(code, !mask, 0xff), Some(false));
        }
        for code in [0, 3, 0x13, 0x41, 0xa6, 255] {
            assert_eq!(direct(code, 0xff, 0xff), None);
        }
    }

    #[test]
    fn held_binding_families() {
        for (key, expected) in (223..=254).zip([
            0x60, 0x6e, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x2d, 0x2e, 0x23,
            0x28, 0x22, 0x25, 0x0c, 0x27, 0x24, 0x26, 0x21, 0x2d, 0x2e, 0x23, 0x28, 0x22, 0x25,
            0x27, 0x24, 0x26, 0x21,
        ]) {
            assert_eq!(binding(key), expected);
        }
        for key in [0, 13, 65, 106, 222, 255] {
            assert_eq!(binding(key), key);
        }
    }
}
