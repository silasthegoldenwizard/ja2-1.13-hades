//! Keyboard transitions and binding queries on live input state.

#![forbid(unsafe_code)]

use super::{binding, decode, direct, modifiers, step, InputKey, ALT_DOWN, CTRL_DOWN, SHIFT_DOWN};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct KeyAction {
    pub accepted: bool,
    pub event: u8,
    pub translation: u16,
}

/// A temporary view of the scan, count, and modifier state.
pub struct Keyboard<'a> {
    scans: &'a mut [i32; 512],
    counts: &'a mut [u32; 256],
    sides: &'a mut [u8; 6],
    modifiers: &'a mut u16,
}

impl<'a> Keyboard<'a> {
    pub fn new(
        scans: &'a mut [i32; 512],
        counts: &'a mut [u32; 256],
        sides: &'a mut [u8; 6],
        modifiers: &'a mut u16,
    ) -> Self {
        Self {
            scans,
            counts,
            sides,
            modifiers,
        }
    }

    /// Apply one transition using the caller's live pressed-key array.
    pub fn key(&mut self, keys: &mut [u8; 256], scan: i32, num: bool, down: bool) -> KeyAction {
        let Ok(index) = usize::try_from(scan) else {
            return KeyAction::default();
        };
        let Some(held) = self.scans.get_mut(index) else {
            return KeyAction::default();
        };

        let accepted = KeyAction {
            accepted: true,
            ..KeyAction::default()
        };

        match decode(scan, num, *held) {
            InputKey::Ignored => KeyAction::default(),
            InputKey::Modifier(side) => {
                let Some(side) = self.sides.get_mut(usize::from(side)) else {
                    return KeyAction::default();
                };
                *side = u8::from(down);
                let flags = modifiers(side_mask(self.sides));
                *self.modifiers = flags;
                keys[16] = u8::from(flags & SHIFT_DOWN != 0);
                keys[17] = u8::from(flags & CTRL_DOWN != 0);
                keys[18] = u8::from(flags & ALT_DOWN != 0);
                accepted
            }
            InputKey::Key(key) => {
                let index = usize::from(key);
                let count = &mut self.counts[index];
                let pressed = &mut keys[index];
                let next = step(key, *held, *count, *pressed, down);
                if *held != next.held {
                    *held = next.held;
                }
                if *count != next.count {
                    *count = next.count;
                }
                if u32::from(*pressed) != next.pressed {
                    *pressed = next.pressed as u8;
                }

                if next.event == 0 {
                    return accepted;
                }
                let bank = if *self.modifiers & SHIFT_DOWN != 0 {
                    256
                } else {
                    0
                };
                KeyAction {
                    accepted: true,
                    event: next.event as u8,
                    translation: u16::from(key) + bank,
                }
            }
        }
    }
}

fn side_mask(sides: &[u8; 6]) -> u8 {
    sides
        .iter()
        .enumerate()
        .fold(0, |mask, (bit, &side)| mask | (u8::from(side != 0) << bit))
}

/// Query physical bindings without consulting or modifying the pressed-key array.
pub fn bound(scans: &[i32; 512], sides: &[u8; 6], code: u8, buttons: u8) -> bool {
    if let Some(active) = direct(code, buttons, side_mask(sides)) {
        return active;
    }
    scans
        .iter()
        .copied()
        .any(|held| (1..=256).contains(&held) && binding((held - 1) as u8) == code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{KEY_DOWN, KEY_REPEAT, KEY_UP};

    struct Fixture {
        scans: [i32; 512],
        counts: [u32; 256],
        sides: [u8; 6],
        flags: u16,
        keys: [u8; 256],
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                scans: [0; 512],
                counts: [0; 256],
                sides: [0; 6],
                flags: 0,
                keys: [0; 256],
            }
        }

        fn key(&mut self, scan: i32, num: bool, down: bool) -> KeyAction {
            Keyboard::new(
                &mut self.scans,
                &mut self.counts,
                &mut self.sides,
                &mut self.flags,
            )
            .key(&mut self.keys, scan, num, down)
        }
    }

    fn action(event: u32, translation: u16) -> KeyAction {
        KeyAction {
            accepted: true,
            event: event as u8,
            translation,
        }
    }

    #[test]
    fn num_lock_changes_only_affect_new_presses() {
        let mut f = Fixture::new();
        assert_eq!(f.key(89, true, true), action(KEY_DOWN, 225));
        assert_eq!(f.key(89, false, true), action(KEY_REPEAT, 225));
        assert_eq!((f.scans[89], f.counts[225], f.counts[236]), (226, 1, 0));
        assert_eq!(f.key(89, false, false), action(KEY_UP, 225));
        assert_eq!(f.key(89, false, true), action(KEY_DOWN, 236));
        assert_eq!(f.key(89, true, false), action(KEY_UP, 236));
    }

    #[test]
    fn foreign_pressed_values_and_count_wrap() {
        let mut f = Fixture::new();
        f.keys[65] = 0x80;
        f.keys[66] = 0xff;
        f.counts[65] = u32::MAX;

        assert_eq!(f.key(4, false, false), action(0, 0));
        assert_eq!((f.scans[4], f.counts[65], f.keys[65]), (0, u32::MAX, 0x80));

        assert_eq!(f.key(4, false, true), action(KEY_REPEAT, 65));
        assert_eq!((f.scans[4], f.counts[65], f.keys[65]), (66, 0, 1));
        assert_eq!(f.key(4, false, false), action(KEY_UP, 65));
        assert_eq!((f.scans[4], f.counts[65], f.keys[65]), (0, 0, 0));
        assert_eq!(f.keys[66], 0xff);
    }

    #[test]
    fn invalid_states_do_not_write() {
        let mut f = Fixture::new();
        f.scans[4] = -1;
        f.scans[5] = 257;
        f.keys[16] = 0xfe;
        f.keys[65] = 0xff;
        f.counts[65] = 9;

        for scan in [-1, 0, 4, 5, 512, i32::MAX] {
            assert_eq!(f.key(scan, false, true), KeyAction::default());
        }
        assert_eq!((f.scans[4], f.scans[5], f.counts[65]), (-1, 257, 9));
        assert_eq!(
            (f.sides, f.flags, f.keys[16], f.keys[65]),
            ([0; 6], 0, 0xfe, 0xff)
        );
    }

    #[test]
    fn bindings_use_only_valid_held_values_and_prioritize_direct_states() {
        let mut f = Fixture::new();
        f.scans[..6].copy_from_slice(&[2, 17, 226, 257, i32::MIN, 256]);
        f.keys[65] = 1;

        assert!(!bound(&f.scans, &f.sides, 0x01, 0));
        assert!(bound(&f.scans, &f.sides, 0x01, 1));
        assert!(!bound(&f.scans, &f.sides, 0x10, 0));
        assert!(bound(&f.scans, &f.sides, 0x61, 0));
        assert!(bound(&f.scans, &f.sides, 0xff, 0));
        assert!(!bound(&f.scans, &f.sides, 65, 0));
        assert!(!bound(&f.scans, &f.sides, 0, 0));

        f.sides[1] = 0x80;
        assert!(bound(&f.scans, &f.sides, 0x10, 0));
        assert!(!bound(&f.scans, &f.sides, 0xa0, 0));
        assert!(bound(&f.scans, &f.sides, 0xa1, 0));
    }
}
