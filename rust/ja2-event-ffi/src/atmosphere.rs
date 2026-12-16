use ja2_core::events::atmosphere::{self, WeatherChange, WeatherLoopAction, WeatherSector};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2WeatherChange {
    pub invalid: u8,
    pub write: u8,
    pub notify: u8,
    pub relight: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2WeatherLoop {
    pub action: u8,
    pub volume: u8,
    pub check_lightning: u8,
}

#[no_mangle]
pub extern "C" fn ja2_event_weather_sector(x: i16, y: i16, depth: i8) -> u16 {
    WeatherSector::from_coordinates(x, y, depth).map_or(256, |sector| u16::from(sector.index()))
}

#[no_mangle]
pub extern "C" fn ja2_event_change_weather(
    previous: u32,
    requested: u8,
    sector: u8,
    current: u16,
    covered: u8,
) -> Ja2WeatherChange {
    let current = u8::try_from(current).ok().map(WeatherSector::from);
    let (invalid, write, notify, relight) =
        match atmosphere::change_weather(previous, requested, sector.into(), current, covered != 0)
        {
            WeatherChange::Invalid => (true, false, false, false),
            WeatherChange::Unchanged => (false, false, false, false),
            WeatherChange::Write { notify, relight } => (false, true, notify, relight),
        };

    Ja2WeatherChange {
        invalid: u8::from(invalid),
        write: u8::from(write),
        notify: u8::from(notify),
        relight: u8::from(relight),
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_weather_loop(weather: u32, enabled: u8, active: u8) -> Ja2WeatherLoop {
    let decision = atmosphere::weather_loop(weather.into(), enabled == 1, active != 0);
    let (action, volume) = match decision.action {
        WeatherLoopAction::Hold => (0, 0),
        WeatherLoopAction::Stop => (1, 0),
        WeatherLoopAction::StartRain(volume) => (2, volume),
        WeatherLoopAction::StartWind(volume) => (3, volume),
    };

    Ja2WeatherLoop {
        action,
        volume,
        check_lightning: u8::from(decision.check_lightning),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_current_sector_does_not_alias_a_surface_sector() {
        assert_eq!(ja2_event_weather_sector(16, 16, 0), 255);
        assert_eq!(ja2_event_weather_sector(16, 16, -1), 256);

        for current in [256, 511, u16::MAX] {
            assert_eq!(
                ja2_event_change_weather(0, 1, current as u8, current, 0),
                Ja2WeatherChange {
                    invalid: 0,
                    write: 1,
                    notify: 0,
                    relight: 0,
                }
            );
        }
    }

    #[test]
    fn noncanonical_boolean_values_follow_the_cpp_checks() {
        assert_eq!(
            ja2_event_change_weather(256, 0, 255, 255, 2),
            Ja2WeatherChange {
                invalid: 0,
                write: 1,
                notify: 1,
                relight: 0,
            }
        );

        for (weather, enabled, active, action, volume, check_lightning) in [
            (2, 2, 0, 0, 0, 1),
            (0, 255, 1, 0, 0, 0),
            (0, 1, 2, 1, 0, 0),
            (0x8000_0002, 1, 1, 1, 0, 0),
            (1, 1, 0, 2, 70, 1),
            (2, 1, 0, 2, 140, 1),
            (3, 1, 0, 3, 105, 1),
        ] {
            assert_eq!(
                ja2_event_weather_loop(weather, enabled, active),
                Ja2WeatherLoop {
                    action,
                    volume,
                    check_lightning,
                }
            );
        }
    }
}
