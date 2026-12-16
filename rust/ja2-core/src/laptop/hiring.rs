//! Vertrags- und Buchungsregeln der Laptop-Simulation.

/// Vertragsdauer, Vertragsart und Deckung.
#[derive(Debug, PartialEq, Eq)]
pub struct Contract {
    pub days: i16,
    pub kind: u8,
    pub funded: bool,
}

/// Bestimmt die Vertragsdaten unabhängig von der Deckung.
pub fn contract(balance: i32, amount: i32, duration: u8) -> Contract {
    let (days, kind) = match duration {
        0 => (1, 0),
        1 => (7, 1),
        2 => (14, 2),
        _ => (0, 0),
    };
    Contract {
        days,
        kind,
        funded: balance >= amount,
    }
}

/// Ankunft in Minuten ab Mitternacht des gewählten Tages.
#[derive(Debug, PartialEq, Eq)]
pub struct Arrival {
    pub offset: u16,
    pub tomorrow: bool,
}

/// Wählt den Ankunftstermin, ohne die Uhr zu lesen.
pub fn arrival(hour: u32) -> Arrival {
    if hour > 13 {
        return Arrival {
            offset: 450,
            tomorrow: true,
        };
    }

    let offset = match hour + 6 {
        0..=7 => 450,
        8..=13 => 810,
        _ => 1170,
    };
    Arrival {
        offset,
        tomorrow: false,
    }
}

/// Bedeutung des Rückgabecodes.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Failure,
    LimitReached,
    Continue,
}

/// Wertet nur die beiden festgelegten Fehlercodes aus.
pub fn outcome(code: i8) -> Outcome {
    match code {
        -1 => Outcome::LimitReached,
        0 => Outcome::Failure,
        _ => Outcome::Continue,
    }
}

/// Buchungsbeträge und Kennzeichen für die separate Kaution.
#[derive(Debug, PartialEq, Eq)]
pub struct Booking {
    pub fee: i32,
    pub deposit: i32,
    pub separate: bool,
}

/// Berechnet die Beträge mit definiertem Überlaufverhalten.
pub fn booking(amount: i32, deposit: u16, medical: i8) -> Booking {
    let deposit = i32::from(deposit);
    Booking {
        fee: amount.wrapping_sub(deposit).wrapping_neg(),
        deposit: -deposit,
        separate: medical != 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_duration_and_signed_funding() {
        for (duration, days, kind) in [(0, 1, 0), (1, 7, 1), (2, 14, 2), (3, 0, 0), (255, 0, 0)] {
            assert_eq!(
                contract(-5, -5, duration),
                Contract {
                    days,
                    kind,
                    funded: true
                }
            );
            assert_eq!(
                contract(-6, -5, duration),
                Contract {
                    days,
                    kind,
                    funded: false
                }
            );
        }
        assert!(contract(i32::MAX, i32::MIN, 0).funded);
        assert!(!contract(i32::MIN, i32::MAX, 0).funded);
    }

    #[test]
    fn arrival_endpoints_and_rollover() {
        for (hour, offset, tomorrow) in [
            (0, 450, false),
            (1, 450, false),
            (2, 810, false),
            (7, 810, false),
            (8, 1170, false),
            (13, 1170, false),
            (14, 450, true),
            (u32::MAX, 450, true),
        ] {
            assert_eq!(arrival(hour), Arrival { offset, tomorrow });
        }
    }

    #[test]
    fn outcome_includes_unknown_negative_codes() {
        for code in i8::MIN..=i8::MAX {
            let expected = if code == -1 {
                Outcome::LimitReached
            } else if code == 0 {
                Outcome::Failure
            } else {
                Outcome::Continue
            };
            assert_eq!(outcome(code), expected);
        }
    }

    #[test]
    fn booking_signed_arithmetic_and_wrapping() {
        for (amount, deposit, medical, fee, debit, separate) in [
            (100, 30, 0, -70, -30, false),
            (10, 30, 1, 20, -30, true),
            (-5, 30, -1, 35, -30, true),
            (100, 0, -1, -100, 0, true),
            (i32::MIN, 0, 0, i32::MIN, 0, false),
            (i32::MIN, 1, 0, -i32::MAX, -1, false),
            (i32::MAX, u16::MAX, 0, -2_147_418_112, -65_535, false),
        ] {
            assert_eq!(
                booking(amount, deposit, medical),
                Booking {
                    fee,
                    deposit: debit,
                    separate
                }
            );
        }
    }
}
