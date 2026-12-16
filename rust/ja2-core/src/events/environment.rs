use crate::daylight::{DAWN_START, DUSK_START};

pub const DAYLIGHT_ENTRY_COUNT: usize = 30;

const NORMAL_LIGHTLEVEL_NIGHT: u8 = 12;
const NORMAL_LIGHTLEVEL_DAY: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightHours {
    pub night_on: u8,
    pub night_off: u8,
    pub prime_on: u8,
    pub prime_off: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DaylightEntry {
    pub minute: u32,
    pub event: DaylightEvent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DaylightEvent {
    Light(u8),
    Temperature(TemperatureCode),
    NightOn,
    NightOff,
    PrimeOn,
    PrimeOff,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemperatureCode {
    DesertCool = 0,
    DesertWarm = 1,
    DesertHot = 2,
    GlobalCool = 3,
    GlobalWarm = 4,
    GlobalHot = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Temperature {
    Cool = 0,
    Warm = 1,
    Hot = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemperatureWrite {
    None,
    Desert(Temperature),
    Global(Temperature),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    Rain,
    Thunderstorms,
    Sandstorm,
    Snow,
    Other,
}

impl From<u32> for Weather {
    fn from(raw: u32) -> Self {
        match raw {
            1 => Self::Rain,
            2 => Self::Thunderstorms,
            3 => Self::Sandstorm,
            4 => Self::Snow,
            _ => Self::Other,
        }
    }
}

const fn entry(minute: u32, event: DaylightEvent) -> DaylightEntry {
    DaylightEntry { minute, event }
}

const fn hour_minute(hour: u8) -> u32 {
    if hour == 24 {
        0
    } else {
        hour as u32 * 60
    }
}

const fn temperature_entry(hour: u8, code: TemperatureCode) -> DaylightEntry {
    entry(hour_minute(hour), DaylightEvent::Temperature(code))
}

/// Tagesplan in Einfügereihenfolge. Bei gleichen Uhrzeiten entscheidet die Reihenfolge.
pub fn daylight_plan(hours: LightHours) -> [DaylightEntry; DAYLIGHT_ENTRY_COUNT] {
    use DaylightEvent::{Light, NightOff, NightOn, PrimeOff, PrimeOn};
    use TemperatureCode::{DesertCool, DesertHot, DesertWarm, GlobalCool, GlobalHot, GlobalWarm};

    let temperatures = [
        temperature_entry(8, DesertWarm),
        temperature_entry(9, DesertHot),
        temperature_entry(17, DesertWarm),
        temperature_entry(19, DesertCool),
        temperature_entry(9, GlobalWarm),
        temperature_entry(12, GlobalHot),
        temperature_entry(14, GlobalWarm),
        temperature_entry(17, GlobalCool),
    ];

    core::array::from_fn(|index| match index {
        0..=8 => entry(
            DAWN_START + 2 * index as u32,
            Light(NORMAL_LIGHTLEVEL_NIGHT - 1 - index as u8),
        ),
        9..=16 => temperatures[index - 9],
        17..=25 => {
            let step = (index - 17) as u8;
            entry(
                DUSK_START + 2 * u32::from(step),
                Light(NORMAL_LIGHTLEVEL_DAY + 1 + step),
            )
        }
        26 => entry(hour_minute(hours.night_on), NightOn),
        27 => entry(hour_minute(hours.night_off), NightOff),
        28 => entry(hour_minute(hours.prime_on), PrimeOn),
        _ => entry(hour_minute(hours.prime_off), PrimeOff),
    })
}

pub const fn temperature_write(code: u8) -> TemperatureWrite {
    use Temperature::{Cool, Hot, Warm};
    use TemperatureWrite::{Desert, Global, None};

    match code {
        x if x == TemperatureCode::DesertCool as u8 => Desert(Cool),
        x if x == TemperatureCode::DesertWarm as u8 => Desert(Warm),
        x if x == TemperatureCode::DesertHot as u8 => Desert(Hot),
        x if x == TemperatureCode::GlobalCool as u8 => Global(Cool),
        x if x == TemperatureCode::GlobalWarm as u8 => Global(Warm),
        x if x == TemperatureCode::GlobalHot as u8 => Global(Hot),
        _ => None,
    }
}

pub fn sector_temperature(depth: i8, desert: bool, weather: Weather, local: u8, global: u8) -> i8 {
    let raw = if depth > 0 {
        Temperature::Cool as u8
    } else if desert && !matches!(weather, Weather::Rain | Weather::Thunderstorms) {
        local
    } else {
        global
    };
    i8::from_ne_bytes([raw])
}

const LIGHT_SPR_ACTIVE: u32 = 0x0001;
const LIGHT_SPR_ON: u32 = 0x0002;
const MERC_LIGHT: u32 = 0x0040;
const LIGHT_PRIMETIME: u32 = 0x0080;
const LIGHT_NIGHTTIME: u32 = 0x0100;
const HOT_DAY_LIGHTLEVEL: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteLightGroup {
    Night,
    Prime,
}

impl SpriteLightGroup {
    pub const fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Night),
            1 => Some(Self::Prime),
            _ => None,
        }
    }
}

/// Entscheidet anhand der aktuellen Sprite-Flags, ob geschaltet werden muss.
pub const fn sprite_power(flags: u32, group: SpriteLightGroup, on: bool) -> bool {
    let group_bit = match group {
        SpriteLightGroup::Night => LIGHT_NIGHTTIME,
        SpriteLightGroup::Prime => LIGHT_PRIMETIME,
    };
    let required = LIGHT_SPR_ACTIVE | group_bit;
    flags & required == required && flags & MERC_LIGHT == 0 && (flags & LIGHT_SPR_ON != 0) != on
}

pub const fn ambient_light(environment: u8, temperature: i8) -> u8 {
    if temperature == Temperature::Hot as i8 {
        HOT_DAY_LIGHTLEVEL
    } else {
        environment
    }
}

pub fn weather_light(ambient: u8, environment: u8, weather: Weather) -> u8 {
    let adjustment = match weather {
        Weather::Rain | Weather::Snow => 1,
        Weather::Thunderstorms => 2,
        Weather::Sandstorm => 5,
        Weather::Other => return ambient,
    };
    // Wie in C++ erst nach der Addition begrenzen.
    (u16::from(environment) + adjustment).min(u16::from(NORMAL_LIGHTLEVEL_NIGHT)) as u8
}

#[cfg(test)]
mod light_tests {
    use super::*;

    #[test]
    fn sprite_power_uses_live_state_and_group_bits() {
        let overlap = 0x0180;
        let irrelevant = 0x8000_003c;
        for (group, own, other) in [
            (SpriteLightGroup::Night, 0x0100, 0x0080),
            (SpriteLightGroup::Prime, 0x0080, 0x0100),
        ] {
            for bits in [own, overlap, own | irrelevant, overlap | irrelevant] {
                let active = bits | 0x0001;
                assert!(sprite_power(active, group, true));
                assert!(!sprite_power(active, group, false));
                assert!(!sprite_power(active | 0x0002, group, true));
                assert!(sprite_power(active | 0x0002, group, false));
                assert!(!sprite_power(active | 0x0040, group, true));
                assert!(!sprite_power(active | 0x0042, group, false));
                assert!(!sprite_power(bits, group, true));
                assert!(!sprite_power(bits | 0x0002, group, false));
            }
            assert!(!sprite_power(other | 0x0001 | irrelevant, group, true));
            assert!(!sprite_power(other | 0x0003 | irrelevant, group, false));
            assert!(!sprite_power(u32::MAX, group, true));
            assert!(!sprite_power(u32::MAX, group, false));
        }
    }

    #[test]
    fn unknown_groups_reject_and_unknown_weather_keeps_ambient() {
        assert_eq!(SpriteLightGroup::from_raw(2), None);
        assert_eq!(SpriteLightGroup::from_raw(u8::MAX), None);
        for raw in [5, 0x0001_0001, u32::MAX] {
            assert_eq!(Weather::from(raw), Weather::Other);
        }
    }

    #[test]
    fn ambient_only_overrides_hot() {
        assert_eq!(ambient_light(0, 2), 2);
        assert_eq!(ambient_light(u8::MAX, 2), 2);
        for temperature in [i8::MIN, -1, 0, 1, 3, i8::MAX] {
            assert_eq!(ambient_light(u8::MAX, temperature), u8::MAX);
        }
    }

    #[test]
    fn weather_uses_environment_only_for_known_adjustments() {
        use Weather::{Other, Rain, Sandstorm, Snow, Thunderstorms};

        assert_eq!(weather_light(200, 7, Other), 200);
        for (weather, adjustment) in [(Rain, 1), (Thunderstorms, 2), (Sandstorm, 5), (Snow, 1)] {
            assert_eq!(weather_light(2, 0, weather), adjustment);
            assert_eq!(weather_light(2, 6, weather), 6 + adjustment);
            assert_eq!(weather_light(2, 12 - adjustment, weather), 12);
            assert_eq!(weather_light(2, 13 - adjustment, weather), 12);
            assert_eq!(weather_light(2, u8::MAX, weather), 12);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_times_keep_insertion_order() {
        use DaylightEvent::{NightOff, NightOn, PrimeOff, PrimeOn, Temperature};
        use TemperatureCode::{DesertHot, DesertWarm, GlobalCool, GlobalWarm};

        let plan = daylight_plan(LightHours {
            night_on: 9,
            night_off: 17,
            prime_on: 9,
            prime_off: 17,
        });

        for (minute, expected) in [
            (
                540,
                [
                    Temperature(DesertHot),
                    Temperature(GlobalWarm),
                    NightOn,
                    PrimeOn,
                ],
            ),
            (
                1020,
                [
                    Temperature(DesertWarm),
                    Temperature(GlobalCool),
                    NightOff,
                    PrimeOff,
                ],
            ),
        ] {
            assert!(plan
                .iter()
                .filter(|event| event.minute == minute)
                .map(|event| event.event)
                .eq(expected));
        }
    }

    #[test]
    fn sector_weather_and_depth() {
        for depth in [i8::MIN, -1, 0] {
            for raw in [0u32, 3, 4, 5, 0x101, u32::MAX] {
                assert_eq!(sector_temperature(depth, true, Weather::from(raw), 2, 1), 2);
            }
            assert_eq!(sector_temperature(depth, true, Weather::Rain, 2, 1), 1);
            assert_eq!(
                sector_temperature(depth, true, Weather::Thunderstorms, 2, 1),
                1
            );
            assert_eq!(sector_temperature(depth, false, Weather::Other, 2, 1), 1);
        }
        for depth in [1, i8::MAX] {
            assert_eq!(sector_temperature(depth, true, Weather::Other, 255, 128), 0);
        }
    }
}
