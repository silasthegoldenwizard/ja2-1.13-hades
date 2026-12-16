//! C bindings for mouse confinement.

use super::Ja2InputClip;
use ja2_core::input::clip::{barrier, Axis, Barrier};

#[repr(C)]
pub struct Ja2CursorGeometry {
    pub width: i32,
    pub height: i32,
    pub window_width: i32,
    pub window_height: i32,
    pub pixel_width: i32,
    pub pixel_height: i32,
    pub x: i32,
    pub y: i32,
    pub content_width: i32,
    pub content_height: i32,
}

#[repr(C)]
pub struct Ja2InputBarrier {
    pub status: u32,
    pub inexact: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Status 0 requests the original calculation, 1 means empty and 2
/// returns a rectangle. All arguments are fixed-size values.
#[no_mangle]
pub extern "C" fn ja2_input_barrier(
    clip: Ja2InputClip,
    area: Ja2CursorGeometry,
) -> Ja2InputBarrier {
    let horizontal = Axis {
        lo: clip.left,
        hi: clip.right,
        logical: area.width,
        window: area.window_width,
        pixel: area.pixel_width,
        offset: area.x,
        content: area.content_width,
    };
    let vertical = Axis {
        lo: clip.top,
        hi: clip.bottom,
        logical: area.height,
        window: area.window_height,
        pixel: area.pixel_height,
        offset: area.y,
        content: area.content_height,
    };

    let (result, inexact) = barrier(horizontal, vertical);
    let (status, x, y, width, height) = match result {
        Barrier::Invalid => (0, 0, 0, 0, 0),
        Barrier::Empty => (1, 0, 0, 0, 0),
        Barrier::Rect {
            x,
            y,
            width,
            height,
        } => (2, x, y, width, height),
    };
    Ja2InputBarrier {
        status,
        inexact: u32::from(inexact),
        x,
        y,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn cursor_abi() {
        assert_eq!(
            (size_of::<Ja2InputClip>(), align_of::<Ja2InputClip>()),
            (16, 4)
        );
        assert_eq!(
            (
                size_of::<Ja2CursorGeometry>(),
                align_of::<Ja2CursorGeometry>()
            ),
            (40, 4)
        );
        assert_eq!(offset_of!(Ja2CursorGeometry, pixel_width), 16);
        assert_eq!(offset_of!(Ja2CursorGeometry, x), 24);
        assert_eq!(offset_of!(Ja2CursorGeometry, content_height), 36);
        assert_eq!(
            (size_of::<Ja2InputBarrier>(), align_of::<Ja2InputBarrier>()),
            (24, 4)
        );
        assert_eq!(offset_of!(Ja2InputBarrier, inexact), 4);
        assert_eq!(offset_of!(Ja2InputBarrier, x), 8);
        assert_eq!(offset_of!(Ja2InputBarrier, height), 20);
    }
}
