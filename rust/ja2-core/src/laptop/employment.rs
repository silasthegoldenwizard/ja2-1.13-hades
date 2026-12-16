//! Reine Vertragsberechnungen für den Laptop, ohne Uhrzugriff oder Seiteneffekte.

/// Vertragsdaten, die der Aufrufer übernehmen soll.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Employment {
    /// 0 steht für einen Tag, 1 für sieben und 2 für vierzehn Tage.
    pub kind: i8,
    /// Vorgabe für die Bindungsfrist. Bei `None` liest der Aufrufer die Uhr.
    pub sign_at: Option<i32>,
}

/// Addiert Start und Verzögerung in Sekunden mit `u32`-Überlauf und rechnet
/// die Summe modulo 2³² in volle Minuten um.
pub fn first_arrival(start: u32, delay: u32) -> u32 {
    start.wrapping_add(delay) / 60
}

/// Addiert bei `extra` einen Tag und interpretiert das Ergebnis als `u32`.
/// `extra` steht für eine spätere Einstellung außerhalb des Netzwerkspiels.
/// Die Addition ist auch für `i32::MAX` durch Überlauf definiert.
pub fn contract_days(length: i32, extra: bool) -> u32 {
    length.wrapping_add(i32::from(extra)) as u32
}

/// Addiert Mitternacht und den mit 60 multiplizierten Stundenwert modulo 2³²
/// und interpretiert die Ergebnisbits als `i32`.
pub fn contract_end(midnight: u32, hour: u32) -> i32 {
    midnight.wrapping_add(hour.wrapping_mul(60)) as i32
}

/// Liefert die Vertragsdaten für 1, 7 oder 14 Tage.
/// Bei jeder anderen Laufzeit lässt der Aufrufer die bestehenden Daten unverändert.
pub fn employment(length: i16, end: i32) -> Option<Employment> {
    let (kind, sign_at) = match length {
        1 => (0, None),
        7 => (1, None),
        14 => (2, Some(end)),
        _ => return None,
    };
    Some(Employment { kind, sign_at })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrival_truncates_after_wrapping() {
        assert_eq!(first_arrival(0, 0), 0);
        assert_eq!(first_arrival(58, 1), 0);
        assert_eq!(first_arrival(58, 2), 1);
        assert_eq!(first_arrival(u32::MAX, 0), u32::MAX / 60);
        assert_eq!(first_arrival(u32::MAX, 1), 0);
        assert_eq!(first_arrival(u32::MAX, 61), 1);
    }

    #[test]
    fn days_adds_before_unsigned_conversion() {
        assert_eq!(contract_days(0, false), 0);
        assert_eq!(contract_days(14, true), 15);
        assert_eq!(contract_days(-1, false), u32::MAX);
        assert_eq!(contract_days(-1, true), 0);
        assert_eq!(contract_days(i32::from(i16::MIN), true), 0xffff_8001);
        assert_eq!(contract_days(i32::from(i16::MAX), true), 32_768);
        assert_eq!(contract_days(i32::MIN, false), 0x8000_0000);
        assert_eq!(contract_days(i32::MAX, true), 0x8000_0000);
    }

    #[test]
    fn end_preserves_low_bits() {
        assert_eq!(contract_end(0, 0), 0);
        assert_eq!(contract_end(1_440, 25), 2_940);
        assert_eq!(contract_end(0x7fff_ffff, 0), i32::MAX);
        assert_eq!(contract_end(0x7fff_ffc4, 1), i32::MIN);
        assert_eq!(contract_end(u32::MAX, 0), -1);
        assert_eq!(contract_end(u32::MAX, 1), 59);
        assert_eq!(contract_end(0, u32::MAX), -60);
        assert_eq!(contract_end(61, u32::MAX), 1);
    }

    #[test]
    fn employment_matches_the_contract_for_every_i16() {
        for end in [i32::MIN, 0, i32::MAX] {
            let expected = [(1_i16, 0_i8, None), (7, 1, None), (14, 2, Some(end))];
            for length in i16::MIN..=i16::MAX {
                let want = expected
                    .iter()
                    .find(|entry| entry.0 == length)
                    .map(|entry| (entry.1, entry.2));
                let actual = employment(length, end).map(|value| (value.kind, value.sign_at));
                assert_eq!(actual, want, "Laufzeit: {length}, Vertragsende: {end}");
            }
        }
    }
}
