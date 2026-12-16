const NAMES: [&[u8]; 8] = [
    b"ENGLISH", b"GERMAN", b"RUSSIAN", b"DUTCH", b"POLISH", b"FRENCH", b"ITALIAN", b"CHINESE",
];

const ENGLISH_TAG: u8 = 0;
const CHINESE_TAG: u8 = 7;

pub fn language(name: &[u8], alphabet: &[u8; 26]) -> Option<u8> {
    NAMES
        .iter()
        .position(|word| {
            let translated = word
                .iter()
                .map(|&letter| alphabet[usize::from(letter - b'A')]);
            name.iter().copied().eq(translated)
        })
        .map(|tag| tag as u8)
}

pub fn locale(tag: u8) -> ([u8; 9], u8) {
    let mut prefix = [0; 9];
    let Some(word) = NAMES.get(usize::from(tag)).filter(|_| tag != ENGLISH_TAG) else {
        return (prefix, 9);
    };

    prefix[..word.len()].copy_from_slice(word);
    prefix[1..word.len()].make_ascii_lowercase();
    prefix[word.len()] = b'.';

    let rows = if tag == CHINESE_TAG { 6 } else { 9 };
    (prefix, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASCII_LOWER: [u8; 26] = *b"abcdefghijklmnopqrstuvwxyz";

    #[test]
    fn every_locale_tag() {
        let expected: [&[u8]; 8] = [
            b"",
            b"German.",
            b"Russian.",
            b"Dutch.",
            b"Polish.",
            b"French.",
            b"Italian.",
            b"Chinese.",
        ];

        for tag in 0..=u8::MAX {
            let bytes = expected.get(usize::from(tag)).copied().unwrap_or(b"");
            let mut padded = [0; 9];
            padded[..bytes.len()].copy_from_slice(bytes);
            assert_eq!(locale(tag), (padded, if tag == 7 { 6 } else { 9 }), "{tag}");
        }
    }

    #[test]
    fn every_ascii_case_combination_after_host_lowering() {
        assert_eq!(language(b"english", &ASCII_LOWER), Some(0));

        for (tag, word) in NAMES.iter().enumerate() {
            for mask in 0..(1usize << word.len()) {
                let mut mixed = [0; 7];
                for (index, (&letter, byte)) in word.iter().zip(&mut mixed).enumerate() {
                    *byte = if mask & (1 << index) == 0 {
                        letter
                    } else {
                        letter.to_ascii_lowercase()
                    };
                }

                let name = &mut mixed[..word.len()];
                name.make_ascii_lowercase();
                assert_eq!(language(name, &ASCII_LOWER), Some(tag as u8));
            }
        }
    }

    #[test]
    fn unknown_names() {
        let unknown: [&[u8]; 6] = [
            b"",
            b"spanish",
            b"engl1sh",
            b"eng\0ish",
            b" dutch",
            b"dutch ",
        ];

        for name in unknown {
            assert_eq!(language(name, &ASCII_LOWER), None);
        }
    }

    #[test]
    fn truncated_and_excess_names() {
        for word in NAMES {
            let mut name = word.to_ascii_lowercase();
            for length in 0..name.len() {
                assert_eq!(language(&name[..length], &ASCII_LOWER), None);
            }
            name.push(b'x');
            assert_eq!(language(&name, &ASCII_LOWER), None);
        }

        assert_eq!(language(b"english\0", &ASCII_LOWER), None);
        assert_eq!(language(b"english-extra", &ASCII_LOWER), None);
    }

    #[test]
    fn custom_non_ascii_alphabet() {
        let alphabet = std::array::from_fn(|index| 0x80 + index as u8);
        let polish = [0x8f, 0x8e, 0x8b, 0x88, 0x92, 0x87];

        assert_eq!(language(&polish, &alphabet), Some(4));
        assert_eq!(language(b"polish", &alphabet), None);
        assert_eq!(language(&polish[..5], &alphabet), None);
    }

    #[test]
    fn aliased_alphabet_takes_first_match_of_exact_length() {
        let alphabet = [0xe9; 26];

        assert_eq!(language(&[0xe9; 4], &alphabet), None);
        assert_eq!(language(&[0xe9; 5], &alphabet), Some(3));
        assert_eq!(language(&[0xe9; 6], &alphabet), Some(1));
        assert_eq!(language(&[0xe9; 7], &alphabet), Some(0));
        assert_eq!(language(&[0xe9; 8], &alphabet), None);
    }
}
