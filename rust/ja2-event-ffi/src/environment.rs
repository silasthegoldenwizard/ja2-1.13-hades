use ja2_core::events::environment::{
    self, DaylightEntry, DaylightEvent, LightHours, TemperatureWrite,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2DaylightEntry {
    pub minute: u16,
    pub kind: u8,
    pub param: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2DaylightPlan {
    pub entries: [Ja2DaylightEntry; 30],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2TemperatureWrite {
    pub target: u8,
    pub value: u8,
}

fn abi_daylight_entry(entry: DaylightEntry) -> Ja2DaylightEntry {
    let (kind, param) = match entry.event {
        DaylightEvent::Light(level) => (0, level),
        DaylightEvent::Temperature(code) => (1, code as u8),
        DaylightEvent::NightOn => (2, 0),
        DaylightEvent::NightOff => (3, 0),
        DaylightEvent::PrimeOn => (4, 0),
        DaylightEvent::PrimeOff => (5, 0),
    };
    Ja2DaylightEntry {
        // Auch 255 Stunden ergeben nur 15_300 Minuten.
        minute: entry.minute as u16,
        kind,
        param,
    }
}

/// C++ registriert die Einträge einmal pro Kampagne in Array-Reihenfolge.
#[no_mangle]
pub extern "C" fn ja2_event_daylight_plan(
    night_on: u8,
    night_off: u8,
    prime_on: u8,
    prime_off: u8,
) -> Ja2DaylightPlan {
    let hours = LightHours {
        night_on,
        night_off,
        prime_on,
        prime_off,
    };
    Ja2DaylightPlan {
        entries: environment::daylight_plan(hours).map(abi_daylight_entry),
    }
}

/// C++ setzt gfDoLighting danach immer auf TRUE, auch bei target == 0.
#[no_mangle]
pub extern "C" fn ja2_event_temperature(code: u8) -> Ja2TemperatureWrite {
    let (target, value) = match environment::temperature_write(code) {
        TemperatureWrite::None => (0, 0),
        TemperatureWrite::Desert(temperature) => (1, temperature as u8),
        TemperatureWrite::Global(temperature) => (2, temperature as u8),
    };
    Ja2TemperatureWrite { target, value }
}

/// C++ fragt die Wüste nur bei depth <= 0 ab und liest nur dann bei Wüste
/// das Wetter des Weltsektors. Für nicht gelesene Werte übergibt es Null.
#[no_mangle]
pub extern "C" fn ja2_event_sector_temperature(
    depth: i8,
    desert: u8,
    weather: u32,
    local: u8,
    global: u8,
) -> i8 {
    environment::sector_temperature(depth, desert != 0, weather.into(), local, global)
}

/// C++ behält die Schleife 0..4095 (inklusive) und übergibt die aktuellen Flags.
#[no_mangle]
pub extern "C" fn ja2_event_sprite_power(flags: u32, group: u8, on: u8) -> u8 {
    let Some(group) = environment::SpriteLightGroup::from_raw(group) else {
        return 0;
    };
    let on = match on {
        0 => false,
        1 => true,
        _ => return 0,
    };
    u8::from(environment::sprite_power(flags, group, on))
}

/// C++ ruft dies nur außerhalb des Netzwerks und nach `SectorTemperature` auf.
#[no_mangle]
pub extern "C" fn ja2_event_ambient_light(environment: u8, temperature: i8) -> u8 {
    environment::ambient_light(environment, temperature)
}

/// C++ bestimmt zuerst `ambient` und ruft dies nur ohne Keller oder Höhle auf.
/// `environment` ist der unveränderte Wert von `gubEnvLightValue`.
#[no_mangle]
pub extern "C" fn ja2_event_weather_light(ambient: u8, environment: u8, weather: u32) -> u8 {
    environment::weather_light(ambient, environment, weather.into())
}

#[cfg(test)]
mod light_tests {
    use super::*;

    #[test]
    fn sprite_abi_decodes_group_and_switch() {
        for (group, flags, other_flags) in [(0, 0x0101, 0x0081), (1, 0x0081, 0x0101)] {
            assert_eq!(ja2_event_sprite_power(flags, group, 1), 1);
            assert_eq!(ja2_event_sprite_power(flags | 2, group, 0), 1);
            assert_eq!(ja2_event_sprite_power(other_flags, group, 1), 0);
            assert_eq!(ja2_event_sprite_power(other_flags | 2, group, 0), 0);
            assert_eq!(ja2_event_sprite_power(0x8000_01bd, group, 1), 1);
            assert_eq!(ja2_event_sprite_power(0x8000_01bf, group, 0), 1);
        }
        for invalid in 2..=u8::MAX {
            assert_eq!(ja2_event_sprite_power(0x0181, invalid, 1), 0);
            assert_eq!(ja2_event_sprite_power(0x0183, invalid, 0), 0);
            assert_eq!(ja2_event_sprite_power(0x0181, 0, invalid), 0);
            assert_eq!(ja2_event_sprite_power(0x0183, 1, invalid), 0);
        }
    }

    #[test]
    fn ambient_abi_preserves_signed_temperature() {
        assert_eq!(ja2_event_ambient_light(7, 2), 2);
        assert_eq!(ja2_event_ambient_light(0, i8::MIN), 0);
        assert_eq!(ja2_event_ambient_light(u8::MAX, i8::MAX), u8::MAX);
    }

    #[test]
    fn weather_abi_does_not_truncate_or_mix_light_values() {
        for (weather, expected) in [
            (0, 2),
            (1, 8),
            (2, 9),
            (3, 12),
            (4, 8),
            (5, 2),
            (0x0001_0001, 2),
            (u32::MAX, 2),
        ] {
            assert_eq!(ja2_event_weather_light(2, 7, weather), expected);
        }
        assert_eq!(ja2_event_weather_light(0, u8::MAX, 3), 12);
        assert_eq!(ja2_event_weather_light(u8::MAX, 0, 0), u8::MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(size_of::<Ja2DaylightEntry>(), 4);
        assert_eq!(align_of::<Ja2DaylightEntry>(), align_of::<u16>());
        assert_eq!(offset_of!(Ja2DaylightEntry, minute), 0);
        assert_eq!(offset_of!(Ja2DaylightEntry, kind), 2);
        assert_eq!(offset_of!(Ja2DaylightEntry, param), 3);

        assert_eq!(size_of::<Ja2DaylightPlan>(), 120);
        assert_eq!(
            align_of::<Ja2DaylightPlan>(),
            align_of::<Ja2DaylightEntry>()
        );
        assert_eq!(offset_of!(Ja2DaylightPlan, entries), 0);

        assert_eq!(size_of::<Ja2TemperatureWrite>(), 2);
        assert_eq!(align_of::<Ja2TemperatureWrite>(), 1);
        assert_eq!(offset_of!(Ja2TemperatureWrite, target), 0);
        assert_eq!(offset_of!(Ja2TemperatureWrite, value), 1);
    }

    #[test]
    fn daily_schedule_in_call_order() {
        assert_eq!(
            ja2_event_daylight_plan(21, 7, 21, 24).entries.map(|entry| (
                entry.minute,
                entry.kind,
                entry.param
            )),
            [
                (407, 0, 11),
                (409, 0, 10),
                (411, 0, 9),
                (413, 0, 8),
                (415, 0, 7),
                (417, 0, 6),
                (419, 0, 5),
                (421, 0, 4),
                (423, 0, 3),
                (480, 1, 1),
                (540, 1, 2),
                (1020, 1, 1),
                (1140, 1, 0),
                (540, 1, 4),
                (720, 1, 5),
                (840, 1, 4),
                (1020, 1, 3),
                (1257, 0, 4),
                (1259, 0, 5),
                (1261, 0, 6),
                (1263, 0, 7),
                (1265, 0, 8),
                (1267, 0, 9),
                (1269, 0, 10),
                (1271, 0, 11),
                (1273, 0, 12),
                (1260, 2, 0),
                (420, 3, 0),
                (1260, 4, 0),
                (0, 5, 0),
            ]
        );
    }

    #[test]
    fn only_hour_24_wraps_to_zero() {
        for hour in u8::MIN..=u8::MAX {
            let expected = if hour == 24 { 0 } else { u16::from(hour) * 60 };
            let plan = ja2_event_daylight_plan(hour, hour, hour, hour);
            for (entry, kind) in plan.entries[26..].iter().zip(2u8..=5) {
                assert_eq!((entry.minute, entry.kind, entry.param), (expected, kind, 0));
            }
        }
    }

    #[test]
    fn all_temperature_codes() {
        for (code, (target, value)) in (0u8..).zip([(1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (2, 2)])
        {
            assert_eq!(
                ja2_event_temperature(code),
                Ja2TemperatureWrite { target, value }
            );
        }
        for code in 6..=u8::MAX {
            assert_eq!(
                ja2_event_temperature(code),
                Ja2TemperatureWrite {
                    target: 0,
                    value: 0
                }
            );
        }
    }

    #[test]
    fn sector_weather_width_and_signed_result() {
        for (weather, expected) in [
            (0, -1),
            (1, -128),
            (2, -128),
            (3, -1),
            (4, -1),
            (0x101, -1),
            (0x102, -1),
            (u32::MAX, -1),
        ] {
            assert_eq!(
                ja2_event_sector_temperature(0, 255, weather, 255, 128),
                expected
            );
        }
        assert_eq!(ja2_event_sector_temperature(i8::MIN, 1, 0, 127, 128), 127);
        assert_eq!(ja2_event_sector_temperature(0, 0, 0, 255, 128), -128);
        assert_eq!(ja2_event_sector_temperature(1, 255, 0x101, 255, 128), 0);
    }
}
