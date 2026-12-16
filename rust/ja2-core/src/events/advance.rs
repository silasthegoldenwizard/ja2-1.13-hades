/// Werte vor der Ereignisabfrage.
pub struct Plan {
    pub direct: u32,
    pub query: u32,
    pub poll: bool,
}

/// Werte nach den Rückrufen.
pub struct Commit {
    pub clock: u32,
    pub backwards: bool,
    pub clear: bool,
}

/// Bereitet den Zeitschritt vor.
pub fn begin(clock: u32, rate: u32, last: u32, mode: u8) -> Plan {
    let poll = mode != 0;
    Plan {
        direct: clock.wrapping_add(rate),
        query: if poll { clock } else { last },
        poll,
    }
}

/// Begrenzt die Uhr nach unten.
pub fn finish(current: u32, previous: u32, reset: bool, occupied: bool) -> Commit {
    Commit {
        clock: current.max(previous),
        backwards: current < previous,
        clear: reset && !occupied,
    }
}

/// Berechnet die Sekunden bis morgen um 08 Uhr 15.
pub fn tomorrow(day: u32, clock: u32) -> u32 {
    day.wrapping_add(1)
        .wrapping_mul(86_400)
        .wrapping_add(8 * 3_600 + 15 * 60)
        .wrapping_sub(clock)
}

#[cfg(test)]
mod tests {
    use super::{begin, finish, tomorrow};

    #[test]
    fn begin_covers_every_mode() {
        for mode in 0..=u8::MAX {
            for (clock, rate, last, direct) in [
                (0, 0, 7, 0),
                (10, 5, 3, 15),
                (u32::MAX - 1, 1, 9, u32::MAX),
                (u32::MAX, 1, 9, 0),
                (u32::MAX, u32::MAX, 9, u32::MAX - 1),
            ] {
                let plan = begin(clock, rate, last, mode);
                let (query, poll) = match mode {
                    0 => (last, false),
                    _ => (clock, true),
                };
                assert_eq!((plan.direct, plan.query, plan.poll), (direct, query, poll));
            }
        }
    }

    #[test]
    fn finish_compares_unsigned_clocks_without_inferring_wraps() {
        for (current, previous, clock, backwards) in [
            (0, 0, 0, false),
            (42, 42, 42, false),
            (41, 42, 42, true),
            (43, 42, 43, false),
            (0, u32::MAX, u32::MAX, true),
            (u32::MAX, 0, u32::MAX, false),
        ] {
            let commit = finish(current, previous, false, false);
            assert_eq!((commit.clock, commit.backwards), (clock, backwards));
        }
    }

    #[test]
    fn finish_covers_clear_truth_table() {
        for (reset, occupied, clear) in [
            (false, false, false),
            (false, true, false),
            (true, false, true),
            (true, true, false),
        ] {
            assert_eq!(finish(40, 41, reset, occupied).clear, clear);
        }
    }

    #[test]
    fn tomorrow_uses_the_cached_day_and_modular_difference() {
        for (day, clock) in [
            (0, 0),
            (0, 116_100),
            (0, 116_101),
            (10, 0),
            (0, u32::MAX),
            (49_709, 1),
            (49_710, 1),
            (u32::MAX - 1, u32::MAX),
            (u32::MAX, 29_701),
        ] {
            let target = (i64::from(day) + 1) * 86_400 + 29_700;
            let expected = (target - i64::from(clock)).rem_euclid(1_i64 << 32);
            assert_eq!(i64::from(tomorrow(day, clock)), expected);
        }
    }
}
