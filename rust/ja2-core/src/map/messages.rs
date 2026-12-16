const SCROLL_SPAN: u16 = 48;
const TRACK_START: u8 = 5;
const TRACK_END: u8 = 54;

const LEFT_PRESS: i32 = 4;
const LEFT_RELEASE: i32 = 8;
const LEFT_REPEAT: i32 = 256;
const RIGHT_PRESS: i32 = 16;
const RIGHT_RELEASE: i32 = 32;
const RIGHT_REPEAT: i32 = 512;

const MARKED: u32 = 2;
const DIRTY: u32 = 512;
const REPEAT_DELAY: u32 = 100;
const SINGLE_LINE: u8 = 1;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Bar {
    pub up: bool,
    pub down: bool,
    pub enabled: bool,
    pub offset: u8,
}

pub fn bar(count: u8, visible: u8, first: u8) -> Bar {
    if count <= visible {
        return Bar::default();
    }

    let first = u16::from(first);
    Bar {
        up: first != 0,
        down: first + u16::from(visible) < u16::from(count),
        enabled: true,
        offset: (SCROLL_SPAN * first / u16::from(count - visible)) as u8,
    }
}

pub fn target(count: u8, visible: u8, first: u8, mouse_y: i32, top: i32) -> Option<u8> {
    if count <= visible {
        return None;
    }

    let max = count - visible;
    let dy = (mouse_y as u8).wrapping_sub(top as u8);
    let index = match dy {
        ..TRACK_START => 0,
        TRACK_END.. => max,
        _ => {
            let steps = u16::from(dy - TRACK_START);
            ((steps * u16::from(max) + SCROLL_SPAN / 2) / SCROLL_SPAN) as u8
        }
    };
    (index != first).then_some(index)
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Action {
    #[default]
    NoOp,
    Press,
    Release,
    Repeat,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Button {
    pub action: Action,
    pub lines: u8,
    pub dirty: bool,
}

pub fn button(
    reason: i32,
    up: bool,
    visible: u8,
    flags: u32,
    area: u32,
    now: u32,
    last: u32,
) -> Button {
    use Action::{Press, Release, Repeat};

    let Some((mask, action, lines)) = [
        (LEFT_PRESS, Press, SINGLE_LINE),
        (LEFT_RELEASE, Release, SINGLE_LINE),
        (LEFT_REPEAT, Repeat, SINGLE_LINE),
        (RIGHT_PRESS, Press, visible),
        (RIGHT_RELEASE, Release, visible),
        (RIGHT_REPEAT, Repeat, visible),
    ]
    .into_iter()
    .find(|&(mask, _, _)| reason & mask != 0) else {
        return Button::default();
    };

    match action {
        Press => Button {
            action,
            lines: 0,
            dirty: (if mask == LEFT_PRESS && up {
                area
            } else {
                flags
            }) & DIRTY
                != 0,
        },
        Release if flags & MARKED != 0 => Button {
            action,
            lines,
            dirty: flags & DIRTY != 0,
        },
        Repeat if now.wrapping_sub(last) >= REPEAT_DELAY => Button {
            action,
            lines,
            dirty: false,
        },
        _ => Button::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_promotes_arithmetic_and_narrows_offset() {
        assert_eq!(bar(5, 6, 254), Bar::default());
        assert_eq!(bar(6, 6, 254), Bar::default());

        for (visible, offset) in [(6, 48), (9, 49), (254, 160)] {
            assert_eq!(
                bar(255, visible, 254),
                Bar {
                    up: true,
                    down: false,
                    enabled: true,
                    offset
                }
            );
        }

        for visible in [6, 9] {
            assert!(!bar(255, visible, 0).up);
            assert!(bar(255, visible, 254 - visible).down);
            assert!(!bar(255, visible, 255 - visible).down);
        }
    }

    #[test]
    fn target_boundaries_and_no_effect() {
        for (visible, before_end, max) in [(6, 244, 249), (9, 241, 246)] {
            for (dy, expected) in [
                (4, 0),
                (5, 0),
                (6, 5),
                (52, before_end),
                (53, max),
                (54, max),
                (255, max),
            ] {
                assert_eq!(target(255, visible, 254, dy, 0), Some(expected));
            }
            assert_eq!(target(255, visible, max, 54, 0), None);
        }
        assert_eq!(target(6, 6, 0, 54, 0), None);
        assert_eq!(target(5, 6, 0, 54, 0), None);
    }

    #[test]
    fn target_wraps_both_coordinates() {
        assert_eq!(target(255, 6, 254, 255, 0), Some(249));
        assert_eq!(target(255, 6, 254, 256, 0), Some(0));
        assert_eq!(target(255, 6, 254, 0, -6), Some(5));
        assert_eq!(target(255, 6, 254, -1, 0), Some(249));
        assert_eq!(target(255, 6, 254, i32::MIN, i32::MAX), Some(0));
        assert_eq!(target(255, 6, 254, i32::MAX, i32::MIN), Some(249));
    }

    #[test]
    fn button_priority_and_no_fallthrough() {
        use Action::{Press, Release, Repeat};

        let mut reason =
            LEFT_PRESS | LEFT_RELEASE | LEFT_REPEAT | RIGHT_PRESS | RIGHT_RELEASE | RIGHT_REPEAT;
        for (mask, action, lines) in [
            (LEFT_PRESS, Press, 0),
            (LEFT_RELEASE, Release, 1),
            (LEFT_REPEAT, Repeat, 1),
            (RIGHT_PRESS, Press, 0),
            (RIGHT_RELEASE, Release, 9),
            (RIGHT_REPEAT, Repeat, 9),
        ] {
            assert_eq!(
                button(reason, false, 9, MARKED, 0, REPEAT_DELAY, 0),
                Button {
                    action,
                    lines,
                    dirty: false
                }
            );
            reason &= !mask;
        }

        assert_eq!(button(1, false, 9, MARKED, 0, 100, 0), Button::default());
        assert_eq!(
            button(LEFT_RELEASE | LEFT_REPEAT, false, 9, DIRTY, 0, 100, 0),
            Button::default()
        );
        assert_eq!(
            button(RIGHT_RELEASE | RIGHT_REPEAT, false, 9, 0, 0, 100, 0),
            Button::default()
        );
        assert_eq!(
            button(LEFT_REPEAT | RIGHT_PRESS, false, 9, MARKED, 0, 99, 0),
            Button::default()
        );
    }

    #[test]
    fn button_dirty_source_and_repeat_rollover() {
        assert!(!button(LEFT_PRESS, true, 6, DIRTY, 0, 0, 0).dirty);
        assert!(button(LEFT_PRESS, true, 6, 0, DIRTY, 0, 0).dirty);
        assert!(button(LEFT_PRESS, false, 6, DIRTY, 0, 0, 0).dirty);
        assert!(!button(RIGHT_PRESS, true, 6, 0, DIRTY, 0, 0).dirty);
        assert!(button(RIGHT_PRESS, true, 6, DIRTY, 0, 0, 0).dirty);
        assert!(button(LEFT_RELEASE, true, 6, MARKED | DIRTY, 0, 0, 0).dirty);
        assert!(!button(LEFT_RELEASE, true, 6, MARKED, DIRTY, 0, 0).dirty);

        let last = u32::MAX - 50;
        assert_eq!(
            button(RIGHT_REPEAT, false, 6, DIRTY, DIRTY, 48, last),
            Button::default()
        );
        assert_eq!(
            button(RIGHT_REPEAT, false, 6, DIRTY, DIRTY, 49, last),
            Button {
                action: Action::Repeat,
                lines: 6,
                dirty: false
            }
        );
    }
}
