//! SMK-Videoablauf mit Wertübergabe und genau einer Aktion pro Rückgabe.

use ja2_core::platform::smkplay::{self, SmkCloseStep, SmkFrameStep, SmkOpenStep, SmkSlotsStep};

#[no_mangle]
#[must_use]
pub extern "C" fn ja2_platform_smk_open(
    previous: u8,
    slot: u8,
    status: i8,
    micros: f64,
    auto_close: u8,
) -> SmkOpenStep {
    smkplay::open(previous, slot, status, micros, auto_close)
}

#[no_mangle]
#[must_use]
pub extern "C" fn ja2_platform_smk_slots(
    previous: u8,
    slot: u8,
    value: u8,
    status: i8,
    auto_close: u8,
    any: u8,
) -> SmkSlotsStep {
    smkplay::slots(previous, slot, value, status, auto_close, any)
}

#[no_mangle]
#[must_use]
pub extern "C" fn ja2_platform_smk_close(previous: u8, track: u8, value: u32) -> SmkCloseStep {
    smkplay::close(previous, track, value)
}

#[no_mangle]
#[must_use]
pub extern "C" fn ja2_platform_smk_frame(
    previous: u8,
    status: i8,
    now: u32,
    start: u32,
    frame: u32,
    target: u32,
) -> SmkFrameStep {
    smkplay::frame(previous, status, now, start, frame, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_und_slots_abi() -> Result<(), &'static str> {
        let open = ja2_platform_smk_open(4, 2, 0, 2_500.0, 7);
        let slots = ja2_platform_smk_slots(4, 3, 0, -1, 7, 9);
        (open == smkplay::open(4, 2, 0, 2_500.0, 7)
            && (open.action as u8, open.millis, open.slot, open.auto_close) == (5, 2.5, 2, 0)
            && slots == smkplay::slots(4, 3, 0, -1, 7, 9)
            && (slots.action as u8, slots.slot, slots.any) == (7, 3, 1))
            .then_some(())
            .ok_or("Open-/Slots-ABI")
    }

    #[test]
    fn close_und_frame_abi() -> Result<(), &'static str> {
        let close = ja2_platform_smk_close(1, 6, u32::MAX);
        let frame = ja2_platform_smk_frame(0, -1, 1, u32::MAX, 5, 8);
        (close == smkplay::close(1, 6, u32::MAX)
            && (close.action as u8, close.track) == (3, 6)
            && frame == smkplay::frame(0, -1, 1, u32::MAX, 5, 8)
            && (frame.action as u8, frame.value, frame.reserved) == (1, 2, [0; 3]))
            .then_some(())
            .ok_or("Close-/Frame-ABI")
    }
}
