//! C-Schnittstelle für INI-Zahlen unter Linux x86-64 mit glibc.

use ja2_formats::ini::numbers;
use std::ffi::{c_char, c_float, c_int, c_long, CStr};
use std::ptr;

const ERANGE: c_int = 34;

extern "C" {
    fn __errno_location() -> *mut c_int;
    fn strtol(input: *const c_char, end: *mut *mut c_char, base: c_int) -> c_long;
    fn strtof(input: *const c_char, end: *mut *mut c_char) -> c_float;
}

#[repr(C)]
pub struct Ja2IniTokens {
    pub bytes: [u8; 512],
}

#[repr(C)]
pub struct Ja2IniWords {
    pub values: [u32; 256],
    pub count: u32,
    pub report: u32,
    pub status: i32,
}

#[derive(Clone, Copy)]
enum Kind {
    Integer,
    Float,
}

fn convert(token: &CStr, kind: Kind) -> Option<u32> {
    let start = token.as_ptr();
    let mut end = ptr::null_mut();

    // SAFETY: `start` zeigt bis zum NUL auf lesbaren Speicher aus `token`.
    // `end` ist ein beschreibbarer Zeigerplatz, den glibc nicht speichert.
    // `__errno_location` liefert die gültige, beschreibbare errno-Adresse
    // des aktuellen Threads. Alle Zugriffe erfolgen in diesem Thread.
    let (word, conversion_errno) = unsafe {
        let errno = __errno_location();
        let saved = *errno;
        *errno = 0;

        let word = match kind {
            Kind::Integer => i32::try_from(strtol(start, &mut end, 10))
                .ok()
                .map(|value| value as u32),
            Kind::Float => Some(strtof(start, &mut end).to_bits()),
        };

        let conversion_errno = *errno;
        if conversion_errno == 0 {
            *errno = saved;
        }
        (word, conversion_errno)
    };

    if ptr::eq(start, end.cast_const()) || conversion_errno == ERANGE {
        None
    } else {
        word
    }
}

/// Konvertiert die Werte als dezimale `i32` (`kind = 0`) oder als `f32` (`kind = 1`).
/// `report = 1` meldet einen Tokenfehler. `status = 1` meldet einen Aufruffehler.
#[no_mangle]
pub extern "C" fn ja2_ini_numbers(tokens: Ja2IniTokens, length: usize, kind: u8) -> Ja2IniWords {
    const ERROR: Ja2IniWords = Ja2IniWords {
        values: [0; 256],
        count: 0,
        report: 0,
        status: 1,
    };

    let kind = match kind {
        0 => Kind::Integer,
        1 => Kind::Float,
        _ => return ERROR,
    };
    let Some(bytes) = tokens.bytes.get(..length) else {
        return ERROR;
    };
    let Some(parsed) = numbers::parse(bytes, |token| convert(token, kind)) else {
        return ERROR;
    };

    Ja2IniWords {
        values: parsed.values,
        count: parsed.len as u32,
        report: u32::from(parsed.report),
        status: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(input: &[u8], kind: u8) -> Ja2IniWords {
        let mut bytes = [0; 512];
        bytes[..input.len()].copy_from_slice(input);
        ja2_ini_numbers(Ja2IniTokens { bytes }, input.len(), kind)
    }

    fn check(out: Ja2IniWords, expected: &[u32], report: u32) {
        assert_eq!(out.status, 0);
        assert_eq!(out.report, report);
        assert_eq!(out.count as usize, expected.len());
        assert_eq!(&out.values[..expected.len()], expected);
        assert!(out.values[expected.len()..].iter().all(|&word| word == 0));
    }

    #[test]
    fn rejects_bad_framing_and_unknown_kind() {
        for out in [
            run(b"", 0),
            run(b"7\x008", 0),
            ja2_ini_numbers(Ja2IniTokens { bytes: [0; 512] }, 513, 0),
            run(b"7\x00", 2),
        ] {
            assert_eq!(out.status, 1);
            assert_eq!(out.count, 0);
            assert_eq!(out.report, 0);
            assert_eq!(out.values, [0; 256]);
        }
    }

    #[test]
    fn token_errors_keep_only_the_converted_prefix() {
        check(run(b"\x007\x00", 0), &[], 1);
        check(run(b"7\x00\x00", 0), &[7], 1);
        check(run(b"7\x00abc\x009\x00", 0), &[7], 1);
        check(run(b"\t \x00", 1), &[], 1);
    }

    #[test]
    fn integer_limits_and_decimal_prefixes() {
        check(
            run(
                b"-2147483648\x002147483647\x00\t+42junk\x00010\x000x10\x00",
                0,
            ),
            &[0x8000_0000, 0x7fff_ffff, 42, 10, 0],
            0,
        );
        for input in [
            &b"2147483648\x00"[..],
            &b"-2147483649\x00"[..],
            &b"9223372036854775808\x00"[..],
            &b"-9223372036854775809\x00"[..],
        ] {
            check(run(input, 0), &[], 1);
        }
    }

    #[test]
    fn float_bits_and_prefixes() {
        check(
            run(
                b"-0\x00+0\x00\t\n-0x1.8p+2rest\x000x1.fffffep127\x000x1p-126\x00",
                1,
            ),
            &[
                (-0.0_f32).to_bits(),
                0.0_f32.to_bits(),
                (-6.0_f32).to_bits(),
                f32::MAX.to_bits(),
                f32::MIN_POSITIVE.to_bits(),
            ],
            0,
        );

        let out = run(b"NaN\x00", 1);
        assert!(f32::from_bits(out.values[0]).is_nan());
        let word = out.values[0];
        check(out, &[word], 0);
    }

    #[test]
    fn float_overflow_and_underflow_keep_the_prefix() {
        check(run(b"1\x001e1000\x009\x00", 1), &[1.0_f32.to_bits()], 1);
        check(run(b"1\x001e-1000\x009\x00", 1), &[1.0_f32.to_bits()], 1);
    }

    fn run_with_errno(input: &[u8], kind: u8, initial: c_int) -> (Ja2IniWords, c_int) {
        // SAFETY: Die von glibc gelieferte errno-Adresse bleibt während dieses
        // synchronen Aufrufs im selben Thread gültig und beschreibbar.
        unsafe {
            let errno = __errno_location();
            let saved = *errno;
            *errno = initial;
            let out = run(input, kind);
            let observed = *errno;
            *errno = saved;
            (out, observed)
        }
    }

    #[test]
    fn preserves_errno_only_when_glibc_leaves_it_clear() {
        const EDOM: c_int = 33;

        let (out, errno) = run_with_errno(b"7junk\x00", 0, ERANGE);
        check(out, &[7], 0);
        assert_eq!(errno, ERANGE);

        let (out, errno) = run_with_errno(b"-0\x00", 1, EDOM);
        check(out, &[(-0.0_f32).to_bits()], 0);
        assert_eq!(errno, EDOM);

        let (out, errno) = run_with_errno(b"junk\x00", 1, EDOM);
        check(out, &[], 1);
        assert_eq!(errno, EDOM);

        for (input, kind) in [
            (&b"9223372036854775808\x00"[..], 0),
            (&b"1e1000\x00"[..], 1),
            (&b"1e-1000\x00"[..], 1),
        ] {
            let (out, errno) = run_with_errno(input, kind, EDOM);
            check(out, &[], 1);
            assert_eq!(errno, ERANGE);
        }
    }
}
