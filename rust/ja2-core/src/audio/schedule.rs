// ja2_core/src/audio/schedule.rs

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Random {
    pub time_min: u32,
    pub time_max: u32,
    pub volume_min: u32,
    pub volume_max: u32,
    pub pan_min: u32,
    pub pan_max: u32,
    pub priority: u32,
    pub instances: u32,
}

/// Resolve defaults before checking ranges. A default pan minimum resets both ends.
pub fn random(mut value: Random, volume: u32) -> Option<Random> {
    fn default_to(value: u32, fallback: u32) -> u32 {
        if value == u32::MAX {
            fallback
        } else {
            value
        }
    }

    if value.time_min == u32::MAX {
        return None;
    }
    value.time_max = default_to(value.time_max, value.time_min);
    value.volume_min = default_to(value.volume_min, volume);
    value.volume_max = default_to(value.volume_max, volume);
    if value.pan_min == u32::MAX {
        value.pan_min = 128;
        value.pan_max = 128;
    } else {
        value.pan_max = default_to(value.pan_max, value.pan_min);
    }
    value.priority = default_to(value.priority, u32::MAX - 2);
    value.instances = default_to(value.instances, 1);

    (value.time_min <= value.time_max
        && value.volume_min <= value.volume_max
        && value.pan_min <= value.pan_max)
        .then_some(value)
}

pub fn pending(flags: u32, next: u64, now: u64, count: u32, instances: u32) -> bool {
    flags & 4 != 0 && flags & 8 == 0 && next <= now && count < instances
}

#[derive(Debug, PartialEq, Eq)]
pub enum Throttle {
    Blocked,
    Scheduled { slot: u32, cursor: u32, until: u64 },
}

/// A live filename match blocks scheduling even if an earlier slot is free.
pub fn throttle(until: &[u64; 128], matching: &[u8; 128], now: u64, cursor: u32) -> Throttle {
    if matching
        .iter()
        .zip(until)
        .any(|(&same, &end)| same != 0 && end > now)
    {
        return Throttle::Blocked;
    }

    let first = matching
        .iter()
        .zip(until)
        .position(|(&same, &end)| same != 0 || end <= now);
    let (slot, cursor) = match first {
        Some(slot) => (slot as u32, cursor),
        None => (cursor % 128, cursor.wrapping_add(1)),
    };
    Throttle::Scheduled {
        slot,
        cursor,
        until: now.wrapping_add(50),
    }
}

/// Elapsed time modulo 2^32.
pub fn position(now: u64, started: u32) -> u32 {
    (now as u32).wrapping_sub(started)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw() -> Random {
        Random {
            time_min: 10,
            time_max: u32::MAX,
            volume_min: u32::MAX,
            volume_max: u32::MAX,
            pan_min: u32::MAX,
            pan_max: 3,
            priority: u32::MAX,
            instances: u32::MAX,
        }
    }

    #[test]
    fn resolves_defaults_without_clamping() {
        assert_eq!(
            random(raw(), 900),
            Some(Random {
                time_min: 10,
                time_max: 10,
                volume_min: 900,
                volume_max: 900,
                pan_min: 128,
                pan_max: 128,
                priority: u32::MAX - 2,
                instances: 1,
            }),
        );
    }

    #[test]
    fn rejects_default_time_min() {
        assert_eq!(
            random(
                Random {
                    time_min: u32::MAX,
                    ..raw()
                },
                20
            ),
            None
        );
    }

    #[test]
    fn rejects_inverted_time() {
        assert_eq!(
            random(
                Random {
                    time_max: 9,
                    ..raw()
                },
                20
            ),
            None
        );
    }

    #[test]
    fn defaults_volume_endpoints_independently() {
        let min_default = random(
            Random {
                volume_max: 40,
                ..raw()
            },
            20,
        )
        .unwrap();
        assert_eq!((min_default.volume_min, min_default.volume_max), (20, 40));
        let max_default = random(
            Random {
                volume_min: 10,
                ..raw()
            },
            20,
        )
        .unwrap();
        assert_eq!((max_default.volume_min, max_default.volume_max), (10, 20));
        assert_eq!(
            random(
                Random {
                    volume_min: 21,
                    ..raw()
                },
                20
            ),
            None
        );
    }

    #[test]
    fn defaults_pan_max_to_explicit_min_and_preserves_zero_instances() {
        let value = random(
            Random {
                pan_min: 200,
                pan_max: u32::MAX,
                priority: 7,
                instances: 0,
                ..raw()
            },
            20,
        )
        .unwrap();
        assert_eq!((value.pan_min, value.pan_max), (200, 200));
        assert_eq!((value.priority, value.instances), (7, 0));
    }

    #[test]
    fn rejects_inverted_explicit_pan() {
        assert_eq!(
            random(
                Random {
                    pan_min: 4,
                    ..raw()
                },
                20
            ),
            None
        );
    }

    #[test]
    fn pending_requires_all_gates() {
        assert!(pending(4 | 16, 100, 100, 1, 2));
        assert!(!pending(0, 100, 100, 1, 2));
        assert!(!pending(4 | 8, 100, 100, 1, 2));
        assert!(!pending(4, 101, 100, 1, 2));
        assert!(!pending(4, 100, 100, 2, 2));
        assert!(!pending(4, 100, 100, 0, 0));
    }

    #[test]
    fn live_match_blocks_an_earlier_expired_slot() {
        let mut until = [101; 128];
        let mut matching = [0; 128];
        until[0] = 99;
        matching[127] = 2;
        assert_eq!(throttle(&until, &matching, 100, 9), Throttle::Blocked);
    }

    #[test]
    fn first_expired_slot_wins_over_later_match() {
        let mut until = [101; 128];
        let mut matching = [0; 128];
        until[3] = 100;
        until[8] = 99;
        matching[8] = 1;
        assert_eq!(
            throttle(&until, &matching, 100, 9),
            Throttle::Scheduled {
                slot: 3,
                cursor: 9,
                until: 150
            },
        );
    }

    #[test]
    fn matching_slot_at_deadline_is_reusable() {
        let mut until = [101; 128];
        let mut matching = [0; 128];
        until[5] = 100;
        matching[5] = 1;
        assert_eq!(
            throttle(&until, &matching, 100, 9),
            Throttle::Scheduled {
                slot: 5,
                cursor: 9,
                until: 150
            },
        );
    }

    #[test]
    fn full_table_wraps_cursor_and_deadline() {
        assert_eq!(
            throttle(&[u64::MAX; 128], &[0; 128], u64::MAX - 1, u32::MAX),
            Throttle::Scheduled {
                slot: 127,
                cursor: 0,
                until: 48
            },
        );
    }

    #[test]
    fn position_discards_high_bits_and_wraps() {
        assert_eq!(position((1_u64 << 32) + 3, 1), 2);
        assert_eq!(position(2, u32::MAX), 3);
    }
}
