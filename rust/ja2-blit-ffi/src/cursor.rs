//! Cursor planning and native-endian RGB565 to ARGB8888 rendering.

use crate::viewport::Ja2Viewport;
use std::mem::MaybeUninit;

pub(crate) const MAX_SOURCE: u16 = 64;
const MAX_OUTPUT: i32 = 4096;
const OUTSIDE: u8 = u8::MAX;

/// Source size and signed hotspot, in source pixels.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct Ja2CursorSpec {
    pub view: Ja2Viewport,
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
}

/// Scaled bitmap size and hotspot, in window points.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct Ja2CursorPlan {
    pub width: i32,
    pub height: i32,
    pub hot_x: i32,
    pub hot_y: i32,
}

struct Geometry {
    plan: Ja2CursorPlan,
    left: i32,
    top: i32,
    scale_x: f64,
    scale_y: f64,
}

fn geometry(spec: Ja2CursorSpec) -> Option<Geometry> {
    let v = spec.view;
    if !(1..=MAX_SOURCE).contains(&spec.width)
        || !(1..=MAX_SOURCE).contains(&spec.height)
        || [
            v.window_width,
            v.window_height,
            v.pixel_width,
            v.pixel_height,
            v.width,
            v.height,
            v.logical_width,
            v.logical_height,
        ]
        .into_iter()
        .any(|size| size <= 0)
    {
        return None;
    }

    let x = i32::from(spec.x);
    let y = i32::from(spec.y);
    let left = x.min(0);
    let top = y.min(0);
    let right = i32::from(spec.width).max(x + 1);
    let bottom = i32::from(spec.height).max(y + 1);
    let scale_x = f64::from(v.width) * f64::from(v.window_width)
        / (f64::from(v.pixel_width) * f64::from(v.logical_width));
    let scale_y = f64::from(v.height) * f64::from(v.window_height)
        / (f64::from(v.pixel_height) * f64::from(v.logical_height));
    let width = (f64::from(right - left) * scale_x).ceil();
    let height = (f64::from(bottom - top) * scale_y).ceil();
    let valid = 1.0..=f64::from(MAX_OUTPUT);
    if !valid.contains(&width) || !valid.contains(&height) {
        return None;
    }

    Some(Geometry {
        plan: Ja2CursorPlan {
            width: width as i32,
            height: height as i32,
            hot_x: (f64::from(x - left) * scale_x).floor() as i32,
            hot_y: (f64::from(y - top) * scale_y).floor() as i32,
        },
        left,
        top,
        scale_x,
        scale_y,
    })
}

/// Returns `None` for hidden or invalid cursors.
pub fn plan(spec: Ja2CursorSpec) -> Option<Ja2CursorPlan> {
    geometry(spec).map(|g| g.plan)
}

pub(crate) fn extent(width: usize, height: usize, pitch: usize, bpp: usize) -> Option<usize> {
    let row = width.checked_mul(bpp)?;
    if pitch < row {
        return None;
    }
    height.checked_sub(1)?.checked_mul(pitch)?.checked_add(row)
}

fn argb(color: u16) -> u32 {
    if color == 0 {
        return 0;
    }
    let color = u32::from(color);
    let r = (color >> 11) & 31;
    let g = (color >> 5) & 63;
    let b = color & 31;
    0xff00_0000 | ((r * 255 / 31) << 16) | ((g * 255 / 63) << 8) | (b * 255 / 31)
}

fn draw_with(
    spec: Ja2CursorSpec,
    expected: Ja2CursorPlan,
    source: &[&[u8]],
    target_len: usize,
    target_pitch: usize,
    mut write: impl FnMut(usize, u32),
) -> bool {
    let Some(g) = geometry(spec) else {
        return false;
    };
    if g.plan != expected {
        return false;
    }
    let sw = usize::from(spec.width);
    let sh = usize::from(spec.height);
    let dw = g.plan.width as usize;
    let dh = g.plan.height as usize;
    if source.len() != sh
        || source.iter().any(|row| row.len() < sw * 2)
        || extent(dw, dh, target_pitch, 4).is_none_or(|len| len > target_len)
    {
        return false;
    }
    let mut columns = [OUTSIDE; MAX_OUTPUT as usize];
    let columns = &mut columns[..dw];
    for (px, col) in columns.iter_mut().enumerate() {
        let sx = (px as f64 / g.scale_x).floor() as i32 + g.left;
        if (0..i32::from(spec.width)).contains(&sx) {
            *col = sx as u8;
        }
    }
    for py in 0..dh {
        let sy = (py as f64 / g.scale_y).floor() as i32 + g.top;
        let target_row = py * target_pitch;
        let source_row = (0..i32::from(spec.height))
            .contains(&sy)
            .then(|| source[sy as usize]);
        for (px, &sx) in columns.iter().enumerate() {
            let pixel = match source_row {
                Some(row) if sx != OUTSIDE => {
                    let i = usize::from(sx) * 2;
                    argb(u16::from_ne_bytes([row[i], row[i + 1]]))
                }
                _ => 0,
            };
            write(target_row + px * 4, pixel);
        }
    }
    true
}

/// Reads visible rows only. A successful draw initializes the ARGB pixels
/// without reading or overwriting padding in either buffer.
pub fn draw(
    spec: Ja2CursorSpec,
    expected: Ja2CursorPlan,
    source: &[&[u8]],
    target: &mut [MaybeUninit<u8>],
    target_pitch: usize,
) -> bool {
    draw_with(
        spec,
        expected,
        source,
        target.len(),
        target_pitch,
        |i, pixel| {
            for (dst, byte) in target[i..i + 4].iter_mut().zip(pixel.to_ne_bytes()) {
                dst.write(byte);
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(width: u16, height: u16) -> Ja2CursorSpec {
        Ja2CursorSpec {
            view: Ja2Viewport {
                logical_width: 1,
                logical_height: 1,
                window_width: 1,
                window_height: 1,
                pixel_width: 1,
                pixel_height: 1,
                x: -20,
                y: 30,
                width: 1,
                height: 1,
            },
            width,
            height,
            ..Ja2CursorSpec::default()
        }
    }

    #[test]
    fn signed_hotspot_padding() {
        let s = Ja2CursorSpec {
            x: -1,
            y: 2,
            ..spec(2, 1)
        };
        let p = Ja2CursorPlan {
            width: 3,
            height: 3,
            hot_x: 0,
            hot_y: 2,
        };
        let mut pixels = [1; 9];
        assert!(draw_with(s, p, &[&[255; 4]], 36, 12, |i, v| pixels
            [i / 4] =
            v));
        assert_eq!(pixels, [0, u32::MAX, u32::MAX, 0, 0, 0, 0, 0, 0]);
        let mut far = Ja2CursorSpec {
            x: i16::MIN,
            ..spec(1, 1)
        };
        far.view.pixel_width = 16;
        assert_eq!(plan(far).unwrap().width, 2049);
    }

    #[test]
    fn hidpi_and_limits() {
        let mut s = Ja2CursorSpec { x: 1, ..spec(3, 1) };
        s.view.width = 6;
        s.view.window_width = 5;
        s.view.pixel_width = 10;
        s.view.logical_width = 2;
        assert_eq!(
            plan(s),
            Some(Ja2CursorPlan {
                width: 5,
                height: 1,
                hot_x: 1,
                hot_y: 0
            })
        );
        let mut edge = spec(64, 1);
        edge.view.width = 64;
        assert_eq!(plan(edge).unwrap().width, 4096);
        edge.view.width = 65;
        assert_eq!(plan(edge), None);
        assert_eq!(plan(spec(65, 1)), None);
        assert_eq!(plan(spec(1, 0)), None);
        s.view.pixel_width = 0;
        assert_eq!(plan(s), None);
    }

    #[test]
    fn colors_and_pitches() {
        let s = spec(2, 2);
        let p = plan(s).unwrap();
        let source = [0xf800_u16, 0, 0xffff, 0x07e0, 0x001f]
            .map(u16::to_ne_bytes)
            .concat();
        let rows: [&[u8]; 2] = [&source[..4], &source[6..]];
        let mut pixels = [1; 5];
        assert!(draw_with(s, p, &rows, 20, 12, |i, v| pixels[i / 4] = v));
        assert_eq!(pixels, [0xffff_0000, 0, 1, 0xff00_ff00, 0xff00_00ff]);
        assert!(draw(s, p, &rows, &mut [MaybeUninit::uninit(); 20], 12));
    }

    #[test]
    fn rejects_before_writing() {
        let s = spec(2, 2);
        let p = plan(s).unwrap();
        let row: &[u8] = &[0; 4];
        for (size, pitch) in [(15, 8), (16, 7), (16, usize::MAX)] {
            assert!(!draw_with(s, p, &[row, row], size, pitch, |_, _| panic!(
                "write"
            )));
        }
        let wrong = Ja2CursorPlan { hot_x: 1, ..p };
        assert!(!draw_with(s, wrong, &[row, row], 16, 8, |_, _| panic!(
            "write"
        )));
        assert!(!draw_with(s, p, &[row, &row[..3]], 16, 8, |_, _| panic!(
            "write"
        )));
        assert!(!draw_with(s, p, &[row], 16, 8, |_, _| panic!("write")));
    }
}
