//! Übersetzt die Legacy-ABI in typisierte Entscheidungen.

use ja2_core::events::compression::{self, Action, Stage, TimeAction, TimeCommand};

#[no_mangle]
pub extern "C" fn ja2_event_time_request(command: u8, running: u8) -> u8 {
    let command = match command {
        0 => TimeCommand::Toggle,
        1 => TimeCommand::Higher,
        2 => TimeCommand::Lower,
        _ => return 0,
    };
    match compression::time_request(command, running != 0) {
        TimeAction::Start => 1,
        TimeAction::Stop => 2,
        TimeAction::Increase => 3,
        TimeAction::Decrease => 4,
        TimeAction::Set5Min => 5,
        TimeAction::ExplainIfBlocked => 6,
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_compression(
    stage: u8,
    on: u8,
    paused: u8,
    permitted: u8,
    occurred: u8,
    mode: i32,
) -> u8 {
    let stage = match stage {
        0 => Stage::Beginning {
            on: on != 0,
            paused: paused != 0,
        },
        1 => Stage::AfterResume {
            paused: paused != 0,
        },
        2 => Stage::AfterPermission {
            permitted: permitted != 0,
            mode,
        },
        3 => Stage::AfterIncrease,
        4 => Stage::AfterApplyingCurrent {
            occurred: occurred != 0,
        },
        5 => Stage::Stopping { on: on != 0 },
        _ => return 0,
    };
    match compression::decide(stage) {
        Action::Done => 0,
        Action::Resume => 1,
        Action::Ask => 2,
        Action::Explain => 3,
        Action::Increase => 4,
        Action::ApplyCurrent => 5,
        Action::MarkFirst => 6,
        Action::ApplyZero => 7,
    }
}

#[cfg(test)]
mod tests {
    use super::{ja2_event_compression as compress, ja2_event_time_request as request};

    #[test]
    fn request_codes() {
        for (command, stopped, running) in [(0, 1, 2), (1, 5, 3), (2, 6, 4)] {
            assert_eq!(request(command, 0), stopped);
            for flag in 1..=u8::MAX {
                assert_eq!(request(command, flag), running);
            }
        }
        for command in 3..=u8::MAX {
            assert_eq!(request(command, 0), 0);
            assert_eq!(request(command, 255), 0);
        }
    }

    #[test]
    fn compression_codes_and_ignored_inputs() {
        for (stage, on, paused, permitted, occurred, mode, expected) in [
            (0, 0, 9, 0, 7, -1, 1),
            (1, 8, 0, 6, 0, 2, 2), // Nach Resume haben sich Werte geändert.
            (1, 8, 9, 6, 7, 2, 0),
            (0, 8, 9, 0, 7, -1, 0),
            (0, 0, 0, 0, 7, -1, 2),
            (2, 8, 9, 0, 7, 2, 3),
            (2, 8, 9, 6, 7, 1, 4),
            (2, 8, 9, 6, 7, 2, 5),
            (3, 0, 9, 0, 7, i32::MIN, 5),
            (4, 8, 9, 0, 0, -1, 6),
            (4, 0, 0, 6, 7, 2, 0),
            (5, 8, 9, 0, 7, -1, 7),
            (5, 0, 9, 6, 7, 2, 0),
        ] {
            assert_eq!(
                compress(stage, on, paused, permitted, occurred, mode),
                expected
            );
        }
        for stage in 6..=u8::MAX {
            assert_eq!(compress(stage, 8, 9, 6, 7, i32::MAX), 0);
        }
    }
}
