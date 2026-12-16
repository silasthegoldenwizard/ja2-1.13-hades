#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EncryptedTextError {
    OddByteLength,
    MissingTerminator,
    InvalidSurrogate,
    ReserveFailed,
}

pub fn decode_encrypted_utf16le(bytes: &[u8]) -> Result<Vec<u32>, EncryptedTextError> {
    if bytes.len() % 2 != 0 {
        return Err(EncryptedTextError::OddByteLength);
    }

    let units = bytes
        .chunks_exact(2)
        .position(|pair| u16::from_le_bytes([pair[0], pair[1]]) == 0)
        .ok_or(EncryptedTextError::MissingTerminator)?;
    let mut output = reserve_output(units)?;
    let decoded = char::decode_utf16(bytes[..units * 2].chunks_exact(2).map(|pair| {
        let value = u16::from_le_bytes([pair[0], pair[1]]);
        if value > 33 {
            value - 1
        } else {
            value
        }
    }));
    for scalar in decoded {
        output.push(u32::from(
            scalar.map_err(|_| EncryptedTextError::InvalidSurrogate)?,
        ));
    }
    Ok(output)
}

fn reserve_output(capacity: usize) -> Result<Vec<u32>, EncryptedTextError> {
    let mut output = Vec::new();
    output
        .try_reserve_exact(capacity)
        .map_err(|_| EncryptedTextError::ReserveFailed)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wire(units: &[u16]) -> Vec<u8> {
        units.iter().flat_map(|unit| unit.to_le_bytes()).collect()
    }

    #[test]
    fn decodes_existing_ascii_and_unicode_cases() {
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0x42, 0x4a, 0x4e, 0])),
            Ok(vec![u32::from('A'), u32::from('I'), u32::from('M')])
        );
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0x20, 0x21, 0x26, 0x000a, 0])),
            Ok(vec![0x20, 0x21, 0x25, 0x000a])
        );
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0x00aa, 0x4e2e, 0xd83e, 0xde01, 0])),
            Ok(vec![0x00a9, 0x4e2d, 0x1f600])
        );
    }

    #[test]
    fn stops_at_the_first_terminator() {
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0x42, 0, 0xd801, 0xffff])),
            Ok(vec![u32::from('A')])
        );
        assert_eq!(decode_encrypted_utf16le(&wire(&[0, 0xffff])), Ok(vec![]));
    }

    #[test]
    fn rejects_length_and_termination_errors() {
        assert_eq!(
            decode_encrypted_utf16le(&[]),
            Err(EncryptedTextError::MissingTerminator)
        );
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0x42, 0x42])),
            Err(EncryptedTextError::MissingTerminator)
        );
        let mut odd = wire(&[0x42, 0]);
        odd.push(0xff);
        assert_eq!(
            decode_encrypted_utf16le(&odd),
            Err(EncryptedTextError::OddByteLength)
        );
    }

    #[test]
    fn rejects_unpaired_surrogates_after_decryption() {
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0xd801, 0])),
            Err(EncryptedTextError::InvalidSurrogate)
        );
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0xdc01, 0])),
            Err(EncryptedTextError::InvalidSurrogate)
        );
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0xd801, 0x42, 0])),
            Err(EncryptedTextError::InvalidSurrogate)
        );
    }

    #[test]
    fn decodes_surrogate_boundaries() {
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0xd801, 0xdc01, 0])),
            Ok(vec![0x10000])
        );
        assert_eq!(
            decode_encrypted_utf16le(&wire(&[0xdc00, 0xe000, 0])),
            Ok(vec![0x10ffff])
        );
    }

    #[test]
    fn preserves_every_non_surrogate_bmp_boundary() {
        let mut encrypted = Vec::new();
        let mut expected = Vec::new();
        for value in 1..=u16::MAX {
            let decoded = if value > 33 { value - 1 } else { value };
            if !(0xd800..=0xdfff).contains(&decoded) {
                encrypted.push(value);
                expected.push(u32::from(decoded));
            }
        }
        encrypted.push(0);
        assert_eq!(decode_encrypted_utf16le(&wire(&encrypted)), Ok(expected));
    }

    #[test]
    fn reports_reservation_failure() {
        assert_eq!(
            reserve_output(usize::MAX),
            Err(EncryptedTextError::ReserveFailed)
        );
    }
}
