use super::{CLICKED_ON, ENABLED};

const RGB_TEXT: u32 = 65_536;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Colors {
    pub fore: i16,
    pub shadow: i16,
    pub down_fore: i16,
    pub down_shadow: i16,
    pub hover_fore: i16,
    pub hover_shadow: i16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ink {
    pub fore: i16,
    pub shadow: i16,
    pub change_fore: bool,
    pub change_shadow: bool,
    pub rgb: bool,
    pub rgb_shadow: bool,
}

pub fn ink(flags: u32, hover: bool, colors: Colors) -> Ink {
    let highlighted = hover && flags & ENABLED != 0;
    let clicked = flags & CLICKED_ON != 0;
    let select = |base, down, hilite| {
        if highlighted && hilite != -1 {
            (hilite, true)
        } else if clicked && down != -1 {
            (down, true)
        } else {
            (base, false)
        }
    };
    let (fore, change_fore) = select(colors.fore, colors.down_fore, colors.hover_fore);
    let (shadow, change_shadow) = select(colors.shadow, colors.down_shadow, colors.hover_shadow);
    let rgb = !change_shadow && flags & RGB_TEXT != 0;
    Ink {
        fore,
        shadow,
        change_fore,
        change_shadow,
        rgb,
        rgb_shadow: rgb && colors.shadow < 1,
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WrapScan {
    pub cursor: usize,
    pub space: usize,
    pub used: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WrapStep {
    Invalid,
    Measure,
    Continue(WrapScan),
    Emit { end: usize, next: usize },
}

pub fn wrap(
    scan: WrapScan,
    remaining: usize,
    code: u32,
    limit: i16,
    advance: Option<i16>,
) -> WrapStep {
    let WrapScan {
        cursor,
        space,
        used,
    } = scan;
    if remaining == 0
        || cursor > remaining
        || (space != 0 && space >= cursor)
        || ((cursor == remaining) != (code == 0))
    {
        return WrapStep::Invalid;
    }
    if cursor == remaining {
        return WrapStep::Emit {
            end: cursor,
            next: cursor,
        };
    }
    if matches!(code, 177 | 10) {
        return WrapStep::Emit {
            end: cursor,
            next: cursor + 1,
        };
    }
    let Some(advance) = advance else {
        return WrapStep::Measure;
    };
    let sum = i64::from(used) + i64::from(advance);
    if sum < i64::from(i32::MIN) {
        return WrapStep::Invalid;
    }
    let space = if code == 32 && cursor > 0 {
        cursor
    } else {
        space
    };
    if sum > i64::from(limit) && cursor > 0 {
        return if space == 0 {
            WrapStep::Emit {
                end: cursor,
                next: cursor,
            }
        } else {
            WrapStep::Emit {
                end: space,
                next: space + 1,
            }
        };
    }
    match i32::try_from(sum) {
        Ok(used) => WrapStep::Continue(WrapScan {
            cursor: cursor + 1,
            space,
            used,
        }),
        Err(_) => WrapStep::Invalid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ink_overrides_and_rgb() {
        let colors = Colors {
            fore: -2,
            shadow: 0,
            down_fore: 4,
            down_shadow: -3,
            hover_fore: -2,
            hover_shadow: -1,
        };
        assert_eq!(
            ink(ENABLED | CLICKED_ON | RGB_TEXT, true, colors),
            Ink {
                fore: -2,
                shadow: -3,
                change_fore: true,
                change_shadow: true,
                rgb: false,
                rgb_shadow: false,
            }
        );
        assert_eq!(ink(CLICKED_ON | RGB_TEXT, true, colors).fore, 4);
        assert_eq!(
            ink(ENABLED | RGB_TEXT, true, colors),
            Ink {
                fore: -2,
                shadow: 0,
                change_fore: true,
                change_shadow: false,
                rgb: true,
                rgb_shadow: true,
            }
        );
        assert!(
            !ink(
                RGB_TEXT,
                false,
                Colors {
                    shadow: 1,
                    ..colors
                }
            )
            .rgb_shadow
        );
        assert!(!ink(0, false, colors).rgb);
    }

    fn reference(mut text: &[(u32, i16)], limit: i16) -> Vec<Vec<u32>> {
        let mut lines = Vec::new();
        while !text.is_empty() {
            let mut used = 0;
            let mut end = text.len();
            let mut next = end;
            for (i, &(code, width)) in text.iter().enumerate() {
                if code == 10 || code == 177 {
                    (end, next) = (i, i + 1);
                    break;
                }
                used += i32::from(width);
                if used > i32::from(limit) && i != 0 {
                    (end, next) = (i, i);
                    if let Some(j) = text[1..=i].iter().rposition(|&(c, _)| c == 32) {
                        (end, next) = (j + 1, j + 2);
                    }
                    break;
                }
            }
            lines.push(text[..end].iter().map(|&(c, _)| c).collect());
            text = &text[next..];
        }
        lines
    }

    fn drive(mut text: &[(u32, i16)], limit: i16) -> Vec<Vec<u32>> {
        let mut lines = Vec::new();
        while !text.is_empty() {
            let mut scan = WrapScan::default();
            loop {
                let (code, width) = text.get(scan.cursor).copied().unwrap_or((0, 0));
                let mut step = wrap(scan, text.len(), code, limit, None);
                if step == WrapStep::Measure {
                    step = wrap(scan, text.len(), code, limit, Some(width));
                }
                match step {
                    WrapStep::Continue(updated) => scan = updated,
                    WrapStep::Emit { end, next } => {
                        assert!(next > 0);
                        lines.push(text[..end].iter().map(|&(c, _)| c).collect());
                        text = &text[next..];
                        break;
                    }
                    other => panic!("unexpected step: {other:?}"),
                }
            }
        }
        lines
    }

    #[test]
    fn small_cases_match_reference() {
        let glyphs = [(32, 2), (65, 3), (66, -2), (10, 0), (177, 0)];
        for len in 0..=4 {
            for mut n in 0..glyphs.len().pow(len) {
                let text: Vec<_> = (0..len)
                    .map(|_| {
                        let glyph = glyphs[n % glyphs.len()];
                        n /= glyphs.len();
                        glyph
                    })
                    .collect();
                for limit in [-2, 0, 1, 3, 6] {
                    assert_eq!(
                        drive(&text, limit),
                        reference(&text, limit),
                        "{text:?}, {limit}"
                    );
                }
            }
        }
        assert_eq!(drive(&[(65, 1), (32, 2)], 1), [vec![65]]);
        assert_eq!(drive(&[(32, 1), (65, 1)], 1), [vec![32], vec![65]]);
        assert_eq!(drive(&[(65, 3), (10, 0)], 1), [vec![65]]);
    }
}
