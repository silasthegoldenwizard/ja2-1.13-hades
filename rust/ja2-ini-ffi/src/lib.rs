//! INI decisions for CIniReader. The caller retains its original numeric
//! values and performs the selected assignment without a float round-trip.
#![deny(unsafe_op_in_unsafe_fn)]
mod layers;
mod mount;
mod numbers;
mod runtime;

use ja2_formats::ini::{self, Selection};
use std::slice;

pub const JA2_INI_OK: i32 = 0;
pub const JA2_INI_INVALID: i32 = 1;
pub const JA2_INI_ORIGINAL: usize = 0;
pub const JA2_INI_MINIMUM: usize = 1;
pub const JA2_INI_MAXIMUM: usize = 2;
pub const JA2_INI_UNKNOWN_BOOL: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2IniResult {
    pub value: usize,
    pub status: i32,
    pub report: u32,
}

const INVALID: Ja2IniResult = Ja2IniResult {
    value: 0,
    status: JA2_INI_INVALID,
    report: 0,
};

fn ok(value: usize, report: bool) -> Ja2IniResult {
    Ja2IniResult {
        value,
        status: JA2_INI_OK,
        report: u32::from(report),
    }
}

fn range<T: PartialOrd>(value: T, low: T, high: T) -> Ja2IniResult {
    match ini::select(value, low, high) {
        Selection::Original => ok(JA2_INI_ORIGINAL, false),
        Selection::Minimum => ok(JA2_INI_MINIMUM, true),
        Selection::Maximum => ok(JA2_INI_MAXIMUM, true),
    }
}

#[no_mangle]
pub extern "C" fn ja2_ini_i32(value: i32, low: i32, high: i32) -> Ja2IniResult {
    range(value, low, high)
}

#[no_mangle]
pub extern "C" fn ja2_ini_u32(value: u32, low: u32, high: u32) -> Ja2IniResult {
    range(value, low, high)
}

#[no_mangle]
pub extern "C" fn ja2_ini_f32(value: f32, low: f32, high: f32) -> Ja2IniResult {
    range(value, low, high)
}

#[no_mangle]
pub extern "C" fn ja2_ini_f64(value: f64, low: f64, high: f64) -> Ja2IniResult {
    range(value, low, high)
}

#[no_mangle]
pub extern "C" fn ja2_ini_boolean(parsed: u32, fallback: u32, display: u32) -> Ja2IniResult {
    if fallback > 1 || display > 1 {
        return INVALID;
    }
    let parsed = match parsed {
        0 => Some(false),
        1 => Some(true),
        JA2_INI_UNKNOWN_BOOL => None,
        _ => return INVALID,
    };
    let choice = ini::boolean(parsed, fallback != 0, display != 0);
    ok(usize::from(choice.value), choice.report)
}

#[no_mangle]
pub extern "C" fn ja2_ini_text_len(bytes: usize, capacity: usize) -> Ja2IniResult {
    ok(ini::text_len(bytes, capacity), false)
}

fn valid(ptr: *const u8, len: usize) -> bool {
    !ptr.is_null() && len <= isize::MAX as usize && ptr.addr().checked_add(len).is_some()
}

/// # Safety
/// The non-null path must refer to one stable allocation of at least
/// `len` initialized bytes. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_ini_override_prefix(path: *const u8, len: usize) -> Ja2IniResult {
    if !valid(path, len) {
        return INVALID;
    }
    // SAFETY: the live path is provided by the caller, with a checked byte span.
    let bytes = unsafe { slice::from_raw_parts(path, len) };
    ok(ini::override_prefix(bytes), false)
}

/// # Safety
/// The non-null input must point to an exclusive initialized writable span
/// of `len` bytes in one allocation. Include the first terminator only.
/// The returned byte count includes the final terminator.
#[no_mangle]
pub unsafe extern "C" fn ja2_ini_split_array(data: *mut u8, len: usize) -> Ja2IniResult {
    if !(1..=512).contains(&len) || !valid(data, len) {
        return INVALID;
    }
    // SAFETY: the caller grants exclusive access to the initialized prefix only.
    let text = unsafe { slice::from_raw_parts_mut(data, len) };
    ini::split_array(text).map_or(INVALID, |n| ok(n, false))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_and_selections() {
        assert_eq!(std::mem::size_of::<Ja2IniResult>(), 16);
        assert_eq!(ja2_ini_i32(-8, -7, 4), ok(1, true));
        assert_eq!(ja2_ini_u32(u32::MAX, 0, 9), ok(2, true));
        assert_eq!(ja2_ini_f32(-0.0, 0.0, 0.0), ok(0, false));
        assert_eq!(ja2_ini_f64(f64::NAN, -1.0, 1.0), ok(0, false));
        assert_eq!(ja2_ini_boolean(3, 0, 0), INVALID);
        assert_eq!(ja2_ini_boolean(1, 2, 0), INVALID);
        assert_eq!(ja2_ini_boolean(2, 1, 1), ok(1, true));
        assert_eq!(ja2_ini_text_len(513, 512), ok(511, false));
    }
    #[test]
    fn in_place_prefix_only() {
        let mut bytes = *b" 1, 2\0!";
        let mut malformed = *b" ,\0x\0";
        let before = malformed;
        // SAFETY: the mutable arrays are exclusive and the split ends before the guard.
        unsafe {
            assert_eq!(ja2_ini_split_array(bytes.as_mut_ptr(), 6), ok(4, false));
            assert_eq!(ja2_ini_split_array(malformed.as_mut_ptr(), 5), INVALID);
            assert_eq!(ja2_ini_split_array(std::ptr::null_mut(), 1), INVALID);
            assert_eq!(ja2_ini_override_prefix(std::ptr::null(), 0), INVALID);
        }
        assert_eq!(&bytes[..4], b"1\x002\x00");
        assert_eq!(bytes[6], b'!');
        assert_eq!(malformed, before);
    }
}
