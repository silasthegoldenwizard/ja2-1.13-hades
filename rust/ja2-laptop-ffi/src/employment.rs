//! C-ABI für die Vertragsberechnungen. Uhrzugriff und Änderungen bleiben im Host.

use ja2_core::laptop::employment;

/// Vertragsdaten und Anweisungen für den Host.
#[repr(C)]
pub struct Ja2LaptopEmployment {
    /// Vorgegebene Bindungsfrist bei einer Laufzeit von vierzehn Tagen.
    pub sign: i32,
    /// Vertragsart für einen Tag, eine Woche oder zwei Wochen.
    pub kind: i8,
    /// Eins, wenn der Host die aktuelle Uhrzeit lesen soll, sonst null.
    pub clock: u8,
    /// Eins, wenn der Host die Vertragsdaten übernehmen soll, sonst null.
    pub apply: u8,
    /// Für spätere Erweiterungen auf null gesetzt.
    pub reserved: u8,
}

/// Berechnet die erste Ankunft in vollen Minuten aus zwei Sekundenwerten.
#[no_mangle]
pub extern "C" fn ja2_laptop_first_arrival(start: u32, delay: u32) -> u32 {
    employment::first_arrival(start, delay)
}

/// Berechnet die Vertragsdauer. Jeder von null verschiedene Wert für `extra`
/// steht für einen zusätzlichen Tag.
#[no_mangle]
pub extern "C" fn ja2_laptop_contract_days(length: i32, extra: u8) -> u32 {
    employment::contract_days(length, extra != 0)
}

/// Berechnet das Vertragsende ohne Begrenzung des Stundenwerts.
#[no_mangle]
pub extern "C" fn ja2_laptop_contract_end(midnight: u32, hour: u32) -> i32 {
    employment::contract_end(midnight, hour)
}

/// Kodiert die Vertragsdaten, ohne die Uhr zu lesen oder Änderungen vorzunehmen.
#[no_mangle]
pub extern "C" fn ja2_laptop_employment(length: i16, end: i32) -> Ja2LaptopEmployment {
    match employment::employment(length, end) {
        Some(value) => Ja2LaptopEmployment {
            sign: value.sign_at.unwrap_or(0),
            kind: value.kind,
            clock: u8::from(value.sign_at.is_none()),
            apply: 1,
            reserved: 0,
        },
        None => Ja2LaptopEmployment {
            sign: 0,
            kind: 0,
            clock: 0,
            apply: 0,
            reserved: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn employment_has_the_c_layout() {
        assert_eq!(size_of::<Ja2LaptopEmployment>(), 8);
        assert_eq!(align_of::<Ja2LaptopEmployment>(), 4);
        assert_eq!(offset_of!(Ja2LaptopEmployment, sign), 0);
        assert_eq!(offset_of!(Ja2LaptopEmployment, kind), 4);
        assert_eq!(offset_of!(Ja2LaptopEmployment, clock), 5);
        assert_eq!(offset_of!(Ja2LaptopEmployment, apply), 6);
        assert_eq!(offset_of!(Ja2LaptopEmployment, reserved), 7);
    }

    #[test]
    fn scalar_exports_preserve_wrapping_and_conversion() {
        assert_eq!(ja2_laptop_first_arrival(u32::MAX, 60), 0);
        assert_eq!(ja2_laptop_first_arrival(u32::MAX, 61), 1);
        assert_eq!(ja2_laptop_contract_days(-1, 0), u32::MAX);
        for extra in 1..=u8::MAX {
            assert_eq!(ja2_laptop_contract_days(-1, extra), 0);
        }
        assert_eq!(ja2_laptop_contract_days(i32::MAX, 1), 0x8000_0000);
        assert_eq!(ja2_laptop_contract_end(u32::MAX, 1), 59);
        assert_eq!(ja2_laptop_contract_end(0, u32::MAX), -60);
    }

    #[test]
    fn employment_export_maps_flags_and_unused_fields() {
        let cases = [
            (1, i32::MAX, (0, 0, 1, 1, 0)),
            (7, i32::MIN, (0, 1, 1, 1, 0)),
            (14, i32::MIN, (i32::MIN, 2, 0, 1, 0)),
            (14, 0, (0, 2, 0, 1, 0)),
            (i16::MIN, 42, (0, 0, 0, 0, 0)),
            (0, 42, (0, 0, 0, 0, 0)),
            (i16::MAX, 42, (0, 0, 0, 0, 0)),
        ];

        for (length, end, expected) in cases {
            let value = ja2_laptop_employment(length, end);
            assert_eq!(
                (
                    value.sign,
                    value.kind,
                    value.clock,
                    value.apply,
                    value.reserved
                ),
                expected,
                "Laufzeit: {length}, Vertragsende: {end}"
            );
        }
    }
}
