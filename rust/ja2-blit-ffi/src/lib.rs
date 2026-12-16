//! Optional RGB565 copy for P710 Blt16BPPTo16BPP.
#![deny(unsafe_op_in_unsafe_fn)]

use std::ops::Range;
use std::slice;

pub mod cursor;
mod cursor_ffi;
mod etrle;
mod grid;
pub mod scroll;
mod scroll_ffi;
pub mod surface;
mod surface_ffi;
pub mod video;
pub mod viewport;
pub use etrle::{
    ja2_blt_etrle_obscured_z_to_16, ja2_blt_etrle_outline_obscured_z_to_16,
    ja2_blt_etrle_outline_shadow_to_16, ja2_blt_etrle_outline_to_16, ja2_blt_etrle_outline_z_to_16,
    ja2_blt_etrle_palette_z_to_16, ja2_blt_etrle_pixelate_z_to_16, ja2_blt_etrle_shadow_to_16,
    ja2_blt_etrle_table_z_to_16, ja2_blt_etrle_tile_z_to_16, ja2_blt_etrle_to_16,
    ja2_blt_etrle_trans_shadow_alpha_to_16, ja2_blt_etrle_trans_shadow_to_16,
    ja2_blt_etrle_translucent_z_to_16, Ja2ClipRect, Ja2EtrleFrame, Ja2Rgb565Surface,
};
pub use surface_ffi::*;

/// Byte capacity and requested pitch, pixel origin, then the optional
/// P710 BackgroundView. A zero surface_pitch denotes an unregistered buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2BlitRegion {
    pub bytes: usize,
    pub pitch: u32,
    pub x: i32,
    pub y: i32,
    pub surface_pitch: u32,
    pub surface_width: u32,
    pub surface_height: u32,
}

impl Ja2BlitRegion {
    // Includes pitch gaps between rows. P710 uses this entire interval when
    // rejecting overlap, even for disjoint columns of a shared allocation.
    fn span(self, base: usize, width: u32, height: u32) -> Option<Range<usize>> {
        let pitch = self.pitch as usize;
        if base == 0 || base % 2 != 0 || pitch % 2 != 0 {
            return None;
        }
        let x = usize::try_from(self.x).ok()?;
        let y = usize::try_from(self.y).ok()?;
        let right = x.checked_add(width as usize)?;
        let bottom = y.checked_add(height as usize)?;
        if right > pitch / 2 {
            return None;
        }
        let start = y.checked_mul(pitch)?.checked_add(x * 2)?;
        let end = if height == 0 {
            start
        } else {
            (bottom - 1).checked_mul(pitch)?.checked_add(right * 2)?
        };
        if end > isize::MAX as usize || base.checked_add(end).is_none() {
            return None;
        }
        if self.surface_pitch != 0
            && (self.pitch != self.surface_pitch
                || right > self.surface_width as usize
                || bottom > self.surface_height as usize
                || end > self.bytes)
        {
            return None;
        }
        // Unregistered pointers in the legacy API have no capacity field.
        // Require an explicit bound for every actual read and write here.
        if width != 0 && height != 0 && end > self.bytes {
            return None;
        }
        Some(start..end)
    }
}

/// Return 1 on success, 0 on rejection. Validate both regions before writing.
///
/// # Safety
/// For a nonempty copy, each non-null pointer must refer to one live allocation
/// containing at least the declared number of initialized bytes. The destination
/// must be writable. No other access to the copied spans is allowed during the
/// call. Shared backing storage is allowed: overlapping spans are rejected
/// before constructing references. Neither pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt16_to_16(
    dst: *mut u8,
    dest: Ja2BlitRegion,
    src: *const u8,
    source: Ja2BlitRegion,
    width: u32,
    height: u32,
) -> u8 {
    let Some(d) = dest.span(dst.addr(), width, height) else {
        return 0;
    };
    let Some(s) = source.span(src.addr(), width, height) else {
        return 0;
    };
    if width == 0 || height == 0 {
        return 1;
    }
    if dst.addr() + d.start < src.addr() + s.end && src.addr() + s.start < dst.addr() + d.end {
        return 0;
    }

    // SAFETY: span checked both end addresses and capacities, and only the
    // two disjoint intervals are borrowed, never the entire buffers.
    let (out, input) = unsafe {
        (
            slice::from_raw_parts_mut(dst.add(d.start), d.len()),
            slice::from_raw_parts(src.add(s.start), s.len()),
        )
    };
    let row_bytes = width as usize * 2;
    for (to, from) in out
        .chunks_mut(dest.pitch as usize)
        .zip(input.chunks(source.pitch as usize))
    {
        to[..row_bytes].copy_from_slice(&from[..row_bytes]);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    // Two rows of two pixels, with a two-byte gap and no trailing padding.
    const REGION: Ja2BlitRegion = Ja2BlitRegion {
        bytes: 10,
        pitch: 6,
        x: 0,
        y: 0,
        surface_pitch: 0,
        surface_width: 0,
        surface_height: 0,
    };

    #[test]
    fn exact_end_keeps_padding() {
        let input = [0u16, 0xffff, 0x1234, 0x7e0, 0x1f];
        let mut output = [0x5555u16; 5];
        // SAFETY: two disjoint, initialized ten-byte arrays.
        let result = unsafe {
            ja2_blt16_to_16(
                output.as_mut_ptr().cast(),
                REGION,
                input.as_ptr().cast(),
                REGION,
                2,
                2,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(output, [0, 0xffff, 0x5555, 0x7e0, 0x1f]);
    }

    #[test]
    fn short_buffers_rejected_before_first_row() {
        let input = [0xffffu16; 5];
        let mut output = [0x5555u16; 5];
        for bytes in 0..10 {
            let short = Ja2BlitRegion { bytes, ..REGION };
            for (dst, src) in [(short, REGION), (REGION, short)] {
                // SAFETY: both arrays cover the declared capacities.
                let result = unsafe {
                    ja2_blt16_to_16(
                        output.as_mut_ptr().cast(),
                        dst,
                        input.as_ptr().cast(),
                        src,
                        2,
                        2,
                    )
                };
                assert_eq!(result, 0);
                assert_eq!(output, [0x5555; 5]);
            }
        }
    }

    #[test]
    fn null_rejected_even_for_empty_copy() {
        let mut output = [0x5555u16; 5];
        // SAFETY: the empty request cannot access either buffer.
        unsafe {
            assert_eq!(
                ja2_blt16_to_16(
                    ptr::null_mut(),
                    REGION,
                    output.as_ptr().cast(),
                    REGION,
                    0,
                    0
                ),
                0
            );
            assert_eq!(
                ja2_blt16_to_16(
                    output.as_mut_ptr().cast(),
                    REGION,
                    ptr::null(),
                    REGION,
                    0,
                    0
                ),
                0
            );
        }
    }

    #[test]
    fn address_and_extent_overflow() {
        assert_eq!(REGION.span(usize::MAX - 1, 1, 1), None);
        let huge = Ja2BlitRegion {
            bytes: usize::MAX,
            pitch: u32::MAX - 1,
            y: i32::MAX,
            ..REGION
        };
        assert_eq!(huge.span(2, 1, u32::MAX), None);
        assert_eq!(huge.span(2, 1, 4), None);
    }

    #[test]
    fn exact_pitch_and_surface_edges() {
        let row = Ja2BlitRegion { x: 2, ..REGION };
        assert_eq!(row.span(2, 1, 1), Some(4..6));
        assert_eq!(row.span(2, 2, 1), None);

        let corner = Ja2BlitRegion {
            // A spare row keeps the capacity check from masking a missing height check.
            bytes: 36,
            pitch: 12,
            x: 4,
            y: 1,
            surface_pitch: 12,
            surface_width: 5,
            surface_height: 2,
        };
        assert_eq!(corner.span(2, 1, 1), Some(20..22));
        assert_eq!(corner.span(2, 2, 1), None);
        assert_eq!(corner.span(2, 1, 2), None);
    }

    #[test]
    fn copies_every_rgb565_value() {
        let input: Vec<u16> = (0..=u16::MAX).collect();
        let mut output: Vec<u16> = input.iter().map(|value| !value).collect();
        let region = Ja2BlitRegion {
            bytes: std::mem::size_of_val(input.as_slice()),
            pitch: 512,
            surface_pitch: 512,
            surface_width: 256,
            surface_height: 256,
            ..REGION
        };
        // SAFETY: Both allocations are disjoint and contain all 256 initialized rows.
        let result = unsafe {
            ja2_blt16_to_16(
                output.as_mut_ptr().cast(),
                region,
                input.as_ptr().cast(),
                region,
                256,
                256,
            )
        };
        assert_eq!(result, 1);
        for value in 0..=u16::MAX {
            let i = usize::from(value);
            assert_eq!(input[i], value, "source pixel {i}");
            assert_eq!(output[i], value, "destination pixel {i}");
        }
    }
}
