//! Button layout and sprite selection using the original signed coordinate rules.

use super::buttons::{CHECKBOX, CLICKED_ON, ENABLED};

#[derive(Clone, Copy)]
pub struct Area {
    pub x: i16,
    pub y: i16,
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
pub struct Label {
    pub wrap: i16,
    pub pixels: i16,
    pub height: u16,
    pub clip_right: u16,
    pub dx: i8,
    pub dy: i8,
    pub sub_x: i8,
    pub sub_y: i8,
    pub align: i8,
    pub shift: bool,
}

#[derive(Clone, Copy)]
pub struct Icon {
    pub width: u16,
    pub height: u16,
    pub offset_x: i16,
    pub offset_y: i16,
    pub dx: i8,
    pub dy: i8,
    pub shift: bool,
}

#[derive(Clone, Copy)]
pub struct Frames {
    pub gray: i32,
    pub off: i32,
    pub off_hover: i32,
    pub on: i32,
    pub on_hover: i32,
}

const LEFT: i8 = -1;
const CENTER: i8 = 0;
const RIGHT: i8 = 1;

impl Area {
    fn size(self, icon: bool) -> (i32, i32) {
        let (left, top) = if icon {
            (self.x, self.y)
        } else {
            (self.left, self.top)
        };
        (
            i32::from(self.right) - i32::from(left),
            i32::from(self.bottom) - i32::from(top),
        )
    }
}

/// Intersects the clip edges without normalizing empty or reversed clips.
pub fn gui_clip(area: Area, outer: Clip, width: u16, height: u16, icon: bool) -> Clip {
    let (bw, bh) = area.size(icon);
    let (x, y) = (i32::from(area.x), i32::from(area.y));
    Clip {
        left: (x + 3).max(outer.left).max(0),
        top: (y + 2).max(outer.top).max(0),
        right: (x + bw - 3).min(outer.right).min(i32::from(width)),
        bottom: (y + bh - 2).min(outer.bottom).min(i32::from(height)),
    }
}

/// Returns the origin before the wrapped line loop or unwrapped draw.
pub fn gui_label(area: Area, label: Label) -> Point {
    let (bw, bh) = area.size(false);
    let (ax, ay) = (i32::from(area.x), i32::from(area.y));
    let pixels = i32::from(label.pixels);
    let auto_x = label.dx == -1;
    let shift = i32::from(label.shift);
    let mut x = if auto_x {
        match label.align {
            LEFT => ax + 6,
            RIGHT => i32::from(label.clip_right) - pixels - 3,
            _ => (bw - 6 - pixels) / 2 + ax + 3,
        }
    } else {
        ax + i32::from(label.dx)
    };
    let mut y = if label.dy == -1 {
        (bh - i32::from(label.height)) / 2 + ay + 1
    } else {
        ay + i32::from(label.dy)
    };
    x += shift;
    y += shift;

    if auto_x && label.wrap != -1 {
        let wrap = i32::from(label.wrap);
        y = ay + 2;
        match label.align {
            RIGHT => x = i32::from(area.right) - 3 - wrap,
            CENTER => x = ax + 3 + wrap / 2,
            _ => {}
        }
        if label.align != LEFT {
            x += shift;
            y += shift;
        }
    }

    Point {
        x: x + i32::from(label.sub_x),
        y: y + i32::from(label.sub_y),
    }
}

pub fn gui_line(wrap: i16, pixels: i16, align: i8) -> i32 {
    let gap = i32::from(wrap) - i32::from(pixels);
    match align {
        RIGHT => gap,
        CENTER => (gap + 1) / 2,
        _ => 0,
    }
}

pub fn gui_icon(area: Area, icon: Icon) -> Point {
    let (bw, bh) = area.size(true);
    let dx = if icon.dx == -1 {
        3 + (bw - 6 - i32::from(icon.width) - i32::from(icon.offset_x)) / 2
    } else {
        i32::from(icon.dx)
    };
    let dy = if icon.dy == -1 {
        2 + (bh - 4 - i32::from(icon.height) - i32::from(icon.offset_y)) / 2
    } else {
        i32::from(icon.dy)
    };
    let shift = i32::from(icon.shift);
    Point {
        x: i32::from(area.x) + dx + shift,
        y: i32::from(area.y) + dy + shift,
    }
}

/// Selects a frame without validating its final range.
pub fn gui_frame(flags: u32, hover: bool, left: bool, frames: Frames) -> i32 {
    let checked = flags & CHECKBOX != 0;
    let (normal, hilite) = if flags & CLICKED_ON != 0 {
        (frames.on, frames.on_hover)
    } else {
        (frames.off, frames.off_hover)
    };

    if flags & ENABLED != 0 {
        if hover && (!checked || left) && hilite != -1 {
            hilite
        } else if normal != -1 {
            normal
        } else {
            0
        }
    } else if frames.gray != -1 {
        frames.gray
    } else if checked {
        hilite
    } else {
        frames.off
    }
}

pub fn gui_skin(flags: u32, hover: bool, available: u8) -> u32 {
    if flags & ENABLED == 0 {
        u32::from(available & 1 == 0)
    } else if flags & CLICKED_ON != 0 {
        if hover && available & (1 << 4) != 0 {
            4
        } else {
            3
        }
    } else if hover && available & (1 << 2) != 0 {
        2
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Area = Area {
        x: 10,
        y: 20,
        left: 7,
        top: 15,
        right: 31,
        bottom: 40,
    };
    const LABEL: Label = Label {
        wrap: 9,
        pixels: 23,
        height: 8,
        clip_right: 28,
        dx: -1,
        dy: -1,
        sub_x: -2,
        sub_y: 3,
        align: 7,
        shift: true,
    };

    #[test]
    fn clip_uses_distinct_origins_and_preserves_reversed_edges() {
        let outer = Clip {
            left: i32::MIN,
            top: i32::MIN,
            right: i32::MAX,
            bottom: i32::MAX,
        };
        let text = gui_clip(AREA, outer, u16::MAX, u16::MAX, false);
        let icon = gui_clip(AREA, outer, u16::MAX, u16::MAX, true);
        assert_eq!((text.right, text.bottom), (31, 43));
        assert_eq!((icon.right, icon.bottom), (28, 38));

        let extreme = Area {
            x: i16::MIN,
            y: i16::MIN,
            left: i16::MAX,
            top: i16::MAX,
            right: i16::MIN,
            bottom: i16::MIN,
        };
        assert_eq!(
            gui_clip(extreme, outer, 0, 0, false),
            Clip {
                left: 0,
                top: 0,
                right: -98_306,
                bottom: -98_305
            }
        );
    }

    #[test]
    fn wrapped_auto_label_preserves_shift_order() {
        for (align, x, y) in [
            (7, 11, 26),
            (LEFT, 15, 25),
            (CENTER, 16, 26),
            (RIGHT, 18, 26),
        ] {
            assert_eq!(gui_label(AREA, Label { align, ..LABEL }), Point { x, y });
        }
    }

    #[test]
    fn label_uses_clip_right_or_explicit_offsets() {
        let unwrapped = Label {
            wrap: -1,
            align: RIGHT,
            ..LABEL
        };
        assert_eq!(gui_label(AREA, unwrapped), Point { x: 1, y: 33 });
        let explicit = Label {
            dx: -2,
            dy: 6,
            ..LABEL
        };
        assert_eq!(gui_label(AREA, explicit), Point { x: 7, y: 30 });
    }

    #[test]
    fn line_widens_before_subtraction_and_truncates_toward_zero() {
        assert_eq!(gui_line(i16::MIN, i16::MAX, RIGHT), -65_535);
        assert_eq!(gui_line(0, 4, CENTER), -1);
        assert_eq!(gui_line(0, 4, 7), 0);
    }

    #[test]
    fn icon_centers_using_location_and_frame_offsets() {
        let icon = Icon {
            width: 24,
            height: 17,
            offset_x: 2,
            offset_y: -2,
            dx: -1,
            dy: -1,
            shift: true,
        };
        assert_eq!(gui_icon(AREA, icon), Point { x: 9, y: 23 });
    }

    #[test]
    fn frame_checks_checkbox_press_and_exact_sentinel() {
        let frames = Frames {
            gray: -1,
            off: -1,
            off_hover: 2,
            on: 3,
            on_hover: -2,
        };
        assert_eq!(
            gui_frame(ENABLED | CHECKBOX | CLICKED_ON, true, false, frames),
            3
        );
        assert_eq!(
            gui_frame(ENABLED | CHECKBOX | CLICKED_ON, true, true, frames),
            -2
        );
        assert_eq!(gui_frame(CHECKBOX, false, false, frames), 2);
        assert_eq!(gui_frame(0, false, false, frames), -1);
        assert_eq!(gui_frame(ENABLED, false, false, frames), 0);
    }

    #[test]
    fn skin_uses_image_index_bits_and_ignores_checkbox() {
        assert_eq!(gui_skin(0, true, 1), 0);
        assert_eq!(gui_skin(0, true, 4), 1);
        assert_eq!(gui_skin(ENABLED | CHECKBOX, true, 4), 2);
        assert_eq!(gui_skin(ENABLED | CLICKED_ON, true, 4), 3);
        assert_eq!(gui_skin(ENABLED | CLICKED_ON, true, 16), 4);
    }
}
