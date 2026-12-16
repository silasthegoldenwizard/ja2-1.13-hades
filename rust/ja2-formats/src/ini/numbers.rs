//! Konvertiert NUL-getrennte INI-Token ohne Allokation.

use std::ffi::CStr;

/// Erfolgreich konvertierte Werte und Meldungsflag.
pub struct Numbers<T> {
    pub values: [T; 256],
    pub len: usize,
    pub report: bool,
}

/// Prüft den Rahmen vor der Konvertierung und stoppt beim ersten ungültigen Token.
pub fn parse<T: Copy + Default>(
    tokens: &[u8],
    mut convert: impl FnMut(&CStr) -> Option<T>,
) -> Option<Numbers<T>> {
    if tokens.len() > 512 || tokens.last() != Some(&0) {
        return None;
    }

    let mut out = Numbers {
        values: [T::default(); 256],
        len: 0,
        report: false,
    };

    for token in tokens.split_inclusive(|&byte| byte == 0) {
        if token.len() == 1 {
            out.report = true;
            break;
        }

        let slot = out.values.get_mut(out.len)?;
        let token = CStr::from_bytes_with_nul(token).ok()?;
        let Some(value) = convert(token) else {
            out.report = true;
            break;
        };
        *slot = value;
        out.len += 1;
    }

    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decimal(token: &CStr) -> Option<u32> {
        token.to_str().ok()?.parse().ok()
    }

    #[test]
    fn rejects_malformed_framing_before_conversion() {
        let oversized = [0; 513];
        for input in [&b""[..], &b"7\x008"[..], &oversized[..]] {
            assert!(parse::<u32>(input, |_| panic!("unerwartete Konvertierung")).is_none());
        }
    }

    #[test]
    fn stops_at_first_conversion_error() {
        let mut calls = 0;
        let out = parse(b"7\x00x\x009\x00", |token| {
            calls += 1;
            decimal(token)
        })
        .unwrap();

        assert_eq!(calls, 2);
        assert_eq!(out.len, 1);
        assert!(out.report);
        assert_eq!(out.values[0], 7);
        assert!(out.values[1..].iter().all(|&value| value == 0));
    }

    #[test]
    fn stops_at_empty_tokens_without_converting_them() {
        for (input, expected) in [
            (&b"\x00"[..], &[][..]),
            (&b"\x007\x00"[..], &[][..]),
            (&b"7\x00\x009\x00"[..], &[7][..]),
            (&b"7\x00\x00"[..], &[7][..]),
        ] {
            let mut calls = 0;
            let out = parse(input, |token| {
                calls += 1;
                decimal(token)
            })
            .unwrap();

            assert!(out.report);
            assert_eq!(calls, expected.len());
            assert_eq!(out.len, expected.len());
            assert_eq!(&out.values[..out.len], expected);
        }
    }

    #[test]
    fn accepts_all_256_numbers() {
        let mut input = [0; 512];
        for token in input.chunks_exact_mut(2) {
            token[0] = b'7';
        }

        let out = parse(&input, decimal).unwrap();
        assert_eq!(out.len, 256);
        assert!(!out.report);
        assert_eq!(out.values, [7; 256]);
    }

    #[test]
    fn stops_at_first_of_512_delimiters() {
        let out = parse::<u32>(&[0; 512], |_| panic!("unerwartete Konvertierung")).unwrap();
        assert_eq!(out.len, 0);
        assert!(out.report);
        assert_eq!(out.values, [0; 256]);
    }
}
