/// Kategorie für die Eröffnungseinlage.
pub const CATEGORY_OPENING: u8 = 0;
/// Kategorie für Mineneinnahmen.
pub const CATEGORY_MINE: u8 = 1;
/// Kategorie für Handel.
pub const CATEGORY_TRADE: u8 = 2;
/// Kategorie für sonstige Buchungen.
pub const CATEGORY_OTHER: u8 = 3;

/// Ergebnis einer Buchung.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Posting {
    /// Neuer Kontostand nach Addition modulo 2³².
    pub balance: i32,
    /// Profilkosten modulo 2³². Ohne Erfassung bleibt der Wert null.
    pub cost: u32,
    /// Gibt an, ob die Profilkosten erfasst werden.
    pub track: bool,
    /// Kategorie des Buchungscodes.
    pub category: u8,
}

/// Berechnet Kontostand, Profilkosten und Kategorie einer Buchung.
pub fn posting(balance: i32, amount: i32, code: u8) -> Posting {
    let track = matches!(code, 3 | 7 | 13 | 14 | 15 | 22);
    let cost = if track {
        amount.wrapping_neg() as u32
    } else {
        0
    };
    let category = match code {
        1 => CATEGORY_OPENING,
        16 | 17 => CATEGORY_MINE,
        28 => CATEGORY_TRADE,
        _ => CATEGORY_OTHER,
    };

    Posting {
        balance: balance.wrapping_add(amount),
        cost,
        track,
        category,
    }
}

/// Kodiert den Kontostand als vier Little-Endian-Bytes.
pub fn pack(balance: i32) -> [u8; 4] {
    balance.to_le_bytes()
}

/// Dekodiert alle vier Bytes, auch nach einem teilweisen Überschreiben.
pub fn unpack(bytes: [u8; 4]) -> i32 {
    i32::from_le_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::{pack, posting, unpack};

    #[test]
    fn all_codes() {
        for code in u8::MIN..=u8::MAX {
            let result = posting(100, -17, code);
            let track = [3, 7, 13, 14, 15, 22].contains(&code);
            let category = if code == 1 {
                0
            } else if [16, 17].contains(&code) {
                1
            } else if code == 28 {
                2
            } else {
                3
            };

            assert_eq!(result.balance, 83, "Code {code}");
            assert_eq!(result.track, track, "Code {code}");
            assert_eq!(result.cost, if track { 17 } else { 0 }, "Code {code}");
            assert_eq!(result.category, category, "Code {code}");
        }
    }

    #[test]
    fn wrapping_totals() {
        let result = posting(i32::MAX, 1, 3);
        assert_eq!(result.balance, i32::MIN);
        assert_eq!(result.cost, u32::MAX);

        let result = posting(i32::MIN, -1, 3);
        assert_eq!(result.balance, i32::MAX);
        assert_eq!(result.cost, 1);
        assert_eq!(u32::MAX.wrapping_add(result.cost), 0);

        let result = posting(i32::MIN, i32::MIN, 3);
        assert_eq!(result.balance, 0);
        assert_eq!(result.cost, 0x8000_0000);
        assert_eq!(posting(0, i32::MAX, 3).cost, 0x8000_0001);
        assert_eq!(posting(0, i32::MIN, 1).cost, 0);
    }

    #[test]
    fn wire_bit_patterns() {
        for (balance, bytes) in [
            (0, [0; 4]),
            (-1, [0xff; 4]),
            (i32::MIN, [0x00, 0x00, 0x00, 0x80]),
            (i32::MAX, [0xff, 0xff, 0xff, 0x7f]),
            (0x1234_5678, [0x78, 0x56, 0x34, 0x12]),
            (-0x0123_4568, [0x98, 0xba, 0xdc, 0xfe]),
        ] {
            assert_eq!(pack(balance), bytes);
            assert_eq!(unpack(bytes), balance);
        }
    }

    #[test]
    fn partial_prefix_read() {
        let incoming = [0xef, 0xcd, 0xab, 0x89];
        for (index, expected) in [0x1234_56ef, 0x1234_cdef, 0x12ab_cdef, -0x7654_3211]
            .into_iter()
            .enumerate()
        {
            let len = index + 1;
            let mut bytes = pack(0x1234_5678);
            bytes[..len].copy_from_slice(&incoming[..len]);
            assert_eq!(unpack(bytes), expected, "Präfixlänge {len}");
        }
    }
}
