pub const GAME_TIMER_BASE_SLICE: i32 = 10;

const MAX_PERIOD: u32 = i32::MAX as u32;
const MAX_WAIT_DRIFT: u64 = 15_000;
const REPAIRED_WAIT: u32 = 125;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameTimerError {
    InvalidUpdatePeriod,
    InvalidFastForwardPeriod,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GameTimerDecision {
    pub tick: bool,
    pub notify: bool,
    pub time_left: i32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GameTimerTick {
    pub decision: GameTimerDecision,
    pub deadline: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GameTimerWait {
    pub wait_microseconds: u32,
    pub deadline: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GameTimerClocks {
    pub game_clock: u32,
    pub no_pause_clock: u32,
    pub overflow: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GameTimerCountdown {
    pub counter: i32,
    pub time_left: i32,
    pub notify: bool,
}

fn validate_periods(
    update_microseconds: u32,
    fast_forward_microseconds: u32,
) -> Result<(), GameTimerError> {
    if update_microseconds == 0 || update_microseconds > MAX_PERIOD {
        return Err(GameTimerError::InvalidUpdatePeriod);
    }
    if fast_forward_microseconds == 0 || fast_forward_microseconds > MAX_PERIOD {
        return Err(GameTimerError::InvalidFastForwardPeriod);
    }
    Ok(())
}

pub fn accepted_game_timer_tick(
    high_speed: bool,
    fast_forward: bool,
    update_microseconds: u32,
    fast_forward_microseconds: u32,
) -> Result<GameTimerDecision, GameTimerError> {
    validate_periods(update_microseconds, fast_forward_microseconds)?;
    Ok(GameTimerDecision {
        tick: true,
        notify: if high_speed {
            fast_forward
        } else {
            !fast_forward
        },
        time_left: if high_speed {
            if fast_forward {
                fast_forward_microseconds as i32
            } else {
                update_microseconds as i32
            }
        } else {
            0
        },
    })
}

pub fn decide_game_timer_tick(
    high_speed: bool,
    fast_forward: bool,
    update_microseconds: u32,
    fast_forward_microseconds: u32,
    now: u64,
    deadline: u64,
) -> Result<GameTimerTick, GameTimerError> {
    let accepted = accepted_game_timer_tick(
        high_speed,
        fast_forward,
        update_microseconds,
        fast_forward_microseconds,
    )?;
    if high_speed && now <= deadline {
        return Ok(GameTimerTick {
            decision: GameTimerDecision::default(),
            deadline,
        });
    }
    let deadline = if high_speed {
        let period = if fast_forward {
            fast_forward_microseconds
        } else {
            update_microseconds
        };
        now.wrapping_add(u64::from(period))
    } else {
        deadline
    };
    Ok(GameTimerTick {
        decision: accepted,
        deadline,
    })
}

pub fn next_game_timer_wait(now: u64, deadline: u64) -> GameTimerWait {
    let wait = deadline.wrapping_sub(now) as i64;
    if wait.unsigned_abs() > MAX_WAIT_DRIFT {
        GameTimerWait {
            wait_microseconds: REPAIRED_WAIT,
            deadline: now.wrapping_add(u64::from(REPAIRED_WAIT)),
        }
    } else {
        GameTimerWait {
            wait_microseconds: wait.max(0) as u32,
            deadline,
        }
    }
}

pub fn advance_game_timer_clocks(
    game_clock: u32,
    no_pause_clock: u32,
    paused: bool,
) -> GameTimerClocks {
    let no_pause_clock = no_pause_clock.wrapping_add(GAME_TIMER_BASE_SLICE as u32);
    if paused {
        return GameTimerClocks {
            game_clock,
            no_pause_clock,
            overflow: false,
        };
    }

    let before = game_clock;
    let advanced = game_clock.wrapping_add(GAME_TIMER_BASE_SLICE as u32);
    let game_clock = if advanced > i32::MAX as u32 {
        0
    } else {
        advanced
    };
    GameTimerClocks {
        game_clock,
        no_pause_clock,
        overflow: before > game_clock,
    }
}

pub fn update_game_timer_countdown(counter: i32, time_left: i32) -> GameTimerCountdown {
    if counter == 0 {
        return GameTimerCountdown {
            counter,
            time_left,
            notify: false,
        };
    }
    if i64::from(counter) - i64::from(GAME_TIMER_BASE_SLICE) < 0 {
        return GameTimerCountdown {
            counter: 0,
            time_left,
            notify: true,
        };
    }

    let counter = counter - GAME_TIMER_BASE_SLICE;
    GameTimerCountdown {
        counter,
        time_left: time_left.min(counter),
        notify: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_tick_covers_every_mode_and_period_boundary() {
        for high_speed in [false, true] {
            for fast_forward in [false, true] {
                for update in [1, 1_000, 10_000, MAX_PERIOD] {
                    for fast in [1, 1_000, 10_000, MAX_PERIOD] {
                        assert_eq!(
                            accepted_game_timer_tick(high_speed, fast_forward, update, fast),
                            Ok(GameTimerDecision {
                                tick: true,
                                notify: if high_speed {
                                    fast_forward
                                } else {
                                    !fast_forward
                                },
                                time_left: if high_speed {
                                    (if fast_forward { fast } else { update }) as i32
                                } else {
                                    0
                                },
                            })
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn accepted_tick_rejects_each_invalid_period() {
        for invalid in [0, MAX_PERIOD + 1, u32::MAX] {
            assert_eq!(
                accepted_game_timer_tick(false, false, invalid, 1),
                Err(GameTimerError::InvalidUpdatePeriod)
            );
            assert_eq!(
                accepted_game_timer_tick(false, false, 1, invalid),
                Err(GameTimerError::InvalidFastForwardPeriod)
            );
        }
    }

    #[test]
    fn tick_decision_preserves_strict_deadline_and_wrapping() {
        assert_eq!(
            decide_game_timer_tick(true, false, 10_000, 1_000, 100, 100),
            Ok(GameTimerTick {
                decision: GameTimerDecision::default(),
                deadline: 100,
            })
        );
        assert_eq!(
            decide_game_timer_tick(true, false, 10_000, 1_000, 101, 100),
            Ok(GameTimerTick {
                decision: GameTimerDecision {
                    tick: true,
                    notify: false,
                    time_left: 10_000,
                },
                deadline: 10_101,
            })
        );
        assert_eq!(
            decide_game_timer_tick(true, true, 10_000, 1, u64::MAX, u64::MAX - 1),
            Ok(GameTimerTick {
                decision: GameTimerDecision {
                    tick: true,
                    notify: true,
                    time_left: 1,
                },
                deadline: 0,
            })
        );
        assert_eq!(
            decide_game_timer_tick(false, true, 10_000, 1_000, 0, 77),
            Ok(GameTimerTick {
                decision: GameTimerDecision {
                    tick: true,
                    notify: false,
                    time_left: 0,
                },
                deadline: 77,
            })
        );
    }

    #[test]
    fn wait_hint_preserves_p710_signed_wrap_and_repairs_large_differences() {
        assert_eq!(
            next_game_timer_wait(1_000, 11_000),
            GameTimerWait {
                wait_microseconds: 10_000,
                deadline: 11_000,
            }
        );
        assert_eq!(
            next_game_timer_wait(1_000, 999),
            GameTimerWait {
                wait_microseconds: 0,
                deadline: 999,
            }
        );
        assert_eq!(
            next_game_timer_wait(20_000, 5_000),
            GameTimerWait {
                wait_microseconds: 0,
                deadline: 5_000,
            }
        );
        assert_eq!(
            next_game_timer_wait(20_001, 5_000),
            GameTimerWait {
                wait_microseconds: 125,
                deadline: 20_126,
            }
        );
        assert_eq!(
            next_game_timer_wait(5_000, 20_000),
            GameTimerWait {
                wait_microseconds: 15_000,
                deadline: 20_000,
            }
        );
        assert_eq!(
            next_game_timer_wait(5_000, 20_001),
            GameTimerWait {
                wait_microseconds: 125,
                deadline: 5_125,
            }
        );
        assert_eq!(
            next_game_timer_wait(0, u64::MAX),
            GameTimerWait {
                wait_microseconds: 0,
                deadline: u64::MAX,
            }
        );
        assert_eq!(
            next_game_timer_wait(u64::MAX, 0),
            GameTimerWait {
                wait_microseconds: 1,
                deadline: 0,
            }
        );
        assert_eq!(
            next_game_timer_wait(1_u64 << 63, 0),
            GameTimerWait {
                wait_microseconds: 125,
                deadline: (1_u64 << 63) + 125,
            }
        );
    }

    #[test]
    fn tick_and_wait_chain_crosses_the_u64_boundary() {
        let now = u64::MAX - 5;
        let tick = decide_game_timer_tick(true, true, 10_000, 10, now, now - 1).unwrap();
        assert_eq!(tick.deadline, 4);
        assert_eq!(
            next_game_timer_wait(now, tick.deadline),
            GameTimerWait {
                wait_microseconds: 10,
                deadline: 4,
            }
        );
    }

    #[test]
    fn clocks_preserve_p710_signed_boundary_and_unsigned_wrap() {
        let cases = [
            (0, 10, false),
            (i32::MAX as u32 - 10, i32::MAX as u32, false),
            (i32::MAX as u32 - 9, 0, true),
            (u32::MAX - 9, 0, true),
            (u32::MAX, 9, true),
        ];
        for (before, expected, overflow) in cases {
            assert_eq!(
                advance_game_timer_clocks(before, u32::MAX - 4, false),
                GameTimerClocks {
                    game_clock: expected,
                    no_pause_clock: 5,
                    overflow,
                }
            );
        }
        assert_eq!(
            advance_game_timer_clocks(u32::MAX, u32::MAX, true),
            GameTimerClocks {
                game_clock: u32::MAX,
                no_pause_clock: 9,
                overflow: false,
            }
        );
    }

    #[test]
    fn countdown_preserves_completion_and_minimum_hint_edges() {
        for counter in [i32::MIN, -1, 1, 9] {
            assert_eq!(
                update_game_timer_countdown(counter, 123),
                GameTimerCountdown {
                    counter: 0,
                    time_left: 123,
                    notify: true,
                }
            );
        }
        assert_eq!(
            update_game_timer_countdown(0, 123),
            GameTimerCountdown {
                counter: 0,
                time_left: 123,
                notify: false,
            }
        );
        assert_eq!(
            update_game_timer_countdown(10, 123),
            GameTimerCountdown {
                counter: 0,
                time_left: 0,
                notify: false,
            }
        );
        assert_eq!(
            update_game_timer_countdown(35, 100),
            GameTimerCountdown {
                counter: 25,
                time_left: 25,
                notify: false,
            }
        );
        assert_eq!(
            update_game_timer_countdown(i32::MAX, -7),
            GameTimerCountdown {
                counter: i32::MAX - 10,
                time_left: -7,
                notify: false,
            }
        );
    }
}
