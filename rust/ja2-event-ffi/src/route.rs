use ja2_core::events::route;

/// Ergebnis eines Ereignisschritts für C.
#[repr(C)]
pub struct Ja2EventStep {
    /// Aktion des Ereignisschritts
    pub action: u32,
    /// Uhrzeit nach dem Schritt
    pub clock: u32,
    /// Verbleibende Zeit nach dem Schritt
    pub remaining: u32,
}

/// Ergebnis einer Löschentscheidung für C.
#[repr(C)]
pub struct Ja2EventRemoval {
    /// Aktion der Löschentscheidung
    pub action: u8,
    /// Flags nach der Löschentscheidung
    pub flags: u8,
}

/// Entscheidet über ein bereits fälliges Ereignis.
#[no_mangle]
pub extern "C" fn ja2_event_step(
    time: u32,
    clock: u32,
    remaining: u32,
    target: u8,
    has_next: u8,
    next: u32,
) -> Ja2EventStep {
    let result = route::step(
        time,
        clock,
        remaining,
        target != 0,
        (has_next != 0).then_some(next),
    );
    Ja2EventStep {
        action: result.action as u32,
        clock: result.clock,
        remaining: result.remaining,
    }
}

/// Addiert ohne Unterbrechung die verbleibende Zeit.
#[no_mangle]
pub extern "C" fn ja2_event_tail(clock: u32, remaining: u32, interrupt: u8) -> u32 {
    route::tail(clock, remaining, interrupt != 0)
}

/// Wählt Behalten, Löschen oder Vormerken.
#[no_mangle]
pub extern "C" fn ja2_event_remove(
    mode: u8,
    flags: u8,
    blocked: u8,
    id: u8,
    wanted: u8,
    param: u32,
    needle: u32,
) -> Ja2EventRemoval {
    let result = route::remove(mode, flags, blocked != 0, id, wanted, param, needle);
    Ja2EventRemoval {
        action: result.action as u8,
        flags: result.flags,
    }
}
