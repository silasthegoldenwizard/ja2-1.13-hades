use super::{SECONDS_PER_DAY, SECONDS_PER_MINUTE};

const MINUTES_PER_HOUR: u32 = 60;
const SECONDS_PER_HOUR: u32 = MINUTES_PER_HOUR * SECONDS_PER_MINUTE;
const MINUTES_PER_DAY: u32 = SECONDS_PER_DAY / SECONDS_PER_MINUTE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    pub seconds: u32,
    pub resolution: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Seconds,
    Minutes,
    Hours,
}

pub fn clock(seconds: u32) -> Clock {
    Clock {
        day: seconds / SECONDS_PER_DAY,
        hour: (seconds % SECONDS_PER_DAY) / SECONDS_PER_HOUR,
        minute: minutes(seconds) % MINUTES_PER_HOUR,
    }
}

pub fn minutes(seconds: u32) -> u32 {
    seconds / SECONDS_PER_MINUTE
}

pub fn minute_of_day(hour: u32, minute: u32) -> u32 {
    hour.wrapping_mul(MINUTES_PER_HOUR).wrapping_add(minute)
}

pub fn day_start(day: u32) -> u32 {
    day.wrapping_mul(SECONDS_PER_DAY)
}

pub fn day_minutes(day: u32) -> u32 {
    minutes(day_start(day))
}

pub fn midnight(seconds: u32, hour: u32, minute: u32, days: u32) -> u32 {
    minutes(seconds)
        .wrapping_add(days.wrapping_mul(MINUTES_PER_DAY))
        .wrapping_sub(minute_of_day(hour, minute))
}

pub fn daylight(hour: u32) -> bool {
    (7..21).contains(&hour)
}

pub fn resolution(ticks: u8) -> u8 {
    ticks.min(60)
}

pub fn rate(unit: Unit, value: u32) -> Rate {
    let (seconds, ticks) = match unit {
        Unit::Seconds if value == 0 => (0, 0),
        Unit::Seconds => (value, resolution((minutes(value) as u8).max(1))),
        Unit::Minutes => (
            value.wrapping_mul(SECONDS_PER_MINUTE),
            resolution(value as u8),
        ),
        Unit::Hours => (
            value.wrapping_mul(SECONDS_PER_HOUR),
            if value == 1 { 60 } else { 59 },
        ),
    };

    Rate {
        seconds,
        resolution: u32::from(ticks),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_rolls_over_after_last_second() {
        assert_eq!(
            clock(86_399),
            Clock {
                day: 0,
                hour: 23,
                minute: 59,
            }
        );
        assert_eq!(
            clock(86_400),
            Clock {
                day: 1,
                hour: 0,
                minute: 0,
            }
        );
    }

    #[test]
    fn day_minutes_divides_after_wrapping() {
        assert_eq!(day_start(49_711), 63_104);
        assert_eq!(day_minutes(49_711), 1_051);
        assert_eq!(day_start(u32::MAX), 4_294_880_896);
        assert_eq!(day_minutes(u32::MAX), 71_581_348);
    }

    #[test]
    fn midnight_uses_cached_time_and_wraps() {
        assert_eq!(midnight(45_299, 1, 2, 2), 3_572);
        assert_eq!(midnight(0, 0, 1, 0), u32::MAX);
        assert_eq!(midnight(0, 0, 0, u32::MAX), u32::MAX - 1_439);
        assert_eq!(minute_of_day(u32::MAX, 60), 0);
    }

    #[test]
    fn daylight_has_inclusive_start_and_exclusive_end() {
        assert!(!daylight(6));
        assert!(daylight(7));
        assert!(daylight(20));
        assert!(!daylight(21));
        assert!(!daylight(u32::MAX));
    }

    #[test]
    fn seconds_and_minutes_narrow_before_clamping() {
        assert_eq!(resolution(u8::MAX), 60);
        assert_eq!(rate(Unit::Seconds, 0).resolution, 0);
        assert_eq!(rate(Unit::Seconds, 59).resolution, 1);
        assert_eq!(rate(Unit::Seconds, 255 * 60).resolution, 60);
        assert_eq!(rate(Unit::Seconds, 256 * 60).resolution, 1);
        assert_eq!(rate(Unit::Minutes, 256).resolution, 0);
        assert_eq!(rate(Unit::Minutes, u32::MAX).seconds, u32::MAX - 59);
    }

    #[test]
    fn hourly_resolution_is_sixty_only_for_one_hour() {
        assert_eq!(rate(Unit::Hours, 0).resolution, 59);
        assert_eq!(rate(Unit::Hours, 1).resolution, 60);
        assert_eq!(
            rate(Unit::Hours, u32::MAX),
            Rate {
                seconds: u32::MAX - 3_599,
                resolution: 59,
            }
        );
    }
}
