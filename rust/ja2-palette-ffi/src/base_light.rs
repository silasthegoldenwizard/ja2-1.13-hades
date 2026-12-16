use ja2_core::base_light::{self, BaseLightAction, MapDimensions, TilePosition};
use std::mem::{align_of, size_of};

/// Bei `ok = 1` gelten beide Lichtwerte.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2BaseLight {
    pub ambient: u8,
    pub tile: u8,
    pub ok: u8,
}

/// Inklusive Versätze mit DX außen und DY innen.
/// Ein leerer Bereich ist auf beiden Achsen `0..=-1`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2LightBounds {
    pub x_lo: i8,
    pub x_hi: i8,
    pub y_lo: i8,
    pub y_hi: i8,
}

const _: () = {
    assert!(size_of::<Ja2BaseLight>() == 3);
    assert!(align_of::<Ja2BaseLight>() == 1);
    assert!(size_of::<Ja2LightBounds>() == 4);
    assert!(align_of::<Ja2LightBounds>() == 1);
};

/// `op` ist 0 für Set, 1 für Add und 2 für Subtract.
/// Andere Werte liefern ausschließlich Nullen.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_base_light(op: u8, ambient: u8, amount: u8) -> Ja2BaseLight {
    let action = match op {
        0 => BaseLightAction::Set,
        1 => BaseLightAction::Add,
        2 => BaseLightAction::Subtract,
        _ => return Ja2BaseLight::default(),
    };
    let result = base_light::base_light(action, ambient, amount);
    Ja2BaseLight {
        ambient: result.ambient,
        tile: result.tile,
        ok: 1,
    }
}

/// Liefert 0 oder 1.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_shadows(ambient: u8) -> u8 {
    u8::from(base_light::shadows(ambient))
}

/// Nur bei gefundenem Knoten aufrufen. C++ behält die originale Bonusberechnung.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_true_light(natural: u8, sum: u8, fake: u8, bonus: i32) -> u8 {
    base_light::true_light(natural, sum, fake, bonus)
}

/// Jeder Wert ungleich null aktiviert den erweiterten Bereich.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_light_bounds(
    x: i16,
    y: i16,
    cols: i32,
    rows: i32,
    improved: u8,
) -> Ja2LightBounds {
    let bounds = base_light::light_bounds(
        TilePosition { x, y },
        MapDimensions { cols, rows },
        improved != 0,
    );
    Ja2LightBounds {
        x_lo: bounds.x_lo,
        x_hi: bounds.x_hi,
        y_lo: bounds.y_lo,
        y_hi: bounds.y_hi,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_light_abi() {
        let call: extern "C" fn(u8, u8, u8) -> Ja2BaseLight = ja2_palette_base_light;
        for (op, old, amount, ambient, tile, ok) in [
            (0, 4, 255, 255, 15, 1),
            (1, 20, 3, 17, 3, 1),
            (2, 1, 3, 4, 3, 1),
            (3, 255, 255, 0, 0, 0),
            (255, 255, 255, 0, 0, 0),
        ] {
            assert_eq!(call(op, old, amount), Ja2BaseLight { ambient, tile, ok });
        }
    }

    #[test]
    fn shade_abi() {
        let shadows: extern "C" fn(u8) -> u8 = ja2_palette_shadows;
        let true_light: extern "C" fn(u8, u8, u8, i32) -> u8 = ja2_palette_true_light;
        assert_eq!(shadows(7), 1);
        assert_eq!(shadows(8), 0);
        assert_eq!(true_light(4, 10, 9, 2), 5);
        assert_eq!(true_light(0, 255, 0, i32::MIN), 1);
    }

    #[test]
    fn bounds_abi() {
        let call: extern "C" fn(i16, i16, i32, i32, u8) -> Ja2LightBounds =
            ja2_palette_light_bounds;
        assert_eq!(
            call(-1, 2, 3, 5, 255),
            Ja2LightBounds {
                x_lo: 1,
                x_hi: 1,
                y_lo: -2,
                y_hi: 1,
            }
        );
        assert_eq!(
            call(-1, 2, 3, 5, 0),
            Ja2LightBounds {
                x_lo: 0,
                x_hi: -1,
                y_lo: 0,
                y_hi: -1,
            }
        );
    }
}
