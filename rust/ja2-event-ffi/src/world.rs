use ja2_core::events::world;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2EventClock {
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2EventRate {
    pub ok: u32,
    pub seconds: u32,
    pub resolution: u32,
}

#[no_mangle]
pub extern "C" fn ja2_event_clock(seconds: u32) -> Ja2EventClock {
    let world::Clock { day, hour, minute } = world::clock(seconds);
    Ja2EventClock { day, hour, minute }
}

#[no_mangle]
pub extern "C" fn ja2_event_minutes(seconds: u32) -> u32 {
    world::minutes(seconds)
}

#[no_mangle]
pub extern "C" fn ja2_event_minute_of_day(hour: u32, minute: u32) -> u32 {
    world::minute_of_day(hour, minute)
}

#[no_mangle]
pub extern "C" fn ja2_event_day_start(day: u32) -> u32 {
    world::day_start(day)
}

#[no_mangle]
pub extern "C" fn ja2_event_day_minutes(day: u32) -> u32 {
    world::day_minutes(day)
}

#[no_mangle]
pub extern "C" fn ja2_event_midnight(seconds: u32, hour: u32, minute: u32, days: u32) -> u32 {
    world::midnight(seconds, hour, minute, days)
}

#[no_mangle]
pub extern "C" fn ja2_event_daylight(hour: u32) -> u8 {
    u8::from(world::daylight(hour))
}

#[no_mangle]
pub extern "C" fn ja2_event_resolution(ticks: u8) -> u8 {
    world::resolution(ticks)
}

#[no_mangle]
pub extern "C" fn ja2_event_rate(unit: u8, value: u32) -> Ja2EventRate {
    let unit = match unit {
        0 => world::Unit::Seconds,
        1 => world::Unit::Minutes,
        2 => world::Unit::Hours,
        _ => return Ja2EventRate::default(),
    };
    let world::Rate {
        seconds,
        resolution,
    } = world::rate(unit, value);
    Ja2EventRate {
        ok: 1,
        seconds,
        resolution,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_units_return_all_zeros() {
        assert_eq!(ja2_event_rate(3, 1), Ja2EventRate::default());
        assert_eq!(ja2_event_rate(u8::MAX, u32::MAX), Ja2EventRate::default());
        assert_eq!(ja2_event_rate(0, 0).ok, 1);
    }
}
