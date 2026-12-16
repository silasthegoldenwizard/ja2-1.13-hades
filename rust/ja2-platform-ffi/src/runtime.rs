use ja2_core::platform::runtime::{decide_main, MainAction, MainCheckpoint, MainExit, MainRequest};

#[repr(C)]
pub struct Ja2MainStep {
    pub action: MainAction,
    pub failed: u8,
}

#[no_mangle]
pub extern "C" fn ja2_platform_main(phase: u8, value: u8, failed: u8) -> Ja2MainStep {
    let Some(request) = decode_request(phase, value, failed) else {
        return Ja2MainStep {
            action: MainAction::Invalid,
            failed: 0,
        };
    };
    let decision = decide_main(request);
    Ja2MainStep {
        action: decision.action,
        failed: u8::from(decision.failed),
    }
}

fn decode_bool(value: u8) -> Option<bool> {
    match value {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

fn decode_request(phase: u8, value: u8, failed: u8) -> Option<MainRequest> {
    use MainCheckpoint::*;
    use MainRequest::*;

    let prior_failed = decode_bool(failed)?;
    let request = match (phase, prior_failed) {
        (0, false) => OptionsParsed {
            help: decode_bool(value)?,
        },
        (1, false) => ProfileValidated {
            check_profile: decode_bool(value)?,
        },
        (2, false) => PlatformInitialized {
            is_english: decode_bool(value)?,
        },
        (3, false) => FrameHead {
            running: decode_bool(value)?,
        },
        (4, _) => {
            let checkpoint = match value {
                0 => BeforeDirectoryChange,
                1 => DirectoryChanged,
                2 => CrashReporterInstalled,
                3 => InitializationAttempted,
                _ => return None,
            };
            let exit = match (prior_failed, checkpoint) {
                (true, checkpoint) => MainExit::RuntimeError(checkpoint),
                (false, InitializationAttempted) => MainExit::FrameLoopEnded,
                (false, _) => return None,
            };
            AfterTry(exit)
        }
        (5, _) => AfterShutdown {
            shutdown_failed: decode_bool(value)?,
            prior_failed,
        },
        (6, _) => AfterRestore {
            restore_failed: decode_bool(value)?,
            prior_failed,
        },
        _ => return None,
    };
    Some(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(phase: u8, value: u8, failed: u8, expected: (MainAction, u8)) {
        let step = ja2_platform_main(phase, value, failed);
        assert_eq!(
            (step.action, step.failed),
            expected,
            "input: ({phase}, {value}, {failed})"
        );
    }

    #[test]
    fn maps_startup_frame_and_exit_inputs() {
        use MainAction::*;

        for (phase, value, failed, action) in [
            (0, 0, 0, Validate),
            (0, 1, 0, Usage),
            (1, 0, 0, Setup),
            (1, 1, 0, Confirm),
            (2, 0, 0, Activate),
            (2, 1, 0, Splash),
            (3, 0, 0, Finish),
            (3, 1, 0, Frame),
            (4, 0, 1, Done),
            (4, 1, 1, Restore),
            (4, 2, 1, Restore),
            (4, 3, 1, Shutdown),
            (4, 3, 0, Shutdown),
        ] {
            check(phase, value, failed, (action, failed));
        }
    }

    #[test]
    fn maps_cleanup_inputs() {
        for (phase, action) in [(5, MainAction::Restore), (6, MainAction::Done)] {
            for (value, prior_failed, failed) in [(0, 0, 0), (1, 0, 1), (0, 1, 1), (1, 1, 1)] {
                check(phase, value, prior_failed, (action, failed));
            }
        }
    }

    #[test]
    fn rejects_invalid_inputs() {
        let invalid = (MainAction::Invalid, 0);

        for phase in [0, 1, 2, 3, 5, 6] {
            check(phase, 2, 0, invalid);
            check(phase, 0, 255, invalid);
        }
        for phase in 0..=3 {
            check(phase, 0, 1, invalid);
            check(phase, 1, 1, invalid);
        }
        for (phase, value, failed) in [
            (4, 0, 0),
            (4, 1, 0),
            (4, 2, 0),
            (4, 4, 1),
            (4, 255, 1),
            (4, 3, 2),
            (7, 0, 0),
            (255, 0, 0),
        ] {
            check(phase, value, failed, invalid);
        }
    }
}
