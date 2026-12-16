//! Anordnung und Reihenfolge der Zeichenoperationen von WordWrap.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Action {
    Center = 1,
    Right = 2,
    SetFontAndColors = 3,
    MeasureShadow = 4,
    ShadowRect = 5,
    Dirty = 6,
    Print = 7,
    MeasureInvalidation = 8,
    Invalidate = 9,
    FontHeight = 10,
    Wrap = 11,
    DrawRow = 12,
}

pub type Reply = Option<(u16, u16)>;
pub type Event<'a> = dyn FnMut(Action, [i32; 4]) -> Reply + 'a;

const LEFT: u32 = 1;
const CENTER: u32 = 2;
const RIGHT: u32 = 4;
const SHADOW: u32 = 8;
const INVALIDATE: u32 = 16;
const DONT_DISPLAY: u32 = 32;

const NO_ARGS: [i32; 4] = [0; 4];
const MAX_ROWS: u16 = u16::MAX;

fn point(x: u16, y: u16) -> [i32; 4] {
    [i32::from(x), i32::from(y), 0, 0]
}

pub fn shadow(x: u16, y: u16, event: &mut Event<'_>) -> Option<()> {
    let (width, height) = event(Action::MeasureShadow, NO_ARGS)?;
    let width = i32::from(width as i16) as u32;
    let right = u32::from(x).wrapping_add(width).wrapping_add(1) as i32;
    let bottom = i32::from(y) + i32::from(height) + 1;
    event(
        Action::ShadowRect,
        [i32::from(x), i32::from(y), right, bottom],
    )?;
    Some(())
}

pub fn text(x: u16, y: u16, flags: u32, dirty: u8, event: &mut Event<'_>) -> Option<()> {
    // Bit 32 beendet den Aufruf vor einem möglichen Schattenreset.
    if flags & DONT_DISPLAY != 0 {
        return Some(());
    }

    let (x, y) = if flags == 0 || flags & LEFT != 0 {
        (x, y)
    } else if flags & CENTER != 0 {
        event(Action::Center, point(x, y))?
    } else if flags & RIGHT != 0 {
        event(Action::Right, point(x, y))?
    } else {
        (0, 0)
    };

    event(Action::SetFontAndColors, NO_ARGS)?;
    if flags & SHADOW != 0 {
        shadow(x.wrapping_sub(1), y.wrapping_sub(1), event)?;
    }
    if dirty != 0 {
        event(
            Action::Dirty,
            [i32::from(x as i16), i32::from(y as i16), 0, 0],
        )?;
    }
    event(Action::Print, point(x, y))?;

    if flags & INVALIDATE != 0 {
        let (width, height) = event(Action::MeasureInvalidation, NO_ARGS)?;
        let (x, y) = (i32::from(x), i32::from(y));
        event(
            Action::Invalidate,
            [x, y, x + i32::from(width), y + i32::from(height)],
        )?;
    }
    Some(())
}

pub fn rows(mut y: u16, gap: u8, event: &mut Event<'_>) -> Option<u16> {
    let gap = u16::from(gap);
    let (first_height, _) = event(Action::FontHeight, NO_ARGS)?;
    let (mut pending, _) = event(Action::Wrap, NO_ARGS)?;
    let step = first_height.wrapping_add(gap);
    let mut count = 0;

    while pending != 0 {
        if pending != 1 || count == MAX_ROWS {
            return None;
        }
        (pending, _) = event(Action::DrawRow, point(0, y))?;
        count += 1;
        y = y.wrapping_add(step);
    }

    let (last_height, _) = event(Action::FontHeight, NO_ARGS)?;
    Some(count.wrapping_mul(last_height.wrapping_add(gap)))
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};

    fn script<T>(steps: &[(Action, [i32; 4], Reply)], run: impl FnOnce(&mut Event<'_>) -> T) -> T {
        let mut steps = steps.iter();
        let result = run(&mut |action, args| {
            let &(expected, expected_args, reply) = steps.next().expect("unerwarteter Aufruf");
            assert_eq!((action, args), (expected, expected_args));
            reply
        });
        assert!(steps.next().is_none());
        result
    }

    const OK: Reply = Some((0, 0));

    #[test]
    fn flags_and_alignment() {
        assert_eq!(script(&[], |e| text(7, 9, u32::MAX, 1, e)), Some(()));
        for (flags, pos) in [
            (0, [7, 9, 0, 0]),
            (LEFT | CENTER | RIGHT, [7, 9, 0, 0]),
            (64, NO_ARGS),
        ] {
            let steps = [(SetFontAndColors, NO_ARGS, OK), (Print, pos, OK)];
            assert_eq!(script(&steps, |e| text(7, 9, flags, 0, e)), Some(()));
        }
        let steps = [
            (Right, [7, 9, 0, 0], Some((8, 10))),
            (SetFontAndColors, NO_ARGS, OK),
            (Print, [8, 10, 0, 0], OK),
        ];
        assert_eq!(script(&steps, |e| text(7, 9, RIGHT, 0, e)), Some(()));
    }

    #[test]
    fn text_order_and_signed_coordinates() {
        let steps = [
            (Center, [7, 9, 0, 0], Some((65535, 0))),
            (SetFontAndColors, NO_ARGS, OK),
            (MeasureShadow, NO_ARGS, Some((65533, 5))),
            (ShadowRect, [65534, 65535, 65532, 65541], OK),
            (Dirty, [-1, 0, 0, 0], OK),
            (Print, [65535, 0, 0, 0], OK),
            (MeasureInvalidation, NO_ARGS, Some((65533, 6))),
            (Invalidate, [65535, 0, 131068, 6], OK),
        ];
        let flags = CENTER | RIGHT | SHADOW | INVALIDATE;
        assert_eq!(script(&steps, |e| text(7, 9, flags, 255, e)), Some(()));
    }

    #[test]
    fn direct_shadow_wraps_before_signed_conversion() {
        let steps = [
            (MeasureShadow, NO_ARGS, Some((65533, 65535))),
            (ShadowRect, [0, 65535, -2, 131071], OK),
        ];
        assert_eq!(script(&steps, |e| shadow(0, 65535, e)), Some(()));
    }

    #[test]
    fn row_heights_are_independent() {
        let steps = [
            (FontHeight, NO_ARGS, Some((4, 0))),
            (Wrap, NO_ARGS, Some((1, 0))),
            (DrawRow, [0, 65534, 0, 0], Some((1, 0))),
            (DrawRow, [0, 5, 0, 0], OK),
            (FontHeight, NO_ARGS, Some((65535, 0))),
        ];
        assert_eq!(script(&steps, |e| rows(65534, 3, e)), Some(4));

        let empty = [
            (FontHeight, NO_ARGS, OK),
            (Wrap, NO_ARGS, OK),
            (FontHeight, NO_ARGS, OK),
        ];
        assert_eq!(script(&empty, |e| rows(0, 0, e)), Some(0));
    }

    #[test]
    fn callback_abort_stops_the_sequence() {
        let text_steps = [
            (SetFontAndColors, NO_ARGS, OK),
            (MeasureShadow, NO_ARGS, None),
        ];
        assert_eq!(
            script(&text_steps, |e| text(0, 0, LEFT | SHADOW, 1, e)),
            None
        );

        let row_steps = [
            (FontHeight, NO_ARGS, OK),
            (Wrap, NO_ARGS, Some((1, 0))),
            (DrawRow, [0, 7, 0, 0], None),
        ];
        assert_eq!(script(&row_steps, |e| rows(7, 0, e)), None);
    }

    #[test]
    fn malformed_host_cannot_keep_rows_running() {
        let mut drawn = 0;
        assert_eq!(
            rows(0, 0, &mut |action, _| match action {
                FontHeight => OK,
                Wrap => Some((1, 0)),
                DrawRow => {
                    drawn += 1;
                    Some((1, 0))
                }
                _ => unreachable!(),
            }),
            None
        );
        assert_eq!(drawn, MAX_ROWS);
    }
}
