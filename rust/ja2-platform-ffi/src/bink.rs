//! Bink-ABI mit reiner Wertübergabe. Seiteneffekte bleiben in C++.

use ja2_core::platform::bink::{self, BinkRead, BinkStart, BinkState, BinkStep};

#[no_mangle]
#[must_use]
pub extern "C" fn ja2_platform_bink_slot(open: u8) -> u8 {
    bink::slot(open)
}

#[no_mangle]
#[must_use]
pub extern "C" fn ja2_platform_bink_read(has_frame: u8, eof: u8, error: u8) -> BinkRead {
    bink::read(has_frame, eof, error)
}

#[no_mangle]
#[must_use]
pub extern "C" fn ja2_platform_bink_start(
    flags: u32,
    top: u32,
    screen_height: u32,
    video_height: u32,
) -> BinkStart {
    bink::start(flags, top, screen_height, video_height)
}

#[no_mangle]
#[must_use]
pub extern "C" fn ja2_platform_bink_poll(previous: u8, result: u8, state: BinkState) -> BinkStep {
    bink::poll(previous, result, state)
}
