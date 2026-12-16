//! Convert one validated image frame into a newly allocated native surface.

use super::{
    converted_color, write_pixel, PixelFormat, SurfaceError, SurfaceLayout, ValidatedSurface,
};
use ja2_core::rgb565_palette_color;
use ja2_formats::stci::Subimage;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageFormat {
    Indexed8,
    Rgb565,
    Etrle8,
    Tga555,
    Bgr,
    Bgrx,
    Rgb,
    Rgba,
}

impl ImageFormat {
    pub fn indexed(self) -> bool {
        matches!(self, Self::Indexed8 | Self::Etrle8)
    }

    fn pixel_bytes(self) -> Option<usize> {
        match self {
            Self::Indexed8 => Some(1),
            Self::Rgb565 | Self::Tga555 => Some(2),
            Self::Bgr | Self::Rgb => Some(3),
            Self::Bgrx | Self::Rgba => Some(4),
            Self::Etrle8 => None,
        }
    }

    fn color(self, pixel: &[u8], palette: Option<&[u16]>) -> Option<u16> {
        let color = match self {
            Self::Indexed8 => converted_color(u16::from(pixel[0]), palette),
            Self::Rgb565 => u16::from_ne_bytes([pixel[0], pixel[1]]),
            Self::Tga555 => {
                let rgb = u16::from_ne_bytes([pixel[0], pixel[1]]);
                // Expand five green bits by repeating their most significant bit.
                ((rgb & 0x7fe0) << 1) | ((rgb & 0x0200) >> 4) | (rgb & 31)
            }
            Self::Bgr | Self::Bgrx => rgb565_palette_color(pixel[2], pixel[1], pixel[0]),
            Self::Rgb => rgb565_palette_color(pixel[0], pixel[1], pixel[2]),
            Self::Rgba => {
                if pixel[3] == 0 {
                    return None;
                }
                // P710 divides first in double precision, then truncates each component.
                let factor = f64::from(pixel[3]) / 255.0;
                let scale = |channel: u8| (factor * f64::from(channel)) as u8;
                rgb565_palette_color(scale(pixel[0]), scale(pixel[1]), scale(pixel[2]))
            }
            Self::Etrle8 => return None,
        };
        Some(color)
    }
}

/// Convert the exact source span selected by the image loader. Transparent
/// pixels and row padding retain their initial values. A malformed final
/// row or an extra byte rejects the entire frame before the first write.
pub fn convert(
    destination: &mut [u8],
    layout: SurfaceLayout,
    source: &[u8],
    format: ImageFormat,
    palette: Option<&[u16]>,
) -> Result<(), SurfaceError> {
    let target = ValidatedSurface::new(layout, destination.len())?;
    let colors = match (format.indexed(), layout.format) {
        (true, PixelFormat::Rgb565) => Some(
            palette
                .and_then(|words| words.get(..256))
                .ok_or(SurfaceError::MissingPalette)?,
        ),
        (false, PixelFormat::Indexed8) => return Err(SurfaceError::UnsupportedFormats),
        _ => None,
    };
    if let Some(stride) = format.pixel_bytes() {
        let row = (layout.width as usize)
            .checked_mul(stride)
            .ok_or(SurfaceError::InvalidLayout)?;
        if row.checked_mul(layout.height as usize) != Some(source.len()) {
            return Err(SurfaceError::InvalidLayout);
        }
        for (y, line) in source.chunks_exact(row).enumerate() {
            for (x, pixel) in line.chunks_exact(stride).enumerate() {
                if let Some(color) = format.color(pixel, colors) {
                    write_pixel(destination, target, x as i64, y as i64, color);
                }
            }
        }
        return Ok(());
    }

    let frame = Subimage {
        data_offset: 0,
        data: source,
        offset_x: 0,
        offset_y: 0,
        width: layout.width as u16,
        height: layout.height as u16,
    };
    if frame.encoded_len() != Ok(source.len()) {
        return Err(SurfaceError::InvalidImage);
    }
    frame
        .visit_literals(|y, start, indices| {
            for (i, &index) in indices.iter().enumerate() {
                let color = converted_color(u16::from(index), colors);
                write_pixel(
                    destination,
                    target,
                    i64::from(start) + i as i64,
                    i64::from(y),
                    color,
                );
            }
        })
        .map_err(|_| SurfaceError::InvalidImage)
}

#[cfg(test)]
mod tests {
    use super::{
        convert,
        ImageFormat::{Bgr, Bgrx, Etrle8, Rgb, Rgba, Tga555},
        PixelFormat::{Indexed8, Rgb565},
        SurfaceError, SurfaceLayout,
    };

    fn layout() -> SurfaceLayout {
        SurfaceLayout {
            width: 3,
            height: 2,
            pitch_bytes: 9,
            format: Rgb565,
        }
    }

    #[test]
    fn padded_raw_rows_and_channels() {
        let cases: &[(super::ImageFormat, &[u8])] = &[
            (
                Rgb,
                &[
                    255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 1, 1, 1, 255, 255, 255,
                ],
            ),
            (
                Bgr,
                &[
                    0, 0, 255, 0, 255, 0, 255, 0, 0, 0, 0, 0, 1, 1, 1, 255, 255, 255,
                ],
            ),
            (
                Bgrx,
                &[
                    0, 0, 255, 0, 0, 255, 0, 42, 255, 0, 0, 255, 0, 0, 0, 1, 1, 1, 1, 0, 255, 255,
                    255, 2,
                ],
            ),
            (
                super::ImageFormat::Rgb565,
                &[0, 248, 224, 7, 31, 0, 0, 0, 1, 0, 255, 255],
            ),
        ];
        for &(format, source) in cases {
            let mut out = [0xa5; 15];
            convert(&mut out, layout(), source, format, None).unwrap();
            assert_eq!(
                out,
                [0, 248, 224, 7, 31, 0, 0xa5, 0xa5, 0xa5, 0, 0, 1, 0, 255, 255]
            );
            let before = out;
            for n in 0..source.len() {
                assert_eq!(
                    convert(&mut out, layout(), &source[..n], format, None),
                    Err(SurfaceError::InvalidLayout)
                );
                assert_eq!(out, before);
            }
            assert!(convert(&mut out[..14], layout(), source, format, None).is_err());
            assert_eq!(out, before);
            let mut longer = source.to_vec();
            longer.push(0);
            assert!(convert(&mut out, layout(), &longer, format, None).is_err());
            assert_eq!(out, before);
        }
    }

    #[test]
    fn rgba_preserves_transparency_and_double_rounding() {
        let source = [
            255, 255, 255, 0, 0, 204, 0, 155, 1, 1, 1, 1, 0, 1, 0, 255, 255, 0, 0, 128, 0, 0, 255,
            255,
        ];
        let mut out = [0xa5; 18];
        convert(&mut out, layout(), &source, Rgba, None).unwrap();
        assert_eq!(
            out,
            [0xa5, 0xa5, 0xc0, 3, 0, 0, 0xa5, 0xa5, 0xa5, 1, 0, 0, 128, 31, 0, 0xa5, 0xa5, 0xa5]
        );
    }

    #[test]
    fn tga_expands_green_and_discards_bit_15() {
        let mut source = Vec::new();
        let mut expected = Vec::new();
        for word in 0u16..=u16::MAX {
            source.extend_from_slice(&word.to_ne_bytes());
            let green = (word >> 5) & 31;
            let expanded = (word >> 10 & 31) * 2048 + (2 * green + green / 16) * 32 + word % 32;
            expected.extend_from_slice(&expanded.to_ne_bytes());
        }
        let target = SurfaceLayout {
            width: 256,
            height: 256,
            pitch_bytes: 512,
            ..layout()
        };
        let mut out = vec![0; expected.len()];
        convert(&mut out, target, &source, Tga555, None).unwrap();
        assert_eq!(out, expected);
    }

    #[test]
    fn indexed_and_encoded_pixels_preserve_literal_zero() {
        let colors: [u16; 256] = std::array::from_fn(|i| 0x1200 + i as u16);
        let encoded = [0x80, 2, 0, 255, 0x81, 0, 0x81, 2, 1, 2, 0];
        let mut out = [0xa5; 15];
        convert(&mut out, layout(), &encoded, Etrle8, Some(&colors)).unwrap();
        assert_eq!(
            out,
            [0, 18, 255, 18, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 1, 18, 2, 18]
        );
        let target = SurfaceLayout {
            format: Indexed8,
            pitch_bytes: 4,
            ..layout()
        };
        let mut indices = [0xff; 8];
        convert(&mut indices, target, &encoded, Etrle8, None).unwrap();
        assert_eq!(indices, [0, 255, 255, 255, 255, 1, 2, 255]);
        let raw = [0, 255, 3, 5, 1, 2];
        convert(
            &mut indices,
            target,
            &raw,
            super::ImageFormat::Indexed8,
            None,
        )
        .unwrap();
        assert_eq!(indices, [0, 255, 3, 255, 5, 1, 2, 255]);
        convert(
            &mut out,
            layout(),
            &raw,
            super::ImageFormat::Indexed8,
            Some(&colors),
        )
        .unwrap();
        assert_eq!(
            out,
            [0, 18, 255, 18, 3, 18, 0xa5, 0xa5, 0xa5, 5, 18, 1, 18, 2, 18]
        );
    }

    #[test]
    fn malformed_second_row_and_extra_bytes_leave_entire_target_unchanged() {
        let mut out = [0x5c; 18];
        let colors = [0x3518; 256];
        for suffix in [
            &[][..],
            &[0],
            &[2, 1],
            &[0x84, 0],
            &[0x83, 0, 0],
            &[3, 8, 7, 6, 0, 0x80],
        ] {
            let mut stream = vec![3, 0, 1, 2, 0];
            stream.extend_from_slice(suffix);
            assert_eq!(
                convert(&mut out, layout(), &stream, Etrle8, Some(&colors)),
                Err(SurfaceError::InvalidImage)
            );
            assert_eq!(out, [0x5c; 18]);
        }
        assert_eq!(
            convert(
                &mut out,
                layout(),
                &[0x83, 0, 0x83, 0],
                Etrle8,
                Some(&colors[..255])
            ),
            Err(SurfaceError::MissingPalette)
        );
        assert_eq!(
            convert(
                &mut out,
                SurfaceLayout {
                    format: Indexed8,
                    ..layout()
                },
                &[1; 18],
                Bgr,
                None
            ),
            Err(SurfaceError::UnsupportedFormats)
        );
        assert_eq!(out, [0x5c; 18]);
    }
}
