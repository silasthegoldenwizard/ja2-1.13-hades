//! JA2 profile traversal and value rules. VFS supplies files and decodes properties.

pub mod layers;
pub mod mount;
pub mod numbers;
pub mod runtime;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Selection {
    Original,
    Minimum,
    Maximum,
}

/// The minimum takes precedence for inverted bounds. Unordered comparisons
/// preserve the original value or permit the other limit to apply.
pub fn select<T: PartialOrd>(value: T, low: T, high: T) -> Selection {
    if value < low {
        Selection::Minimum
    } else if value > high {
        Selection::Maximum
    } else {
        Selection::Original
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Boolean {
    pub value: bool,
    pub report: bool,
}

/// The reader supplies the locale-aware VFS comparison, if either spelling matched.
pub fn boolean(parsed: Option<bool>, default: bool, display: bool) -> Boolean {
    Boolean {
        value: parsed.unwrap_or(default),
        report: parsed.is_none() && display,
    }
}

/// Byte prefix before appending ".Override". Preserve the original spelling.
pub fn override_prefix(path: &[u8]) -> usize {
    match path.iter().rposition(|b| matches!(b, b'/' | b'\\' | b'.')) {
        Some(i) if path[i] == b'.' => i,
        _ => path.len(),
    }
}

/// Reserve one byte for the terminator. Stock profiles may truncate inside UTF-8.
pub fn text_len(bytes: usize, capacity: usize) -> usize {
    bytes.min(capacity.saturating_sub(1))
}

/// Compact an initialized NUL-terminated STRING512 prefix into adjacent
/// NUL-terminated tokens. Preserve empty tokens, including the final one.
pub fn split_array(text: &mut [u8]) -> Option<usize> {
    let (&last, data) = text.split_last()?;
    if text.len() > 512 || last != 0 || data.contains(&0) {
        return None;
    }
    let mut at = 0;
    for i in 0..text.len() {
        let c = text[i];
        if c != b' ' {
            text[at] = if c == b',' { 0 } else { c };
            at += 1;
        }
    }
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Selection::*;

    #[test]
    fn lower_limit_precedes_upper_limit() {
        assert_eq!(select(5, 6, 4), Minimum);
        assert_eq!(select(6, 6, 4), Maximum);
        assert_eq!(select(4, 4, 4), Original);
        assert_eq!(select(i32::MIN, -1, 0), Minimum);
        assert_eq!(select(u32::MAX, 0, u32::MAX - 1), Maximum);
        assert_eq!(select(-0.0, 0.0, 0.0), Original);
        assert_eq!(select(f32::NAN, -1.0, 1.0), Original);
        assert_eq!(select(1.0, f64::NAN, 0.0), Maximum);
        assert_eq!(select(f32::NEG_INFINITY, 0.0, f32::NAN), Minimum);
    }

    #[test]
    fn missing_boolean_respects_both_flags() {
        for d in [false, true] {
            for show in [false, true] {
                assert_eq!(
                    boolean(None, d, show),
                    Boolean {
                        value: d,
                        report: show
                    }
                );
                for value in [false, true] {
                    assert_eq!(
                        boolean(Some(value), d, show),
                        Boolean {
                            value,
                            report: false
                        }
                    );
                }
            }
        }
    }

    #[test]
    fn extension_after_the_last_separator() {
        for (path, stem) in [
            ("", ""),
            (".ini", ""),
            ("a.b/c", "a.b/c"),
            ("a.b\\test", "a.b\\test"),
            ("a.b/.hidden", "a.b/"),
            ("子/a.b.c", "子/a.b"),
            ("x.", "x"),
            ("dir./", "dir./"),
        ] {
            assert_eq!(override_prefix(path.as_bytes()), stem.len());
        }
        assert_eq!(override_prefix(b"\xff.abc"), 1);
        assert_eq!(text_len(usize::MAX, usize::MAX), usize::MAX - 1);
        assert_eq!(text_len(7, 0), 0);
        assert_eq!(text_len("ü".len(), 2), 1);
    }

    #[test]
    fn array_tokens_keep_tabs_and_trailing_empties() {
        for input in [&b" , 1 2 ,\t3,,4, "[..], b"", b"  ", b"1,2.4e+ 3", b",,"] {
            let mut raw = input.to_vec();
            raw.push(0);
            let len = split_array(&mut raw).unwrap();
            let expected: Vec<_> = input
                .split(|&v| v == b',')
                .flat_map(|part| part.iter().copied().filter(|&v| v != b' ').chain([0]))
                .collect();
            assert_eq!(&raw[..len], expected);
        }
        let mut full = [b','; 512];
        full[511] = 0;
        assert_eq!(split_array(&mut full), Some(512));
        assert_eq!(full, [0; 512]);
        for mut bad in [vec![], vec![0, 0], vec![b',', b'x'], vec![b','; 513]] {
            let before = bad.clone();
            assert_eq!(split_array(&mut bad), None);
            assert_eq!(bad, before);
        }
    }
}
