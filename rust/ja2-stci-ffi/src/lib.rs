//! STCI metadata and ETRLE validation for the native FileMan loader.
#![deny(unsafe_op_in_unsafe_fn)]

use flate2::{Decompress, FlushDecompress, Status};
use ja2_formats::stci::{self, Error, Format};
use std::ops::Range;
use std::slice;

#[cfg(test)]
mod tests;

pub const JA2_STCI_OK: u32 = 0;
pub const JA2_STCI_INVALID: u32 = 1;
pub const JA2_STCI_SPAN: u32 = 2;
pub const JA2_STCI_MISSING_TERMINATOR: u32 = 3;
pub const JA2_STCI_ROW_UNDERFLOW: u32 = 4;
pub const JA2_STCI_RUN_OVERFLOW: u32 = 5;
pub const JA2_STCI_TRUNCATED_LITERAL: u32 = 6;

const OUTPUT_CHUNK: usize = 4096;

fn span(pointer: *const u8, len: usize) -> Option<Range<usize>> {
    if len == 0 || len > isize::MAX as usize {
        return None;
    }
    let start = pointer as usize;
    Some(start..start.checked_add(len)?)
}

fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}

fn validate_deflate(bytes: &[u8], original_size: u32) -> bool {
    let Ok(expected) = usize::try_from(original_size) else {
        return false;
    };
    let mut stream = Decompress::new(true);
    let mut input_offset = 0;
    let mut output = [0u8; OUTPUT_CHUNK];
    loop {
        let before_in = stream.total_in();
        let before_out = stream.total_out();
        let Ok(status) =
            stream.decompress(&bytes[input_offset..], &mut output, FlushDecompress::None)
        else {
            return false;
        };
        let Ok(consumed) = usize::try_from(stream.total_in()) else {
            return false;
        };
        let Ok(produced) = usize::try_from(stream.total_out()) else {
            return false;
        };
        if consumed > bytes.len() || produced > expected {
            return false;
        }
        if status == Status::StreamEnd {
            return consumed == bytes.len() && produced == expected;
        }
        if stream.total_in() == before_in && stream.total_out() == before_out {
            return false;
        }
        input_offset = consumed;
    }
}

fn decode_deflate(bytes: &[u8], expected: usize) -> Option<Vec<u8>> {
    let capacity = expected.checked_add(1)?;
    let mut output = Vec::new();
    output.try_reserve_exact(capacity).ok()?;
    output.resize(capacity, 0);
    let mut stream = Decompress::new(true);
    let status = stream
        .decompress(bytes, &mut output, FlushDecompress::Finish)
        .ok()?;
    if status != Status::StreamEnd
        || usize::try_from(stream.total_in()).ok()? != bytes.len()
        || usize::try_from(stream.total_out()).ok()? != expected
    {
        return None;
    }
    output.truncate(expected);
    Some(output)
}

/// Decoded values, never a packed file representation. Channel order is RGBA.
#[derive(Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2StciHeader {
    pub original_size: u32,
    pub stored_size: u32,
    pub transparent_value: u32,
    pub flags: u32,
    pub app_data_size: u32,
    pub palette_offset: u32,
    pub subimages_offset: u32,
    pub pixels_offset: u32,
    pub app_offset: u32,
    pub masks: [u32; 4],
    pub colours: u32,
    pub subimages: u16,
    pub width: u16,
    pub height: u16,
    pub depth: u8,
    pub depths: [u8; 4],
}

#[derive(Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2StciSubimage {
    pub data_offset: u32,
    pub data_length: u32,
    pub offset_x: i16,
    pub offset_y: i16,
    pub height: u16,
    pub width: u16,
}

/// Check a 64-byte header and section bounds against the full file size.
/// The caller still validates zlib streams. Output is written only on success.
///
/// # Safety
/// Non-null input must be readable for len initialized bytes. Non-null out
/// must be aligned, writable and disjoint from the input for the whole call.
#[no_mangle]
pub unsafe extern "C" fn ja2_stci_decode_header(
    data: *const u8,
    len: usize,
    file_size: usize,
    out: *mut Ja2StciHeader,
) -> u32 {
    if data.is_null() || out.is_null() || len != stci::HEADER_SIZE {
        return JA2_STCI_INVALID;
    }
    // SAFETY: the caller provides the fixed-size header, not the whole file.
    let bytes = unsafe { slice::from_raw_parts(data, len) };
    let Ok(h) = stci::decode_header(bytes, file_size) else {
        return JA2_STCI_INVALID;
    };
    let (colours, subimages, masks, depths) = match h.format {
        Format::Indexed {
            colours,
            subimages,
            depths: [r, g, b],
        } => (colours, subimages, [0; 4], [r, g, b, 0]),
        Format::Rgb { masks, depths } => (0, 0, masks, depths),
    };
    let result = Ja2StciHeader {
        original_size: h.original_size,
        stored_size: h.stored_size,
        transparent_value: h.transparent_value,
        flags: h.flags,
        app_data_size: h.app_data_size,
        palette_offset: h.sections.palette,
        subimages_offset: h.sections.subimages,
        pixels_offset: h.sections.pixels,
        app_offset: h.sections.app,
        masks,
        colours,
        subimages,
        width: h.width,
        height: h.height,
        depth: h.depth,
        depths,
    };
    // SAFETY: out points to a separate caller-owned result.
    unsafe { out.write(result) };
    JA2_STCI_OK
}

/// Validate a 16-byte descriptor and its ETRLE rows within the stored pixels.
/// Each call is independent. Output is written only on success.
///
/// # Safety
/// Each non-null input must cover its declared initialized bytes in one live
/// allocation. Non-null out must be aligned, writable and separate from both
/// inputs. No buffer is retained or accessed concurrently during the call.
#[no_mangle]
pub unsafe extern "C" fn ja2_stci_decode_subimage(
    record: *const u8,
    len: usize,
    pixels: *const u8,
    stored_size: usize,
    out: *mut Ja2StciSubimage,
) -> u32 {
    if record.is_null()
        || pixels.is_null()
        || out.is_null()
        || len != stci::DESCRIPTOR_SIZE
        || stored_size == 0
        || stored_size > u32::MAX as usize
        || stored_size > isize::MAX as usize
    {
        return JA2_STCI_INVALID;
    }
    // SAFETY: both extents are checked above and backed by the loader.
    let record = unsafe { slice::from_raw_parts(record, len) };
    let pixels = unsafe { slice::from_raw_parts(pixels, stored_size) };
    let frame = match stci::decode_subimage(record, pixels) {
        Ok(frame) => frame,
        Err(Error::SubimageBounds) => return JA2_STCI_SPAN,
        Err(Error::MissingTerminator) => return JA2_STCI_MISSING_TERMINATOR,
        Err(Error::RowUnderflow) => return JA2_STCI_ROW_UNDERFLOW,
        Err(Error::RunOverflow) => return JA2_STCI_RUN_OVERFLOW,
        Err(Error::TruncatedLiteral) => return JA2_STCI_TRUNCATED_LITERAL,
        Err(_) => return JA2_STCI_INVALID,
    };
    let result = Ja2StciSubimage {
        data_offset: frame.data_offset,
        // The encoded length is bounded by the 32-bit stored_size above.
        data_length: frame.data.len() as u32,
        offset_x: frame.offset_x,
        offset_y: frame.offset_y,
        height: frame.height,
        width: frame.width,
    };
    // SAFETY: out points to a separate caller-owned result.
    unsafe { out.write(result) };
    JA2_STCI_OK
}

/// # Safety
/// For a non-null `data` whose nonzero `stored_size` passes the scalar limits,
/// the pointer must cover one contiguous allocation of that many initialized
/// bytes and remain immutable and live for the call. Null pointers and rejected
/// scalar sizes are not dereferenced. The pointer is not retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_stci_validate_deflate(
    data: *const u8,
    stored_size: usize,
    original_size: u32,
) -> u32 {
    if data.is_null()
        || stored_size == 0
        || stored_size > u32::MAX as usize
        || stored_size > isize::MAX as usize
    {
        return JA2_STCI_INVALID;
    }
    // SAFETY: the size limits are checked above and the caller owns the live input.
    let bytes = unsafe { slice::from_raw_parts(data, stored_size) };
    if validate_deflate(bytes, original_size) {
        JA2_STCI_OK
    } else {
        JA2_STCI_INVALID
    }
}

/// Decode one complete zlib stream into an exactly sized caller buffer.
/// Output is written only after the stream, checksum and both lengths match.
///
/// # Safety
/// Both non-null pointers must cover their declared initialized input or
/// writable output extents in live allocations for the whole call. The extents
/// must not overlap and are not retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_stci_decode_deflate(
    data: *const u8,
    stored_size: usize,
    output: *mut u8,
    output_size: usize,
) -> u32 {
    if data.is_null()
        || output.is_null()
        || stored_size == 0
        || output_size == 0
        || stored_size > u32::MAX as usize
        || output_size > u32::MAX as usize
    {
        return JA2_STCI_INVALID;
    }
    let Some(input_span) = span(data, stored_size) else {
        return JA2_STCI_INVALID;
    };
    let Some(output_span) = span(output.cast_const(), output_size) else {
        return JA2_STCI_INVALID;
    };
    if overlaps(&input_span, &output_span) {
        return JA2_STCI_INVALID;
    }
    // SAFETY: both checked extents are disjoint and guaranteed live by the caller.
    let bytes = unsafe { slice::from_raw_parts(data, stored_size) };
    let Some(decoded) = decode_deflate(bytes, output_size) else {
        return JA2_STCI_INVALID;
    };
    // SAFETY: output is a separate writable extent of exactly decoded.len() bytes.
    unsafe { slice::from_raw_parts_mut(output, output_size) }.copy_from_slice(&decoded);
    JA2_STCI_OK
}
