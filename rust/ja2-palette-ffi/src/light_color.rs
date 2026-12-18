//! Zeigerfreie C-ABI für Lichtfarben und beleuchtete RGB-Palettenbänke.
//! Rot liegt in Bit 0–7, Grün in Bit 8–15 und Blau in Bit 16–23.
//! Das oberste Byte wird beim Lesen ignoriert und beim Schreiben genullt.
//! Die Umwandlung in 16-Bit-Paletten bleibt beim bestehenden Aufrufer.

use crate::Ja2PaletteColors;
use ja2_core::light_color::{light_change, lit_palette, LightInput, Rgb};
use std::mem::{align_of, offset_of, size_of};

/// `count` zählt die Eingabefarben des Lichtwechsels.
/// Bei `count == 1` darf der Adapter nur `active[0]` übernehmen.
/// Bei `count == 2` sind alle drei Einträge aktiv.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2LightColors {
    pub active: [u32; 3],
    pub reload: u8,
    pub count: u8,
    pub reserved: [u8; 2],
}

const _: () = {
    assert!(size_of::<Ja2LightColors>() == 16);
    assert!(align_of::<Ja2LightColors>() == 4);
    assert!(offset_of!(Ja2LightColors, active) == 0);
    assert!(offset_of!(Ja2LightColors, reload) == 12);
    assert!(offset_of!(Ja2LightColors, count) == 13);
    assert!(offset_of!(Ja2LightColors, reserved) == 14);
};

fn unpack(value: u32) -> Rgb {
    let (red, green, blue) = crate::unpack(value);
    Rgb { red, green, blue }
}

fn pack(color: Rgb) -> u32 {
    u32::from(color.red) | (u32::from(color.green) << 8) | (u32::from(color.blue) << 16)
}

/// Berechnet die aktiven Lichtfarben. Ungültige Anzahlen liefern nur Nullen.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_light_colors(
    old: u32,
    first: u32,
    second: u32,
    count: u8,
) -> Ja2LightColors {
    let input = match count {
        1 => LightInput::One(unpack(first)),
        2 => LightInput::Two(unpack(first), unpack(second)),
        _ => return Ja2LightColors::default(),
    };

    let change = light_change(unpack(old), input);
    let mut active = [pack(change.primary), 0, 0];
    if let Some([half, weighted]) = change.mixed {
        active[1] = pack(half);
        active[2] = pack(weighted);
    }

    Ja2LightColors {
        active,
        reload: u8::from(change.reload),
        count,
        reserved: [0; 2],
    }
}

/// Addiert das Licht zu allen 256 Einträgen mit Sättigung pro Kanal.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_lit_palette(
    colors: Ja2PaletteColors,
    light: u32,
) -> Ja2PaletteColors {
    let mut result = Ja2PaletteColors { values: [0; 256] };
    let lit = lit_palette(unpack(light), |index| unpack(colors.values[index]));
    for (output, color) in result.values.iter_mut().zip(lit) {
        *output = pack(color);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_counts_return_all_zero_fields() {
        for count in [0, 3, u8::MAX] {
            let result = ja2_palette_light_colors(u32::MAX, 1, u32::MAX, count);
            assert_eq!(
                result,
                Ja2LightColors {
                    active: [0; 3],
                    reload: 0,
                    count: 0,
                    reserved: [0; 2],
                }
            );
        }
    }

    #[test]
    fn one_color_ignores_second_and_compares_only_primary_rgb() {
        let unchanged = Ja2LightColors {
            active: [0x0003_0201, 0, 0],
            reload: 0,
            count: 1,
            reserved: [0; 2],
        };
        for second in [0, u32::MAX] {
            assert_eq!(
                ja2_palette_light_colors(0xaa03_0201, 0xbb03_0201, second, 1),
                unchanged
            );
        }

        assert_eq!(
            ja2_palette_light_colors(0xaa04_0201, 0xbb03_0201, u32::MAX, 1),
            Ja2LightColors {
                reload: 1,
                ..unchanged
            }
        );
    }

    #[test]
    fn two_colors_pack_both_mixes_in_legacy_order() {
        assert_eq!(
            ja2_palette_light_colors(0x11ff_0365, 0xaaff_0365, 0xbbff_01cb, 2),
            Ja2LightColors {
                active: [0x00ff_0365, 0x00fe_0197, 0x00fe_00ac],
                reload: 0,
                count: 2,
                reserved: [0; 2],
            }
        );
    }

    #[test]
    fn lit_bank_ignores_high_bytes_and_saturates_through_the_last_entry() {
        let mut colors = Ja2PaletteColors {
            values: std::array::from_fn(|index| 0xaa00_0000 | index as u32),
        };
        colors.values[254] = 0xaafb_fefe;
        colors.values[255] = 0xaafc_fdff;

        let lit = ja2_palette_lit_palette(colors, 0xcc03_0201);
        for (index, &color) in lit.values[..254].iter().enumerate() {
            assert_eq!(color, 0x0003_0200 | (index as u32 + 1));
        }
        assert_eq!(lit.values[254], 0x00fe_ffff);
        assert_eq!(lit.values[255], 0x00ff_ffff);

        let neutral = ja2_palette_lit_palette(colors, 0xff00_0000);
        for (&output, &input) in neutral.values.iter().zip(&colors.values) {
            assert_eq!(output, input & 0x00ff_ffff);
        }
    }
}
