use std::{ffi::c_void, mem::size_of, slice};

use ja2_core::input::buttons::decor::{self, Piece, Surface, Tile};

use super::{Ja2InputArea, Ja2InputClip};

#[repr(C)]
pub struct Ja2ButtonOverlay {
    pub rect: Ja2InputClip,
    pub style: u32,
}

#[repr(C)]
pub struct Ja2ButtonTile {
    pub step_x: i32,
    pub step_y: i32,
    pub dx: i16,
    pub dy: i16,
    pub frame: u16,
    pub enabled: u16,
}

#[repr(C)]
pub struct Ja2ButtonPiece {
    pub rect: Ja2InputClip,
    pub x: i32,
    pub y: i32,
    pub index: u16,
    pub part: u16,
}

pub type Ja2ButtonVisitor = Option<unsafe extern "C" fn(*mut c_void, Ja2ButtonPiece) -> u8>;

#[no_mangle]
pub extern "C" fn ja2_input_gui_overlay(
    area: Ja2InputArea,
    outer: Ja2InputClip,
    width: u16,
    height: u16,
    flags: u32,
    style: i8,
    text: u8,
    gray: u8,
) -> Ja2ButtonOverlay {
    let overlay = decor::disabled_overlay(
        area.into(),
        outer.into(),
        (width, height),
        flags,
        style,
        text != 0,
        gray != 0,
    );
    Ja2ButtonOverlay {
        rect: overlay.rect.into(),
        style: overlay.style,
    }
}

/// # Safety
/// If the pointer and size checks pass, `data` must cover `bytes` writable
/// bytes in one live allocation, with exclusive access for the call. Its
/// `pitch * height` prefix must be initialized.
/// For shade style, `shade` must then point to `entries` initialized `u16`s
/// in one live allocation that remains readable and unmodified for the call.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_gui_pixels(
    data: *mut u8,
    bytes: usize,
    pitch: u32,
    width: u32,
    height: u32,
    rect: Ja2InputClip,
    style: u32,
    fill: u16,
    shade: *const u16,
    entries: usize,
) -> u32 {
    let surface = Surface {
        pitch,
        width,
        height,
    };
    let Some(required_len) = surface.required_len() else {
        return 0;
    };
    if data.is_null() || bytes < required_len || bytes > isize::MAX as usize {
        return 0;
    }
    let data_start = data as usize;
    let Some(data_end) = data_start.checked_add(bytes) else {
        return 0;
    };

    let table: &[u16] = match style {
        decor::STYLE_SOLID | decor::STYLE_HATCH => &[],
        decor::STYLE_SHADE => {
            if shade.is_null() || !shade.is_aligned() || entries != decor::SHADE_ENTRIES {
                return 0;
            }
            let shade_start = shade as usize;
            let Some(shade_end) = shade_start.checked_add(decor::SHADE_ENTRIES * size_of::<u16>())
            else {
                return 0;
            };
            if data_start < shade_end && shade_start < data_end {
                return 0;
            }
            unsafe { slice::from_raw_parts(shade, entries) }
        }
        _ => return 0,
    };
    let pixels = unsafe { slice::from_raw_parts_mut(data, required_len) };
    u32::from(decor::paint_pixels(
        pixels,
        surface,
        rect.into(),
        style,
        fill,
        table,
    ))
}

/// # Safety
/// The visitor must be callable with `context` and every supplied piece and
/// must not unwind. Calls are synchronous. Nothing is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_gui_tiles(
    area: Ja2InputArea,
    clip: Ja2InputClip,
    flags: u32,
    tile: Ja2ButtonTile,
    context: *mut c_void,
    visit: Ja2ButtonVisitor,
) -> u32 {
    let Some(visit) = visit else {
        return 0;
    };
    let tile = Tile {
        step_x: tile.step_x,
        step_y: tile.step_y,
        dx: tile.dx,
        dy: tile.dy,
        frame: tile.frame,
        enabled: tile.enabled,
    };
    u32::from(decor::visit_tiles(
        area.into(),
        clip.into(),
        flags,
        tile,
        |Piece {
             rect,
             x,
             y,
             index,
             part,
         }| {
            let piece = Ja2ButtonPiece {
                rect: rect.into(),
                x,
                y,
                index,
                part,
            };
            (unsafe { visit(context, piece) }) != 0
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    fn clip(left: i32, top: i32, right: i32, bottom: i32) -> Ja2InputClip {
        Ja2InputClip {
            left,
            top,
            right,
            bottom,
        }
    }

    fn area() -> Ja2InputArea {
        Ja2InputArea {
            x: 0,
            y: 0,
            left: 1,
            top: 1,
            right: 5,
            bottom: 5,
        }
    }

    fn tile() -> Ja2ButtonTile {
        Ja2ButtonTile {
            step_x: 3,
            step_y: 3,
            dx: -1,
            dy: 0,
            frame: 17,
            enabled: 1,
        }
    }

    #[test]
    fn abi_layout_and_overlay_values() {
        assert_eq!(size_of::<Ja2ButtonOverlay>(), 20);
        assert_eq!(size_of::<Ja2ButtonTile>(), 16);
        assert_eq!(size_of::<Ja2ButtonPiece>(), 28);

        let overlay = ja2_input_gui_overlay(area(), clip(0, 0, 6, 6), 4, 3, 4096 | 32, 1, 7, 0);
        assert_eq!(overlay.style, 3);
        assert_eq!(
            (
                overlay.rect.left,
                overlay.rect.top,
                overlay.rect.right,
                overlay.rect.bottom
            ),
            (1, 1, 4, 3)
        );

        for (flags, gray) in [(4096 | 32 | 1, 0), (4096 | 32, 9)] {
            let overlay = ja2_input_gui_overlay(area(), clip(0, 0, 6, 6), 4, 3, flags, 1, 7, gray);
            assert_eq!(
                (
                    overlay.rect.left,
                    overlay.rect.top,
                    overlay.rect.right,
                    overlay.rect.bottom,
                    overlay.style,
                ),
                (0, 0, 0, 0, 0)
            );
        }
    }

    #[test]
    fn solid_ignores_shade_and_preserves_odd_pitch_padding() {
        let mut bytes = [0xaa; 11];
        let result = unsafe {
            ja2_input_gui_pixels(
                bytes.as_mut_ptr(),
                bytes.len(),
                5,
                2,
                2,
                clip(1, 0, 2, 2),
                0,
                0x1234,
                ptr::null(),
                usize::MAX,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(
            bytes,
            [0xaa, 0xaa, 0x34, 0x12, 0xaa, 0xaa, 0xaa, 0x34, 0x12, 0xaa, 0xaa]
        );
    }

    #[test]
    fn shade_reads_native_pixels_on_odd_pitch() {
        let mut table = [0; decor::SHADE_ENTRIES];
        table[0x1234] = 0xabcd;
        table[usize::from(u16::MAX)] = 0x5678;
        let mut bytes = [0x34, 0x12, 0xaa, 0xff, 0xff, 0xbb];
        let result = unsafe {
            ja2_input_gui_pixels(
                bytes.as_mut_ptr(),
                bytes.len(),
                3,
                1,
                2,
                clip(0, 0, 1, 2),
                3,
                0,
                table.as_ptr(),
                table.len(),
            )
        };
        assert_eq!(result, 1);
        assert_eq!(bytes, [0xcd, 0xab, 0xaa, 0x78, 0x56, 0xbb]);
    }

    #[test]
    fn shade_overlap_including_declared_tail_is_rejected() {
        let mut storage = [0x1234_u16; decor::SHADE_ENTRIES + 4];
        let base = storage.as_mut_ptr();
        let data = base.cast::<u8>();
        for shade in [base, base.wrapping_add(2)] {
            let result = unsafe {
                ja2_input_gui_pixels(
                    data,
                    8,
                    2,
                    1,
                    1,
                    clip(0, 0, 1, 1),
                    3,
                    0,
                    shade,
                    decor::SHADE_ENTRIES,
                )
            };
            assert_eq!(result, 0);
        }
        assert!(storage.iter().all(|&word| word == 0x1234));
    }

    #[test]
    fn oversized_byte_count_is_rejected() {
        let mut pixel = [0xaa; 2];
        let result = unsafe {
            ja2_input_gui_pixels(
                pixel.as_mut_ptr(),
                isize::MAX as usize + 1,
                2,
                1,
                1,
                clip(0, 0, 1, 1),
                0,
                0,
                ptr::null(),
                0,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(pixel, [0xaa; 2]);
    }

    #[derive(Default)]
    struct VisitLog {
        calls: usize,
        fill_seen: bool,
        stopped_at_background: bool,
    }

    unsafe extern "C" fn stop_at_background(context: *mut c_void, piece: Ja2ButtonPiece) -> u8 {
        let log = unsafe { &mut *context.cast::<VisitLog>() };
        log.calls += 1;
        match log.calls {
            1 => {
                log.fill_seen = (piece.part, piece.index, piece.x, piece.y) == (0, 0, 0, 0)
                    && (
                        piece.rect.left,
                        piece.rect.top,
                        piece.rect.right,
                        piece.rect.bottom,
                    ) == (0, 0, 5, 5);
                2
            }
            2 => {
                log.stopped_at_background = (piece.part, piece.index, piece.x, piece.y)
                    == (1, 17, 0, -2)
                    && (
                        piece.rect.left,
                        piece.rect.top,
                        piece.rect.right,
                        piece.rect.bottom,
                    ) == (1, 1, 5, 5);
                0
            }
            _ => 0,
        }
    }

    #[test]
    fn visitor_stops_before_any_later_piece() {
        let mut log = VisitLog::default();
        let result = unsafe {
            ja2_input_gui_tiles(
                area(),
                clip(0, 0, 5, 5),
                2,
                tile(),
                ptr::from_mut(&mut log).cast(),
                Some(stop_at_background),
            )
        };
        assert_eq!(result, 0);
        assert_eq!(log.calls, 2);
        assert!(log.fill_seen);
        assert!(log.stopped_at_background);
    }

    unsafe extern "C" fn accept_empty_clip_borders(
        context: *mut c_void,
        piece: Ja2ButtonPiece,
    ) -> u8 {
        u8::from(
            context.is_null()
                && piece.part == 2
                && piece.rect.left == 65_535
                && piece.rect.right == 65_535
                && piece.rect.top == 0
                && piece.rect.bottom == 0,
        )
    }

    #[test]
    fn empty_clip_allows_borders_and_visitor_may_accept_null_context() {
        let result = unsafe {
            ja2_input_gui_tiles(
                area(),
                clip(65_535, 0, 65_535, 0),
                0,
                tile(),
                ptr::null_mut(),
                Some(accept_empty_clip_borders),
            )
        };
        assert_eq!(result, 1);

        let missing = unsafe {
            ja2_input_gui_tiles(area(), clip(0, 0, 0, 0), 0, tile(), ptr::null_mut(), None)
        };
        assert_eq!(missing, 0);
    }
}
