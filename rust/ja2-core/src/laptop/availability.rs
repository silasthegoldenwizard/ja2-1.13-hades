//! Verfügbarkeit und Wartezeiten im Kontaktfenster.

#[derive(Debug, PartialEq, Eq)]
pub struct Availability {
    pub dead: bool,
    pub hireable: bool,
    /// Null fordert die normale Verfügbarkeitsprüfung samt Partnerabfrage an.
    pub call: u8,
    pub reset: i8,
}

pub fn availability(status: i8, day: u32) -> Availability {
    Availability {
        dead: status == -5,
        hireable: day == 0 && status <= 0 && !matches!(status, -8..=-4 | -1),
        call: match status {
            -3 => 6,
            -4 | -1 | 1..=i8::MAX => 5,
            _ => 0,
        },
        reset: match status {
            -3 | -2 => 0,
            _ => status,
        },
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Attitude {
    pub due: bool,
    pub action: u8,
    pub level: u8,
    pub hang: bool,
}

pub fn attitude(last: u32, now: u32, level: u8) -> Attitude {
    let delay = if level <= 1 { 3_000 } else { 10_000 };
    if now.wrapping_sub(last) <= delay {
        return Attitude {
            due: false,
            action: 0,
            level,
            hang: false,
        };
    }

    Attitude {
        due: true,
        action: match level {
            1..=4 | 6 => level,
            _ => 0,
        },
        level: match level {
            5 | 6 => level,
            _ => level.wrapping_add(1),
        },
        hang: matches!(level, 4 | 6),
    }
}

pub fn annoyed(status: i8) -> i8 {
    match status {
        0 => -2,
        -2 => -3,
        _ => status,
    }
}

pub fn expiry(minutes: u32, jitter: u32) -> u32 {
    minutes.wrapping_add(360).wrapping_add(jitter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_by_status() {
        for (status, dead, hireable, call, reset) in [
            (i8::MIN, false, true, 0, i8::MIN),
            (-9, false, true, 0, -9),
            (-8, false, false, 0, -8),
            (-7, false, false, 0, -7),
            (-6, false, false, 0, -6),
            (-5, true, false, 0, -5),
            (-4, false, false, 5, -4),
            (-3, false, true, 6, 0),
            (-2, false, true, 0, 0),
            (-1, false, false, 5, -1),
            (0, false, true, 0, 0),
            (1, false, false, 5, 1),
            (i8::MAX, false, false, 5, i8::MAX),
        ] {
            assert_eq!(
                availability(status, 0),
                Availability {
                    dead,
                    hireable,
                    call,
                    reset,
                },
                "status {status}"
            );
        }
    }

    #[test]
    fn nonzero_day_only_blocks_hiring() {
        assert_eq!(
            availability(-3, u32::MAX),
            Availability {
                dead: false,
                hireable: false,
                call: 6,
                reset: 0,
            }
        );
    }

    #[test]
    fn attitude_delays_and_transitions() {
        for (level, delay, action, next, hang) in [
            (0, 3_000, 0, 1, false),
            (1, 3_000, 1, 2, false),
            (2, 10_000, 2, 3, false),
            (3, 10_000, 3, 4, false),
            (4, 10_000, 4, 5, true),
            (5, 10_000, 0, 5, false),
            (6, 10_000, 6, 6, true),
            (7, 10_000, 0, 8, false),
            (u8::MAX, 10_000, 0, 0, false),
        ] {
            assert_eq!(
                attitude(10, 10 + delay, level),
                Attitude {
                    due: false,
                    action: 0,
                    level,
                    hang: false,
                }
            );
            assert_eq!(
                attitude(10, 11 + delay, level),
                Attitude {
                    due: true,
                    action,
                    level: next,
                    hang,
                }
            );
        }
    }

    #[test]
    fn attitude_clock_wraps() {
        let last = u32::MAX - 2_999;
        assert!(!attitude(last, 0, 1).due);
        assert!(attitude(last, 1, 1).due);
    }

    #[test]
    fn annoyance_changes_only_two_statuses() {
        for (status, expected) in [(0, -2), (-2, -3), (-3, -3), (i8::MIN, i8::MIN), (1, 1)] {
            assert_eq!(annoyed(status), expected);
        }
    }

    #[test]
    fn expiry_wraps() {
        assert_eq!(expiry(10, 7), 377);
        assert_eq!(expiry(u32::MAX, u32::MAX), 358);
    }
}
