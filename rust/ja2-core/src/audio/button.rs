// ja2_core/src/audio/button.rs
//! Pure value decisions for button audio.

/// A button event's audio decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Silent,
    InvalidEvent,
    Unbound,
    MissingSample,
    PlaySample(u32),
    PlayFile,
}

/// Resolves a direct scheme, applying screen overrides only to the generic one.
pub fn resolve_scheme(scheme: i8, screen: u32) -> Option<u32> {
    match scheme {
        1 => Some(match screen {
            4 | 11 | 15 | 17 | 18 => 7,
            10 => 8,
            16 | 9 | 5 | 19 => 5,
            21 => 3,
            _ => 1,
        }),
        0 | 2..=9 => Some(scheme as u32),
        _ => None,
    }
}

/// Selects audio without performing playback or changing state.
pub fn decide(
    scheme: u8,
    event: i32,
    sample_bound: bool,
    file_bound: bool,
    on: [u32; 8],
    off: [u32; 8],
) -> Decision {
    if !(2..=9).contains(&scheme) {
        return Decision::Silent;
    }

    match event {
        0 | 4 | 8 | 32 | 64 | 128 => Decision::Silent,
        16 if file_bound => Decision::PlayFile,
        16 => Decision::Unbound,
        1 | 2 if !sample_bound => Decision::Unbound,
        1 | 2 => {
            let samples = if event == 1 { on } else { off };
            match samples[usize::from(scheme - 2)] {
                u32::MAX => Decision::MissingSample,
                sample => Decision::PlaySample(sample),
            }
        }
        _ => Decision::InvalidEvent,
    }
}

/// Reports whether playback was submitted.
pub fn playback_submitted(playback: u32) -> bool {
    playback != u32::MAX
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheme_bounds_and_direct_schemes() {
        for scheme in [i8::MIN, -1, 10, i8::MAX] {
            assert_eq!(resolve_scheme(scheme, 4), None);
        }
        for scheme in [0, 2, 3, 4, 5, 6, 7, 8, 9] {
            assert_eq!(resolve_scheme(scheme, 4), Some(scheme as u32));
        }
    }

    #[test]
    fn generic_screen_mapping() {
        for (screen, expected) in [
            (4, 7),
            (11, 7),
            (15, 7),
            (17, 7),
            (18, 7),
            (10, 8),
            (16, 5),
            (9, 5),
            (5, 5),
            (19, 5),
            (21, 3),
            (0, 1),
            (20, 1),
            (u32::MAX, 1),
        ] {
            assert_eq!(resolve_scheme(1, screen), Some(expected));
        }
    }

    #[test]
    fn scheme_and_event_precedence() {
        let missing = [u32::MAX; 8];
        for scheme in [0, 1, 10, u8::MAX] {
            for event in [-1, 1, 16] {
                assert_eq!(
                    decide(scheme, event, false, false, missing, missing),
                    Decision::Silent
                );
            }
        }
        for (event, expected) in [
            (0, Decision::Silent),
            (4, Decision::Silent),
            (8, Decision::Silent),
            (32, Decision::Silent),
            (64, Decision::Silent),
            (128, Decision::Silent),
            (-1, Decision::InvalidEvent),
            (3, Decision::InvalidEvent),
            (17, Decision::InvalidEvent),
            (256, Decision::InvalidEvent),
            (1, Decision::Unbound),
            (2, Decision::Unbound),
            (16, Decision::Unbound),
        ] {
            assert_eq!(decide(2, event, false, false, missing, missing), expected);
        }
    }

    #[test]
    fn sample_index_extremes_and_independent_bindings() {
        let on = [0, 11, 12, 13, 14, 15, 16, 17];
        let off = [20, 21, 22, 23, 24, 25, 26, u32::MAX];
        for (scheme, event, expected) in [
            (2, 1, Decision::PlaySample(0)),
            (9, 1, Decision::PlaySample(17)),
            (2, 2, Decision::PlaySample(20)),
            (9, 2, Decision::MissingSample),
            (2, 16, Decision::Unbound),
        ] {
            assert_eq!(decide(scheme, event, true, false, on, off), expected);
        }
        assert_eq!(decide(2, 16, false, true, on, off), Decision::PlayFile);
        assert_eq!(decide(2, 1, false, true, on, off), Decision::Unbound);
    }

    #[test]
    fn playback_result_boundary() {
        assert!(!playback_submitted(u32::MAX));
        assert!(playback_submitted(u32::MAX - 1));
        assert!(playback_submitted(0));
    }
}
