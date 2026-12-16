const RED_MASK: u16 = 0xf800;
const GREEN_MASK: u16 = 0x07e0;
const BLUE_MASK: u16 = 0x001f;
const BLACK_SUBSTITUTE: u16 = 0x0001;

pub fn rgb565_palette_color(red: u8, green: u8, blue: u8) -> u16 {
    let color = ((u16::from(red) << 8) & RED_MASK)
        | ((u16::from(green) << 3) & GREEN_MASK)
        | ((u16::from(blue) >> 3) & BLUE_MASK);
    if color == 0 && u16::from(red) + u16::from(green) + u16::from(blue) != 0 {
        BLACK_SUBSTITUTE
    } else {
        color
    }
}

/// One contiguous block of the RGB565 shade or intensity table, selected by
/// the high byte of the input pixel. P710 supplies factors in 0..=1.
/// Conversion to u8 truncates after the single-precision multiplication.
pub fn rgb565_lighting_block(high: u8, factor: f32) -> [u16; 256] {
    std::array::from_fn(|low| {
        let pixel = u16::from_be_bytes([high, low as u8]);
        // P710 visits RGB triples in steps of four. The last writer in each
        // bin has bit 2 set in red and blue. Nonblack triples quantized to
        // zero write index 1 instead, so only (0, 0, 0) ever writes index 0.
        if pixel == 0 {
            return 0;
        }
        let red = ((pixel >> 11) * 8 + 4) as u8;
        let green = ((pixel >> 5) & 63) as u8 * 4;
        let blue = (pixel & 31) as u8 * 8 + 4;
        let scale = |component: u8| (f32::from(component) * factor) as u8;
        rgb565_palette_color(scale(red), scale(green), scale(blue))
    })
}

#[inline]
fn scaled_channel(scale: u32, channel: u32) -> u8 {
    // P710 performs this unsigned multiplication before division, so overflow wraps in 32 bits.
    (scale.wrapping_mul(channel) / 256).min(255) as u8
}

#[inline]
pub fn shaded_rgb565_palette_color(
    red: u8,
    green: u8,
    blue: u8,
    red_scale: u32,
    green_scale: u32,
    blue_scale: u32,
    monochrome: bool,
) -> u16 {
    let (red_source, green_source, blue_source) = if monochrome {
        // The three divisions are intentionally separate to preserve P710's integer rounding.
        let luminance = u32::from(red) * 299 / 1000
            + u32::from(green) * 587 / 1000
            + u32::from(blue) * 114 / 1000;
        (luminance, luminance, luminance)
    } else {
        (u32::from(red), u32::from(green), u32::from(blue))
    };
    rgb565_palette_color(
        scaled_channel(red_scale, red_source),
        scaled_channel(green_scale, green_source),
        scaled_channel(blue_scale, blue_source),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lighting_uses_the_last_source_and_single_precision_rounding() {
        let shade = |input: u16, factor| {
            let [high, low] = input.to_be_bytes();
            rgb565_lighting_block(high, factor)[usize::from(low)]
        };
        assert_eq!(shade(0, 0.48), 0);
        assert_eq!(shade(1, 0.20), 1);
        assert_eq!(shade(0x20, 0.20), 0);
        assert_eq!(shade(4, 0.48), 2);
        assert_eq!(shade(0x001f, 0.48), 15);
        assert_eq!(shade(0x0020, 0.48), 1);
        assert_eq!(shade(0x0320, 0.48), 0x0180);
        assert_eq!(shade(0x1000, 0.48), 0x0800);
        assert_eq!(shade(0xffff, 0.48), 0x7bcf);
        assert_eq!(shade(0xffff, 0.80), 0xce59);
    }

    #[test]
    fn lighting_covers_every_index_of_the_original_rgb_grid() {
        for factor in [0.0, 0.2, 0.48, 0.8, 1.0] {
            let mut reference = vec![None; 65536];
            let scale = |c: u8| (f32::from(c) * factor) as u8;
            for r in (0..=255).step_by(4) {
                for g in (0..=255).step_by(4) {
                    for b in (0..=255).step_by(4) {
                        let input = rgb565_palette_color(r, g, b);
                        let output = rgb565_palette_color(scale(r), scale(g), scale(b));
                        reference[usize::from(input)] = Some(output);
                    }
                }
            }
            for high in 0..=255 {
                let block = rgb565_lighting_block(high, factor);
                for (low, actual) in block.iter().enumerate() {
                    let index = usize::from(high) * 256 + low;
                    assert_eq!(
                        Some(*actual),
                        reference[index],
                        "pixel {index}, factor {factor}"
                    );
                }
            }
        }
    }

    #[test]
    fn base_vectors_include_the_black_substitute_boundary() {
        assert_eq!(rgb565_palette_color(0, 0, 0), 0x0000);
        assert_eq!(rgb565_palette_color(255, 0, 0), 0xf800);
        assert_eq!(rgb565_palette_color(0, 255, 0), 0x07e0);
        assert_eq!(rgb565_palette_color(0, 0, 255), 0x001f);
        assert_eq!(rgb565_palette_color(255, 255, 255), 0xffff);
        assert_eq!(rgb565_palette_color(1, 1, 1), BLACK_SUBSTITUTE);
        assert_eq!(rgb565_palette_color(0, 0, 8), 0x0001);
    }

    #[test]
    fn shading_preserves_rounding_clamping_and_wrapping() {
        assert_eq!(
            shaded_rgb565_palette_color(255, 0, 0, 256, 256, 256, false),
            0xf800
        );
        assert_eq!(shaded_rgb565_palette_color(1, 1, 1, 256, 256, 256, true), 0);
        assert_eq!(
            shaded_rgb565_palette_color(2, 0, 0, 0x8000_0000, 0, 0, false),
            0
        );
        assert_eq!(
            shaded_rgb565_palette_color(255, 0, 0, 257, 0, 0, false),
            0xf800
        );
        assert_eq!(
            shaded_rgb565_palette_color(1, 0, 0, 256, 0, 0, false),
            BLACK_SUBSTITUTE
        );
    }
}
