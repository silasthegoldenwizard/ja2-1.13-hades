use ja2_core::events::weather;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2WeatherCell {
    pub wet: u8,
    pub handled: u8,
    pub chance: u8,
}

#[repr(C)]
pub struct Ja2WeatherMap {
    pub cells: [Ja2WeatherCell; 256],
}

#[repr(C)]
pub struct Ja2WeatherRandom {
    pub draw: Option<extern "C" fn(u32) -> u32>,
}

/// Der synchrone Rückruf liefert für jede positive Grenze genau einen
/// Zufallswert im halboffenen Bereich 0..Grenze.
/// Er muss bis zur Rückkehr gültig bleiben und darf keine Ausnahme über die
/// ABI-Grenze tragen. Ohne Rückruf bleibt das Eingabefeld unverändert.
#[no_mangle]
pub extern "C" fn ja2_event_local_weather(
    input: Ja2WeatherMap,
    random: Ja2WeatherRandom,
) -> Ja2WeatherMap {
    let Some(draw) = random.draw else {
        return input;
    };

    // Die Daten bleiben während der gesamten Ausbreitung in Rust.
    let mut cells = input.cells.map(|cell| weather::Cell {
        wet: cell.wet,
        handled: cell.handled,
        chance: cell.chance,
    });
    weather::distribute(&mut cells, |bound| draw(bound));
    Ja2WeatherMap {
        cells: cells.map(|cell| Ja2WeatherCell {
            wet: cell.wet,
            handled: cell.handled,
            chance: cell.chance,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn c_layout() {
        assert_eq!(size_of::<Ja2WeatherCell>(), 3);
        assert_eq!(align_of::<Ja2WeatherCell>(), 1);
        assert_eq!(offset_of!(Ja2WeatherCell, wet), 0);
        assert_eq!(offset_of!(Ja2WeatherCell, handled), 1);
        assert_eq!(offset_of!(Ja2WeatherCell, chance), 2);

        assert_eq!(size_of::<Ja2WeatherMap>(), 768);
        assert_eq!(align_of::<Ja2WeatherMap>(), 1);
        assert_eq!(offset_of!(Ja2WeatherMap, cells), 0);

        type Callback = extern "C" fn(u32) -> u32;
        assert_eq!(size_of::<Ja2WeatherRandom>(), size_of::<Callback>());
        assert_eq!(align_of::<Ja2WeatherRandom>(), align_of::<Callback>());
        assert_eq!(offset_of!(Ja2WeatherRandom, draw), 0);
    }

    #[test]
    fn null_callback_preserves_all_bytes() {
        let cells = std::array::from_fn(|index| Ja2WeatherCell {
            wet: index as u8,
            handled: !(index as u8),
            chance: (index as u8).wrapping_mul(17),
        });

        let output =
            ja2_event_local_weather(Ja2WeatherMap { cells }, Ja2WeatherRandom { draw: None });
        assert_eq!(output.cells, cells);
    }

    extern "C" fn dispatch_draw(bound: u32) -> u32 {
        match bound {
            51 => 50,
            100 => 49,
            _ => u32::MAX,
        }
    }

    #[test]
    fn dispatches_seed_and_spread_draws() {
        let mut cells = [Ja2WeatherCell {
            wet: 0,
            handled: 0,
            chance: 0,
        }; 256];
        cells[15].wet = 9;
        cells[15].handled = 7;
        cells[16].chance = 50;
        cells[170].chance = 1;
        cells[255].chance = 255;
        let mut expected = cells;
        for cell in &mut expected[..255] {
            if cell.handled == 0 {
                cell.handled = 1;
            }
        }
        expected[16].wet = 1;
        expected[170].wet = 1;

        let output = ja2_event_local_weather(
            Ja2WeatherMap { cells },
            Ja2WeatherRandom {
                draw: Some(dispatch_draw),
            },
        );
        assert_eq!(output.cells, expected);
    }
}
