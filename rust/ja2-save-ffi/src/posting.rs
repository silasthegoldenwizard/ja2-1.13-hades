use ja2_core::save::posting;

/// Buchungsergebnis für die C-Schnittstelle.
#[repr(C)]
pub struct Ja2SavePosting {
    /// Neuer Kontostand.
    pub balance: i32,
    /// Profilkosten modulo 2³².
    pub cost: u32,
    /// Eins bei Profilerfassung, sonst null.
    pub track: u8,
    /// Kategorie des Buchungscodes.
    pub category: u8,
    /// Reserviert; immer null.
    pub reserved: u16,
}

/// Kontostand im Speicherformat.
#[repr(C)]
pub struct Ja2SaveCash {
    /// Vier Little-Endian-Bytes.
    pub bytes: [u8; 4],
}

/// Berechnet das Ergebnis einer Buchung.
#[no_mangle]
pub extern "C" fn ja2_save_posting(balance: i32, amount: i32, code: u8) -> Ja2SavePosting {
    let result = posting::posting(balance, amount, code);
    Ja2SavePosting {
        balance: result.balance,
        cost: result.cost,
        track: u8::from(result.track),
        category: result.category,
        reserved: 0,
    }
}

/// Kodiert den Kontostand für die Datei.
#[no_mangle]
pub extern "C" fn ja2_save_cash_pack(balance: i32) -> Ja2SaveCash {
    Ja2SaveCash {
        bytes: posting::pack(balance),
    }
}

/// Dekodiert den Kontostand aus allen vier Bytes.
#[no_mangle]
pub extern "C" fn ja2_save_cash_unpack(cash: Ja2SaveCash) -> i32 {
    posting::unpack(cash.bytes)
}
