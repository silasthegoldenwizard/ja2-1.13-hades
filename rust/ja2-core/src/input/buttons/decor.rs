use super::{CHECKBOX, CLICKED_ON, ENABLED};
use crate::input::layout::{Area, Clip};

pub const STYLE_SOLID: u32 = 0;
pub const STYLE_HATCH: u32 = 2;
pub const STYLE_SHADE: u32 = 3;
pub const SHADE_ENTRIES: usize = 65_536;

const BUTTON_GENERIC: u32 = 32;
const MAX_TILE_STEP: i32 = 98_302;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Overlay {
    pub rect: Clip,
    pub style: u32,
}

const NO_OVERLAY: Overlay = Overlay {
    rect: Clip {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    },
    style: 0,
};

fn is_nonempty(rect: Clip) -> bool {
    rect.left < rect.right && rect.top < rect.bottom
}

pub fn disabled_overlay(
    area: Area,
    outer: Clip,
    (width, height): (u16, u16),
    flags: u32,
    style: i8,
    has_text: bool,
    is_gray: bool,
) -> Overlay {
    if flags & ENABLED != 0 || is_gray {
        return NO_OVERLAY;
    }

    let style = match style {
        1 if has_text && (flags & BUTTON_GENERIC != 0 || flags & CHECKBOX == 0) => STYLE_SHADE,
        1 | 2 => STYLE_HATCH,
        3 => STYLE_SHADE,
        _ => return NO_OVERLAY,
    };
    let rect = Clip {
        left: i32::from(area.left).max(outer.left).max(0),
        top: i32::from(area.top).max(outer.top).max(0),
        right: i32::from(area.right).min(outer.right).min(i32::from(width)),
        bottom: i32::from(area.bottom)
            .min(outer.bottom)
            .min(i32::from(height)),
    };

    if is_nonempty(rect) {
        Overlay { rect, style }
    } else {
        NO_OVERLAY
    }
}

#[derive(Clone, Copy)]
pub struct Surface {
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
}

impl Surface {
    pub fn required_len(self) -> Option<usize> {
        if self.width == 0 || self.height == 0 {
            return None;
        }

        let pitch = usize::try_from(self.pitch).ok()?;
        let row_bytes = usize::try_from(self.width).ok()?.checked_mul(2)?;
        if pitch < row_bytes {
            return None;
        }

        pitch.checked_mul(usize::try_from(self.height).ok()?)
    }
}

enum Paint<'a> {
    Solid([u8; 2]),
    Hatch,
    Shade(&'a [u16; SHADE_ENTRIES]),
}

pub fn paint_pixels(
    data: &mut [u8],
    surface: Surface,
    rect: Clip,
    style: u32,
    fill: u16,
    shade: &[u16],
) -> bool {
    let Some(required_len) = surface.required_len() else {
        return false;
    };
    if data.len() < required_len
        || !is_nonempty(rect)
        || rect.left < 0
        || rect.top < 0
        || rect.right as u32 > surface.width
        || rect.bottom as u32 > surface.height
    {
        return false;
    }

    let paint = match style {
        STYLE_SOLID => Paint::Solid(fill.to_ne_bytes()),
        STYLE_HATCH => Paint::Hatch,
        STYLE_SHADE => {
            let Ok(table) = <&[u16; SHADE_ENTRIES]>::try_from(shade) else {
                return false;
            };
            Paint::Shade(table)
        }
        _ => return false,
    };

    let left = rect.left as usize * 2;
    let right = rect.right as usize * 2;
    let top = rect.top as usize;
    let rows = rect.bottom as usize - top;

    for (y, row) in data[..required_len]
        .chunks_exact_mut(surface.pitch as usize)
        .skip(top)
        .take(rows)
        .enumerate()
    {
        for (x, pixel) in row[left..right].chunks_exact_mut(2).enumerate() {
            let color = match paint {
                Paint::Solid(color) => color,
                Paint::Hatch if x == 0 || (x ^ y) & 1 == 0 => [0; 2],
                Paint::Hatch => continue,
                Paint::Shade(table) => {
                    let old = u16::from_ne_bytes([pixel[0], pixel[1]]);
                    table[usize::from(old)].to_ne_bytes()
                }
            };
            pixel.copy_from_slice(&color);
        }
    }

    true
}

#[derive(Clone, Copy)]
pub struct Tile {
    pub step_x: i32,
    pub step_y: i32,
    pub dx: i16,
    pub dy: i16,
    pub frame: u16,
    pub enabled: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Piece {
    pub rect: Clip,
    pub x: i32,
    pub y: i32,
    pub index: u16,
    pub part: u16,
}

fn tile_start(origin: i32, shift: i32, offset: i16, step: i32, edge: i32) -> i32 {
    let mut remainder = i32::from(offset) % step;
    if remainder >= 0 {
        remainder -= step;
    }

    let mut start = origin + shift + remainder;
    if start + step < edge {
        start += ((edge - start - step) / step) * step;
    }
    start
}

pub fn visit_tiles(
    area: Area,
    clip: Clip,
    flags: u32,
    tile: Tile,
    mut visit: impl FnMut(Piece) -> bool,
) -> bool {
    if clip.left < 0
        || clip.top < 0
        || clip.right < clip.left
        || clip.bottom < clip.top
        || clip.right > i32::from(u16::MAX)
        || clip.bottom > i32::from(u16::MAX)
        || (tile.enabled != 0
            && (!(1..=MAX_TILE_STEP).contains(&tile.step_x)
                || !(1..=MAX_TILE_STEP).contains(&tile.step_y)))
    {
        return false;
    }

    let x = i32::from(area.x);
    let y = i32::from(area.y);
    let right = i32::from(area.right);
    let bottom = i32::from(area.bottom);
    let fill_rect = Clip {
        left: clip.left.max(x),
        top: clip.top.max(y),
        right: clip.right.min(right),
        bottom: clip.bottom.min(bottom),
    };
    if is_nonempty(fill_rect)
        && !visit(Piece {
            rect: fill_rect,
            x: 0,
            y: 0,
            index: 0,
            part: 0,
        })
    {
        return false;
    }

    if tile.enabled != 0 {
        let shift = i32::from(flags & CLICKED_ON != 0);
        let tile_rect = Clip {
            left: fill_rect.left.max(x + shift),
            top: fill_rect.top.max(y + shift),
            ..fill_rect
        };
        let start_x = tile_start(x, shift, tile.dx, tile.step_x, tile_rect.left);
        let start_y = tile_start(y, shift, tile.dy, tile.step_y, tile_rect.top);

        if is_nonempty(tile_rect) {
            let mut tile_y = start_y;
            while tile_y < tile_rect.bottom {
                let mut tile_x = start_x;
                while tile_x < tile_rect.right {
                    if !visit(Piece {
                        rect: tile_rect,
                        x: tile_x,
                        y: tile_y,
                        index: tile.frame,
                        part: 1,
                    }) {
                        return false;
                    }
                    tile_x += tile.step_x;
                }
                tile_y += tile.step_y;
            }
        }
    }

    let wide = (right - x) / 3;
    let height = bottom - y;
    let high = height / 2;
    let right_x = right - 3;
    let bottom_y = bottom - 2;
    let mut border = |index, x, y| {
        visit(Piece {
            rect: clip,
            x,
            y,
            index,
            part: 2,
        })
    };

    for q in 0..wide {
        let column = x + q * 3;
        if !border(if q == 0 { 0 } else { 1 }, column, y)
            || !border(if q == 0 { 5 } else { 6 }, column, bottom_y)
        {
            return false;
        }
    }
    if !border(2, right_x, y) || !border(7, right_x, bottom_y) {
        return false;
    }
    if height % 2 != 0 {
        let row = y + (high - 1) * 2 - 1;
        if !border(3, x, row) || !border(4, right_x, row) {
            return false;
        }
    }
    for q in 1..high - 1 {
        let row = y + q * 2;
        if !border(3, x, row) || !border(4, right_x, row) {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(left: i32, top: i32, right: i32, bottom: i32) -> Clip {
        Clip {
            left,
            top,
            right,
            bottom,
        }
    }

    fn area(x: i16, y: i16, right: i16, bottom: i16) -> Area {
        Area {
            x,
            y,
            left: -4,
            top: 2,
            right,
            bottom,
        }
    }

    fn tile(step_x: i32, step_y: i32, enabled: u16) -> Tile {
        Tile {
            step_x,
            step_y,
            dx: -4,
            dy: 5,
            frame: 9,
            enabled,
        }
    }

    #[test]
    fn overlay_flags_and_clamping() {
        let button = area(100, 100, 10, 12);
        let outer = clip(-2, 1, 9, 11);
        let rect = clip(0, 2, 8, 7);
        for (flags, style, text, gray, expected) in [
            (0, 1, true, false, STYLE_SHADE),
            (2, 1, false, false, STYLE_HATCH),
            (4096, 1, true, false, STYLE_HATCH),
            (4096 | 32, 1, true, false, STYLE_SHADE),
            (32, 1, false, false, STYLE_HATCH),
            (32, 2, true, false, STYLE_HATCH),
            (4096, 3, false, false, STYLE_SHADE),
            (4096 | 32 | 1, 1, true, false, 0),
            (0, 3, true, true, 0),
            (0, -1, true, false, 0),
            (0, 4, true, false, 0),
        ] {
            let wanted = if expected == 0 {
                NO_OVERLAY
            } else {
                Overlay {
                    rect,
                    style: expected,
                }
            };
            assert_eq!(
                disabled_overlay(button, outer, (8, 7), flags, style, text, gray),
                wanted
            );
        }
        assert_eq!(
            disabled_overlay(button, outer, (8, 2), 0, 2, false, false),
            NO_OVERLAY
        );
    }

    #[test]
    fn hatch_keeps_padding_and_always_paints_the_left_edge() {
        let surface = Surface {
            pitch: 9,
            width: 4,
            height: 3,
        };
        let mut data = [0xaa; 28];
        assert!(paint_pixels(
            &mut data,
            surface,
            clip(1, 1, 4, 3),
            STYLE_HATCH,
            u16::MAX,
            &[],
        ));
        let mut expected = [0xaa; 28];
        for start in [11, 15, 20, 22] {
            expected[start..start + 2].fill(0);
        }
        assert_eq!(data, expected);
    }

    #[test]
    fn invalid_pixels_do_not_write() {
        let surface = Surface {
            pitch: 5,
            width: 2,
            height: 2,
        };
        let full = clip(0, 0, 2, 2);
        let mut data = [0xaa; 10];
        for (layout, rect, style, len) in [
            (surface, full, STYLE_SOLID, 9),
            (surface, clip(0, 0, 3, 2), STYLE_SOLID, 10),
            (surface, clip(-1, 0, 2, 2), STYLE_SOLID, 10),
            (surface, clip(1, 1, 1, 2), STYLE_SOLID, 10),
            (surface, full, STYLE_SHADE, 10),
            (surface, full, 1, 10),
            (
                Surface {
                    pitch: u32::MAX,
                    width: u32::MAX,
                    height: u32::MAX,
                },
                full,
                STYLE_SOLID,
                10,
            ),
        ] {
            assert!(!paint_pixels(&mut data[..len], layout, rect, style, 0, &[]));
            assert_eq!(data, [0xaa; 10]);
        }
    }

    #[test]
    fn clicked_tiles_use_signed_offsets_and_reference_order() {
        let outer = clip(0, 0, 6, 6);
        let inner = clip(0, 0, 5, 4);
        let expected = [
            (0, 0, 0, 0),
            (1, 9, -2, -3),
            (1, 9, 1, -3),
            (1, 9, 4, -3),
            (1, 9, -2, 1),
            (1, 9, 1, 1),
            (1, 9, 4, 1),
            (2, 0, -2, -1),
            (2, 5, -2, 2),
            (2, 1, 1, -1),
            (2, 6, 1, 2),
            (2, 2, 2, -1),
            (2, 7, 2, 2),
            (2, 3, -2, 0),
            (2, 4, 2, 0),
        ];
        let mut seen = 0;
        assert!(visit_tiles(
            area(-2, -1, 5, 4),
            outer,
            2,
            tile(3, 4, 1),
            |piece| {
                assert_eq!((piece.part, piece.index, piece.x, piece.y), expected[seen]);
                assert_eq!(piece.rect, if piece.part == 2 { outer } else { inner });
                seen += 1;
                true
            },
        ));
        assert_eq!(seen, expected.len());
    }

    #[test]
    fn empty_clip_keeps_borders_for_inverted_odd_geometry() {
        let outer = clip(65_535, 3, 65_535, 3);
        let expected = [(2, 2, 8), (7, 2, 3), (3, 7, 3), (4, 2, 3)];
        let mut seen = 0;
        assert!(visit_tiles(
            area(7, 8, 5, 5),
            outer,
            0,
            tile(0, i32::MIN, 0),
            |piece| {
                assert_eq!(piece.part, 2);
                assert_eq!(piece.rect, outer);
                assert_eq!((piece.index, piece.x, piece.y), expected[seen]);
                seen += 1;
                true
            },
        ));
        assert_eq!(seen, expected.len());
    }

    #[test]
    fn tile_skip_near_bounds_stops_on_first_failure() {
        let button = area(i16::MIN, i16::MIN, i16::MAX, i16::MAX);
        let outer = clip(32_766, 32_766, 65_535, 65_535);
        let mut seen = 0;
        assert!(!visit_tiles(button, outer, 0, tile(1, 2, 1), |piece| {
            seen += 1;
            match seen {
                1 => {
                    assert_eq!(piece.part, 0);
                    true
                }
                2 => {
                    assert_eq!((piece.part, piece.x, piece.y), (1, 32_765, 32_763));
                    assert_eq!(piece.rect, clip(32_766, 32_766, 32_767, 32_767));
                    false
                }
                _ => panic!("visitor called after failure"),
            }
        }));
        assert_eq!(seen, 2);

        assert!(!visit_tiles(
            button,
            outer,
            0,
            tile(MAX_TILE_STEP + 1, 1, 1),
            |_| panic!("visitor called with invalid steps"),
        ));
        assert!(!visit_tiles(
            button,
            clip(0, 0, 65_536, 0),
            0,
            tile(1, 1, 1),
            |_| panic!("visitor called with invalid clip"),
        ));
    }
}
