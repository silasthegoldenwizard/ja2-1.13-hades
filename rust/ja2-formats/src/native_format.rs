use std::mem::{size_of, MaybeUninit};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeFormatWidth {
    Byte,
    Wide,
}

impl NativeFormatWidth {
    pub const fn unit_bytes(self) -> usize {
        match self {
            Self::Byte => size_of::<u8>(),
            Self::Wide => size_of::<u32>(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeFormatError {
    InvalidExtent,
    InvalidFormat,
    LengthOverflow,
    AllocationFailed,
    OutputTooSmall,
}

pub struct ValidatedNativeFormat<'a> {
    bytes: &'a [u8],
    width: NativeFormatWidth,
    output_units: usize,
}

impl ValidatedNativeFormat<'_> {
    pub fn output_units(&self) -> usize {
        self.output_units
    }

    pub fn write_into(&self, output: &mut [MaybeUninit<u8>]) -> Result<(), NativeFormatError> {
        let output_bytes = self
            .output_units
            .checked_mul(self.width.unit_bytes())
            .ok_or(NativeFormatError::LengthOverflow)?;
        if output.len() < output_bytes {
            return Err(NativeFormatError::OutputTooSmall);
        }

        let mut cursor = 0usize;
        parse(self.bytes, self.width, |value| {
            match self.width {
                NativeFormatWidth::Byte => {
                    output[cursor].write(value as u8);
                    cursor += 1;
                }
                NativeFormatWidth::Wide => {
                    for byte in value.to_ne_bytes() {
                        output[cursor].write(byte);
                        cursor += 1;
                    }
                }
            }
            Ok(())
        })?;
        debug_assert_eq!(cursor, output_bytes);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Length {
    None,
    H,
    Hh,
    L,
    Ll,
    J,
    Z,
    T,
    CapitalL,
}

fn unit(bytes: &[u8], width: NativeFormatWidth, index: usize) -> u32 {
    match width {
        NativeFormatWidth::Byte => u32::from(bytes[index]),
        NativeFormatWidth::Wide => {
            let offset = index * size_of::<u32>();
            u32::from_ne_bytes(bytes[offset..offset + size_of::<u32>()].try_into().unwrap())
        }
    }
}

fn ascii_in(value: u32, values: &[u8]) -> bool {
    values
        .iter()
        .any(|&candidate| value == u32::from(candidate))
}

fn parse_length<F>(length: Length, emit: &mut F) -> Result<(), NativeFormatError>
where
    F: FnMut(u32) -> Result<(), NativeFormatError>,
{
    let units: &[u8] = match length {
        Length::None => &[],
        Length::H => b"h",
        Length::Hh => b"hh",
        Length::L => b"l",
        Length::Ll => b"ll",
        Length::J => b"j",
        Length::Z => b"z",
        Length::T => b"t",
        Length::CapitalL => b"L",
    };
    for &value in units {
        emit(u32::from(value))?;
    }
    Ok(())
}

fn parse<F>(bytes: &[u8], width: NativeFormatWidth, mut emit: F) -> Result<(), NativeFormatError>
where
    F: FnMut(u32) -> Result<(), NativeFormatError>,
{
    let unit_bytes = width.unit_bytes();
    if bytes.len() % unit_bytes != 0 {
        return Err(NativeFormatError::InvalidExtent);
    }
    let units = bytes.len() / unit_bytes;
    let mut cursor = 0usize;
    let peek = |index: usize| (index < units).then(|| unit(bytes, width, index));

    while let Some(value) = peek(cursor) {
        if value == 0 {
            break;
        }
        if value != u32::from(b'%') {
            emit(value)?;
            cursor += 1;
            continue;
        }
        emit(value)?;
        cursor += 1;
        if peek(cursor) == Some(u32::from(b'%')) {
            emit(u32::from(b'%'))?;
            cursor += 1;
            continue;
        }
        while peek(cursor).is_some_and(|value| ascii_in(value, b"-+ #0")) {
            emit(peek(cursor).unwrap())?;
            cursor += 1;
        }
        if peek(cursor) == Some(u32::from(b'*')) {
            emit(u32::from(b'*'))?;
            cursor += 1;
        } else {
            while peek(cursor)
                .is_some_and(|value| value >= u32::from(b'0') && value <= u32::from(b'9'))
            {
                emit(peek(cursor).unwrap())?;
                cursor += 1;
            }
        }
        if peek(cursor) == Some(u32::from(b'.')) {
            emit(u32::from(b'.'))?;
            cursor += 1;
            if peek(cursor) == Some(u32::from(b'*')) {
                emit(u32::from(b'*'))?;
                cursor += 1;
            } else {
                while peek(cursor)
                    .is_some_and(|value| value >= u32::from(b'0') && value <= u32::from(b'9'))
                {
                    emit(peek(cursor).unwrap())?;
                    cursor += 1;
                }
            }
        }

        let length = match peek(cursor) {
            Some(value) if ascii_in(value, b"hljztL") => {
                cursor += 1;
                match value {
                    value if value == u32::from(b'h') => {
                        if peek(cursor) == Some(value) {
                            cursor += 1;
                            Length::Hh
                        } else {
                            Length::H
                        }
                    }
                    value if value == u32::from(b'l') => {
                        if peek(cursor) == Some(value) {
                            cursor += 1;
                            Length::Ll
                        } else {
                            Length::L
                        }
                    }
                    value if value == u32::from(b'j') => Length::J,
                    value if value == u32::from(b'z') => Length::Z,
                    value if value == u32::from(b't') => Length::T,
                    _ => Length::CapitalL,
                }
            }
            _ => Length::None,
        };

        let Some(conversion) = peek(cursor).filter(|&value| value != 0) else {
            return Err(NativeFormatError::InvalidFormat);
        };
        cursor += 1;
        if ascii_in(conversion, b"sScC") {
            if !matches!(length, Length::None | Length::H | Length::L) {
                return Err(NativeFormatError::InvalidFormat);
            }
            let uppercase = ascii_in(conversion, b"SC");
            let wide_argument = match length {
                Length::H => false,
                Length::L => true,
                Length::None => (width == NativeFormatWidth::Wide) != uppercase,
                _ => unreachable!(),
            };
            if wide_argument {
                emit(u32::from(b'l'))?;
            }
            emit(u32::from(if ascii_in(conversion, b"sS") {
                b's'
            } else {
                b'c'
            }))?;
        } else if ascii_in(conversion, b"diouxX") {
            if length == Length::CapitalL {
                return Err(NativeFormatError::InvalidFormat);
            }
            parse_length(length, &mut emit)?;
            emit(conversion)?;
        } else if ascii_in(conversion, b"aAeEfFgG") {
            if !matches!(length, Length::None | Length::L | Length::CapitalL) {
                return Err(NativeFormatError::InvalidFormat);
            }
            parse_length(length, &mut emit)?;
            emit(conversion)?;
        } else if conversion == u32::from(b'p') && length == Length::None {
            emit(conversion)?;
        } else {
            return Err(NativeFormatError::InvalidFormat);
        }
    }
    Ok(())
}

pub fn host_format_length(
    bytes: &[u8],
    width: NativeFormatWidth,
) -> Result<usize, NativeFormatError> {
    Ok(validate_host_format(bytes, width)?.output_units())
}

pub fn validate_host_format(
    bytes: &[u8],
    width: NativeFormatWidth,
) -> Result<ValidatedNativeFormat<'_>, NativeFormatError> {
    let mut length = 0usize;
    parse(bytes, width, |_| {
        length = length
            .checked_add(1)
            .ok_or(NativeFormatError::LengthOverflow)?;
        Ok(())
    })?;
    Ok(ValidatedNativeFormat {
        bytes,
        width,
        output_units: length,
    })
}

pub fn host_format(bytes: &[u8], width: NativeFormatWidth) -> Result<Vec<u8>, NativeFormatError> {
    let output_units = host_format_length(bytes, width)?;
    let output_bytes = output_units
        .checked_mul(width.unit_bytes())
        .ok_or(NativeFormatError::LengthOverflow)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(output_bytes)
        .map_err(|_| NativeFormatError::AllocationFailed)?;
    parse(bytes, width, |value| {
        match width {
            NativeFormatWidth::Byte => output.push(value as u8),
            NativeFormatWidth::Wide => output.extend_from_slice(&value.to_ne_bytes()),
        }
        Ok(())
    })?;
    Ok(output)
}

pub fn host_format_into(
    bytes: &[u8],
    width: NativeFormatWidth,
    output: &mut [MaybeUninit<u8>],
) -> Result<usize, NativeFormatError> {
    let format = validate_host_format(bytes, width)?;
    format.write_into(output)?;
    Ok(format.output_units())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(text: &str, width: NativeFormatWidth) -> Vec<u8> {
        match width {
            NativeFormatWidth::Byte => text.as_bytes().to_vec(),
            NativeFormatWidth::Wide => text
                .bytes()
                .flat_map(|value| u32::from(value).to_ne_bytes())
                .collect(),
        }
    }

    fn translated(text: &str, width: NativeFormatWidth) -> Result<String, NativeFormatError> {
        let output = host_format(&encoded(text, width), width)?;
        let bytes = match width {
            NativeFormatWidth::Byte => output,
            NativeFormatWidth::Wide => output
                .chunks_exact(size_of::<u32>())
                .map(|unit| u32::from_ne_bytes(unit.try_into().unwrap()) as u8)
                .collect(),
        };
        Ok(String::from_utf8(bytes).unwrap())
    }

    #[test]
    fn string_and_character_width_rules_match_windows_formats() {
        let cases = [
            (NativeFormatWidth::Byte, "", 's', "s"),
            (NativeFormatWidth::Byte, "", 'S', "ls"),
            (NativeFormatWidth::Byte, "", 'c', "c"),
            (NativeFormatWidth::Byte, "", 'C', "lc"),
            (NativeFormatWidth::Wide, "", 's', "ls"),
            (NativeFormatWidth::Wide, "", 'S', "s"),
            (NativeFormatWidth::Wide, "", 'c', "lc"),
            (NativeFormatWidth::Wide, "", 'C', "c"),
        ];
        for (width, length, conversion, expected) in cases {
            assert_eq!(
                translated(&format!("%{length}{conversion}"), width),
                Ok(format!("%{expected}"))
            );
        }
        for width in [NativeFormatWidth::Byte, NativeFormatWidth::Wide] {
            for (length, expected_prefix) in [("h", ""), ("l", "l")] {
                for conversion in ['s', 'S', 'c', 'C'] {
                    let normalized = if matches!(conversion, 's' | 'S') {
                        's'
                    } else {
                        'c'
                    };
                    let expected = format!("%{expected_prefix}{normalized}");
                    assert_eq!(
                        translated(&format!("%{length}{conversion}"), width),
                        Ok(expected)
                    );
                }
            }
        }
    }

    #[test]
    fn integer_float_and_pointer_lengths_are_classified_explicitly() {
        for width in [NativeFormatWidth::Byte, NativeFormatWidth::Wide] {
            for length in ["", "h", "hh", "l", "ll", "j", "z", "t"] {
                for conversion in "diouxX".chars() {
                    let format = format!("%{length}{conversion}");
                    assert_eq!(translated(&format, width), Ok(format));
                }
            }
            for length in ["", "l", "L"] {
                for conversion in "aAeEfFgG".chars() {
                    let format = format!("%{length}{conversion}");
                    assert_eq!(translated(&format, width), Ok(format));
                }
            }
            assert_eq!(translated("%p", width), Ok("%p".to_owned()));
            for invalid in ["%Ld", "%hf", "%llf", "%jf", "%zp", "%tp", "%Lp"] {
                assert_eq!(
                    translated(invalid, width),
                    Err(NativeFormatError::InvalidFormat)
                );
            }
        }
    }

    #[test]
    fn flags_width_precision_literals_and_percent_escapes_are_preserved() {
        for width in [NativeFormatWidth::Byte, NativeFormatWidth::Wide] {
            for format in [
                "literal",
                "%%",
                "%%%%",
                "%%%s",
                "% -+ #00123.045lld",
                "%*.*S",
                "%.f",
                "%0#-+ 12.3p",
            ] {
                let expected = if format == "%%%s" && width == NativeFormatWidth::Wide {
                    "%%%ls"
                } else if format == "%*.*S" {
                    if width == NativeFormatWidth::Byte {
                        "%*.*ls"
                    } else {
                        "%*.*s"
                    }
                } else {
                    format
                };
                assert_eq!(translated(format, width), Ok(expected.to_owned()));
            }
        }
    }

    #[test]
    fn malformed_formats_are_rejected_before_output_is_returned() {
        for width in [NativeFormatWidth::Byte, NativeFormatWidth::Wide] {
            for invalid in [
                "%", "%n", "%lls", "%Ld", "%hs %q", "%1$s", "%*2$s", "%I64d", "%.", "%0", "%hhh",
                "%lll", "%5%",
            ] {
                assert_eq!(
                    translated(invalid, width),
                    Err(NativeFormatError::InvalidFormat)
                );
            }
        }
    }

    #[test]
    fn raw_units_are_preserved_and_nul_ignores_the_remaining_extent() {
        assert_eq!(
            host_format(&[0x80, 0xff, 0, b'%', b'n'], NativeFormatWidth::Byte),
            Ok(vec![0x80, 0xff])
        );
        let wide: Vec<u8> = [
            0xd800,
            0x11_0000,
            u32::MAX,
            0,
            u32::from(b'%'),
            u32::from(b'n'),
        ]
        .into_iter()
        .flat_map(u32::to_ne_bytes)
        .collect();
        assert_eq!(
            host_format(&wide, NativeFormatWidth::Wide),
            Ok([0xd800, 0x11_0000, u32::MAX]
                .into_iter()
                .flat_map(u32::to_ne_bytes)
                .collect())
        );
    }

    #[test]
    fn extents_and_empty_formats_are_checked() {
        assert_eq!(host_format(&[], NativeFormatWidth::Byte), Ok(Vec::new()));
        assert_eq!(host_format(&[], NativeFormatWidth::Wide), Ok(Vec::new()));
        assert_eq!(
            host_format(&[0; 3], NativeFormatWidth::Wide),
            Err(NativeFormatError::InvalidExtent)
        );
    }

    #[test]
    fn caller_storage_is_checked_before_translation() {
        let format = encoded("pre %S %hhd", NativeFormatWidth::Wide);
        let expected = encoded("pre %s %hhd", NativeFormatWidth::Wide);
        let mut output = vec![MaybeUninit::new(0xa5); expected.len()];
        assert_eq!(
            host_format_into(&format, NativeFormatWidth::Wide, &mut output),
            Ok(expected.len() / size_of::<u32>())
        );

        let mut short = [MaybeUninit::new(0xa5); 3];
        assert_eq!(
            host_format_into(&format, NativeFormatWidth::Wide, &mut short),
            Err(NativeFormatError::OutputTooSmall)
        );

        let invalid = encoded("prefix %n", NativeFormatWidth::Wide);
        let mut untouched = vec![MaybeUninit::new(0xa5); 64];
        assert_eq!(
            host_format_into(&invalid, NativeFormatWidth::Wide, &mut untouched),
            Err(NativeFormatError::InvalidFormat)
        );
    }
}
