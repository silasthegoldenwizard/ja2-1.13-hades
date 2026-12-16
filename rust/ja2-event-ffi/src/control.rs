use ja2_core::events::control::{
    event_level, event_pause, event_running, LevelCommand, PauseCommand, PauseOutcome, PauseState,
    Screen,
};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2EventLevel {
    pub mode: i32,
    pub apply: u32,
    pub permission: u32,
    pub clear_stop: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2EventPause {
    pub reason: u32,
    pub paused: u8,
    pub locked: u8,
    pub dirty: u8,
    pub blocked: u8,
}

#[no_mangle]
pub extern "C" fn ja2_event_level(
    command: u8,
    screen: u8,
    current: i32,
    requested: u32,
) -> Ja2EventLevel {
    let command = match command {
        0 => Some(LevelCommand::Set(requested)),
        1 => Some(LevelCommand::Increase),
        2 => Some(LevelCommand::Decrease),
        _ => None,
    };
    let screen = match screen {
        0 => Some(Screen::Other),
        1 => Some(Screen::Game),
        2 => Some(Screen::Map),
        _ => None,
    };
    match command
        .zip(screen)
        .and_then(|(command, screen)| event_level(command, screen, current))
    {
        Some(change) => Ja2EventLevel {
            mode: if change.applicable() {
                change.mode
            } else {
                current
            },
            apply: u32::from(change.applicable()),
            permission: u32::from(change.permission),
            clear_stop: u32::from(change.clear_stop),
        },
        None => Ja2EventLevel {
            mode: current,
            apply: 0,
            permission: 0,
            clear_stop: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_running(enabled: u8, mode: i32, paused: u8) -> u8 {
    u8::from(event_running(enabled != 0, mode, paused != 0))
}

#[no_mangle]
pub extern "C" fn ja2_event_pause(
    command: u8,
    paused: u8,
    locked: u8,
    reason: u32,
    request: u32,
) -> Ja2EventPause {
    let state = PauseState {
        reason,
        paused,
        locked,
    };
    let command = match command {
        0 => Some(PauseCommand::Lock(request)),
        1 => Some(PauseCommand::Unlock),
        2 => Some(PauseCommand::Pause),
        3 => Some(PauseCommand::Resume),
        4 => Some(PauseCommand::Toggle),
        _ => None,
    };
    let outcome = match command {
        Some(command) => event_pause(command, state),
        None => PauseOutcome {
            state,
            dirty: false,
            blocked: false,
        },
    };
    Ja2EventPause {
        reason: outcome.state.reason,
        paused: outcome.state.paused,
        locked: outcome.state.locked,
        dirty: u8::from(outcome.dirty),
        blocked: u8::from(outcome.blocked),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_steps_request_permission_without_applying() {
        for (command, mode) in [(1, i32::MIN), (2, i32::MAX)] {
            assert_eq!(
                ja2_event_level(command, 2, mode, 0),
                Ja2EventLevel {
                    mode,
                    apply: 0,
                    permission: 1,
                    clear_stop: 0
                }
            );
        }
    }

    #[test]
    fn invalid_inputs_are_no_ops() {
        let unchanged = Ja2EventLevel {
            mode: i32::MIN,
            apply: 0,
            permission: 0,
            clear_stop: 0,
        };
        assert_eq!(ja2_event_level(255, 2, i32::MIN, 0), unchanged);
        assert_eq!(ja2_event_level(0, 255, i32::MIN, 0), unchanged);
        assert_eq!(ja2_event_level(0, 1, i32::MIN, u32::MAX), unchanged);
        assert_eq!(
            ja2_event_pause(255, 7, 9, 42, 13),
            Ja2EventPause {
                reason: 42,
                paused: 7,
                locked: 9,
                dirty: 0,
                blocked: 0,
            }
        );
    }
}
