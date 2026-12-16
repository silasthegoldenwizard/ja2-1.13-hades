//! Bitmap font translation, advance and positioning in the native P710 UI.

pub mod glyph;
pub mod markup;
pub mod panel;

pub const INDEX_COUNT: usize = 1 << 16;
pub const ENGLISH_COUNT: usize = 255;

/// The first 229 entries are assigned in NativeFontTranslation.cpp.
/// The first zero in the remaining slots also has a visible index.
pub const ENGLISH: [u16; ENGLISH_COUNT] = {
    let codes = [
        65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87,
        88, 89, 90, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112,
        113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57,
        33, 64, 35, 36, 37, 94, 38, 42, 40, 41, 45, 95, 43, 61, 124, 92, 123, 125, 91, 93, 58, 59,
        34, 39, 60, 62, 44, 46, 63, 47, 32, 196, 214, 220, 228, 246, 252, 223, 1040, 1041, 1042,
        1043, 1044, 1045, 1046, 1047, 1048, 1049, 1050, 1051, 1052, 1053, 1054, 1055, 1056, 1057,
        1058, 1059, 1060, 1061, 1062, 1063, 1064, 1065, 1066, 1067, 1068, 1069, 1070, 1071, 1072,
        1073, 1074, 1075, 1076, 1077, 1078, 1079, 1080, 1081, 1082, 1083, 1084, 1085, 1086, 1087,
        1088, 1089, 1090, 1091, 1092, 1093, 1094, 1095, 1096, 1097, 1098, 1099, 1100, 1101, 1102,
        1103, 8470, 1025, 1030, 1038, 1105, 1110, 1118, 1168, 1028, 1031, 1169, 1108, 1111, 260,
        262, 280, 321, 323, 211, 346, 379, 377, 261, 263, 281, 322, 324, 243, 347, 380, 378, 192,
        194, 199, 200, 201, 202, 203, 206, 207, 212, 217, 219, 376, 224, 226, 231, 232, 233, 234,
        235, 238, 239, 244, 249, 251, 255, 204, 236, 210, 242, 198, 338, 230, 339,
    ];
    let mut result = [0; ENGLISH_COUNT];
    let mut i = 0;
    while i < codes.len() {
        result[i] = codes[i];
        i += 1;
    }
    result
};

/// Build the inverse map once. The first matching slot wins, even for zero.
pub fn build_index(symbols: &[u16], indices: &mut [u16]) -> bool {
    if indices.len() != INDEX_COUNT || !(1..=32768).contains(&symbols.len()) {
        return false;
    }
    indices.fill(0);
    for (i, &code) in symbols.iter().enumerate().rev() {
        indices[usize::from(code)] = i as u16;
    }
    true
}

pub fn index(indices: &[u16], code: u32) -> u16 {
    indices.get(code as usize).copied().unwrap_or(0)
}

pub fn width(pixels: u16, offset: i16) -> u32 {
    (i32::from(pixels) + i32::from(offset)).max(0) as u32
}

pub fn height(pixels: u16, offset: i16) -> u16 {
    pixels.saturating_add_signed(offset)
}

/// The caller supplies the exact prefix. SubstringPixLength can include
/// the terminator, which must be processed like any other code.
pub fn measure(indices: &[u16], text: &[i32], mut advance: impl FnMut(u16) -> u32) -> i16 {
    let mut total = 0u32;
    for &code in text {
        total = total.saturating_add(advance(index(indices, code as u32)));
        if total >= i16::MAX as u32 {
            return i16::MAX;
        }
    }
    total as i16
}

pub fn position(rect: [i16; 4], text_width: i16, font_height: u16, center: bool) -> [i16; 2] {
    let [left, top, w, h] = rect.map(i32::from);
    let spare = w - i32::from(text_width);
    let x = left + if center { (spare + 1) / 2 } else { spare };
    let y = top + (h - i32::from(font_height)) / 2;
    [x, y].map(|n| n.clamp(i16::MIN.into(), i16::MAX.into()) as i16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_matches_first_occurrence_for_every_code() {
        let mut table = vec![65535; INDEX_COUNT];
        assert!(build_index(&ENGLISH, &mut table));
        let mut expected = vec![0; INDEX_COUNT];
        for (i, &symbol) in ENGLISH.iter().enumerate() {
            if !ENGLISH[..i].contains(&symbol) {
                expected[symbol as usize] = i as u16;
            }
        }
        assert_eq!(table, expected);
        assert_eq!(index(&table, 0), 229);
        assert_eq!(index(&table, 0x10000), 0);
        assert_eq!(index(&table, u32::MAX), 0);
        assert_eq!(index(&table, 32), 92);
    }

    #[test]
    fn largest_index_and_early_saturation() {
        let mut table = vec![0; INDEX_COUNT];
        let mut symbols = vec![65; 32768];
        symbols[32767] = 65535;
        assert!(build_index(&symbols, &mut table));
        assert_eq!(index(&table, 65), 0);
        let mut seen = Vec::new();
        assert_eq!(
            measure(&table, &[65, -1, 65535, 0], |n| {
                seen.push(n);
                u32::from(n)
            }),
            32767
        );
        assert_eq!(seen, [0, 0, 32767]);
        symbols.push(1);
        assert!(!build_index(&symbols, &mut table));
        assert!(!build_index(&[], &mut table));
        assert!(!build_index(&[2], &mut table[1..]));
        assert_eq!(table[65535], 32767);
    }

    #[test]
    fn extents_and_negative_alignment() {
        assert_eq!(width(65535, 32767), 98302);
        assert_eq!(height(65535, 32767), 65535);
        assert_eq!(width(1, -32768), 0);
        assert_eq!(height(1, -32768), 0);
        assert_eq!(position([1, 2, 1, 1], 5, 6, true), [0, 0]);
        assert_eq!(
            position([32767, -32000, 4, -1], -4, 65535, false),
            [32767, -32768]
        );
    }
}
