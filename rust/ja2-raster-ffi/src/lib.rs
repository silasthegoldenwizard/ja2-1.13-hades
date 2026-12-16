#![deny(unsafe_op_in_unsafe_fn)]

use ja2_formats::pcx_tga::{
    decode_pcx, decode_tga_row, parse_pcx_header, parse_tga_header, tga_row_extents, TgaPlan,
    PCX_HEADER_SIZE, TGA_HEADER_SIZE,
};
use std::mem::{align_of, size_of, MaybeUninit};
use std::ops::Range;
use std::slice;

pub const JA2_RASTER_OK: u32 = 0;
pub const JA2_RASTER_INVALID: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2RasterPcxHeader {
    pub encoded_length: u32,
    pub width: u16,
    pub height: u16,
    pub bytes_per_line: u16,
    pub reserved: [u8; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2RasterTgaHeader {
    pub data_offset: u32,
    pub data_length: u32,
    pub row_bytes: u32,
    pub width: u16,
    pub height: u16,
    pub depth: u8,
    pub descriptor: u8,
    pub reserved: [u8; 2],
}

fn span(pointer: *const u8, len: usize) -> Option<Range<usize>> {
    if pointer.is_null() || len == 0 || len > isize::MAX as usize {
        return None;
    }
    let start = pointer as usize;
    Some(start..start.checked_add(len)?)
}

fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}

fn aligned<T>(pointer: *const T) -> bool {
    (pointer as usize) % align_of::<T>() == 0
}

fn tga_plan(header: Ja2RasterTgaHeader) -> TgaPlan {
    TgaPlan {
        data_offset: header.data_offset,
        data_length: header.data_length,
        row_bytes: header.row_bytes,
        width: header.width,
        height: header.height,
        depth: header.depth,
        descriptor: header.descriptor,
    }
}

/// Decode the PCX header fields owned by P710 and derive the exact RLE extent.
/// The result is not a packed file representation and is written only on success.
///
/// # Safety
/// `header` must cover `header_len` initialized bytes. `out` must be aligned,
/// writable, live, and disjoint from the header for the call. Neither is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_raster_pcx_header(
    header: *const u8,
    header_len: usize,
    file_size: u32,
    out: *mut Ja2RasterPcxHeader,
) -> u32 {
    if header_len != PCX_HEADER_SIZE || out.is_null() || !aligned(out) {
        return JA2_RASTER_INVALID;
    }
    let Some(header_span) = span(header, header_len) else {
        return JA2_RASTER_INVALID;
    };
    let Some(out_span) = span(out.cast(), size_of::<Ja2RasterPcxHeader>()) else {
        return JA2_RASTER_INVALID;
    };
    if overlaps(&header_span, &out_span) {
        return JA2_RASTER_INVALID;
    }
    // SAFETY: the checked fixed extent is initialized and live by contract.
    let bytes = unsafe { slice::from_raw_parts(header, header_len) };
    let Ok(plan) = parse_pcx_header(bytes, u64::from(file_size)) else {
        return JA2_RASTER_INVALID;
    };
    let result = Ja2RasterPcxHeader {
        encoded_length: plan.encoded_length,
        width: plan.width,
        height: plan.height,
        bytes_per_line: plan.bytes_per_line,
        reserved: [0; 2],
    };
    // SAFETY: out is aligned, writable, disjoint, and live by contract.
    unsafe { out.write(result) };
    JA2_RASTER_OK
}

/// Validate a complete PCX RLE stream and optionally decode its visible pixels.
/// A null destination with length zero requests validation only. A non-null
/// destination may be uninitialized and can be partially written on rejection.
///
/// # Safety
/// `encoded` must cover `encoded_len` initialized bytes. A non-null destination
/// must cover `destination_len` writable bytes and be disjoint from the input.
/// Both allocations remain live and exclusively accessible as applicable for
/// the call. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_raster_pcx_decode(
    encoded: *const u8,
    encoded_len: usize,
    width: u16,
    height: u16,
    bytes_per_line: u16,
    destination: *mut u8,
    destination_len: usize,
) -> u32 {
    if encoded_len == 0 || encoded_len > u32::MAX as usize {
        return JA2_RASTER_INVALID;
    }
    let Some(input_span) = span(encoded, encoded_len) else {
        return JA2_RASTER_INVALID;
    };
    let expected = usize::from(width).checked_mul(usize::from(height));
    let output = if destination.is_null() {
        if destination_len != 0 {
            return JA2_RASTER_INVALID;
        }
        None
    } else {
        if expected != Some(destination_len) {
            return JA2_RASTER_INVALID;
        }
        let Some(output_span) = span(destination.cast_const(), destination_len) else {
            return JA2_RASTER_INVALID;
        };
        if overlaps(&input_span, &output_span) {
            return JA2_RASTER_INVALID;
        }
        // SAFETY: the checked output extent is writable and disjoint by contract.
        Some(unsafe {
            slice::from_raw_parts_mut(destination.cast::<MaybeUninit<u8>>(), destination_len)
        })
    };
    // SAFETY: the checked input extent is initialized and live by contract.
    let bytes = unsafe { slice::from_raw_parts(encoded, encoded_len) };
    if decode_pcx(bytes, width, height, bytes_per_line, output).is_ok() {
        JA2_RASTER_OK
    } else {
        JA2_RASTER_INVALID
    }
}

/// Decode the TGA type-2 header fields and checked file extents owned by P710.
/// The result is not a packed file representation and is written only on success.
///
/// # Safety
/// `header` must cover `header_len` initialized bytes. `out` must be aligned,
/// writable, live, and disjoint from the header for the call. Neither is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_raster_tga_header(
    header: *const u8,
    header_len: usize,
    file_size: u32,
    out: *mut Ja2RasterTgaHeader,
) -> u32 {
    if header_len != TGA_HEADER_SIZE || out.is_null() || !aligned(out) {
        return JA2_RASTER_INVALID;
    }
    let Some(header_span) = span(header, header_len) else {
        return JA2_RASTER_INVALID;
    };
    let Some(out_span) = span(out.cast(), size_of::<Ja2RasterTgaHeader>()) else {
        return JA2_RASTER_INVALID;
    };
    if overlaps(&header_span, &out_span) {
        return JA2_RASTER_INVALID;
    }
    // SAFETY: the checked fixed extent is initialized and live by contract.
    let bytes = unsafe { slice::from_raw_parts(header, header_len) };
    let Ok(plan) = parse_tga_header(bytes, u64::from(file_size)) else {
        return JA2_RASTER_INVALID;
    };
    let result = Ja2RasterTgaHeader {
        data_offset: plan.data_offset,
        data_length: plan.data_length,
        row_bytes: plan.row_bytes,
        width: plan.width,
        height: plan.height,
        depth: plan.depth,
        descriptor: plan.descriptor,
        reserved: [0; 2],
    };
    // SAFETY: out is aligned, writable, disjoint, and live by contract.
    unsafe { out.write(result) };
    JA2_RASTER_OK
}

/// Convert one TGA wire row into its canonical position in the complete target.
/// The destination may be uninitialized. This call writes exactly one full row.
///
/// # Safety
/// `source` must cover `source_len` initialized bytes. `destination` must cover
/// `destination_len` writable, possibly uninitialized bytes. The two extents
/// must be disjoint, exclusively accessible as applicable, and live for the
/// call. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_raster_tga_row(
    source: *const u8,
    source_len: usize,
    destination: *mut u8,
    destination_len: usize,
    header: Ja2RasterTgaHeader,
    row: u32,
) -> u32 {
    if header.reserved != [0; 2] {
        return JA2_RASTER_INVALID;
    }
    let plan = tga_plan(header);
    let Ok((expected_source, expected_destination)) = tga_row_extents(plan, row) else {
        return JA2_RASTER_INVALID;
    };
    if source_len != expected_source || destination_len != expected_destination {
        return JA2_RASTER_INVALID;
    }
    let Some(source_span) = span(source, source_len) else {
        return JA2_RASTER_INVALID;
    };
    let Some(destination_span) = span(destination.cast_const(), destination_len) else {
        return JA2_RASTER_INVALID;
    };
    if overlaps(&source_span, &destination_span) {
        return JA2_RASTER_INVALID;
    }
    // SAFETY: the checked source extent is initialized and live by contract.
    let source = unsafe { slice::from_raw_parts(source, source_len) };
    // SAFETY: MaybeUninit permits the checked writable extent to be uninitialized.
    let destination = unsafe {
        slice::from_raw_parts_mut(destination.cast::<MaybeUninit<u8>>(), destination_len)
    };
    if decode_tga_row(plan, row, source, destination).is_ok() {
        JA2_RASTER_OK
    } else {
        JA2_RASTER_INVALID
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};
    use std::ptr;

    fn pcx_header(width: u16, height: u16, stride: u16) -> [u8; PCX_HEADER_SIZE] {
        let mut header = [0; PCX_HEADER_SIZE];
        header[..4].copy_from_slice(&[10, 5, 1, 8]);
        header[4..6].copy_from_slice(&7u16.to_le_bytes());
        header[6..8].copy_from_slice(&11u16.to_le_bytes());
        header[8..10].copy_from_slice(&(width + 6).to_le_bytes());
        header[10..12].copy_from_slice(&(height + 10).to_le_bytes());
        header[65] = 1;
        header[66..68].copy_from_slice(&stride.to_le_bytes());
        header
    }

    fn tga_header(depth: u8, descriptor: u8) -> [u8; TGA_HEADER_SIZE] {
        let mut header = [0; TGA_HEADER_SIZE];
        header[0] = 3;
        header[2] = 2;
        header[12..14].copy_from_slice(&2u16.to_le_bytes());
        header[14..16].copy_from_slice(&2u16.to_le_bytes());
        header[16] = depth;
        header[17] = descriptor;
        header
    }

    #[test]
    fn value_layouts_are_stable() {
        assert_eq!(size_of::<Ja2RasterPcxHeader>(), 12);
        assert_eq!(offset_of!(Ja2RasterPcxHeader, encoded_length), 0);
        assert_eq!(offset_of!(Ja2RasterPcxHeader, width), 4);
        assert_eq!(offset_of!(Ja2RasterPcxHeader, height), 6);
        assert_eq!(offset_of!(Ja2RasterPcxHeader, bytes_per_line), 8);
        assert_eq!(offset_of!(Ja2RasterPcxHeader, reserved), 10);
        assert_eq!(size_of::<Ja2RasterTgaHeader>(), 20);
        assert_eq!(offset_of!(Ja2RasterTgaHeader, data_offset), 0);
        assert_eq!(offset_of!(Ja2RasterTgaHeader, data_length), 4);
        assert_eq!(offset_of!(Ja2RasterTgaHeader, row_bytes), 8);
        assert_eq!(offset_of!(Ja2RasterTgaHeader, width), 12);
        assert_eq!(offset_of!(Ja2RasterTgaHeader, height), 14);
        assert_eq!(offset_of!(Ja2RasterTgaHeader, depth), 16);
        assert_eq!(offset_of!(Ja2RasterTgaHeader, descriptor), 17);
        assert_eq!(offset_of!(Ja2RasterTgaHeader, reserved), 18);
    }

    #[test]
    fn pcx_header_writes_only_valid_results() {
        let header = pcx_header(3, 2, 5);
        let mut out = Ja2RasterPcxHeader {
            encoded_length: u32::MAX,
            width: u16::MAX,
            height: u16::MAX,
            bytes_per_line: u16::MAX,
            reserved: [u8::MAX; 2],
        };
        unsafe {
            assert_eq!(
                ja2_raster_pcx_header(header.as_ptr(), header.len(), 907, &mut out),
                JA2_RASTER_OK
            );
        }
        assert_eq!(
            out,
            Ja2RasterPcxHeader {
                encoded_length: 10,
                width: 3,
                height: 2,
                bytes_per_line: 5,
                reserved: [0; 2],
            }
        );
        let before = out;
        unsafe {
            assert_eq!(
                ja2_raster_pcx_header(header.as_ptr(), header.len(), 897, &mut out),
                JA2_RASTER_INVALID
            );
            assert_eq!(
                ja2_raster_pcx_header(ptr::null(), header.len(), 907, &mut out),
                JA2_RASTER_INVALID
            );
        }
        assert_eq!(out, before);
    }

    #[test]
    fn pcx_decode_covers_literals_runs_padding_and_validation_only() {
        let encoded = [0xc3, 7, 0xc1, 0xc1, 0, 1, 2, 3, 4, 5];
        let mut output = [0xaa; 6];
        unsafe {
            assert_eq!(
                ja2_raster_pcx_decode(
                    encoded.as_ptr(),
                    encoded.len(),
                    3,
                    2,
                    5,
                    output.as_mut_ptr(),
                    output.len(),
                ),
                JA2_RASTER_OK
            );
            assert_eq!(
                ja2_raster_pcx_decode(encoded.as_ptr(), encoded.len(), 3, 2, 5, ptr::null_mut(), 0,),
                JA2_RASTER_OK
            );
        }
        assert_eq!(output, [7, 7, 7, 1, 2, 3]);

        let run = [0xff, 0x80];
        let mut sixty_three = [0; 63];
        unsafe {
            assert_eq!(
                ja2_raster_pcx_decode(
                    run.as_ptr(),
                    run.len(),
                    63,
                    1,
                    63,
                    sixty_three.as_mut_ptr(),
                    sixty_three.len(),
                ),
                JA2_RASTER_OK
            );
        }
        assert!(sixty_three.iter().all(|&value| value == 0x80));
    }

    #[test]
    fn pcx_late_failure_is_visible_only_in_the_temporary_target() {
        let encoded = [0xc3, 9, 0xc2];
        let mut output = [0xaa; 6];
        unsafe {
            assert_eq!(
                ja2_raster_pcx_decode(
                    encoded.as_ptr(),
                    encoded.len(),
                    3,
                    2,
                    3,
                    output.as_mut_ptr(),
                    output.len(),
                ),
                JA2_RASTER_INVALID
            );
        }
        assert_eq!(output, [9, 9, 9, 0xaa, 0xaa, 0xaa]);
    }

    #[test]
    fn pcx_decode_rejects_bad_extents_and_aliases() {
        let encoded = [0xc3, 7];
        let mut output = [0xaa; 3];
        unsafe {
            assert_eq!(
                ja2_raster_pcx_decode(
                    encoded.as_ptr(),
                    encoded.len(),
                    3,
                    1,
                    3,
                    output.as_mut_ptr(),
                    output.len() - 1,
                ),
                JA2_RASTER_INVALID
            );
        }
        assert_eq!(output, [0xaa; 3]);
        let mut shared = [0xc3, 7, 0xaa];
        unsafe {
            assert_eq!(
                ja2_raster_pcx_decode(
                    shared.as_ptr(),
                    2,
                    3,
                    1,
                    3,
                    shared.as_mut_ptr(),
                    shared.len(),
                ),
                JA2_RASTER_INVALID
            );
        }
        assert_eq!(shared, [0xc3, 7, 0xaa]);
    }

    #[test]
    fn tga_header_accounts_for_map_id_and_trailing_data() {
        let mut header = tga_header(24, 0x0f);
        header[1] = 1;
        header[5..7].copy_from_slice(&5u16.to_le_bytes());
        header[7] = 15;
        let mut out = Ja2RasterTgaHeader::default();
        unsafe {
            assert_eq!(
                ja2_raster_tga_header(
                    header.as_ptr(),
                    header.len(),
                    18 + 3 + 10 + 12 + 7,
                    &mut out
                ),
                JA2_RASTER_OK
            );
        }
        assert_eq!(
            out,
            Ja2RasterTgaHeader {
                data_offset: 31,
                data_length: 12,
                row_bytes: 6,
                width: 2,
                height: 2,
                depth: 24,
                descriptor: 0x0f,
                reserved: [0; 2],
            }
        );
        let before = out;
        header[17] = 0x40;
        unsafe {
            assert_eq!(
                ja2_raster_tga_header(header.as_ptr(), header.len(), 50, &mut out),
                JA2_RASTER_INVALID
            );
        }
        assert_eq!(out, before);
    }

    #[test]
    fn tga_rows_cover_all_origins_and_bgr_conversion() {
        let canonical = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        for (descriptor, rows) in [
            (0x00, [[9, 8, 7, 12, 11, 10], [3, 2, 1, 6, 5, 4]]),
            (0x10, [[12, 11, 10, 9, 8, 7], [6, 5, 4, 3, 2, 1]]),
            (0x20, [[3, 2, 1, 6, 5, 4], [9, 8, 7, 12, 11, 10]]),
            (0x30, [[6, 5, 4, 3, 2, 1], [12, 11, 10, 9, 8, 7]]),
        ] {
            let plan = Ja2RasterTgaHeader {
                data_offset: 21,
                data_length: 12,
                row_bytes: 6,
                width: 2,
                height: 2,
                depth: 24,
                descriptor,
                reserved: [0; 2],
            };
            let mut output = [0xaa; 12];
            for (row, source) in rows.iter().enumerate() {
                unsafe {
                    assert_eq!(
                        ja2_raster_tga_row(
                            source.as_ptr(),
                            source.len(),
                            output.as_mut_ptr(),
                            output.len(),
                            plan,
                            row as u32,
                        ),
                        JA2_RASTER_OK
                    );
                }
            }
            assert_eq!(output, canonical);
        }
    }

    #[test]
    fn tga_16_bit_words_keep_the_high_bit() {
        let plan = Ja2RasterTgaHeader {
            data_offset: 18,
            data_length: 8,
            row_bytes: 4,
            width: 2,
            height: 2,
            depth: 16,
            descriptor: 0x20,
            reserved: [0; 2],
        };
        let rows = [[0x00, 0x80, 0xff, 0xff], [0x34, 0x92, 0x00, 0x00]];
        let mut output = [0xaa; 8];
        for (row, source) in rows.iter().enumerate() {
            unsafe {
                assert_eq!(
                    ja2_raster_tga_row(
                        source.as_ptr(),
                        source.len(),
                        output.as_mut_ptr(),
                        output.len(),
                        plan,
                        row as u32,
                    ),
                    JA2_RASTER_OK
                );
            }
        }
        assert_eq!(output, [0x00, 0x80, 0xff, 0xff, 0x34, 0x92, 0x00, 0x00]);
    }

    #[test]
    fn tga_row_rejects_bad_plan_before_writing() {
        let mut plan = Ja2RasterTgaHeader {
            data_offset: 18,
            data_length: 12,
            row_bytes: 6,
            width: 2,
            height: 2,
            depth: 24,
            descriptor: 0x20,
            reserved: [0; 2],
        };
        let source = [0; 6];
        let mut output = [0x5a; 12];
        plan.data_length -= 1;
        unsafe {
            assert_eq!(
                ja2_raster_tga_row(
                    source.as_ptr(),
                    source.len(),
                    output.as_mut_ptr(),
                    output.len(),
                    plan,
                    0,
                ),
                JA2_RASTER_INVALID
            );
        }
        assert_eq!(output, [0x5a; 12]);
        plan.data_length = 12;
        plan.reserved = [1, 0];
        unsafe {
            assert_eq!(
                ja2_raster_tga_row(
                    source.as_ptr(),
                    source.len(),
                    output.as_mut_ptr(),
                    output.len(),
                    plan,
                    0,
                ),
                JA2_RASTER_INVALID
            );
        }
        assert_eq!(output, [0x5a; 12]);
    }
}
