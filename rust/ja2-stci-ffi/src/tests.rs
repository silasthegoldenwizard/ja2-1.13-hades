use super::*;
use std::ffi::{c_int, c_ulong};
use std::ptr;

const Z_OK: c_int = 0;

#[link(name = "z")]
unsafe extern "C" {
    fn compressBound(source_len: c_ulong) -> c_ulong;
    fn compress2(
        dest: *mut u8,
        dest_len: *mut c_ulong,
        source: *const u8,
        source_len: c_ulong,
        level: c_int,
    ) -> c_int;
}

fn compressed(bytes: &[u8]) -> Vec<u8> {
    let source_len = c_ulong::try_from(bytes.len()).unwrap();
    // SAFETY: compressBound has no pointer arguments.
    let mut length = unsafe { compressBound(source_len) };
    let mut result = vec![0; usize::try_from(length).unwrap()];
    // SAFETY: both slices are live and length describes the full output allocation.
    let status = unsafe {
        compress2(
            result.as_mut_ptr(),
            &mut length,
            bytes.as_ptr(),
            source_len,
            9,
        )
    };
    assert_eq!(status, Z_OK);
    result.truncate(usize::try_from(length).unwrap());
    result
}

fn validate(bytes: &[u8], original_size: u32) -> u32 {
    // SAFETY: bytes is a complete live slice for this call.
    unsafe { ja2_stci_validate_deflate(bytes.as_ptr(), bytes.len(), original_size) }
}

fn decode_deflate_ffi(bytes: &[u8], output: &mut [u8]) -> u32 {
    // SAFETY: both slices are complete, live and disjoint for this call.
    unsafe {
        ja2_stci_decode_deflate(
            bytes.as_ptr(),
            bytes.len(),
            output.as_mut_ptr(),
            output.len(),
        )
    }
}

fn indexed() -> [u8; 64] {
    let mut h = [0; 64];
    h[..4].copy_from_slice(b"STCI");
    h[8] = 4;
    h[16] = 8 | 32;
    h[25] = 1;
    h[28] = 1;
    h[30..33].copy_from_slice(&[6, 7, 8]);
    h[44] = 8;
    h[48] = 1;
    h
}

#[test]
fn header_requires_both_bounds_and_preserves_output_on_failure() {
    let bytes = indexed();
    let mut out = Ja2StciHeader {
        flags: 99,
        ..Default::default()
    };
    // All non-null inputs have a complete header. The file size is independent.
    unsafe {
        assert_eq!(
            ja2_stci_decode_header(ptr::null(), 64, 853, &mut out),
            JA2_STCI_INVALID
        );
        assert_eq!(
            ja2_stci_decode_header(bytes.as_ptr(), 64, 853, ptr::null_mut()),
            JA2_STCI_INVALID
        );
        for len in 0..64 {
            assert_eq!(
                ja2_stci_decode_header(bytes.as_ptr(), len, 853, &mut out),
                JA2_STCI_INVALID
            );
        }
        assert_eq!(
            ja2_stci_decode_header(bytes.as_ptr(), 64, 852, &mut out),
            JA2_STCI_INVALID
        );
        assert_eq!(
            out,
            Ja2StciHeader {
                flags: 99,
                ..Default::default()
            }
        );
        assert_eq!(
            ja2_stci_decode_header(bytes.as_ptr(), 64, 853, &mut out),
            JA2_STCI_OK
        );
    }
    assert_eq!(
        (
            out.palette_offset,
            out.subimages_offset,
            out.pixels_offset,
            out.app_offset
        ),
        (64, 832, 848, 852)
    );
    assert_eq!(
        (out.colours, out.subimages, out.depths),
        (256, 1, [6, 7, 8, 0])
    );
    assert_eq!((out.width, out.height, out.stored_size), (0, 0, 4));
}

fn descriptor(len: u32) -> [u8; 16] {
    let mut record = [0; 16];
    record[4..8].copy_from_slice(&len.to_le_bytes());
    record[8..10].copy_from_slice(&i16::MIN.to_le_bytes());
    record[10..12].copy_from_slice(&i16::MAX.to_le_bytes());
    record[12] = 1;
    record[14] = 2;
    record
}

fn decode(record: &[u8], pixels: &[u8], out: &mut Ja2StciSubimage) -> u32 {
    // SAFETY: disjoint output and complete, live slices.
    unsafe {
        ja2_stci_decode_subimage(
            record.as_ptr(),
            record.len(),
            pixels.as_ptr(),
            pixels.len(),
            out,
        )
    }
}

#[test]
fn descriptor_checks_slices_and_nulls() {
    let record = descriptor(2);
    let pixels = [0x82, 0];
    let mut out = Ja2StciSubimage::default();
    for len in 0..16 {
        assert_eq!(decode(&record[..len], &pixels, &mut out), JA2_STCI_INVALID);
    }
    assert_eq!(decode(&record, &[], &mut out), JA2_STCI_INVALID);
    unsafe {
        let r = record.as_ptr();
        let p = pixels.as_ptr();
        assert_eq!(
            ja2_stci_decode_subimage(ptr::null(), 16, p, 2, &mut out),
            JA2_STCI_INVALID
        );
        assert_eq!(
            ja2_stci_decode_subimage(r, 16, ptr::null(), 2, &mut out),
            JA2_STCI_INVALID
        );
        assert_eq!(
            ja2_stci_decode_subimage(r, 16, p, 2, ptr::null_mut()),
            JA2_STCI_INVALID
        );
    }
    assert_eq!(out, Ja2StciSubimage::default());
}

#[test]
fn descriptor_errors_are_distinct_and_atomic() {
    let mut out = Ja2StciSubimage {
        width: 99,
        ..Default::default()
    };
    for (stream, status) in [
        (&[0x83, 0][..], JA2_STCI_RUN_OVERFLOW),
        (&[0x81, 0], JA2_STCI_ROW_UNDERFLOW),
        (&[0x82], JA2_STCI_MISSING_TERMINATOR),
        (&[2, 1], JA2_STCI_TRUNCATED_LITERAL),
    ] {
        assert_eq!(
            decode(&descriptor(stream.len() as u32), stream, &mut out),
            status
        );
    }
    let mut empty = descriptor(0);
    empty[12] = 0;
    empty[0] = 3;
    assert_eq!(decode(&empty, &[1, 2], &mut out), JA2_STCI_SPAN);
    assert_eq!(
        out,
        Ja2StciSubimage {
            width: 99,
            ..Default::default()
        }
    );
    empty[0] = 2;
    assert_eq!(decode(&empty, &[1, 2], &mut out), JA2_STCI_OK);
    assert_eq!(
        (out.data_offset, out.data_length, out.width, out.height),
        (2, 0, 2, 0)
    );
    assert_eq!((out.offset_x, out.offset_y), (i16::MIN, i16::MAX));
}

#[test]
fn stored_span_includes_unused_tail() {
    let mut record = descriptor(6);
    record[0] = 1;
    let mut out = Ja2StciSubimage::default();
    // Transparent pixel, literal index zero, no-op, terminator, unused byte.
    let pixels = [9, 0x81, 1, 0, 0x80, 0, 99];
    assert_eq!(decode(&record, &pixels, &mut out), JA2_STCI_OK);
    assert_eq!(
        (out.data_offset, out.data_length, out.width, out.height),
        (1, 6, 2, 1)
    );
}

#[test]
fn deflate_crosses_output_chunk_boundaries() {
    for size in [0usize, 1, 4095, 4096, 4097, 8193] {
        let input: Vec<u8> = (0..size)
            .map(|i| (i.wrapping_mul(37) & 255) as u8)
            .collect();
        let stream = compressed(&input);
        assert_eq!(validate(&stream, size as u32), JA2_STCI_OK, "size {size}");
    }
}

#[test]
fn deflate_decode_writes_exact_bytes() {
    for size in [1usize, 4095, 4096, 4097, 8193] {
        let expected: Vec<u8> = (0..size)
            .map(|index| (index.wrapping_mul(37) & 255) as u8)
            .collect();
        let stream = compressed(&expected);
        let mut output = vec![0xa5; size];
        assert_eq!(
            decode_deflate_ffi(&stream, &mut output),
            JA2_STCI_OK,
            "size {size}"
        );
        assert_eq!(output, expected, "size {size}");
    }
}

#[test]
fn deflate_decode_is_atomic_on_stream_or_size_errors() {
    let stream = compressed(b"sixsix");
    let mut invalid_streams = Vec::new();
    let mut trailing = stream.clone();
    trailing.push(0xa5);
    invalid_streams.push(trailing);
    let mut concatenated = stream.clone();
    concatenated.extend_from_slice(&compressed(b""));
    invalid_streams.push(concatenated);
    let mut checksum = stream.clone();
    *checksum.last_mut().unwrap() ^= 1;
    invalid_streams.push(checksum);
    invalid_streams.push(stream[..stream.len() - 1].to_vec());

    for invalid in invalid_streams {
        let mut output = [0xa5; 6];
        assert_eq!(decode_deflate_ffi(&invalid, &mut output), JA2_STCI_INVALID);
        assert_eq!(output, [0xa5; 6]);
    }
    for size in [5usize, 7] {
        let mut output = vec![0xa5; size];
        assert_eq!(decode_deflate_ffi(&stream, &mut output), JA2_STCI_INVALID);
        assert!(output.iter().all(|byte| *byte == 0xa5));
    }
    let mut empty = [];
    assert_eq!(
        decode_deflate_ffi(&compressed(b""), &mut empty),
        JA2_STCI_INVALID
    );
}

#[test]
fn deflate_decode_rejects_invalid_extents_and_overlap() {
    let stream = compressed(b"alias");
    let mut output = [0xa5; 5];
    unsafe {
        assert_eq!(
            ja2_stci_decode_deflate(ptr::null(), stream.len(), output.as_mut_ptr(), output.len(),),
            JA2_STCI_INVALID
        );
        assert_eq!(
            ja2_stci_decode_deflate(stream.as_ptr(), stream.len(), ptr::null_mut(), output.len(),),
            JA2_STCI_INVALID
        );

        let mut overlapping = vec![0u8; stream.len() + output.len()];
        overlapping[..stream.len()].copy_from_slice(&stream);
        let before = overlapping.clone();
        assert_eq!(
            ja2_stci_decode_deflate(
                overlapping.as_ptr(),
                stream.len(),
                overlapping.as_mut_ptr().add(1),
                output.len(),
            ),
            JA2_STCI_INVALID
        );
        assert_eq!(overlapping, before);

        let mut identical = stream.clone();
        let before = identical.clone();
        assert_eq!(
            ja2_stci_decode_deflate(
                identical.as_ptr(),
                identical.len(),
                identical.as_mut_ptr(),
                output.len(),
            ),
            JA2_STCI_INVALID
        );
        assert_eq!(identical, before);

        let mut reverse = vec![0xa5; stream.len() + 1];
        reverse[1..].copy_from_slice(&stream);
        let before = reverse.clone();
        assert_eq!(
            ja2_stci_decode_deflate(
                reverse.as_ptr().add(1),
                stream.len(),
                reverse.as_mut_ptr(),
                output.len(),
            ),
            JA2_STCI_INVALID
        );
        assert_eq!(reverse, before);

        let mut shared = vec![0u8; stream.len() + output.len()];
        shared[..stream.len()].copy_from_slice(&stream);
        assert_eq!(
            ja2_stci_decode_deflate(
                shared.as_ptr(),
                stream.len(),
                shared.as_mut_ptr().add(stream.len()),
                output.len(),
            ),
            JA2_STCI_OK
        );
        assert_eq!(&shared[stream.len()..], b"alias");

        if usize::BITS > 32 {
            let dangling = ptr::NonNull::<u8>::dangling().as_ptr();
            assert_eq!(
                ja2_stci_decode_deflate(
                    dangling,
                    u32::MAX as usize + 1,
                    output.as_mut_ptr(),
                    output.len(),
                ),
                JA2_STCI_INVALID
            );
            assert_eq!(
                ja2_stci_decode_deflate(
                    stream.as_ptr(),
                    stream.len(),
                    dangling,
                    u32::MAX as usize + 1,
                ),
                JA2_STCI_INVALID
            );
        }
    }
    assert_eq!(output, [0xa5; 5]);
}

#[test]
fn deflate_requires_exact_output_and_input() {
    let stream = compressed(b"sixsix");
    assert_eq!(validate(&stream, 5), JA2_STCI_INVALID);
    assert_eq!(validate(&stream, 7), JA2_STCI_INVALID);

    let mut trailing = stream.clone();
    trailing.push(0xa5);
    assert_eq!(validate(&trailing, 6), JA2_STCI_INVALID);

    let mut concatenated = stream.clone();
    concatenated.extend_from_slice(&compressed(b""));
    assert_eq!(validate(&concatenated, 6), JA2_STCI_INVALID);
}

#[test]
fn deflate_rejects_corruption_and_truncation() {
    let stream = compressed(b"checksum");
    for length in 1..stream.len() {
        assert_eq!(validate(&stream[..length], 8), JA2_STCI_INVALID);
    }
    let mut corrupt = stream;
    let last = corrupt.len() - 1;
    corrupt[last] ^= 1;
    assert_eq!(validate(&corrupt, 8), JA2_STCI_INVALID);
}

#[test]
fn deflate_ffi_rejects_invalid_extents_before_reading() {
    unsafe {
        assert_eq!(
            ja2_stci_validate_deflate(ptr::null(), 1, 1),
            JA2_STCI_INVALID
        );
        assert_eq!(
            ja2_stci_validate_deflate(ptr::NonNull::<u8>::dangling().as_ptr(), 0, 0),
            JA2_STCI_INVALID
        );
        if usize::BITS > 32 {
            assert_eq!(
                ja2_stci_validate_deflate(
                    ptr::NonNull::<u8>::dangling().as_ptr(),
                    u32::MAX as usize + 1,
                    0,
                ),
                JA2_STCI_INVALID
            );
        }
    }
}
