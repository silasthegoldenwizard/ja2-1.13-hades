//! Buffer boundary for the JA2 PNG/JPC loader on Linux.
#![deny(unsafe_op_in_unsafe_fn)]

use ja2_core::rgb565_palette_color;
use ja2_formats::png;
use std::ops::Range;
use std::slice;

pub const JA2_PNG_OK: i32 = 0;
pub const JA2_PNG_INVALID: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PngHeader {
    pub status: i32,
    pub width: u16,
    pub height: u16,
    pub channels: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PngOffsets {
    pub status: i32,
    pub x: i16,
    pub y: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PngFrame {
    pub status: i32,
    pub bytes: u32,
}

fn span(ptr: *const u8, len: usize) -> Option<Range<usize>> {
    if ptr.is_null() || len == 0 || len > isize::MAX as usize {
        return None;
    }
    Some(ptr.addr()..ptr.addr().checked_add(len)?)
}

/// # Safety
/// A non-null input must point to a single live allocation of the specified
/// length. Its bytes must be initialized and stable throughout this call.
#[no_mangle]
pub unsafe extern "C" fn ja2_png_header(input: *const u8, len: usize) -> Ja2PngHeader {
    let bad = Ja2PngHeader {
        status: JA2_PNG_INVALID,
        width: 0,
        height: 0,
        channels: 0,
    };
    if span(input, len).is_none() {
        return bad;
    }
    // SAFETY: the caller provides live input and its address range is representable.
    match png::header(unsafe { slice::from_raw_parts(input, len) }) {
        Ok(h) => Ja2PngHeader {
            status: JA2_PNG_OK,
            width: h.width,
            height: h.height,
            channels: h.channels.into(),
        },
        Err(_) => bad,
    }
}

/// # Safety
/// Supply the stable, initialized file allocation just decoded by libpng.
/// The pointer is borrowed only for this call.
#[no_mangle]
pub unsafe extern "C" fn ja2_png_offsets(input: *const u8, len: usize) -> Ja2PngOffsets {
    let bad = Ja2PngOffsets {
        status: JA2_PNG_INVALID,
        x: 0,
        y: 0,
    };
    if span(input, len).is_none() {
        return bad;
    }
    // SAFETY: the caller guarantees a readable file throughout this call.
    let bytes = unsafe { slice::from_raw_parts(input, len) };
    match png::header(bytes).and_then(|_| png::offsets(bytes)) {
        Ok((x, y)) => Ja2PngOffsets {
            status: JA2_PNG_OK,
            x,
            y,
        },
        Err(_) => bad,
    }
}

/// Encode indexed pixels or convert RGB triples to native RGB565.
/// A null output with zero bytes measures the required allocation.
///
/// # Safety
/// Each non-null pointer must cover a live, initialized allocation for its
/// indicated span. Input is stable and output exclusively writable during
/// conversion. Overlap is rejected before borrowing. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_png_frame(
    input: *const u8,
    len: usize,
    width: u16,
    height: u16,
    channels: u32,
    output: *mut u8,
    capacity: usize,
) -> Ja2PngFrame {
    let bad = Ja2PngFrame {
        status: JA2_PNG_INVALID,
        bytes: 0,
    };
    let Some(source) = span(input, len) else {
        return bad;
    };
    let pixels = u32::from(width) * u32::from(height);
    if !matches!(channels, 1 | 3)
        || pixels == 0
        || (pixels as usize).checked_mul(channels as usize) != Some(len)
    {
        return bad;
    }
    let measure = output.is_null() && capacity == 0;
    if !measure {
        let Some(target) = span(output, capacity) else {
            return bad;
        };
        if target.start < source.end && source.start < target.end {
            return bad;
        }
    }
    // SAFETY: the caller provides the allocations. The accessed ranges
    // are representable, nonempty and disjoint, including during validation.
    let source = unsafe { slice::from_raw_parts(input, len) };
    let target = (!measure).then(|| unsafe { slice::from_raw_parts_mut(output, capacity) });
    let bytes = if channels == 1 {
        let encoded = match target {
            None => png::etrle_size(source, width, height),
            Some(dest) => png::encode_etrle(source, width, height, dest),
        };
        let Ok(value) = encoded else {
            return bad;
        };
        value
    } else {
        let Some(size) = pixels.checked_mul(2) else {
            return bad;
        };
        if let Some(dest) = target {
            if dest.len() != size as usize {
                return bad;
            }
            for (rgb, out) in source.chunks_exact(3).zip(dest.chunks_exact_mut(2)) {
                out.copy_from_slice(&rgb565_palette_color(rgb[0], rgb[1], rgb[2]).to_ne_bytes());
            }
        }
        size
    };
    Ja2PngFrame {
        status: JA2_PNG_OK,
        bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn header_offsets_and_zeroed_rejection_results() {
        let bytes=b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x02\x08\x06\0\0\0\0\0\0\0\0\0\0\x09oFFs\xff\xff\xff\xfe\0\0\0\x03\x01\0\0\0\0";
        let ptr = bytes.as_ptr();
        // SAFETY: all spans refer to initialized portions of the constant.
        unsafe {
            let header = ja2_png_header(ptr, bytes.len());
            assert_eq!(
                (header.status, header.width, header.height, header.channels),
                (0, 1, 2, 4)
            );
            let pos = ja2_png_offsets(ptr, bytes.len());
            assert_eq!((pos.status, pos.x, pos.y), (0, -2, 3));
            let bad = ja2_png_header(ptr, 32);
            assert_eq!(
                (bad.status, bad.width, bad.height, bad.channels),
                (1, 0, 0, 0)
            );
            let bad = ja2_png_offsets(ptr, bytes.len() - 1);
            assert_eq!((bad.status, bad.x, bad.y), (1, 0, 0));
        }
    }

    #[test]
    fn disjoint_adjacent_buffers_and_unchanged_short_output() {
        let mut data = [0, 5, 0, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33];
        let ptr = data.as_mut_ptr();
        // SAFETY: the two adjacent spans lie within the local array.
        unsafe {
            let size = ja2_png_frame(ptr, 3, 3, 1, 1, ptr::null_mut(), 0);
            assert_eq!((size.status, size.bytes), (0, 5));
            let short = ja2_png_frame(ptr, 3, 3, 1, 1, ptr.add(3), 4);
            assert_eq!((short.status, short.bytes), (1, 0));
            let result = ja2_png_frame(ptr, 3, 3, 1, 1, ptr.add(3), 5);
            assert_eq!((result.status, result.bytes), (0, 5));
        }
        assert_eq!(data, [0, 5, 0, 0x81, 1, 5, 0x81, 0, 0x33]);
    }

    #[test]
    fn rgb_query_and_rejected_capacity() {
        let rgb = [0, 0, 0, 0, 1, 0, 0, 0, 255, 255, 255, 255];
        let mut out = [0x57; 9];
        // SAFETY: disjoint arrays are live through all calls.
        unsafe {
            let size = ja2_png_frame(rgb.as_ptr(), 12, 4, 1, 3, ptr::null_mut(), 0);
            assert_eq!((size.status, size.bytes), (0, 8));
            for len in [0, 7, 9] {
                let v = ja2_png_frame(rgb.as_ptr(), 12, 4, 1, 3, out.as_mut_ptr(), len);
                assert_eq!((v.status, v.bytes), (1, 0));
                assert_eq!(out, [0x57; 9]);
            }
            let v = ja2_png_frame(rgb.as_ptr(), 12, 4, 1, 3, out.as_mut_ptr(), 8);
            assert_eq!((v.status, v.bytes), (0, 8));
        }
        assert_eq!(out, [0, 0, 1, 0, 31, 0, 255, 255, 0x57]);
    }
}
