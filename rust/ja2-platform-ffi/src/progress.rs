use ja2_core::platform::progress;

#[repr(C)]
#[derive(Default)]
pub struct Ja2ProgressRect {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    pub valid: u16,
}

#[repr(C)]
pub struct Ja2ProgressRange {
    pub start: f64,
    pub end: f64,
}

#[repr(C)]
#[derive(Default)]
pub struct Ja2ProgressFill {
    pub last: f64,
    pub end: i32,
    pub valid: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct Ja2ProgressDelay {
    pub wait: u32,
    pub millis: u32,
}

#[no_mangle]
pub extern "C" fn ja2_platform_progress_rect(
    width: u16,
    height: u16,
    aspect: f32,
    mode: u32,
) -> Ja2ProgressRect {
    progress::rect(width, height, aspect, mode).map_or_else(Ja2ProgressRect::default, |r| {
        Ja2ProgressRect {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
            valid: 1,
        }
    })
}

#[no_mangle]
pub extern "C" fn ja2_platform_progress_range(start: u16, end: u16) -> Ja2ProgressRange {
    let r = progress::range(start, end);
    Ja2ProgressRange {
        start: r.start,
        end: r.end,
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_progress_offset(height: u16) -> u8 {
    progress::offset(height)
}

#[no_mangle]
pub extern "C" fn ja2_platform_progress_title(left: u16, right: u16, pixels: i16) -> u16 {
    progress::title(left, right, pixels)
}

#[no_mangle]
pub extern "C" fn ja2_platform_progress_fill(
    start: f64,
    end: f64,
    percentage: u32,
    left: u16,
    right: u16,
) -> Ja2ProgressFill {
    progress::fill(start, end, percentage, left, right).map_or_else(Ja2ProgressFill::default, |f| {
        Ja2ProgressFill {
            last: f.last,
            end: f.end,
            valid: 1,
        }
    })
}

#[no_mangle]
pub extern "C" fn ja2_platform_progress_poll(now: u32, previous: u32) -> u8 {
    u8::from(progress::poll(now, previous))
}

#[no_mangle]
pub extern "C" fn ja2_platform_progress_delay(
    enabled: u8,
    seconds: u32,
    hint: u16,
) -> Ja2ProgressDelay {
    progress::delay(enabled != 0, seconds, hint).map_or_else(Ja2ProgressDelay::default, |millis| {
        Ja2ProgressDelay { wait: 1, millis }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn c_layouts_have_no_padding() {
        assert_eq!(
            (size_of::<Ja2ProgressRect>(), align_of::<Ja2ProgressRect>()),
            (10, 2)
        );
        assert_eq!(
            [
                offset_of!(Ja2ProgressRect, left),
                offset_of!(Ja2ProgressRect, top),
                offset_of!(Ja2ProgressRect, right),
                offset_of!(Ja2ProgressRect, bottom),
                offset_of!(Ja2ProgressRect, valid),
            ],
            [0, 2, 4, 6, 8]
        );
        assert_eq!(
            (
                size_of::<Ja2ProgressRange>(),
                align_of::<Ja2ProgressRange>()
            ),
            (16, 8)
        );
        assert_eq!(
            [
                offset_of!(Ja2ProgressRange, start),
                offset_of!(Ja2ProgressRange, end)
            ],
            [0, 8]
        );
        assert_eq!(
            (size_of::<Ja2ProgressFill>(), align_of::<Ja2ProgressFill>()),
            (16, 8)
        );
        assert_eq!(
            [
                offset_of!(Ja2ProgressFill, last),
                offset_of!(Ja2ProgressFill, end),
                offset_of!(Ja2ProgressFill, valid),
            ],
            [0, 8, 12]
        );
        assert_eq!(
            (
                size_of::<Ja2ProgressDelay>(),
                align_of::<Ja2ProgressDelay>()
            ),
            (8, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2ProgressDelay, wait),
                offset_of!(Ja2ProgressDelay, millis)
            ],
            [0, 4]
        );
    }
}
