use crate::light_ray::Ja2LightRayPoint;
use ja2_core::light_path::{march_clear, step_wall_blocked, Query};
use ja2_core::light_sprite::Position;

pub type Ja2LightPathQuery = Option<extern "C" fn(u8, i16, i16, u8) -> u8>;

/// Modi 0 und 1 melden blockierte Schritte ohne bzw. mit Fenstern.
/// Modus 2 meldet einen freien Weg. Der Wert 2 bezeichnet einen Fehler.
/// Der Aufrufer stellt den synchronen Rückruf für die gesamte Dauer bereit.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_light_path(
    from: Ja2LightRayPoint,
    to: Ja2LightRayPoint,
    mode: u8,
    query: Ja2LightPathQuery,
) -> u8 {
    let Some(query) = query else {
        return 2;
    };

    let from = Position {
        x: from.x,
        y: from.y,
    };
    let to = Position { x: to.x, y: to.y };
    let probe = |kind, Position { x, y }| {
        let (slot, windows) = match kind {
            Query::Solid => (0, 0),
            Query::South(windows) => (1, u8::from(windows)),
            Query::East(windows) => (2, u8::from(windows)),
        };
        match query(slot, x, y, windows) {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    };

    let result = match mode {
        0 | 1 => step_wall_blocked(from, to, mode == 1, probe),
        2 => march_clear(from, to, probe),
        _ => return 2,
    };
    result.map_or(2, u8::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: Ja2LightRayPoint = Ja2LightRayPoint { x: 4, y: 5 };
    const SOUTH: Ja2LightRayPoint = Ja2LightRayPoint { x: 4, y: 6 };
    const EAST: Ja2LightRayPoint = Ja2LightRayPoint { x: 5, y: 5 };

    extern "C" fn walls(slot: u8, x: i16, y: i16, windows: u8) -> u8 {
        match (slot, x, y, windows) {
            (0, 4, 6, 0) | (0, 5, 5, 0) => 0,
            (1, 4, 5, 0 | 1) => windows,
            (2, 4, 5, 0 | 1) => 1 - windows,
            _ => u8::MAX,
        }
    }

    extern "C" fn invalid_solid(_: u8, _: i16, _: i16, _: u8) -> u8 {
        2
    }

    extern "C" fn invalid_edge(slot: u8, _: i16, _: i16, _: u8) -> u8 {
        if slot == 0 {
            0
        } else {
            u8::MAX
        }
    }

    #[test]
    fn modi_slots_fenster_und_wahrheitswerte() {
        for (mode, south, east) in [(0, 0, 1), (1, 1, 0), (2, 1, 0)] {
            assert_eq!(
                ja2_palette_light_path(FROM, SOUTH, mode, Some(walls)),
                south
            );
            assert_eq!(ja2_palette_light_path(FROM, EAST, mode, Some(walls)), east);
        }
        assert_eq!(
            ja2_palette_light_path(FROM, FROM, 0, Some(invalid_solid)),
            0
        );
        assert_eq!(
            ja2_palette_light_path(FROM, FROM, 2, Some(invalid_solid)),
            1
        );
    }

    #[test]
    fn fehlender_callback_auch_auf_nullweg() {
        for mode in 0..=2 {
            assert_eq!(ja2_palette_light_path(FROM, FROM, mode, None), 2);
            assert_eq!(ja2_palette_light_path(FROM, SOUTH, mode, None), 2);
        }
    }

    #[test]
    fn ungueltige_callbackwerte_und_modi() {
        for mode in 0..=2 {
            assert_eq!(
                ja2_palette_light_path(FROM, SOUTH, mode, Some(invalid_solid)),
                2
            );
            assert_eq!(
                ja2_palette_light_path(FROM, EAST, mode, Some(invalid_edge)),
                2
            );
        }
        for mode in [3, u8::MAX] {
            assert_eq!(ja2_palette_light_path(FROM, SOUTH, mode, Some(walls)), 2);
        }
    }
}
