use ja2_core::audio::levels::{self, Axis};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2AudioGain {
    pub ok: u32,
    pub value: u32,
}

/// 0/1 setzen die Obergrenze für Sprache und Effekte, 2/3 skalieren
/// den Eingangspegel anhand des aktuellen Reglers.
#[no_mangle]
pub extern "C" fn ja2_audio_gain(operation: u32, input: u32, level: u32) -> Ja2AudioGain {
    match operation {
        0 | 1 => Some(levels::cap(input)),
        2 | 3 => levels::scale(input, level),
        _ => None,
    }
    .map_or_else(Ja2AudioGain::default, |value| Ja2AudioGain { ok: 1, value })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2AudioProjection {
    pub left: i16,
    pub right: i16,
    pub x: i16,
    pub top: i16,
    pub bottom: i16,
    pub y: i16,
}

/// 0/1 bestimmen das Panorama, 2 und 3 die getrennten Pegelregeln.
/// Der kleinste i32 ist für Eingaben ohne definiertes Ergebnis reserviert.
#[no_mangle]
pub extern "C" fn ja2_audio_space(operation: u32, area: Ja2AudioProjection, initial: i8) -> i32 {
    let x = Axis {
        start: area.left,
        end: area.right,
        position: area.x,
    };
    let y = Axis {
        start: area.top,
        end: area.bottom,
        position: area.y,
    };
    match operation {
        0 | 1 => i32::from(levels::pan(x)),
        2 => levels::discrete(x, y, initial),
        3 => levels::continuous(x, y, initial).map_or(i32::MIN, i32::from),
        _ => i32::MIN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_and_failures() {
        assert_eq!(std::mem::size_of::<Ja2AudioGain>(), 8);
        assert_eq!(std::mem::size_of::<Ja2AudioProjection>(), 12);
        let area = Ja2AudioProjection {
            left: 0,
            right: 0,
            x: 1,
            top: 0,
            bottom: 0,
            y: 0,
        };
        assert_eq!(ja2_audio_space(3, area, 82), i32::MIN);
        assert_eq!(ja2_audio_space(4, area, 82), i32::MIN);
        assert_eq!(ja2_audio_gain(4, 50, 100), Ja2AudioGain::default());
        assert_eq!(ja2_audio_gain(3, u32::MAX, 127), Ja2AudioGain::default());
        assert_eq!(
            ja2_audio_gain(2, 127, 99),
            Ja2AudioGain { ok: 1, value: 99 }
        );
    }
}
