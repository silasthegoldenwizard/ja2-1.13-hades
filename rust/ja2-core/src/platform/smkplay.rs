//! Steuerung der vier SMK-Videoplätze, des Bildfortschritts und der Tonfreigabe.

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmkOpenAction {
    Begin = 0,
    Check,
    Read,
    Open,
    Timing,
    Decode,
    Enable,
    First,
    Clock,
    Start,
    Success,
    Full,
    NoDecoder,
    NoTiming,
    NoVideo,
    Close,
    End,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmkOpenStep {
    pub millis: f64,
    pub action: SmkOpenAction,
    pub slot: u8,
    pub auto_close: u8,
    pub reserved: [u8; 5],
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmkSlotsAction {
    Poll = 0,
    Init,
    Shutdown,
    Check,
    Advance,
    Blit,
    Stop,
    Close,
    Reset,
    Release,
    End,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmkSlotsStep {
    pub action: SmkSlotsAction,
    pub slot: u8,
    pub any: u8,
    pub reserved: u8,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmkCloseAction {
    Begin = 0,
    Check,
    Stop,
    Clear,
    Decoder,
    End,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmkCloseStep {
    pub action: SmkCloseAction,
    pub track: u8,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmkFrameAction {
    Begin = 0,
    Time,
    Next,
    End,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmkFrameStep {
    pub value: u32,
    pub action: SmkFrameAction,
    pub reserved: [u8; 3],
}

const SLOT_COUNT: u8 = 4;
const TRACK_COUNT: u8 = 7;

fn open_step(action: SmkOpenAction, slot: u8) -> SmkOpenStep {
    SmkOpenStep {
        millis: 0.0,
        action,
        slot,
        auto_close: 0,
        reserved: [0; 5],
    }
}

#[must_use]
pub fn open(previous: u8, slot: u8, status: i8, micros: f64, auto_close: u8) -> SmkOpenStep {
    use SmkOpenAction as A;

    if previous == A::Begin as u8 {
        return open_step(A::Check, 0);
    }
    if slot >= SLOT_COUNT {
        return open_step(A::End, 0);
    }

    match previous {
        p if p == A::Check as u8 => {
            if status != 0 {
                open_step(A::Read, slot)
            } else if slot + 1 < SLOT_COUNT {
                open_step(A::Check, slot + 1)
            } else {
                open_step(A::Full, 0)
            }
        }
        p if p == A::Read as u8 && status != 0 => open_step(A::Open, slot),
        p if p == A::Open as u8 => {
            let action = if status != 0 { A::Timing } else { A::NoDecoder };
            open_step(action, slot)
        }
        p if p == A::Timing as u8 => {
            // NaN ist wie in C++ nicht kleiner oder gleich null.
            if status < 0 || micros <= 0.0 {
                open_step(A::NoTiming, slot)
            } else {
                SmkOpenStep {
                    millis: micros / 1000.0,
                    ..open_step(A::Decode, slot)
                }
            }
        }
        p if p == A::Decode as u8 => open_step(A::Enable, slot),
        p if p == A::Enable as u8 => {
            let action = if status < 0 { A::NoVideo } else { A::First };
            open_step(action, slot)
        }
        p if p == A::First as u8 => open_step(A::Clock, slot),
        p if p == A::Clock as u8 => open_step(A::Start, slot),
        p if p == A::Start as u8 => SmkOpenStep {
            auto_close: u8::from(auto_close != 0),
            ..open_step(A::Success, slot)
        },
        p if p == A::NoTiming as u8 || p == A::NoVideo as u8 => open_step(A::Close, slot),
        _ => open_step(A::End, 0),
    }
}

fn slots_step(action: SmkSlotsAction, slot: u8, any: u8) -> SmkSlotsStep {
    SmkSlotsStep {
        action,
        slot,
        any,
        reserved: 0,
    }
}

// Nur mit bereits geprüftem Slot aufrufen.
fn next_slot(action: SmkSlotsAction, slot: u8, any: u8) -> SmkSlotsStep {
    if slot + 1 < SLOT_COUNT {
        slots_step(action, slot + 1, any)
    } else {
        slots_step(SmkSlotsAction::End, 0, any)
    }
}

#[must_use]
pub fn slots(
    previous: u8,
    slot: u8,
    value: u8,
    status: i8,
    auto_close: u8,
    any: u8,
) -> SmkSlotsStep {
    use SmkSlotsAction as A;

    match previous {
        p if p == A::Poll as u8 => return slots_step(A::Check, 0, 0),
        p if p == A::Init as u8 => return slots_step(A::Reset, 0, 0),
        p if p == A::Shutdown as u8 => return slots_step(A::Release, 0, 0),
        _ => {}
    }
    if slot >= SLOT_COUNT {
        return slots_step(A::End, 0, 0);
    }

    let any = u8::from(any != 0);
    match previous {
        p if p == A::Reset as u8 => next_slot(A::Reset, slot, 0),
        p if p == A::Release as u8 => next_slot(A::Release, slot, 0),
        p if p == A::Check as u8 && value != 0 => slots_step(A::Advance, slot, any),
        p if p == A::Advance as u8 => {
            if status == 0 || status == -1 {
                let action = if auto_close != 0 { A::Close } else { A::Stop };
                slots_step(action, slot, any)
            } else {
                slots_step(A::Blit, slot, 1)
            }
        }
        p if p == A::Blit as u8 => next_slot(A::Check, slot, 1),
        p if p == A::Check as u8 || p == A::Stop as u8 || p == A::Close as u8 => {
            next_slot(A::Check, slot, any)
        }
        _ => slots_step(A::End, 0, 0),
    }
}

#[must_use]
pub fn close(previous: u8, track: u8, value: u32) -> SmkCloseStep {
    use SmkCloseAction as A;

    let (action, track) = match previous {
        p if p == A::Begin as u8 && value != 0 => (A::Check, 0),
        _ if track >= TRACK_COUNT => (A::End, 0),
        p if p == A::Check as u8 => {
            let action = if value == u32::MAX { A::Clear } else { A::Stop };
            (action, track)
        }
        p if p == A::Stop as u8 => (A::Clear, track),
        p if p == A::Clear as u8 && track + 1 < TRACK_COUNT => (A::Check, track + 1),
        p if p == A::Clear as u8 => (A::Decoder, 0),
        _ => (A::End, 0),
    };

    SmkCloseStep { action, track }
}

#[must_use]
pub fn frame(
    previous: u8,
    status: i8,
    now: u32,
    start: u32,
    frame: u32,
    target: u32,
) -> SmkFrameStep {
    use SmkFrameAction as A;

    // Die Umrechnung in das Zielbild bleibt beim Aufrufer.
    let (action, value) = match previous {
        p if p == A::Begin as u8 => (A::Time, now.wrapping_sub(start)),
        p if (p == A::Time as u8 || p == A::Next as u8)
            && status != 0
            && status != -1
            && frame != target =>
        {
            (A::Next, frame.wrapping_add(1))
        }
        _ => (A::End, 0),
    };

    SmkFrameStep {
        value,
        action,
        reserved: [0; 3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(condition: bool, message: &'static str) -> Result<(), &'static str> {
        condition.then_some(()).ok_or(message)
    }

    #[test]
    fn poll_durchlaeuft_vier_slots() -> Result<(), &'static str> {
        use SmkSlotsAction as A;

        let mut step = slots(A::Poll as u8, 255, 0, 0, 0, 255);
        check(
            step == slots_step(A::Check, 0, 0),
            "Poll beginnt bei Slot 0",
        )?;

        for (value, status, auto_close, expected) in [
            (1, 0, 0, slots_step(A::Advance, 0, 0)),
            (0, 2, 0, slots_step(A::Blit, 0, 1)),
            (0, 0, 0, slots_step(A::Check, 1, 1)),
            (0, 0, 0, slots_step(A::Check, 2, 1)),
            (1, 0, 0, slots_step(A::Advance, 2, 1)),
            (0, 0, 0, slots_step(A::Stop, 2, 1)),
            (0, 0, 0, slots_step(A::Check, 3, 1)),
            (1, 0, 0, slots_step(A::Advance, 3, 1)),
            (0, -1, 9, slots_step(A::Close, 3, 1)),
            (0, 0, 0, slots_step(A::End, 0, 1)),
        ] {
            step = slots(
                step.action as u8,
                step.slot,
                value,
                status,
                auto_close,
                step.any,
            );
            check(step == expected, "Unerwarteter Auftrag im Poll-Ablauf")?;
        }

        check(
            slots(A::Blit as u8, 3, 0, 0, 0, 0) == slots_step(A::End, 0, 1)
                && slots(A::Stop as u8, 3, 0, 0, 0, 19) == slots_step(A::End, 0, 1),
            "Blit setzt any, Stop normalisiert any",
        )
    }

    #[test]
    fn reset_und_freigabe_durchlaufen_alle_slots() -> Result<(), &'static str> {
        use SmkSlotsAction as A;

        for (entry, action) in [(A::Init, A::Reset), (A::Shutdown, A::Release)] {
            let mut step = slots(entry as u8, 255, 0, 0, 0, 9);
            for slot in 0..SLOT_COUNT {
                check(
                    step == slots_step(action, slot, 0),
                    "Reset-/Release-Auftrag",
                )?;
                step = slots(step.action as u8, step.slot, 0, 0, 0, 9);
            }
            check(step == slots_step(A::End, 0, 0), "Ende nach vier Slots")?;
        }
        Ok(())
    }

    #[test]
    fn oeffnen_und_decoderfehler() -> Result<(), &'static str> {
        use SmkOpenAction as A;

        let mut step = open(A::Begin as u8, 255, 0, 0.0, 9);
        for slot in 0..SLOT_COUNT {
            check(step == open_step(A::Check, slot), "Suche nach freiem Slot")?;
            step = open(step.action as u8, step.slot, 0, 0.0, 9);
        }
        check(step == open_step(A::Full, 0), "Alle Slots belegt")?;

        for (previous, status, expected, expected_slot) in [
            (A::Check, 1, A::Read, 2),
            (A::Read, 0, A::End, 0),
            (A::Read, 1, A::Open, 2),
            (A::Open, 0, A::NoDecoder, 2),
            (A::NoDecoder, 0, A::End, 0),
            (A::Open, 1, A::Timing, 2),
            (A::Timing, -1, A::NoTiming, 2),
            (A::NoTiming, 0, A::Close, 2),
            (A::Decode, 0, A::Enable, 2),
            (A::Enable, -1, A::NoVideo, 2),
            (A::NoVideo, 0, A::Close, 2),
            (A::Close, 0, A::End, 0),
            (A::Enable, 0, A::First, 2),
            (A::First, 0, A::Clock, 2),
            (A::Clock, 0, A::Start, 2),
        ] {
            check(
                open(previous as u8, 2, status, 1_000.0, 9) == open_step(expected, expected_slot),
                "Unerwarteter Auftrag beim Öffnen",
            )?;
        }

        check(
            open(A::Start as u8, 2, 0, 0.0, 9)
                == (SmkOpenStep {
                    auto_close: 1,
                    ..open_step(A::Success, 2)
                })
                && open(A::Start as u8, 2, 0, 0.0, 0) == open_step(A::Success, 2),
            "Nur Success gibt auto_close zurück",
        )
    }

    #[test]
    fn timing_floatgrenzen() -> Result<(), &'static str> {
        use SmkOpenAction as A;

        for micros in [0.0, -0.0, -1.0, f64::NEG_INFINITY] {
            check(
                open(A::Timing as u8, 1, 0, micros, 0) == open_step(A::NoTiming, 1),
                "Nichtpositive Zeit ist ungültig",
            )?;
        }

        for (micros, millis) in [
            (f64::from_bits(1), 0.0),
            (2_500.0, 2.5),
            (f64::INFINITY, f64::INFINITY),
        ] {
            check(
                open(A::Timing as u8, 1, 0, micros, 0)
                    == (SmkOpenStep {
                        millis,
                        ..open_step(A::Decode, 1)
                    }),
                "Positive Zeit wird in Millisekunden umgerechnet",
            )?;
        }

        let nan_step = open(A::Timing as u8, 1, 0, f64::NAN, 0);
        check(
            nan_step.action == A::Decode
                && nan_step.millis.is_nan()
                && open(A::Timing as u8, 1, -1, f64::NAN, 0) == open_step(A::NoTiming, 1),
            "NaN lässt Decode zu, negativer Status nicht",
        )
    }

    #[test]
    fn schliessen_stoppt_vor_dem_leeren() -> Result<(), &'static str> {
        use SmkCloseAction as A;

        let end = SmkCloseStep {
            action: A::End,
            track: 0,
        };
        check(close(A::Begin as u8, 255, 0) == end, "Kein Decoder")?;
        let mut step = close(A::Begin as u8, 255, 1);
        for track in 0..TRACK_COUNT {
            check(
                step == (SmkCloseStep {
                    action: A::Check,
                    track,
                }),
                "Spur prüfen",
            )?;
            let value = if track == 0 { 0 } else { u32::MAX };
            step = close(step.action as u8, step.track, value);
            if track == 0 {
                check(
                    step == (SmkCloseStep {
                        action: A::Stop,
                        track,
                    }),
                    "Sound stoppen",
                )?;
                step = close(step.action as u8, step.track, u32::MAX);
            }
            check(
                step == (SmkCloseStep {
                    action: A::Clear,
                    track,
                }),
                "Spur leeren",
            )?;
            step = close(step.action as u8, step.track, 0);
        }
        check(
            step == (SmkCloseStep {
                action: A::Decoder,
                track: 0,
            }) && close(step.action as u8, step.track, 0) == end,
            "Decoder erst nach allen Tonspuren freigeben",
        )
    }

    #[test]
    fn frame_wrap_und_ende() -> Result<(), &'static str> {
        use SmkFrameAction as A;

        let time = frame(A::Begin as u8, 0, 1, u32::MAX, 0, 0);
        check(
            time == (SmkFrameStep {
                value: 2,
                action: A::Time,
                reserved: [0; 3],
            }),
            "Zeitdifferenz mit Überlauf",
        )?;
        let next = frame(time.action as u8, 1, 0, 0, u32::MAX, 0);
        check(
            next == (SmkFrameStep {
                value: 0,
                action: A::Next,
                reserved: [0; 3],
            }),
            "Framezähler mit Überlauf",
        )?;
        let end = SmkFrameStep {
            value: 0,
            action: A::End,
            reserved: [0; 3],
        };
        check(
            frame(next.action as u8, 1, 0, 0, next.value, 0) == end
                && frame(A::Next as u8, 0, 0, 0, 1, 2) == end
                && frame(A::Time as u8, -1, 0, 0, 1, 2) == end,
            "Zielframe erreicht oder Decoder am Ende",
        )
    }

    #[test]
    fn ungueltige_rohwerte_ergeben_nullfelder() -> Result<(), &'static str> {
        let open_end = open_step(SmkOpenAction::End, 0);
        for previous in [
            SmkOpenAction::Check as u8,
            SmkOpenAction::Start as u8,
            SmkOpenAction::NoTiming as u8,
            SmkOpenAction::NoVideo as u8,
        ] {
            check(
                open(previous, 4, 1, 1.0, 1) == open_end,
                "Ungültiger Open-Slot",
            )?;
        }
        let slots_end = slots_step(SmkSlotsAction::End, 0, 0);
        for previous in SmkSlotsAction::Check as u8..=SmkSlotsAction::Release as u8 {
            check(
                slots(previous, 4, 1, 1, 1, 1) == slots_end,
                "Ungültiger Poll-Slot",
            )?;
        }
        let close_end = SmkCloseStep {
            action: SmkCloseAction::End,
            track: 0,
        };
        for previous in SmkCloseAction::Check as u8..=SmkCloseAction::Clear as u8 {
            check(close(previous, 7, 1) == close_end, "Ungültige Tonspur")?;
        }
        check(
            open(255, 0, 1, 1.0, 1) == open_end
                && slots(255, 0, 1, 1, 1, 1) == slots_end
                && close(255, 0, 1) == close_end
                && frame(255, 1, 5, 1, 1, 2)
                    == (SmkFrameStep {
                        value: 0,
                        action: SmkFrameAction::End,
                        reserved: [0; 3],
                    }),
            "Unbekannte Aktionen ergeben End ohne Nutzdaten",
        )
    }
}
