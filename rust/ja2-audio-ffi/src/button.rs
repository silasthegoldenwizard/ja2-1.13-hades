// ja2_audio_ffi/src/button.rs
//! By-value C ABI for button audio decisions.

use ja2_core::audio::button::{self, Decision};

/// On and off samples for schemes 2 through 9, in order.
#[repr(C)]
pub struct Ja2AudioPairs {
    pub on: [u32; 8],
    pub off: [u32; 8],
}

/// Numeric action and sample ID; the sample is `u32::MAX` unless played.
#[repr(C)]
pub struct Ja2AudioRequest {
    pub action: u32,
    pub sample: u32,
}

/// Resolves the scheme, or returns `u32::MAX` to ignore it.
#[no_mangle]
pub extern "C" fn ja2_audio_scheme(scheme: i8, screen: u32) -> u32 {
    button::resolve_scheme(scheme, screen).unwrap_or(u32::MAX)
}

/// Selects a request for the caller to handle.
#[no_mangle]
pub extern "C" fn ja2_audio_button(
    scheme: u8,
    event: i32,
    sample_bound: u8,
    file_bound: u8,
    samples: Ja2AudioPairs,
) -> Ja2AudioRequest {
    let decision = button::decide(
        scheme,
        event,
        sample_bound != 0,
        file_bound != 0,
        samples.on,
        samples.off,
    );
    let (action, sample) = match decision {
        Decision::Silent => (0, u32::MAX),
        Decision::InvalidEvent => (2, u32::MAX),
        Decision::Unbound => (3, u32::MAX),
        Decision::MissingSample => (4, u32::MAX),
        Decision::PlaySample(sample) => (8, sample),
        Decision::PlayFile => (9, u32::MAX),
    };
    Ja2AudioRequest { action, sample }
}

/// Translates the caller's playback result to Failed (6) or Submitted (7).
#[no_mangle]
pub extern "C" fn ja2_audio_button_result(playback: u32) -> u32 {
    if button::playback_submitted(playback) {
        7
    } else {
        6
    }
}
