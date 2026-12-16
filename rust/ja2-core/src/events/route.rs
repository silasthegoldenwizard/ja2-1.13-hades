const PENDING: u8 = 0x02;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepAction {
    Skip,
    Execute,
    Adjust,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub action: StepAction,
    pub clock: u32,
    pub remaining: u32,
}

/// Entscheidet über ein bereits fälliges Ereignis und erhält die Reihenfolge bei Zeitgleichheit.
pub fn step(time: u32, clock: u32, remaining: u32, target: bool, next: Option<u32>) -> Step {
    let end = clock.wrapping_add(remaining);
    if target && (time != end || next.is_some_and(|stamp| stamp <= end)) {
        return Step {
            action: StepAction::Skip,
            clock,
            remaining,
        };
    }
    if target || time > clock {
        Step {
            action: StepAction::Adjust,
            clock: time,
            remaining: end.wrapping_sub(time),
        }
    } else {
        Step {
            action: StepAction::Execute,
            clock,
            remaining,
        }
    }
}

pub fn tail(clock: u32, remaining: u32, interrupt: bool) -> u32 {
    if interrupt {
        clock
    } else {
        clock.wrapping_add(remaining)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalAction {
    Keep,
    Unlink,
    Defer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Removal {
    pub action: RemovalAction,
    pub flags: u8,
}

pub fn remove(
    mode: u8,
    flags: u8,
    blocked: bool,
    id: u8,
    wanted: u8,
    param: u32,
    needle: u32,
) -> Removal {
    use RemovalAction::{Defer, Keep, Unlink};
    let pending = flags & PENDING != 0;
    let matches = id == wanted && (mode == 0 || (mode == 1 && param == needle));
    let action = if mode == 2 && pending {
        Unlink
    } else if pending || !matches {
        Keep
    } else if blocked {
        Defer
    } else {
        Unlink
    };
    Removal {
        action,
        flags: if action == Defer {
            flags | PENDING
        } else {
            flags
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIMES: [u32; 7] = [0, 1, 2, 3, u32::MAX / 2, u32::MAX - 1, u32::MAX];

    #[test]
    fn delayed_events_and_target_ties() {
        assert_eq!(
            step(8, 10, 3, false, Some(8)),
            Step {
                action: StepAction::Execute,
                clock: 10,
                remaining: 3,
            }
        );
        assert_eq!(step(8, 10, 3, true, None).action as u8, 0);
        assert_eq!(step(13, 10, 3, true, Some(13)).action as u8, 0);
        assert_eq!(step(13, 10, 3, true, Some(14)).action as u8, 2);
        assert_eq!(step(10, 10, 0, true, None).action as u8, 2);
        assert_eq!(step(10, 10, 0, false, None).action as u8, 1);
    }

    #[test]
    fn wrapping_target_and_tail() {
        assert_eq!(
            step(1, u32::MAX, 2, true, None),
            Step {
                action: StepAction::Adjust,
                clock: 1,
                remaining: 0,
            }
        );
        assert_eq!(step(1, u32::MAX, 2, false, None).action as u8, 1);
        assert_eq!(tail(u32::MAX, 2, false), 1);
        assert_eq!(tail(u32::MAX, 2, true), u32::MAX);
    }

    #[test]
    fn all_boundary_time_combinations() {
        const MODULUS: u64 = 1 << 32;

        for clock in TIMES {
            for remaining in TIMES {
                let end = ((u64::from(clock) + u64::from(remaining)) % MODULUS) as u32;
                assert_eq!(tail(clock, remaining, false), end);
                assert_eq!(tail(clock, remaining, true), clock);

                for time in TIMES.into_iter().chain([end]) {
                    if time > end {
                        continue;
                    }

                    for next in [None, Some(end.saturating_sub(1)), Some(end)]
                        .into_iter()
                        .chain(end.checked_add(1).map(Some))
                    {
                        for target in [false, true] {
                            let expected = match (target, time.cmp(&clock)) {
                                (true, _) if time != end || matches!(next, Some(t) if t <= end) => {
                                    (0, clock, remaining)
                                }
                                (false, std::cmp::Ordering::Less | std::cmp::Ordering::Equal) => {
                                    (1, clock, remaining)
                                }
                                _ => (2, time, end - time),
                            };
                            let got = step(time, clock, remaining, target, next);
                            assert_eq!((got.action as u32, got.clock, got.remaining), expected);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn mark_then_sweep_preserves_other_bits() {
        let marked = remove(1, 0x81, true, 7, 7, 9, 9);
        assert_eq!(
            marked,
            Removal {
                action: RemovalAction::Defer,
                flags: 0x83,
            }
        );
        assert_eq!(remove(0, marked.flags, false, 7, 7, 9, 9).action as u8, 0);
        assert_eq!(
            remove(2, marked.flags, true, 7, 8, 9, 10),
            Removal {
                action: RemovalAction::Unlink,
                flags: 0x83,
            }
        );
        assert_eq!(remove(2, 0x81, false, 7, 7, 9, 9).action as u8, 0);
    }

    #[test]
    fn all_modes_flags_and_match_combinations() {
        for mode in u8::MIN..=u8::MAX {
            for flags in u8::MIN..=u8::MAX {
                for blocked in [false, true] {
                    for id_matches in [false, true] {
                        for param_matches in [false, true] {
                            let pending = (flags >> 1) & 1 == 1;
                            let action = match mode {
                                2 if pending => 1,
                                0 | 1 if !pending && id_matches && (mode == 0 || param_matches) => {
                                    if blocked {
                                        2
                                    } else {
                                        1
                                    }
                                }
                                _ => 0,
                            };
                            let expected_flags = if action == 2 { flags + 2 } else { flags };
                            let got = remove(
                                mode,
                                flags,
                                blocked,
                                u8::from(id_matches),
                                1,
                                u32::from(param_matches),
                                1,
                            );
                            assert_eq!((got.action as u8, got.flags), (action, expected_flags));
                        }
                    }
                }
            }
        }
    }
}
