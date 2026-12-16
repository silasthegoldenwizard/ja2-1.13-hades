use ja2_core::events::advance;

/// Werte vor der Ereignisabfrage.
#[repr(C)]
pub struct Ja2EventBegin {
    pub direct: u32,
    pub query: u32,
    pub poll: u32,
}

/// Werte nach den Rückrufen.
#[repr(C)]
pub struct Ja2EventCommit {
    pub clock: u32,
    pub backwards: u32,
    pub clear: u32,
}

/// Bereitet den Zeitschritt vor.
#[no_mangle]
pub extern "C" fn ja2_event_begin(clock: u32, rate: u32, last: u32, mode: u8) -> Ja2EventBegin {
    let plan = advance::begin(clock, rate, last, mode);
    Ja2EventBegin {
        direct: plan.direct,
        query: plan.query,
        poll: u32::from(plan.poll),
    }
}

/// Begrenzt die Uhr nach unten.
#[no_mangle]
pub extern "C" fn ja2_event_commit(
    current: u32,
    previous: u32,
    reset: u8,
    occupied: u8,
) -> Ja2EventCommit {
    let commit = advance::finish(current, previous, reset != 0, occupied != 0);
    Ja2EventCommit {
        clock: commit.clock,
        backwards: u32::from(commit.backwards),
        clear: u32::from(commit.clear),
    }
}

/// Berechnet die Sekunden bis morgen um 08 Uhr 15.
#[no_mangle]
pub extern "C" fn ja2_event_tomorrow(day: u32, clock: u32) -> u32 {
    advance::tomorrow(day, clock)
}
