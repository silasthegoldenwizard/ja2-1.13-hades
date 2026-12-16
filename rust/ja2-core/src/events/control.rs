#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelCommand {
    Set(u32),
    Increase,
    Decrease,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Other,
    Game,
    Map,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelChange {
    pub mode: i32,
    pub permission: bool,
    pub clear_stop: bool,
}

impl LevelChange {
    pub fn applicable(&self) -> bool {
        (0..=5).contains(&self.mode)
    }
}

pub fn event_level(command: LevelCommand, screen: Screen, current: i32) -> Option<LevelChange> {
    let mode = match command {
        LevelCommand::Set(requested @ 0..=5) => {
            let mode = match (screen, requested) {
                (Screen::Game, _) => 1,
                (Screen::Map, 1) => 0,
                _ => requested as i32,
            };
            return Some(LevelChange {
                mode,
                permission: mode >= 2,
                clear_stop: requested == 0,
            });
        }
        LevelCommand::Increase if current < 4 => {
            let next = current + 1;
            if screen == Screen::Map && next == 1 {
                2
            } else {
                next
            }
        }
        LevelCommand::Decrease if current > 0 => {
            let next = current - 1;
            if screen == Screen::Map && next == 1 {
                0
            } else {
                next
            }
        }
        _ => return None,
    };
    Some(LevelChange {
        mode,
        permission: true,
        clear_stop: false,
    })
}

pub fn event_running(enabled: bool, mode: i32, paused: bool) -> bool {
    enabled && mode != 0 && !paused
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseCommand {
    Lock(u32),
    Unlock,
    Pause,
    Resume,
    Toggle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PauseState {
    pub reason: u32,
    pub paused: u8,
    pub locked: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PauseOutcome {
    pub state: PauseState,
    pub dirty: bool,
    pub blocked: bool,
}

pub fn event_pause(command: PauseCommand, mut state: PauseState) -> PauseOutcome {
    let mut dirty = false;
    let mut blocked = false;
    match command {
        PauseCommand::Lock(reason) => {
            state.locked = 1;
            state.reason = reason;
        }
        PauseCommand::Unlock => state.locked = 0,
        PauseCommand::Pause | PauseCommand::Toggle if state.paused == 0 => {
            state.paused = 1;
            dirty = true;
        }
        PauseCommand::Resume | PauseCommand::Toggle if state.paused != 0 => {
            if state.locked == 0 {
                state.paused = 0;
                dirty = true;
            } else {
                blocked = true;
            }
        }
        _ => {}
    }
    PauseOutcome {
        state,
        dirty,
        blocked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_maps_levels_before_checking_permission() {
        assert_eq!(
            event_level(LevelCommand::Set(0), Screen::Game, 1),
            Some(LevelChange {
                mode: 1,
                permission: false,
                clear_stop: true,
            })
        );
        assert_eq!(
            event_level(LevelCommand::Set(1), Screen::Map, 0),
            Some(LevelChange {
                mode: 0,
                permission: false,
                clear_stop: false,
            })
        );
        assert_eq!(event_level(LevelCommand::Set(6), Screen::Game, 0), None);
    }

    #[test]
    fn steps_check_bounds_and_skip_one_on_map() {
        for (command, mode) in [(LevelCommand::Increase, -2), (LevelCommand::Decrease, 7)] {
            let change = event_level(command, Screen::Map, mode).unwrap();
            assert!(change.permission && !change.applicable());
        }
        assert_eq!(event_level(LevelCommand::Increase, Screen::Map, 4), None);
        assert_eq!(event_level(LevelCommand::Decrease, Screen::Map, 0), None);
        assert_eq!(
            event_level(LevelCommand::Decrease, Screen::Map, 6).map(|p| p.mode),
            Some(5)
        );

        let cases = [
            (LevelCommand::Increase, -1, 0),
            (LevelCommand::Increase, 0, 2),
            (LevelCommand::Decrease, 2, 0),
            (LevelCommand::Decrease, 5, 4),
        ];
        for (command, current, mode) in cases {
            assert_eq!(
                event_level(command, Screen::Map, current),
                Some(LevelChange {
                    mode,
                    permission: true,
                    clear_stop: false,
                })
            );
        }
    }

    #[test]
    fn manual_mode_runs_when_enabled_and_unpaused() {
        assert!(event_running(true, -1, false));
        assert!(!event_running(false, -1, false));
        assert!(!event_running(true, -1, true));
        assert!(!event_running(true, 0, false));
    }

    #[test]
    fn locked_toggle_preserves_raw_state() {
        let state = PauseState {
            reason: 42,
            paused: 7,
            locked: 9,
        };
        let outcome = event_pause(PauseCommand::Toggle, state);
        assert_eq!(outcome.state, state);
        assert!(outcome.blocked);
        assert!(!outcome.dirty);

        let unlocked = event_pause(PauseCommand::Unlock, state);
        let resumed = event_pause(PauseCommand::Toggle, unlocked.state);
        assert_eq!(resumed.state.paused, 0);
        assert_eq!(resumed.state.reason, 42);
        assert!(resumed.dirty);
        assert!(!resumed.blocked);
    }
}
