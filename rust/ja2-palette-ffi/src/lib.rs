#![deny(improper_ctypes_definitions, unsafe_code)]

pub mod base_light;
pub mod light_color;
pub mod light_creation;
pub mod light_face;
pub mod light_layers;
pub mod light_pass;
pub mod light_path;
pub mod light_ray;
pub mod light_sprite;
pub mod light_template;
pub mod light_transfer;
pub mod light_world;
pub mod object_palette;
pub mod rgb_distribution;
pub mod shade_bank;
pub mod shade_cache;
pub mod shade_surfaces;
#[cfg(test)]
mod tile_light;
pub mod wall_pass;

use ja2_core::{rgb565_lighting_block, rgb565_palette_color, shaded_rgb565_palette_color};
use std::mem::{align_of, size_of};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2PaletteColors {
    pub values: [u32; 256],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2PaletteWords {
    pub values: [u16; 256],
}

const _: () = {
    assert!(size_of::<Ja2PaletteColors>() == 1024);
    assert!(align_of::<Ja2PaletteColors>() == 4);
    assert!(std::mem::offset_of!(Ja2PaletteColors, values) == 0);
    assert!(size_of::<Ja2PaletteWords>() == 512);
    assert!(align_of::<Ja2PaletteWords>() == 2);
    assert!(std::mem::offset_of!(Ja2PaletteWords, values) == 0);
};

fn unpack(value: u32) -> (u8, u8, u8) {
    (value as u8, (value >> 8) as u8, (value >> 16) as u8)
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_rgb565_lighting_block(high: u8, factor: f32) -> Ja2PaletteWords {
    Ja2PaletteWords {
        values: rgb565_lighting_block(high, factor),
    }
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_rgb565_palette(input: Ja2PaletteColors) -> Ja2PaletteWords {
    Ja2PaletteWords {
        values: std::array::from_fn(|index| {
            let (red, green, blue) = unpack(input.values[index]);
            rgb565_palette_color(red, green, blue)
        }),
    }
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_rgb565_shaded_palette(
    input: Ja2PaletteColors,
    red_scale: u32,
    green_scale: u32,
    blue_scale: u32,
    monochrome: u8,
) -> Ja2PaletteWords {
    Ja2PaletteWords {
        values: std::array::from_fn(|index| {
            let (red, green, blue) = unpack(input.values[index]);
            shaded_rgb565_palette_color(
                red,
                green,
                blue,
                red_scale,
                green_scale,
                blue_scale,
                monochrome != 0,
            )
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lighting_words_use_the_high_byte_and_keep_the_low_byte_in_order() {
        for high in 0..=255 {
            let dark = ja2_palette_rgb565_lighting_block(high, 0.0);
            assert_eq!(dark.values, [0; 256]);
            let full = ja2_palette_rgb565_lighting_block(high, 1.0);
            for (low, &value) in full.values.iter().enumerate() {
                assert_eq!(value, u16::from_be_bytes([high, low as u8]));
            }
        }
        assert_eq!(
            ja2_palette_rgb565_lighting_block(3, 0.48).values[32],
            0x0180
        );
        assert_eq!(
            ja2_palette_rgb565_lighting_block(255, 0.8).values[255],
            0xce59
        );
    }

    fn colors() -> Ja2PaletteColors {
        Ja2PaletteColors {
            values: std::array::from_fn(|index| {
                let red = index as u8;
                let green = red.wrapping_mul(73);
                let blue = red.wrapping_mul(151);
                u32::from(red) | (u32::from(green) << 8) | (u32::from(blue) << 16) | 0xa5_00_00_00
            }),
        }
    }

    #[test]
    fn palette_layouts_are_stable_for_c() {
        assert_eq!(size_of::<Ja2PaletteColors>(), 1024);
        assert_eq!(align_of::<Ja2PaletteColors>(), 4);
        assert_eq!(std::mem::offset_of!(Ja2PaletteColors, values), 0);
        assert_eq!(size_of::<Ja2PaletteWords>(), 512);
        assert_eq!(align_of::<Ja2PaletteWords>(), 2);
        assert_eq!(std::mem::offset_of!(Ja2PaletteWords, values), 0);
    }

    #[test]
    fn base_palette_uses_all_colors_and_ignores_the_high_byte() {
        let input = colors();
        let output = ja2_palette_rgb565_palette(input);
        for (index, value) in input.values.into_iter().enumerate() {
            let (red, green, blue) = unpack(value);
            assert_eq!(output.values[index], rgb565_palette_color(red, green, blue));
        }
    }

    #[test]
    fn upper_input_byte_is_ignored_by_all_palette_operations() {
        let with_upper_byte = colors();
        let without_upper_byte = Ja2PaletteColors {
            values: with_upper_byte.values.map(|value| value & 0x00ff_ffff),
        };

        assert_eq!(
            ja2_palette_rgb565_palette(with_upper_byte),
            ja2_palette_rgb565_palette(without_upper_byte)
        );
        assert_eq!(
            ja2_palette_rgb565_shaded_palette(with_upper_byte, 87, 113, 41, 0),
            ja2_palette_rgb565_shaded_palette(without_upper_byte, 87, 113, 41, 0)
        );
        assert_eq!(
            ja2_palette_rgb565_shaded_palette(with_upper_byte, 87, 113, 41, 1),
            ja2_palette_rgb565_shaded_palette(without_upper_byte, 87, 113, 41, 1)
        );
    }

    #[test]
    fn shaded_palette_preserves_noncanonical_boolean_and_wrapping_scales() {
        let input = colors();
        let expected =
            ja2_palette_rgb565_shaded_palette(input, u32::MAX, 0x8000_0000, 0x4000_0001, 1);
        assert_eq!(
            ja2_palette_rgb565_shaded_palette(input, u32::MAX, 0x8000_0000, 0x4000_0001, u8::MAX,),
            expected
        );
        assert_ne!(
            ja2_palette_rgb565_shaded_palette(input, u32::MAX, 0x8000_0000, 0x4000_0001, 0,),
            expected
        );
    }
}
