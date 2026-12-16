use super::{environment::Weather, weather::sector_id};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherSector(u8);

impl WeatherSector {
    pub fn from_coordinates(x: i16, y: i16, depth: i8) -> Option<Self> {
        (depth == 0).then(|| Self(sector_id(x, y)))
    }

    pub fn index(self) -> u8 {
        self.0
    }
}

impl From<u8> for WeatherSector {
    fn from(index: u8) -> Self {
        Self(index)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeatherChange {
    Invalid,
    Unchanged,
    Write { notify: bool, relight: bool },
}

pub fn change_weather(
    previous: u32,
    requested: u8,
    sector: WeatherSector,
    current: Option<WeatherSector>,
    covered: bool,
) -> WeatherChange {
    if requested >= 5 {
        return WeatherChange::Invalid;
    }
    if previous == u32::from(requested) {
        return WeatherChange::Unchanged;
    }

    let notify = current == Some(sector);
    WeatherChange::Write {
        notify,
        relight: notify && !covered,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeatherLoopAction {
    Hold,
    Stop,
    StartRain(u8),
    StartWind(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherLoop {
    pub action: WeatherLoopAction,
    pub check_lightning: bool,
}

pub fn weather_loop(weather: Weather, enabled: bool, active: bool) -> WeatherLoop {
    use WeatherLoopAction::{Hold, StartRain, StartWind, Stop};

    let start = match weather {
        Weather::Rain => Some(StartRain(70)),
        Weather::Thunderstorms => Some(StartRain(140)),
        Weather::Sandstorm => Some(StartWind(105)),
        Weather::Snow | Weather::Other => None,
    };

    WeatherLoop {
        action: match (enabled, active, start) {
            (true, false, Some(action)) => action,
            (true, true, None) => Stop,
            _ => Hold,
        },
        check_lightning: start.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_sector_wraps_without_validating_coordinates() {
        for (x, y, index) in [
            (1, 1, 0),
            (16, 16, 255),
            (0, 0, 239),
            (i16::MIN, i16::MIN, 239),
            (i16::MAX, i16::MAX, 222),
            (i16::MIN, i16::MAX, 223),
            (i16::MAX, i16::MIN, 238),
        ] {
            assert_eq!(WeatherSector::from_coordinates(x, y, 0), Some(index.into()));
        }

        for depth in [i8::MIN, -1, 1, i8::MAX] {
            assert_eq!(WeatherSector::from_coordinates(1, 1, depth), None);
        }
    }

    #[test]
    fn weather_change_validates_only_the_request_and_compares_all_bits() {
        let sector = 255.into();

        for requested in [5, u8::MAX] {
            assert_eq!(
                change_weather(u32::from(requested), requested, sector, Some(sector), false),
                WeatherChange::Invalid
            );
        }

        assert_eq!(
            change_weather(4, 4, sector, Some(sector), false),
            WeatherChange::Unchanged
        );

        for (previous, current, covered, notify, relight) in [
            (0x8000_0000, Some(sector), false, true, true),
            (u32::MAX, Some(sector), true, true, false),
            (1, Some(0.into()), false, false, false),
            (1, None, false, false, false),
        ] {
            assert_eq!(
                change_weather(previous, 0, sector, current, covered),
                WeatherChange::Write { notify, relight }
            );
        }
    }

    #[test]
    fn weather_loop_keeps_lightning_check_independent_of_audio() {
        use WeatherLoopAction::{Hold, StartRain, StartWind, Stop};

        for (raw, start) in [(1, StartRain(70)), (2, StartRain(140)), (3, StartWind(105))] {
            for (enabled, active, action) in [
                (true, false, start),
                (true, true, Hold),
                (false, false, Hold),
                (false, true, Hold),
            ] {
                assert_eq!(
                    weather_loop(raw.into(), enabled, active),
                    WeatherLoop {
                        action,
                        check_lightning: true,
                    }
                );
            }
        }

        for raw in [0, 4, 5, 0x8000_0002, u32::MAX] {
            for (enabled, active, action) in
                [(true, true, Stop), (true, false, Hold), (false, true, Hold)]
            {
                assert_eq!(
                    weather_loop(raw.into(), enabled, active),
                    WeatherLoop {
                        action,
                        check_lightning: false,
                    }
                );
            }
        }
    }
}
