//! C-Schnittstelle für die Laptop-Regeln.

use ja2_core::laptop::hiring;

/// Vertragsdaten mit `funded` als 0 oder 1.
#[repr(C)]
pub struct Ja2LaptopContract {
    pub days: i16,
    pub kind: u8,
    pub funded: u8,
}

/// Ankunftszeit relativ zur Mitternacht des gewählten Tages.
#[repr(C)]
pub struct Ja2LaptopArrival {
    pub offset: u16,
    pub tomorrow: u8,
    pub reserved: u8,
}

/// Buchungsdaten mit `separate` als 0 oder 1.
#[repr(C)]
pub struct Ja2LaptopBooking {
    pub fee: i32,
    pub deposit: i32,
    pub separate: u8,
    pub reserved: [u8; 3],
}

/// Liefert Vertragsdaten und Deckungsstatus.
#[no_mangle]
pub extern "C" fn ja2_laptop_contract(
    balance: i32,
    amount: i32,
    duration: u8,
) -> Ja2LaptopContract {
    let result = hiring::contract(balance, amount, duration);
    Ja2LaptopContract {
        days: result.days,
        kind: result.kind,
        funded: u8::from(result.funded),
    }
}

/// Liefert Tag und Minutenoffset. Der Aufrufer liest nur die gewählte Mitternacht.
#[no_mangle]
pub extern "C" fn ja2_laptop_arrival(hour: u32) -> Ja2LaptopArrival {
    let result = hiring::arrival(hour);
    Ja2LaptopArrival {
        offset: result.offset,
        tomorrow: u8::from(result.tomorrow),
        reserved: 0,
    }
}

/// Liefert 0 bei Fehlschlag, 1 beim Limit und sonst 2.
#[no_mangle]
pub extern "C" fn ja2_laptop_outcome(code: i8) -> u8 {
    match hiring::outcome(code) {
        hiring::Outcome::Failure => 0,
        hiring::Outcome::LimitReached => 1,
        hiring::Outcome::Continue => 2,
    }
}

/// Liefert Buchungsdaten, ohne Rückrufe auszuführen.
#[no_mangle]
pub extern "C" fn ja2_laptop_booking(amount: i32, deposit: u16, medical: i8) -> Ja2LaptopBooking {
    let result = hiring::booking(amount, deposit, medical);
    Ja2LaptopBooking {
        fee: result.fee,
        deposit: result.deposit,
        separate: u8::from(result.separate),
        reserved: [0; 3],
    }
}
