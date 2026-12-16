#![deny(unsafe_op_in_unsafe_fn)]

use ja2_core::fileman::paths;
use std::{ops::Range, ptr, slice};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2FilePart {
    pub data: *const u8,
    pub len: usize,
}

#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Ja2FileJoin {
    pub ok: u32,
    pub bytes: usize,
}

fn span(data: *const u8, len: usize) -> Option<Range<usize>> {
    if data.is_null() && len != 0 {
        return None;
    }
    let start = data.addr();
    Some(start..start.checked_add(len)?)
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    !a.is_empty() && !b.is_empty() && a.start < b.end && b.start < a.end
}

/// Concatenates raw, NUL-free parts without writing a terminator.
/// A null destination with zero capacity queries the required length.
///
/// # Safety
/// If the length, null, capacity, address-wrap and overlap checks pass, each
/// nonempty source must cover `len` initialized, readable bytes in one live
/// allocation and remain unmodified for the call. Sources may alias each other.
/// For a non-query call with a nonzero total, `dst` must permit exclusive writes
/// to that many bytes in one live allocation for the call. Those bytes need not
/// be initialized. No allocation is required for a zero-length span or for
/// arguments rejected by the checks above.
#[no_mangle]
pub unsafe extern "C" fn ja2_file_join(
    prefix: Ja2FilePart,
    name: Ja2FilePart,
    suffix: Ja2FilePart,
    dst: *mut u8,
    capacity: usize,
) -> Ja2FileJoin {
    let fail = Ja2FileJoin::default();
    let parts = [prefix, name, suffix];
    let Some(bytes) = paths::join_len(parts.map(|part| part.len)) else {
        return fail;
    };

    let query = dst.is_null() && capacity == 0;
    let output = if query {
        0..0
    } else {
        if dst.is_null() || capacity < bytes {
            return fail;
        }
        let Some(output) = span(dst, bytes) else {
            return fail;
        };
        output
    };

    for part in parts {
        let Some(input) = span(part.data, part.len) else {
            return fail;
        };
        if overlaps(&input, &output) {
            return fail;
        }
    }

    let parts = parts.map(|part| {
        if part.len == 0 {
            &[][..]
        } else {
            // SAFETY: All numeric checks passed. The caller guarantees a live,
            // initialized, readable single-allocation span, stable for this call.
            unsafe { slice::from_raw_parts(part.data, part.len) }
        }
    });
    if !paths::valid_parts(parts) {
        return fail;
    }

    if !query {
        let mut offset = 0;
        for part in parts {
            if !part.is_empty() {
                // SAFETY: This subspan lies within the caller's writable output.
                // The checked output span is disjoint from every source span.
                unsafe {
                    ptr::copy_nonoverlapping(part.as_ptr(), dst.add(offset), part.len());
                }
                offset += part.len();
            }
        }
    }
    Ja2FileJoin { ok: 1, bytes }
}

#[repr(C)]
pub struct Ja2FileLocal {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
    pub epoch: i64,
    pub nanos: i64,
}

#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Ja2FileDate {
    pub ok: u32,
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
    pub epoch: i64,
    pub nanos: i32,
}

#[no_mangle]
pub extern "C" fn ja2_file_date(local: Ja2FileLocal) -> Ja2FileDate {
    let Some(date) = paths::date(paths::Local {
        year: local.year,
        month: local.month,
        day: local.day,
        hour: local.hour,
        minute: local.minute,
        second: local.second,
        epoch: local.epoch,
        nanos: local.nanos,
    }) else {
        return Ja2FileDate::default();
    };
    Ja2FileDate {
        ok: 1,
        year: date.year,
        month: date.month,
        day: date.day,
        hour: date.hour,
        minute: date.minute,
        second: date.second,
        epoch: date.epoch,
        nanos: date.nanos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: Ja2FilePart = Ja2FilePart {
        data: ptr::null(),
        len: 0,
    };

    fn part(bytes: &[u8]) -> Ja2FilePart {
        Ja2FilePart {
            data: bytes.as_ptr(),
            len: bytes.len(),
        }
    }

    #[test]
    fn query_and_copy() {
        let mut dst = [0xa5; 8];
        let src = [b'/', 0xff, 0x80, b'\\'];
        let expected = Ja2FileJoin { ok: 1, bytes: 6 };
        // SAFETY: The source slices are live (and may overlap); dst is disjoint.
        unsafe {
            assert_eq!(
                ja2_file_join(EMPTY, EMPTY, EMPTY, ptr::null_mut(), 0),
                Ja2FileJoin { ok: 1, bytes: 0 }
            );
            assert_eq!(
                ja2_file_join(EMPTY, EMPTY, EMPTY, dst.as_mut_ptr(), 0),
                Ja2FileJoin { ok: 1, bytes: 0 }
            );
            assert_eq!(dst, [0xa5; 8]);
            assert_eq!(
                ja2_file_join(part(&src), part(&src[1..3]), EMPTY, ptr::null_mut(), 0),
                expected
            );
            assert_eq!(
                ja2_file_join(
                    part(&src),
                    part(&src[1..3]),
                    EMPTY,
                    dst.as_mut_ptr(),
                    dst.len()
                ),
                expected
            );
        }
        assert_eq!(dst, [b'/', 0xff, 0x80, b'\\', 0xff, 0x80, 0xa5, 0xa5]);
    }

    #[test]
    fn rejects_without_writing() {
        let mut dst = *b"abcd";
        let output = dst.as_mut_ptr();
        let alias = Ja2FilePart {
            data: output,
            len: 2,
        };
        let null = Ja2FilePart { len: 1, ..EMPTY };
        let fail = Ja2FileJoin::default();
        // SAFETY: The overlapping spans are within dst and fail the overlap
        // check. The other nonempty source slices and writable output are live;
        // the null source fails validation before it can be borrowed.
        unsafe {
            assert_eq!(ja2_file_join(alias, EMPTY, EMPTY, output, 4), fail);
            assert_eq!(ja2_file_join(part(b"ab"), EMPTY, EMPTY, output, 1), fail);
            assert_eq!(
                ja2_file_join(part(b"a"), EMPTY, part(b"\0"), output, 4),
                fail
            );
            assert_eq!(ja2_file_join(null, EMPTY, EMPTY, output, 4), fail);
            assert_eq!(ja2_file_join(EMPTY, EMPTY, EMPTY, ptr::null_mut(), 1), fail);
        }
        assert_eq!(dst, *b"abcd");
    }

    #[test]
    fn rejects_length_overflow_and_address_wrap() {
        let src = *b"x";
        let mut dst = [0xa5];
        let large = Ja2FilePart {
            len: usize::MAX,
            ..part(&src)
        };
        let wrap = Ja2FilePart {
            data: ptr::without_provenance(usize::MAX),
            len: 1,
        };
        let fail = Ja2FileJoin::default();
        // SAFETY: The oversized length and wrapped spans fail numeric checks
        // before any borrow or copy; the remaining spans use live allocations.
        unsafe {
            assert_eq!(
                ja2_file_join(large, part(&src), EMPTY, dst.as_mut_ptr(), dst.len()),
                fail
            );
            assert_eq!(
                ja2_file_join(wrap, EMPTY, EMPTY, dst.as_mut_ptr(), dst.len()),
                fail
            );
            assert_eq!(
                ja2_file_join(
                    part(&src),
                    EMPTY,
                    EMPTY,
                    ptr::without_provenance_mut(usize::MAX),
                    1
                ),
                fail
            );
        }
        assert_eq!(dst, [0xa5]);
    }

    #[test]
    fn scalar_results() {
        for (year, expected) in [(-1900, 0), (-1899, 1), (8099, 9999), (8100, 0)] {
            let result = ja2_file_date(Ja2FileLocal {
                year,
                month: 0,
                day: 2,
                hour: 3,
                minute: 4,
                second: 5,
                epoch: -6,
                nanos: 0x1_8000_0000,
            });
            if expected == 0 {
                assert_eq!(result, Ja2FileDate::default());
            } else {
                assert_eq!(
                    result,
                    Ja2FileDate {
                        ok: 1,
                        year: expected,
                        month: 1,
                        day: 2,
                        hour: 3,
                        minute: 4,
                        second: 5,
                        epoch: -6,
                        nanos: i32::MIN,
                    }
                );
            }
        }
    }
}
