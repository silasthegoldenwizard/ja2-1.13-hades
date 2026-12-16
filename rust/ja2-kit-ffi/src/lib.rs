#![deny(unsafe_op_in_unsafe_fn)]

use ja2_core::{consume_kit_entry, KitEntryAction};

pub const JA2_KIT_OK: u32 = 0;
pub const JA2_KIT_INVALID: u32 = 1;

pub const JA2_KIT_FINISH: u8 = 0;
pub const JA2_KIT_KEEP_EMPTY: u8 = 1;
pub const JA2_KIT_REMOVE: u8 = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2KitEntryResult {
    pub points_remaining: u16,
    pub status: i16,
    pub action: u8,
}

/// # Safety
/// `out` must be null or point to one writable, properly aligned
/// `Ja2KitEntryResult`. The pointer is not retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_kit_consume_entry(
    status: i16,
    points: u16,
    drain_percent: u16,
    keep_empty: u8,
    out: *mut Ja2KitEntryResult,
) -> u32 {
    if out.is_null() || drain_percent == 0 || keep_empty > 1 {
        return JA2_KIT_INVALID;
    }
    let Ok(result) = consume_kit_entry(status, points, drain_percent, keep_empty != 0) else {
        return JA2_KIT_INVALID;
    };
    let action = match result.action {
        KitEntryAction::Finish => JA2_KIT_FINISH,
        KitEntryAction::KeepEmpty => JA2_KIT_KEEP_EMPTY,
        KitEntryAction::Remove => JA2_KIT_REMOVE,
    };
    unsafe {
        out.write(Ja2KitEntryResult {
            points_remaining: result.points_remaining,
            status: result.status,
            action,
        });
    }
    JA2_KIT_OK
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{mem, ptr};

    #[test]
    fn result_layout_matches_c() {
        assert_eq!(mem::size_of::<Ja2KitEntryResult>(), 6);
        assert_eq!(mem::align_of::<Ja2KitEntryResult>(), 2);
        assert_eq!(mem::offset_of!(Ja2KitEntryResult, points_remaining), 0);
        assert_eq!(mem::offset_of!(Ja2KitEntryResult, status), 2);
        assert_eq!(mem::offset_of!(Ja2KitEntryResult, action), 4);
    }

    #[test]
    fn maps_all_actions() {
        let mut out = Ja2KitEntryResult {
            points_remaining: u16::MAX,
            status: i16::MIN,
            action: u8::MAX,
        };
        unsafe {
            assert_eq!(ja2_kit_consume_entry(50, 25, 80, 0, &mut out), JA2_KIT_OK);
        }
        assert_eq!(out, result(0, 30, JA2_KIT_FINISH));

        unsafe {
            assert_eq!(ja2_kit_consume_entry(21, 100, 100, 1, &mut out), JA2_KIT_OK);
        }
        assert_eq!(out, result(80, 1, JA2_KIT_KEEP_EMPTY));

        unsafe {
            assert_eq!(ja2_kit_consume_entry(20, 100, 80, 0, &mut out), JA2_KIT_OK);
        }
        assert_eq!(out, result(75, 0, JA2_KIT_REMOVE));
    }

    #[test]
    fn rejects_invalid_inputs_without_writing() {
        let original = result(u16::MAX, i16::MIN, u8::MAX);
        for (drain, keep) in [(0, 0), (1, 2)] {
            let mut out = original;
            unsafe {
                assert_eq!(
                    ja2_kit_consume_entry(50, 25, drain, keep, &mut out),
                    JA2_KIT_INVALID
                );
            }
            assert_eq!(out, original);
        }
        unsafe {
            assert_eq!(
                ja2_kit_consume_entry(50, 25, 80, 0, ptr::null_mut()),
                JA2_KIT_INVALID
            );
        }
    }

    fn result(points_remaining: u16, status: i16, action: u8) -> Ja2KitEntryResult {
        Ja2KitEntryResult {
            points_remaining,
            status,
            action,
        }
    }
}
