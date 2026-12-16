//! Entscheidungen des Hauptprogramms. Erst der erreichte Startabschnitt
//! legt fest, welche Ressourcen beim Verlassen freizugeben sind.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum MainAction {
    Invalid = 0,
    Usage,
    Validate,
    Confirm,
    Setup,
    Splash,
    Activate,
    Frame,
    Finish,
    Shutdown,
    Restore,
    Done,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MainCheckpoint {
    BeforeDirectoryChange,
    DirectoryChanged,
    CrashReporterInstalled,
    InitializationAttempted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MainExit {
    FrameLoopEnded,
    RuntimeError(MainCheckpoint),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MainRequest {
    OptionsParsed {
        help: bool,
    },
    ProfileValidated {
        check_profile: bool,
    },
    PlatformInitialized {
        is_english: bool,
    },
    FrameHead {
        running: bool,
    },
    AfterTry(MainExit),
    AfterShutdown {
        shutdown_failed: bool,
        prior_failed: bool,
    },
    AfterRestore {
        restore_failed: bool,
        prior_failed: bool,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MainDecision {
    pub action: MainAction,
    pub failed: bool,
}

pub fn decide_main(request: MainRequest) -> MainDecision {
    use MainAction::*;
    use MainCheckpoint::*;
    use MainRequest::*;

    let (action, failed) = match request {
        OptionsParsed { help } => (if help { Usage } else { Validate }, false),
        ProfileValidated { check_profile } => (if check_profile { Confirm } else { Setup }, false),
        PlatformInitialized { is_english } => (if is_english { Splash } else { Activate }, false),
        FrameHead { running } => (if running { Frame } else { Finish }, false),
        AfterTry(MainExit::FrameLoopEnded) => (Shutdown, false),
        AfterTry(MainExit::RuntimeError(checkpoint)) => {
            let action = match checkpoint {
                BeforeDirectoryChange => Done,
                DirectoryChanged | CrashReporterInstalled => Restore,
                InitializationAttempted => Shutdown,
            };
            (action, true)
        }
        AfterShutdown {
            shutdown_failed,
            prior_failed,
        } => (Restore, prior_failed || shutdown_failed),
        AfterRestore {
            restore_failed,
            prior_failed,
        } => (Done, prior_failed || restore_failed),
    };

    MainDecision { action, failed }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_and_frame_decisions() {
        use MainAction::*;
        use MainRequest::*;

        for (request, action) in [
            (OptionsParsed { help: true }, Usage),
            (OptionsParsed { help: false }, Validate),
            (
                ProfileValidated {
                    check_profile: true,
                },
                Confirm,
            ),
            (
                ProfileValidated {
                    check_profile: false,
                },
                Setup,
            ),
            (PlatformInitialized { is_english: true }, Splash),
            (PlatformInitialized { is_english: false }, Activate),
            (FrameHead { running: true }, Frame),
            (FrameHead { running: false }, Finish),
        ] {
            assert_eq!(
                decide_main(request),
                MainDecision {
                    action,
                    failed: false
                }
            );
        }
    }

    #[test]
    fn exit_decisions_follow_the_checkpoint() {
        use MainAction::*;
        use MainCheckpoint::*;
        use MainExit::*;

        for (exit, action, failed) in [
            (FrameLoopEnded, Shutdown, false),
            (RuntimeError(BeforeDirectoryChange), Done, true),
            (RuntimeError(DirectoryChanged), Restore, true),
            (RuntimeError(CrashReporterInstalled), Restore, true),
            (RuntimeError(InitializationAttempted), Shutdown, true),
        ] {
            assert_eq!(
                decide_main(MainRequest::AfterTry(exit)),
                MainDecision { action, failed },
            );
        }
    }

    #[test]
    fn cleanup_errors_are_sticky() {
        for (prior_failed, step_failed, failed) in [
            (false, false, false),
            (false, true, true),
            (true, false, true),
            (true, true, true),
        ] {
            let shutdown = MainRequest::AfterShutdown {
                shutdown_failed: step_failed,
                prior_failed,
            };
            let restore = MainRequest::AfterRestore {
                restore_failed: step_failed,
                prior_failed,
            };

            assert_eq!(
                decide_main(shutdown),
                MainDecision {
                    action: MainAction::Restore,
                    failed
                },
            );
            assert_eq!(
                decide_main(restore),
                MainDecision {
                    action: MainAction::Done,
                    failed
                },
            );
        }
    }
}
