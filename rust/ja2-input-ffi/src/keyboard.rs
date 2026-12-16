//! C bindings for the keyboard and binding queries.

use ja2_core::input::keyboard;

#[repr(C)]
pub struct Ja2InputKeyboard {
    pub scans: [i32; 512],
    pub counts: [u32; 256],
    pub sides: [u8; 6],
    pub modifiers: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2InputKeyAction {
    pub accepted: u8,
    pub event: u8,
    pub translation: u16,
}

/// Apply one key transition. Null pointers or noncanonical flags are rejected.
///
/// # Safety
/// When both pointers are non-null and both flags are 0 or 1, `state` must
/// point to an aligned, initialized `Ja2InputKeyboard`, and `keys` to an
/// initialized 256-byte array. Both regions must be disjoint and valid for
/// exclusive read and write access for the entire call.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_key(
    state: *mut Ja2InputKeyboard,
    keys: *mut u8,
    scan: i32,
    num: u8,
    down: u8,
) -> Ja2InputKeyAction {
    if state.is_null() || keys.is_null() || num > 1 || down > 1 {
        return Ja2InputKeyAction::default();
    }

    // SAFETY: The caller guarantees initialized, disjoint, exclusive storage.
    let (state, keys) = unsafe { (&mut *state, &mut *keys.cast::<[u8; 256]>()) };
    let action = keyboard::Keyboard::new(
        &mut state.scans,
        &mut state.counts,
        &mut state.sides,
        &mut state.modifiers,
    )
    .key(keys, scan, num != 0, down != 0);

    Ja2InputKeyAction {
        accepted: u8::from(action.accepted),
        event: action.event,
        translation: action.translation,
    }
}

/// Query a native binding. A null state returns zero.
///
/// # Safety
/// A non-null `state` must point to an aligned, initialized
/// `Ja2InputKeyboard` valid for shared reads and not mutated during the call.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_bound(
    state: *const Ja2InputKeyboard,
    code: u8,
    buttons: u8,
) -> u8 {
    if state.is_null() {
        return 0;
    }

    // SAFETY: The caller guarantees valid, initialized shared storage.
    let state = unsafe { &*state };
    u8::from(keyboard::bound(&state.scans, &state.sides, code, buttons))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::{null, null_mut};

    fn fresh() -> Ja2InputKeyboard {
        Ja2InputKeyboard {
            scans: [0; 512],
            counts: [0; 256],
            sides: [0; 6],
            modifiers: 0,
        }
    }

    fn key(
        state: &mut Ja2InputKeyboard,
        keys: &mut [u8; 256],
        scan: i32,
        down: bool,
    ) -> Ja2InputKeyAction {
        // SAFETY: Both references provide valid, disjoint exclusive storage.
        unsafe { ja2_input_key(state, keys.as_mut_ptr(), scan, 0, u8::from(down)) }
    }

    fn action(event: u8, translation: u16) -> Ja2InputKeyAction {
        Ja2InputKeyAction {
            accepted: 1,
            event,
            translation,
        }
    }

    #[test]
    fn enter_and_keypad_enter_share_the_key_not_the_scan() {
        let mut state = fresh();
        let mut keys = [0; 256];

        assert_eq!(key(&mut state, &mut keys, 40, true), action(1, 13));
        assert_eq!(key(&mut state, &mut keys, 88, true), action(4, 13));
        assert_eq!(
            (state.scans[40], state.scans[88], state.counts[13]),
            (14, 14, 2)
        );

        keys[13] = 0xa5;
        assert_eq!(key(&mut state, &mut keys, 40, false), action(0, 0));
        assert_eq!(
            (state.scans[40], state.scans[88], state.counts[13], keys[13]),
            (0, 14, 1, 0xa5)
        );
        assert_eq!(key(&mut state, &mut keys, 88, false), action(2, 13));
        assert_eq!((state.scans[88], state.counts[13], keys[13]), (0, 0, 0));
    }

    #[test]
    fn both_modifier_sides_and_shift_translation() {
        let mut state = fresh();
        let mut keys = [0; 256];
        for (left, right, key_index, flag) in
            [(225, 229, 16, 1), (224, 228, 17, 2), (226, 230, 18, 4)]
        {
            keys[16..19].fill(0xff);
            for (scan, down, expected) in [
                (left, true, 1),
                (right, true, 1),
                (left, false, 1),
                (right, false, 0),
            ] {
                assert_eq!(key(&mut state, &mut keys, scan, down), action(0, 0));
                assert_eq!(state.modifiers, flag * u16::from(expected));
                for (index, &pressed) in keys.iter().enumerate().take(19).skip(16) {
                    assert_eq!(pressed, if index == key_index { expected } else { 0 });
                }
            }
        }
        assert_eq!(key(&mut state, &mut keys, 229, true), action(0, 0));
        assert_eq!(key(&mut state, &mut keys, 4, true), action(1, 321));
        // SAFETY: The state is initialized and read-only during each query.
        unsafe {
            assert_eq!(ja2_input_bound(&state, 65, 0), 1);
            assert_eq!(ja2_input_bound(&state, 0xa0, 0), 0);
            assert_eq!(ja2_input_bound(&state, 0xa1, 0), 1);
        }
        assert_eq!(key(&mut state, &mut keys, 229, false), action(0, 0));
        assert_eq!(key(&mut state, &mut keys, 4, false), action(2, 65));
    }

    #[test]
    fn rejects_nulls_noncanonical_flags_and_invalid_scans() {
        let mut state = fresh();
        let mut keys = [0x7f; 256];
        state.modifiers = 2;
        let rejected = Ja2InputKeyAction::default();

        // SAFETY: Non-null arguments refer to initialized storage; the null
        // cases are rejected before either pointer is dereferenced.
        unsafe {
            assert_eq!(
                ja2_input_key(null_mut(), keys.as_mut_ptr(), 4, 0, 1),
                rejected
            );
            assert_eq!(ja2_input_key(&mut state, null_mut(), 4, 0, 1), rejected);
            assert_eq!(ja2_input_bound(null(), 1, 1), 0);
            for (num, down) in [(2, 1), (0, 2), (255, 0), (1, 255)] {
                assert_eq!(
                    ja2_input_key(&mut state, keys.as_mut_ptr(), 225, num, down),
                    rejected
                );
            }
        }
        assert_eq!(key(&mut state, &mut keys, 512, true), rejected);
        assert_eq!(key(&mut state, &mut keys, 4, false), action(0, 0));
        assert_eq!(state.sides, [0; 6]);
        assert_eq!(state.modifiers, 2);
        assert!(state.scans.iter().all(|&held| held == 0));
        assert!(state.counts.iter().all(|&count| count == 0));
        assert_eq!(keys, [0x7f; 256]);
    }
}
