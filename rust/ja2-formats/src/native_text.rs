use std::mem::size_of;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeTextError {
    InvalidUtf8,
    InvalidUtf16,
    InvalidScalar,
    InvalidExtent,
    InvalidTerminator,
    WireLimit,
    LengthOverflow,
    AllocationFailed,
}

const MAX_WIRE_UNITS: usize = i32::MAX as usize / 4;

fn checked_output_length(length: usize, terminate: bool) -> Result<usize, NativeTextError> {
    let required = length
        .checked_add(usize::from(terminate))
        .ok_or(NativeTextError::LengthOverflow)?;
    if required > i32::MAX as usize {
        return Err(NativeTextError::LengthOverflow);
    }
    Ok(required)
}

fn checked_utf8_length(length: usize, scalar: char) -> Result<usize, NativeTextError> {
    let length = length
        .checked_add(scalar.len_utf8())
        .ok_or(NativeTextError::LengthOverflow)?;
    if length > i32::MAX as usize {
        return Err(NativeTextError::LengthOverflow);
    }
    Ok(length)
}

fn encode_units<I>(units: I, terminate: bool) -> Result<Vec<u8>, NativeTextError>
where
    I: Clone + Iterator<Item = u32>,
{
    let mut length = 0usize;
    for unit in units.clone() {
        let scalar = char::from_u32(unit).ok_or(NativeTextError::InvalidScalar)?;
        length = length
            .checked_add(scalar.len_utf8())
            .ok_or(NativeTextError::LengthOverflow)?;
        if length > i32::MAX as usize {
            return Err(NativeTextError::LengthOverflow);
        }
    }
    let required = checked_output_length(length, terminate)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(required)
        .map_err(|_| NativeTextError::AllocationFailed)?;
    for unit in units {
        let scalar = char::from_u32(unit).ok_or(NativeTextError::InvalidScalar)?;
        let mut encoded = [0u8; 4];
        output.extend_from_slice(scalar.encode_utf8(&mut encoded).as_bytes());
    }
    if terminate {
        output.push(0);
    }
    Ok(output)
}

fn checked_wire_limit(max_wire_units: usize) -> Result<(), NativeTextError> {
    if max_wire_units == 0 || max_wire_units > MAX_WIRE_UNITS {
        return Err(NativeTextError::WireLimit);
    }
    Ok(())
}

fn encode_utf16le<I>(units: I, max_wire_units: usize) -> Result<Vec<u8>, NativeTextError>
where
    I: Clone + Iterator<Item = u32>,
{
    checked_wire_limit(max_wire_units)?;
    let mut required_units = 1usize;
    for unit in units.clone() {
        if unit == 0 {
            return Err(NativeTextError::InvalidTerminator);
        }
        let scalar = char::from_u32(unit).ok_or(NativeTextError::InvalidScalar)?;
        required_units = required_units
            .checked_add(scalar.len_utf16())
            .ok_or(NativeTextError::LengthOverflow)?;
        if required_units > max_wire_units {
            return Err(NativeTextError::WireLimit);
        }
    }
    let required_bytes = required_units
        .checked_mul(size_of::<u16>())
        .ok_or(NativeTextError::LengthOverflow)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(required_bytes)
        .map_err(|_| NativeTextError::AllocationFailed)?;
    for unit in units {
        let scalar = char::from_u32(unit).ok_or(NativeTextError::InvalidScalar)?;
        let mut encoded = [0u16; 2];
        for value in scalar.encode_utf16(&mut encoded) {
            output.extend_from_slice(&value.to_le_bytes());
        }
    }
    output.extend_from_slice(&0u16.to_le_bytes());
    Ok(output)
}

fn utf16_units(bytes: &[u8]) -> impl Iterator<Item = u16> + '_ {
    bytes
        .chunks_exact(size_of::<u16>())
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
}

pub fn utf8_to_native_wide(bytes: &[u8], terminate: bool) -> Result<Vec<u32>, NativeTextError> {
    let text = std::str::from_utf8(bytes).map_err(|_| NativeTextError::InvalidUtf8)?;
    let required = checked_output_length(text.chars().count(), terminate)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(required)
        .map_err(|_| NativeTextError::AllocationFailed)?;
    output.extend(text.chars().map(u32::from));
    if terminate {
        output.push(0);
    }
    Ok(output)
}

pub fn native_wide_to_utf8(units: &[u32], terminate: bool) -> Result<Vec<u8>, NativeTextError> {
    encode_units(units.iter().copied(), terminate)
}

pub fn native_wide_bytes_to_utf8(
    bytes: &[u8],
    terminate: bool,
) -> Result<Vec<u8>, NativeTextError> {
    if bytes.len() % size_of::<u32>() != 0 {
        return Err(NativeTextError::InvalidExtent);
    }
    encode_units(
        bytes
            .chunks_exact(size_of::<u32>())
            .map(|chunk| u32::from_ne_bytes(chunk.try_into().unwrap())),
        terminate,
    )
}

pub fn native_wide_to_utf16le(
    units: &[u32],
    max_wire_units: usize,
) -> Result<Vec<u8>, NativeTextError> {
    encode_utf16le(units.iter().copied(), max_wire_units)
}

pub fn native_wide_bytes_to_utf16le(
    bytes: &[u8],
    max_wire_units: usize,
) -> Result<Vec<u8>, NativeTextError> {
    if bytes.len() % size_of::<u32>() != 0 {
        return Err(NativeTextError::InvalidExtent);
    }
    encode_utf16le(
        bytes
            .chunks_exact(size_of::<u32>())
            .map(|chunk| u32::from_ne_bytes(chunk.try_into().unwrap())),
        max_wire_units,
    )
}

pub fn utf16le_to_native_wide(
    bytes: &[u8],
    max_wire_units: usize,
) -> Result<Vec<u32>, NativeTextError> {
    if bytes.len() < size_of::<u16>()
        || bytes.len() % size_of::<u16>() != 0
        || bytes.len() > i32::MAX as usize
    {
        return Err(NativeTextError::InvalidExtent);
    }
    let wire_units = bytes.len() / size_of::<u16>();
    if wire_units > max_wire_units {
        return Err(NativeTextError::WireLimit);
    }
    let content = bytes
        .strip_suffix(&0u16.to_le_bytes())
        .ok_or(NativeTextError::InvalidTerminator)?;
    let mut scalar_count = 0usize;
    let mut utf8_length = 1usize;
    for scalar in char::decode_utf16(utf16_units(content)) {
        let scalar = scalar.map_err(|_| NativeTextError::InvalidUtf16)?;
        if scalar == '\0' {
            return Err(NativeTextError::InvalidTerminator);
        }
        utf8_length = checked_utf8_length(utf8_length, scalar)?;
        scalar_count += 1;
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(scalar_count)
        .map_err(|_| NativeTextError::AllocationFailed)?;
    for scalar in char::decode_utf16(utf16_units(content)) {
        output.push(u32::from(
            scalar.map_err(|_| NativeTextError::InvalidUtf16)?,
        ));
    }
    Ok(output)
}

pub fn decode_fixed_utf16le_name(bytes: &[u8]) -> Result<Vec<u32>, NativeTextError> {
    if bytes.is_empty() || bytes.len() % size_of::<u16>() != 0 {
        return Err(NativeTextError::InvalidExtent);
    }
    let content_units = utf16_units(bytes)
        .position(|unit| unit == 0)
        .unwrap_or(bytes.len() / size_of::<u16>());
    let content = &bytes[..content_units * size_of::<u16>()];
    let mut scalar_count = 0usize;
    for scalar in char::decode_utf16(utf16_units(content)) {
        scalar.map_err(|_| NativeTextError::InvalidUtf16)?;
        scalar_count += 1;
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(scalar_count)
        .map_err(|_| NativeTextError::AllocationFailed)?;
    for scalar in char::decode_utf16(utf16_units(content)) {
        output.push(u32::from(
            scalar.map_err(|_| NativeTextError::InvalidUtf16)?,
        ));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn native_bytes(units: &[u32]) -> Vec<u8> {
        units.iter().flat_map(|unit| unit.to_ne_bytes()).collect()
    }

    #[test]
    fn every_unicode_scalar_roundtrips() {
        let mut scalars = Vec::new();
        let mut utf8 = String::new();
        for value in 0..=char::MAX as u32 {
            if let Some(scalar) = char::from_u32(value) {
                scalars.push(value);
                utf8.push(scalar);
            }
        }

        assert_eq!(
            utf8_to_native_wide(utf8.as_bytes(), false),
            Ok(scalars.clone())
        );
        assert_eq!(
            native_wide_to_utf8(&scalars, false),
            Ok(utf8.clone().into_bytes())
        );
        assert_eq!(
            native_wide_bytes_to_utf8(&native_bytes(&scalars), false),
            Ok(utf8.into_bytes())
        );
    }

    #[test]
    fn embedded_nul_and_requested_terminator_are_distinct() {
        assert_eq!(utf8_to_native_wide(b"A\0B", true), Ok(vec![65, 0, 66, 0]));
        assert_eq!(
            native_wide_to_utf8(&[65, 0, 66], true),
            Ok(b"A\0B\0".to_vec())
        );
        assert_eq!(
            native_wide_bytes_to_utf8(&native_bytes(&[65, 0, 66]), true),
            Ok(b"A\0B\0".to_vec())
        );
    }

    #[test]
    fn invalid_encodings_scalars_and_extents_are_rejected() {
        for invalid in [
            &b"\x80"[..],
            &b"\xc0\xaf"[..],
            &b"\xe2\x82"[..],
            &b"\xed\xa0\x80"[..],
            &b"\xf4\x90\x80\x80"[..],
            &b"\xf5\x80\x80\x80"[..],
        ] {
            assert_eq!(
                utf8_to_native_wide(invalid, false),
                Err(NativeTextError::InvalidUtf8)
            );
        }
        for invalid in [0xd800, 0xdfff, 0x11_0000, u32::MAX] {
            assert_eq!(
                native_wide_to_utf8(&[invalid], false),
                Err(NativeTextError::InvalidScalar)
            );
            assert_eq!(
                native_wide_bytes_to_utf8(&invalid.to_ne_bytes(), false),
                Err(NativeTextError::InvalidScalar)
            );
        }
        assert_eq!(
            native_wide_bytes_to_utf8(&[0; 3], false),
            Err(NativeTextError::InvalidExtent)
        );
    }

    #[test]
    fn output_limit_includes_the_requested_terminator() {
        assert_eq!(
            checked_output_length(i32::MAX as usize, false),
            Ok(i32::MAX as usize)
        );
        assert_eq!(
            checked_output_length(i32::MAX as usize, true),
            Err(NativeTextError::LengthOverflow)
        );
        assert_eq!(
            checked_output_length(i32::MAX as usize + 1, false),
            Err(NativeTextError::LengthOverflow)
        );
        assert_eq!(
            checked_output_length(usize::MAX, true),
            Err(NativeTextError::LengthOverflow)
        );
    }

    #[test]
    fn utf16le_roundtrip_preserves_bmp_supplementary_and_limits() {
        let scalars = [0x41, 0xe9, 0x4e2d, 0x1f600];
        let expected = [0x41, 0, 0xe9, 0, 0x2d, 0x4e, 0x3d, 0xd8, 0, 0xde, 0, 0];
        assert_eq!(native_wide_to_utf16le(&scalars, 6), Ok(expected.to_vec()));
        assert_eq!(
            native_wide_bytes_to_utf16le(&native_bytes(&scalars), 6),
            Ok(expected.to_vec())
        );
        assert_eq!(utf16le_to_native_wide(&expected, 6), Ok(scalars.to_vec()));
        assert_eq!(
            native_wide_to_utf16le(&[0x1f600], 3),
            Ok(vec![0x3d, 0xd8, 0, 0xde, 0, 0])
        );
        assert_eq!(
            native_wide_to_utf16le(&[0x1f600], 2),
            Err(NativeTextError::WireLimit)
        );
    }

    #[test]
    fn utf16le_accepts_exact_128_and_512_unit_fields() {
        let field_128 = vec![u32::from(b'A'); 127];
        let encoded_128 = native_wide_to_utf16le(&field_128, 128).unwrap();
        assert_eq!(encoded_128.len(), 256);
        assert_eq!(
            native_wide_to_utf16le(&field_128, 127),
            Err(NativeTextError::WireLimit)
        );
        assert_eq!(
            utf16le_to_native_wide(&encoded_128, 128),
            Ok(field_128.clone())
        );
        assert_eq!(
            utf16le_to_native_wide(&encoded_128, 127),
            Err(NativeTextError::WireLimit)
        );

        let mut field_512 = vec![u32::from(b'B'); 509];
        field_512.push(0x1f600);
        let encoded_512 = native_wide_to_utf16le(&field_512, 512).unwrap();
        assert_eq!(encoded_512.len(), 1024);
        assert_eq!(
            native_wide_to_utf16le(&field_512, 511),
            Err(NativeTextError::WireLimit)
        );
        assert_eq!(utf16le_to_native_wide(&encoded_512, 512), Ok(field_512));
    }

    #[test]
    fn utf16le_rejects_invalid_scalars_sequences_and_terminators() {
        for invalid in [0, 0xd800, 0xdfff, 0x11_0000, u32::MAX] {
            assert!(native_wide_to_utf16le(&[invalid], 4).is_err());
        }
        for invalid in [
            &[][..],
            &[0][..],
            &[b'A', 0][..],
            &[0, 0, b'A', 0, 0, 0][..],
            &[0, 0xd8, 0, 0][..],
            &[0, 0xdc, 0, 0][..],
            &[0, 0xd8, b'A', 0, 0, 0][..],
        ] {
            assert!(utf16le_to_native_wide(invalid, 8).is_err());
        }
        assert_eq!(
            native_wide_bytes_to_utf16le(&[0; 3], 4),
            Err(NativeTextError::InvalidExtent)
        );
    }

    #[test]
    fn utf16le_wire_limit_matches_the_cpp_contract() {
        assert_eq!(
            native_wide_to_utf16le(&[], 0),
            Err(NativeTextError::WireLimit)
        );
        assert_eq!(
            native_wide_to_utf16le(&[], MAX_WIRE_UNITS + 1),
            Err(NativeTextError::WireLimit)
        );
        assert_eq!(
            utf16le_to_native_wide(&[0, 0], MAX_WIRE_UNITS + 1),
            Ok(Vec::new())
        );
        assert_eq!(native_wide_to_utf16le(&[], 1), Ok(vec![0, 0]));
        assert_eq!(utf16le_to_native_wide(&[0, 0], 1), Ok(Vec::new()));
        assert_eq!(
            checked_utf8_length(i32::MAX as usize - 3, '\u{0800}'),
            Ok(i32::MAX as usize)
        );
        assert_eq!(
            checked_utf8_length(i32::MAX as usize - 2, '\u{0800}'),
            Err(NativeTextError::LengthOverflow)
        );
    }

    #[test]
    fn fixed_utf16le_names_accept_bmp_pairs_and_full_fields() {
        let terminated = [0x41, 0, 0xa9, 0x03, 0x3d, 0xd8, 0x42, 0xde, 0, 0, 0, 0xdc];
        assert_eq!(
            decode_fixed_utf16le_name(&terminated),
            Ok(vec![0x41, 0x03a9, 0x1f642])
        );
        assert_eq!(
            decode_fixed_utf16le_name(&[0x41, 0, 0x42, 0, 0x43, 0]),
            Ok(vec![0x41, 0x42, 0x43])
        );
    }

    #[test]
    fn fixed_utf16le_names_ignore_everything_after_the_first_nul() {
        for malformed_tail in [
            [0x41, 0, 0, 0, 0, 0xd8, 0x58, 0],
            [0x41, 0, 0, 0, 0, 0xdc, 0x58, 0],
        ] {
            assert_eq!(decode_fixed_utf16le_name(&malformed_tail), Ok(vec![0x41]));
        }
    }

    #[test]
    fn fixed_utf16le_names_reject_bad_prefixes_and_extents() {
        for invalid in [
            &[][..],
            &[0][..],
            &[0, 0xd8][..],
            &[0, 0xdc][..],
            &[0, 0xd8, 0, 0][..],
            &[0, 0xd8, 0x41, 0][..],
        ] {
            assert!(decode_fixed_utf16le_name(invalid).is_err());
        }
    }
}
