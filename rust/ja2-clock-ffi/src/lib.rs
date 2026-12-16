#![deny(unsafe_code)]

use ja2_core::{
    accepted_game_timer_tick, advance_game_timer_clocks, decide_game_timer_tick,
    next_game_timer_wait, update_game_timer_countdown, GameTimerDecision,
};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2ClockSample {
    pub current: u32,
    pub value: u32,
}

pub const JA2_GAME_TIMER_OK: u32 = 0;
pub const JA2_GAME_TIMER_INVALID: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2GameTimerDecisionResult {
    pub status: u32,
    pub tick: u32,
    pub notify: u32,
    pub time_left: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2GameTimerTickResult {
    pub status: u32,
    pub tick: u32,
    pub notify: u32,
    pub time_left: i32,
    pub deadline: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2GameTimerWaitResult {
    pub status: u32,
    pub wait_microseconds: u32,
    pub deadline: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2GameTimerClocksResult {
    pub status: u32,
    pub game_clock: u32,
    pub no_pause_clock: u32,
    pub overflow: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2GameTimerCountdownResult {
    pub status: u32,
    pub counter: i32,
    pub time_left: i32,
    pub notify: u32,
}

fn countdown_from(current: u32, duration: u32) -> u32 {
    current.wrapping_add(duration)
}

fn remaining_until(current: u32, deadline: u32) -> u32 {
    deadline.saturating_sub(current)
}

struct Clock {
    started: Option<Instant>,
    current: u32,
}

impl Clock {
    const fn new() -> Self {
        Self {
            started: None,
            current: 0,
        }
    }

    fn initialize_at(&mut self, now: Instant) {
        self.started = Some(now);
        self.current = 0;
    }

    fn current_at(&mut self, now: Instant) -> u32 {
        if let Some(started) = self.started {
            self.current = now.saturating_duration_since(started).as_millis() as u32;
        }
        self.current
    }

    fn shutdown_at(&mut self, now: Instant) -> u32 {
        let current = self.current_at(now);
        self.started = None;
        current
    }

    fn set_countdown_at(&mut self, duration: u32, now: Instant) -> Ja2ClockSample {
        let current = self.current_at(now);
        Ja2ClockSample {
            current,
            value: countdown_from(current, duration),
        }
    }

    fn is_ticking_at(&mut self, deadline: u32, now: Instant) -> Ja2ClockSample {
        let current = self.current_at(now);
        Ja2ClockSample {
            current,
            value: remaining_until(current, deadline),
        }
    }
}

static CLOCK: Mutex<Clock> = Mutex::new(Clock::new());

fn lock_clock() -> MutexGuard<'static, Clock> {
    CLOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn with_clock<T>(action: impl FnOnce(&mut Clock) -> T) -> T {
    let mut clock = lock_clock();
    action(&mut clock)
}

fn ffi_value<T>(fallback: T, action: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(action)).unwrap_or(fallback)
}

fn decision_result(decision: GameTimerDecision) -> Ja2GameTimerDecisionResult {
    Ja2GameTimerDecisionResult {
        status: JA2_GAME_TIMER_OK,
        tick: u32::from(decision.tick),
        notify: u32::from(decision.notify),
        time_left: decision.time_left,
    }
}

fn invalid_decision_result() -> Ja2GameTimerDecisionResult {
    Ja2GameTimerDecisionResult {
        status: JA2_GAME_TIMER_INVALID,
        ..Ja2GameTimerDecisionResult::default()
    }
}

// The internal C ABI requires stable symbol names; the lint exception applies only to exports.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_clock_initialize() -> u8 {
    ffi_value(0, || {
        with_clock(|clock| clock.initialize_at(Instant::now()));
        1
    })
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_clock_shutdown() -> u32 {
    ffi_value(0, || with_clock(|clock| clock.shutdown_at(Instant::now())))
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_clock_get() -> u32 {
    ffi_value(0, || with_clock(|clock| clock.current_at(Instant::now())))
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_clock_set_countdown(duration: u32) -> Ja2ClockSample {
    ffi_value(Ja2ClockSample::default(), || {
        with_clock(|clock| clock.set_countdown_at(duration, Instant::now()))
    })
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_clock_is_ticking(deadline: u32) -> Ja2ClockSample {
    ffi_value(Ja2ClockSample::default(), || {
        with_clock(|clock| clock.is_ticking_at(deadline, Instant::now()))
    })
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_game_timer_accepted_tick(
    high_speed: u8,
    fast_forward: u8,
    update_microseconds: u32,
    fast_forward_microseconds: u32,
) -> Ja2GameTimerDecisionResult {
    let invalid = invalid_decision_result();
    ffi_value(invalid, || {
        accepted_game_timer_tick(
            high_speed != 0,
            fast_forward != 0,
            update_microseconds,
            fast_forward_microseconds,
        )
        .map_or(invalid, decision_result)
    })
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_game_timer_decide_tick(
    high_speed: u8,
    fast_forward: u8,
    update_microseconds: u32,
    fast_forward_microseconds: u32,
    now: u64,
    deadline: u64,
) -> Ja2GameTimerTickResult {
    let invalid = Ja2GameTimerTickResult {
        status: JA2_GAME_TIMER_INVALID,
        deadline,
        ..Ja2GameTimerTickResult::default()
    };
    ffi_value(invalid, || {
        decide_game_timer_tick(
            high_speed != 0,
            fast_forward != 0,
            update_microseconds,
            fast_forward_microseconds,
            now,
            deadline,
        )
        .map_or(invalid, |tick| Ja2GameTimerTickResult {
            status: JA2_GAME_TIMER_OK,
            tick: u32::from(tick.decision.tick),
            notify: u32::from(tick.decision.notify),
            time_left: tick.decision.time_left,
            deadline: tick.deadline,
        })
    })
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_game_timer_next_wait(now: u64, deadline: u64) -> Ja2GameTimerWaitResult {
    let invalid = Ja2GameTimerWaitResult {
        status: JA2_GAME_TIMER_INVALID,
        deadline,
        ..Ja2GameTimerWaitResult::default()
    };
    ffi_value(invalid, || {
        let wait = next_game_timer_wait(now, deadline);
        Ja2GameTimerWaitResult {
            status: JA2_GAME_TIMER_OK,
            wait_microseconds: wait.wait_microseconds,
            deadline: wait.deadline,
        }
    })
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_game_timer_advance_clocks(
    game_clock: u32,
    no_pause_clock: u32,
    paused: u8,
) -> Ja2GameTimerClocksResult {
    let invalid = Ja2GameTimerClocksResult {
        status: JA2_GAME_TIMER_INVALID,
        game_clock,
        no_pause_clock,
        overflow: 0,
    };
    ffi_value(invalid, || {
        let clocks = advance_game_timer_clocks(game_clock, no_pause_clock, paused != 0);
        Ja2GameTimerClocksResult {
            status: JA2_GAME_TIMER_OK,
            game_clock: clocks.game_clock,
            no_pause_clock: clocks.no_pause_clock,
            overflow: u32::from(clocks.overflow),
        }
    })
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_game_timer_update_countdown(
    counter: i32,
    time_left: i32,
) -> Ja2GameTimerCountdownResult {
    let invalid = Ja2GameTimerCountdownResult {
        status: JA2_GAME_TIMER_INVALID,
        counter,
        time_left,
        notify: 0,
    };
    ffi_value(invalid, || {
        let countdown = update_game_timer_countdown(counter, time_left);
        Ja2GameTimerCountdownResult {
            status: JA2_GAME_TIMER_OK,
            counter: countdown.counter,
            time_left: countdown.time_left,
            notify: u32::from(countdown.notify),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem;
    use std::panic::catch_unwind;
    use std::sync::{Arc, Barrier};
    use std::thread;
    use std::time::Duration;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn serial() -> MutexGuard<'static, ()> {
        TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn reset_global() {
        with_clock(|clock| *clock = Clock::new());
        CLOCK.clear_poison();
    }

    #[test]
    fn cold_initialize_freeze_and_reinitialize() {
        let _serial = serial();
        let base = Instant::now();
        let mut clock = Clock::new();

        assert_eq!(clock.current_at(base + Duration::from_secs(1)), 0);
        clock.initialize_at(base);
        assert_eq!(clock.current_at(base + Duration::from_millis(37)), 37);
        assert_eq!(clock.shutdown_at(base + Duration::from_millis(41)), 41);
        assert_eq!(clock.current_at(base + Duration::from_secs(10)), 41);

        let second_epoch = base + Duration::from_secs(20);
        clock.initialize_at(second_epoch);
        assert_eq!(clock.current_at(second_epoch), 0);
        assert_eq!(clock.current_at(second_epoch + Duration::from_millis(9)), 9);
    }

    #[test]
    fn elapsed_countdown_and_deadline_keep_u32_behavior() {
        let _serial = serial();
        let base = Instant::now();
        let mut clock = Clock::new();
        clock.initialize_at(base);

        let near_wrap = base + Duration::from_millis(u64::from(u32::MAX) - 2);
        assert_eq!(clock.current_at(near_wrap), u32::MAX - 2);
        assert_eq!(
            clock.set_countdown_at(5, near_wrap),
            Ja2ClockSample {
                current: u32::MAX - 2,
                value: 2,
            }
        );
        assert_eq!(
            clock.is_ticking_at(2, near_wrap),
            Ja2ClockSample {
                current: u32::MAX - 2,
                value: 0,
            }
        );
        assert_eq!(
            clock.is_ticking_at(u32::MAX, near_wrap),
            Ja2ClockSample {
                current: u32::MAX - 2,
                value: 2,
            }
        );

        let after_wrap = base + Duration::from_millis(u64::from(u32::MAX) + 4);
        assert_eq!(clock.current_at(after_wrap), 3);
        assert_eq!(
            clock.is_ticking_at(10, after_wrap),
            Ja2ClockSample {
                current: 3,
                value: 7,
            }
        );

        for current in [0, 1, u32::MAX - 1, u32::MAX] {
            for value in [0, 1, 5, u32::MAX] {
                assert_eq!(countdown_from(current, value), current.wrapping_add(value));
                assert_eq!(
                    remaining_until(current, value),
                    value.saturating_sub(current)
                );
            }
        }
    }

    #[test]
    fn sample_layout_matches_c() {
        assert_eq!(mem::size_of::<Ja2ClockSample>(), 8);
        assert_eq!(mem::align_of::<Ja2ClockSample>(), 4);
        assert_eq!(mem::offset_of!(Ja2ClockSample, current), 0);
        assert_eq!(mem::offset_of!(Ja2ClockSample, value), 4);
    }

    #[test]
    fn game_timer_result_layouts_match_c() {
        assert_eq!(mem::size_of::<Ja2GameTimerDecisionResult>(), 16);
        assert_eq!(mem::align_of::<Ja2GameTimerDecisionResult>(), 4);
        assert_eq!(mem::offset_of!(Ja2GameTimerDecisionResult, status), 0);
        assert_eq!(mem::offset_of!(Ja2GameTimerDecisionResult, tick), 4);
        assert_eq!(mem::offset_of!(Ja2GameTimerDecisionResult, notify), 8);
        assert_eq!(mem::offset_of!(Ja2GameTimerDecisionResult, time_left), 12);

        assert_eq!(mem::size_of::<Ja2GameTimerTickResult>(), 24);
        assert_eq!(mem::align_of::<Ja2GameTimerTickResult>(), 8);
        assert_eq!(mem::offset_of!(Ja2GameTimerTickResult, status), 0);
        assert_eq!(mem::offset_of!(Ja2GameTimerTickResult, tick), 4);
        assert_eq!(mem::offset_of!(Ja2GameTimerTickResult, notify), 8);
        assert_eq!(mem::offset_of!(Ja2GameTimerTickResult, time_left), 12);
        assert_eq!(mem::offset_of!(Ja2GameTimerTickResult, deadline), 16);

        assert_eq!(mem::size_of::<Ja2GameTimerWaitResult>(), 16);
        assert_eq!(mem::align_of::<Ja2GameTimerWaitResult>(), 8);
        assert_eq!(mem::offset_of!(Ja2GameTimerWaitResult, status), 0);
        assert_eq!(
            mem::offset_of!(Ja2GameTimerWaitResult, wait_microseconds),
            4
        );
        assert_eq!(mem::offset_of!(Ja2GameTimerWaitResult, deadline), 8);

        assert_eq!(mem::size_of::<Ja2GameTimerClocksResult>(), 16);
        assert_eq!(mem::align_of::<Ja2GameTimerClocksResult>(), 4);
        assert_eq!(mem::offset_of!(Ja2GameTimerClocksResult, status), 0);
        assert_eq!(mem::offset_of!(Ja2GameTimerClocksResult, game_clock), 4);
        assert_eq!(mem::offset_of!(Ja2GameTimerClocksResult, no_pause_clock), 8);
        assert_eq!(mem::offset_of!(Ja2GameTimerClocksResult, overflow), 12);

        assert_eq!(mem::size_of::<Ja2GameTimerCountdownResult>(), 16);
        assert_eq!(mem::align_of::<Ja2GameTimerCountdownResult>(), 4);
        assert_eq!(mem::offset_of!(Ja2GameTimerCountdownResult, status), 0);
        assert_eq!(mem::offset_of!(Ja2GameTimerCountdownResult, counter), 4);
        assert_eq!(mem::offset_of!(Ja2GameTimerCountdownResult, time_left), 8);
        assert_eq!(mem::offset_of!(Ja2GameTimerCountdownResult, notify), 12);
    }

    #[test]
    fn game_timer_ffi_maps_modes_and_period_validation() {
        assert_eq!(
            ja2_game_timer_accepted_tick(255, 2, 10_000, 1_000),
            Ja2GameTimerDecisionResult {
                status: JA2_GAME_TIMER_OK,
                tick: 1,
                notify: 1,
                time_left: 1_000,
            }
        );
        assert_eq!(
            ja2_game_timer_accepted_tick(0, 7, 10_000, 1_000),
            Ja2GameTimerDecisionResult {
                status: JA2_GAME_TIMER_OK,
                tick: 1,
                notify: 0,
                time_left: 0,
            }
        );
        for invalid in [0, i32::MAX as u32 + 1, u32::MAX] {
            assert_eq!(
                ja2_game_timer_accepted_tick(0, 0, invalid, 1),
                invalid_decision_result()
            );
            assert_eq!(
                ja2_game_timer_accepted_tick(0, 0, 1, invalid),
                invalid_decision_result()
            );
        }
    }

    #[test]
    fn game_timer_tick_and_wait_ffi_preserve_deadlines() {
        assert_eq!(
            ja2_game_timer_decide_tick(1, 0, 10_000, 1_000, 100, 100),
            Ja2GameTimerTickResult {
                status: JA2_GAME_TIMER_OK,
                tick: 0,
                notify: 0,
                time_left: 0,
                deadline: 100,
            }
        );
        assert_eq!(
            ja2_game_timer_decide_tick(1, 1, 10_000, 1, u64::MAX, u64::MAX - 1),
            Ja2GameTimerTickResult {
                status: JA2_GAME_TIMER_OK,
                tick: 1,
                notify: 1,
                time_left: 1,
                deadline: 0,
            }
        );
        assert_eq!(
            ja2_game_timer_decide_tick(1, 0, 0, 1_000, 101, 100),
            Ja2GameTimerTickResult {
                status: JA2_GAME_TIMER_INVALID,
                deadline: 100,
                ..Ja2GameTimerTickResult::default()
            }
        );
        assert_eq!(
            ja2_game_timer_next_wait(u64::MAX, 0),
            Ja2GameTimerWaitResult {
                status: JA2_GAME_TIMER_OK,
                wait_microseconds: 1,
                deadline: 0,
            }
        );
        assert_eq!(
            ja2_game_timer_next_wait(1_000, 11_000),
            Ja2GameTimerWaitResult {
                status: JA2_GAME_TIMER_OK,
                wait_microseconds: 10_000,
                deadline: 11_000,
            }
        );

        for now in [1_u64 << 63, (1_u64 << 63) + 1, u64::MAX - 1, u64::MAX] {
            assert_eq!(
                ja2_game_timer_next_wait(now, now - (1_u64 << 63)),
                Ja2GameTimerWaitResult {
                    status: JA2_GAME_TIMER_OK,
                    wait_microseconds: 125,
                    deadline: now.wrapping_add(125),
                }
            );
        }

        let now = u64::MAX - 5;
        let tick = ja2_game_timer_decide_tick(1, 1, 10_000, 10, now, now - 1);
        assert_eq!(tick.deadline, 4);
        assert_eq!(
            ja2_game_timer_next_wait(now, tick.deadline),
            Ja2GameTimerWaitResult {
                status: JA2_GAME_TIMER_OK,
                wait_microseconds: 10,
                deadline: 4,
            }
        );
    }

    #[test]
    fn game_timer_clock_and_countdown_ffi_keep_integer_edges() {
        assert_eq!(
            ja2_game_timer_advance_clocks(i32::MAX as u32 - 9, u32::MAX - 4, 0),
            Ja2GameTimerClocksResult {
                status: JA2_GAME_TIMER_OK,
                game_clock: 0,
                no_pause_clock: 5,
                overflow: 1,
            }
        );
        assert_eq!(
            ja2_game_timer_advance_clocks(u32::MAX, u32::MAX, 255),
            Ja2GameTimerClocksResult {
                status: JA2_GAME_TIMER_OK,
                game_clock: u32::MAX,
                no_pause_clock: 9,
                overflow: 0,
            }
        );
        assert_eq!(
            ja2_game_timer_update_countdown(i32::MIN, 123),
            Ja2GameTimerCountdownResult {
                status: JA2_GAME_TIMER_OK,
                counter: 0,
                time_left: 123,
                notify: 1,
            }
        );
        assert_eq!(
            ja2_game_timer_update_countdown(10, 123),
            Ja2GameTimerCountdownResult {
                status: JA2_GAME_TIMER_OK,
                counter: 0,
                time_left: 0,
                notify: 0,
            }
        );
    }

    #[test]
    fn game_timer_ffi_fallbacks_preserve_state_after_panics() {
        let tick = Ja2GameTimerTickResult {
            status: JA2_GAME_TIMER_INVALID,
            deadline: 77,
            ..Ja2GameTimerTickResult::default()
        };
        assert_eq!(ffi_value(tick, || panic!("tick")), tick);

        let wait = Ja2GameTimerWaitResult {
            status: JA2_GAME_TIMER_INVALID,
            deadline: 88,
            ..Ja2GameTimerWaitResult::default()
        };
        assert_eq!(ffi_value(wait, || panic!("wait")), wait);

        let clocks = Ja2GameTimerClocksResult {
            status: JA2_GAME_TIMER_INVALID,
            game_clock: 11,
            no_pause_clock: 22,
            overflow: 0,
        };
        assert_eq!(ffi_value(clocks, || panic!("clocks")), clocks);

        let countdown = Ja2GameTimerCountdownResult {
            status: JA2_GAME_TIMER_INVALID,
            counter: 33,
            time_left: 44,
            notify: 0,
        };
        assert_eq!(ffi_value(countdown, || panic!("countdown")), countdown);

        let decision = invalid_decision_result();
        assert_eq!(ffi_value(decision, || panic!("decision")), decision);
    }

    #[test]
    fn poisoned_mutex_is_recovered_without_unwinding() {
        let _serial = serial();
        reset_global();

        let poisoned = thread::spawn(|| {
            let _clock = CLOCK.lock().expect("clock starts healthy");
            panic!("poison clock for recovery test");
        })
        .join();
        assert!(poisoned.is_err());

        let initialized = catch_unwind(|| ja2_clock_initialize());
        assert!(matches!(initialized, Ok(1)));
        assert!(catch_unwind(|| ja2_clock_get()).is_ok());
        assert!(catch_unwind(|| ja2_clock_shutdown()).is_ok());

        reset_global();
    }

    #[test]
    fn concurrent_ffi_calls_remain_serialized() {
        let _serial = serial();
        reset_global();
        assert_eq!(ja2_clock_initialize(), 1);

        const THREADS: usize = 8;
        const ITERATIONS: usize = 1_000;
        let barrier = Arc::new(Barrier::new(THREADS));
        let mut workers = Vec::with_capacity(THREADS);
        for _ in 0..THREADS {
            let barrier = Arc::clone(&barrier);
            workers.push(thread::spawn(move || {
                barrier.wait();
                let mut previous = ja2_clock_get();
                for _ in 0..ITERATIONS {
                    let current = ja2_clock_get();
                    assert!(current >= previous);
                    let deadline = ja2_clock_set_countdown(1_000);
                    assert!(deadline.current >= current);
                    let remaining = ja2_clock_is_ticking(deadline.value);
                    assert!(remaining.value <= 1_000);
                    previous = current;
                }
            }));
        }
        for worker in workers {
            worker.join().expect("clock worker completes");
        }

        let frozen = ja2_clock_shutdown();
        let stopped = ja2_clock_get();
        assert_eq!(stopped, frozen);
        assert_eq!(ja2_clock_get(), stopped);
        reset_global();
    }
}
