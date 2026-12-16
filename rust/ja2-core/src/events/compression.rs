//! Reine Entscheidungen zur Zeitkompression; der Host führt Aktionen aus.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeCommand {
    Toggle,
    Higher,
    Lower,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeAction {
    Start,
    Stop,
    Increase,
    Decrease,
    Set5Min,
    ExplainIfBlocked,
}

/// Bei `ExplainIfBlocked` fragt der Host nach Erlaubnis und erklärt nur eine Ablehnung.
pub fn time_request(command: TimeCommand, running: bool) -> TimeAction {
    match (command, running) {
        (TimeCommand::Toggle, false) => TimeAction::Start,
        (TimeCommand::Toggle, true) => TimeAction::Stop,
        (TimeCommand::Higher, true) => TimeAction::Increase,
        (TimeCommand::Higher, false) => TimeAction::Set5Min,
        (TimeCommand::Lower, true) => TimeAction::Decrease,
        (TimeCommand::Lower, false) => TimeAction::ExplainIfBlocked,
    }
}

/// Jede Phase erhält nur die Werte, die sie für ihre Entscheidung braucht.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Beginning { on: bool, paused: bool },
    AfterResume { paused: bool },
    AfterPermission { permitted: bool, mode: i32 },
    AfterIncrease,
    AfterApplyingCurrent { occurred: bool },
    Stopping { on: bool },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Done,
    Resume,
    Ask,
    Explain,
    Increase,
    ApplyCurrent,
    MarkFirst,
    ApplyZero,
}

/// Nach einem Callback ruft der Host die nächste Phase mit frischen Werten auf.
pub fn decide(stage: Stage) -> Action {
    match stage {
        Stage::Beginning { on: true, .. } | Stage::AfterResume { paused: true } => Action::Done,
        Stage::Beginning {
            on: false,
            paused: true,
        } => Action::Resume,
        Stage::Beginning {
            on: false,
            paused: false,
        }
        | Stage::AfterResume { paused: false } => Action::Ask,
        Stage::AfterPermission {
            permitted: false, ..
        } => Action::Explain,
        Stage::AfterPermission { mode, .. } if mode <= 1 => Action::Increase,
        Stage::AfterPermission { .. } | Stage::AfterIncrease => Action::ApplyCurrent,
        Stage::AfterApplyingCurrent { occurred: true } | Stage::Stopping { on: false } => {
            Action::Done
        }
        Stage::AfterApplyingCurrent { occurred: false } => Action::MarkFirst,
        Stage::Stopping { on: true } => Action::ApplyZero,
    }
}

#[cfg(test)]
mod tests {
    use super::{decide, time_request, Action, Stage, TimeAction, TimeCommand};

    #[test]
    fn requests() {
        use TimeAction::{Decrease, ExplainIfBlocked, Increase, Set5Min, Start, Stop};
        use TimeCommand::{Higher, Lower, Toggle};
        for (command, running, expected) in [
            (Toggle, false, Start),
            (Toggle, true, Stop),
            (Higher, false, Set5Min),
            (Higher, true, Increase),
            (Lower, false, ExplainIfBlocked),
            (Lower, true, Decrease),
        ] {
            assert_eq!(time_request(command, running), expected);
        }
    }

    #[test]
    fn transitions() {
        use Action::{ApplyCurrent, ApplyZero, Ask, Done, MarkFirst, Resume};
        use Stage::{AfterApplyingCurrent, AfterIncrease, AfterResume, Beginning, Stopping};
        for (stage, expected) in [
            (
                Beginning {
                    on: true,
                    paused: true,
                },
                Done,
            ),
            (
                Beginning {
                    on: true,
                    paused: false,
                },
                Done,
            ),
            (
                Beginning {
                    on: false,
                    paused: true,
                },
                Resume,
            ),
            (
                Beginning {
                    on: false,
                    paused: false,
                },
                Ask,
            ),
            (AfterResume { paused: true }, Done),
            (AfterResume { paused: false }, Ask),
            (AfterIncrease, ApplyCurrent),
            (AfterApplyingCurrent { occurred: false }, MarkFirst),
            (AfterApplyingCurrent { occurred: true }, Done),
            (Stopping { on: false }, Done),
            (Stopping { on: true }, ApplyZero),
        ] {
            assert_eq!(decide(stage), expected, "{stage:?}");
        }
    }

    #[test]
    fn permission_and_mode_boundaries() {
        for (mode, expected) in [
            (i32::MIN, Action::Increase),
            (-1, Action::Increase),
            (0, Action::Increase),
            (1, Action::Increase),
            (2, Action::ApplyCurrent),
            (i32::MAX, Action::ApplyCurrent),
        ] {
            assert_eq!(
                decide(Stage::AfterPermission {
                    permitted: true,
                    mode
                }),
                expected
            );
            assert_eq!(
                decide(Stage::AfterPermission {
                    permitted: false,
                    mode
                }),
                Action::Explain
            );
        }
    }
}
