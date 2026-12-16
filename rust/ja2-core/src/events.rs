pub mod advance;
pub mod atmosphere;
pub mod compression;
pub mod control;
pub mod environment;
pub mod forecast;
pub mod lightning;
pub mod notice;
pub mod overlay;
pub mod record;
pub mod route;
pub mod standing;
pub mod tick;
pub mod weather;
pub mod wire;
pub mod world;

const SECONDS_PER_MINUTE: u32 = 60;
const SECONDS_PER_DAY: u32 = 86_400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Units {
    Minutes,
    Seconds,
}

impl Units {
    fn to_seconds(self, value: u32) -> u32 {
        match self {
            Self::Minutes => value.wrapping_mul(SECONDS_PER_MINUTE),
            Self::Seconds => value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeBase {
    Absolute,
    Today,
    FutureDay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Schedule {
    Once(TimeBase),
    Ranged(TimeBase),
    Daily,
    Periodic,
    PeriodicWithInitialOffset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
    pub units: Units,
    pub schedule: Schedule,
}

impl Mode {
    pub fn from_legacy(code: u8) -> Option<Self> {
        let schedule = match code / 2 {
            0 => Schedule::Once(TimeBase::Absolute),
            1 => Schedule::Once(TimeBase::Today),
            2 => Schedule::Once(TimeBase::FutureDay),
            3 => Schedule::Ranged(TimeBase::Absolute),
            4 => Schedule::Ranged(TimeBase::Today),
            5 => Schedule::Ranged(TimeBase::FutureDay),
            6 => Schedule::Daily,
            7 => Schedule::Periodic,
            8 => Schedule::PeriodicWithInitialOffset,
            _ => return None,
        };
        let units = if code & 1 == 0 {
            Units::Minutes
        } else {
            Units::Seconds
        };
        Some(Self { units, schedule })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Kind {
    Once = 0,
    Ranged = 1,
    EndOfRange = 2,
    Daily = 3,
    Periodic = 4,
}

impl Kind {
    pub fn from_legacy(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Once),
            1 => Some(Self::Ranged),
            2 => Some(Self::EndOfRange),
            3 => Some(Self::Daily),
            4 => Some(Self::Periodic),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub kind: Kind,
    pub time: u32,
    pub offset: u32,
}

fn based_time(base: TimeBase, units: Units, day_start: u32, stamp: u32, future_day: u32) -> u32 {
    let start = match base {
        TimeBase::Absolute => return units.to_seconds(stamp),
        TimeBase::Today => day_start,
        TimeBase::FutureDay => world::day_start(future_day),
    };

    match (base, units) {
        (_, Units::Minutes) => units.to_seconds((start / SECONDS_PER_MINUTE).wrapping_add(stamp)),
        // Legacy future-day seconds also truncate the wrapped day start to minutes.
        (TimeBase::FutureDay, Units::Seconds) => Units::Minutes
            .to_seconds(start / SECONDS_PER_MINUTE)
            .wrapping_add(stamp),
        (_, Units::Seconds) => start.wrapping_add(stamp),
    }
}

pub fn plan(mode: Mode, day: u32, stamp: u32, length: u32, days: u32) -> Plan {
    let units = mode.units;
    let day_start = world::day_start(day);
    let offset = units.to_seconds(length);
    let time_at = |base| based_time(base, units, day_start, stamp, day.wrapping_add(days));

    let (kind, time, offset) = match mode.schedule {
        Schedule::Once(base) => (Kind::Once, time_at(base), 0),
        Schedule::Ranged(base) => (Kind::Ranged, time_at(base), offset),
        Schedule::Daily => (
            Kind::Daily,
            day_start.wrapping_add(units.to_seconds(stamp)),
            0,
        ),
        Schedule::Periodic => (Kind::Periodic, day_start.wrapping_add(offset), offset),
        Schedule::PeriodicWithInitialOffset => (
            Kind::Periodic,
            day_start.wrapping_add(units.to_seconds(stamp)),
            offset,
        ),
    };
    Plan { kind, time, offset }
}

pub fn follow(kind: Kind, time: u32, offset: u32) -> Option<Plan> {
    let (kind, delay, offset) = match kind {
        Kind::Ranged => (Kind::EndOfRange, offset, 0),
        Kind::Daily => (Kind::Daily, SECONDS_PER_DAY, 0),
        Kind::Periodic => (Kind::Periodic, offset, offset),
        Kind::Once | Kind::EndOfRange => return None,
    };
    Some(Plan {
        kind,
        time: time.wrapping_add(delay),
        offset,
    })
}

pub fn due(time: u32, clock: u32, adjustment: u32) -> bool {
    time <= clock.wrapping_add(adjustment)
}

pub fn allowed(processing: bool, running: u32, time: u32) -> bool {
    !processing || time > running
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_plan(code: u8, day: u32, stamp: u32, length: u32, days: u32) -> Option<Plan> {
        Mode::from_legacy(code).map(|mode| plan(mode, day, stamp, length, days))
    }

    #[test]
    fn all_modes() {
        use Kind::{Daily, Once, Periodic, Ranged};

        let expected = [
            (Once, 180, 0),
            (Once, 3, 0),
            (Once, 172_980, 0),
            (Once, 172_803, 0),
            (Once, 518_580, 0),
            (Once, 518_403, 0),
            (Ranged, 180, 300),
            (Ranged, 3, 5),
            (Ranged, 172_980, 300),
            (Ranged, 172_803, 5),
            (Ranged, 518_580, 300),
            (Ranged, 518_403, 5),
            (Daily, 172_980, 0),
            (Daily, 172_803, 0),
            (Periodic, 173_100, 300),
            (Periodic, 172_805, 5),
            (Periodic, 172_980, 300),
            (Periodic, 172_803, 5),
        ];
        for (code, (kind, time, offset)) in (0_u8..18).zip(expected) {
            assert_eq!(
                legacy_plan(code, 2, 3, 5, 4),
                Some(Plan { kind, time, offset }),
                "mode {code}"
            );
        }
        for code in 18..=u8::MAX {
            assert_eq!(Mode::from_legacy(code), None);
        }
    }

    #[test]
    fn overflow_and_rounding() {
        let time = |code, day, stamp, days| legacy_plan(code, day, stamp, 0, days).map(|p| p.time);

        assert_eq!(time(0, 0, u32::MAX, 0), Some(u32::MAX - 59));
        assert_eq!(time(2, 1, u32::MAX, 0), Some(86_340));
        assert_eq!(time(3, 1, u32::MAX, 0), Some(86_399));
        assert_eq!(time(4, u32::MAX, 1, 2), Some(86_460));
        assert_eq!(time(5, u32::MAX, 1, 2), Some(86_401));
        assert_eq!(time(2, 49_711, 1, 0), Some(63_120));
        assert_eq!(time(3, 49_711, 1, 0), Some(63_105));
        assert_eq!(time(4, 49_710, 1, 1), Some(63_120));
        assert_eq!(time(5, 49_710, 1, 1), Some(63_061));
        assert_eq!(time(12, 49_711, 1, 0), Some(63_164));
        assert_eq!(
            legacy_plan(14, 1, 9, u32::MAX, 0),
            Some(Plan {
                kind: Kind::Periodic,
                time: 86_340,
                offset: u32::MAX - 59,
            })
        );
    }

    #[test]
    fn recurrence_and_predicates() {
        use Kind::{Daily, EndOfRange, Once, Periodic, Ranged};

        for (kind, next_kind, time, offset) in [
            (Ranged, EndOfRange, 1, 0),
            (Daily, Daily, 86_399, 0),
            (Periodic, Periodic, 1, 2),
        ] {
            assert_eq!(
                follow(kind, u32::MAX, 2),
                Some(Plan {
                    kind: next_kind,
                    time,
                    offset,
                })
            );
        }
        assert_eq!(follow(Once, 0, 0), None);
        assert_eq!(follow(EndOfRange, 0, 0), None);

        assert!(due(0, u32::MAX, 1));
        assert!(!due(1, u32::MAX, 1));
        assert!(due(u32::MAX, u32::MAX, 0));
        assert!(allowed(false, u32::MAX, 0));
        assert!(!allowed(true, 9, 8));
        assert!(!allowed(true, 9, 9));
        assert!(allowed(true, 9, 10));
        assert!(!allowed(true, u32::MAX, u32::MAX));
    }
}
