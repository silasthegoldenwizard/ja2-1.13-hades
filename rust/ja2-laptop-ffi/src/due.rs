use ja2_core::laptop::due;

/// Gibt die Fälligkeitsstunde zurück.
#[no_mangle]
pub extern "C" fn ja2_laptop_due_hour(arrival: u32, network: u8, start: u32, delay: u32) -> u32 {
    due::due_hour(arrival, network != 0, start, delay)
}

/// Prüft, ob der Endtag erreicht ist.
#[no_mangle]
pub extern "C" fn ja2_laptop_due_day(end: i32, day: u32) -> u8 {
    u8::from(due::due_day(end, day))
}

/// Prüft die Fälligkeit mit oder ohne Vorlauf.
#[no_mangle]
pub extern "C" fn ja2_laptop_due_check(hour: u32, current: u32, soon: u8) -> u8 {
    u8::from(due::due_check(hour, current, soon != 0))
}
