//! Native coded text and fast-help marker rules.

pub const ORIGINAL: u16 = 256;

/// Return the final color even when the last marker emits no character.
pub fn coded(text: &[i32], mut emit: impl FnMut(usize, u16)) -> Option<u16> {
    if text.len() >= 512 {
        return None;
    }
    let mut color = ORIGINAL;
    let mut source = text.iter().enumerate();
    while let Some((i, &ch)) = source.next() {
        match ch {
            180 => color = u16::from(*source.next()?.1 as u8),
            181 => color = ORIGINAL,
            _ => emit(i, color),
        }
    }
    Some(color)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Run {
    pub begin: u16,
    pub end: u16,
    pub y: i32,
    pub bold: bool,
    pub ellipsis: bool,
}

/// A '|' marks the next character bold. Adjacent marked characters share
/// a run and a pending marker survives a newline when the run is empty.
pub fn help(text: &[i32], height: i32, screen: u32, mut emit: impl FnMut(Run)) -> Option<u16> {
    if text.len() >= 4096 || height <= 0 || screen <= 10 {
        return None;
    }
    let stride = i64::from(height) + 1;
    let (mut line, mut lines) = (0u16, 1u16);
    let mut bold = false;
    let mut start = None;
    for (i, &ch) in text.iter().enumerate() {
        let y = || i32::try_from(i64::from(line) * stride).ok();
        match ch {
            10 => {
                if let Some(begin) = start.take() {
                    emit(Run {
                        begin,
                        end: i as u16,
                        y: y()?,
                        bold,
                        ellipsis: false,
                    });
                    bold = false;
                }
                if (i64::from(line) + 2) * stride > i64::from(screen - 10) {
                    emit(Run {
                        begin: 0,
                        end: 0,
                        y: y()?,
                        bold: false,
                        ellipsis: true,
                    });
                    break;
                }
                line += 1;
                if i + 1 < text.len() {
                    lines = line + 1;
                }
            }
            124 => bold = true,
            _ => {
                let begin = *start.get_or_insert(i as u16);
                let next = text.get(i + 1);
                if matches!(next, None | Some(10)) || bold != (next == Some(&124)) {
                    emit(Run {
                        begin,
                        end: (i + 1) as u16,
                        y: y()?,
                        bold,
                        ellipsis: false,
                    });
                    start = None;
                    bold = false;
                }
            }
        }
    }
    // A final '|' can still belong to an open bold run.
    if let Some(begin) = start {
        emit(Run {
            begin,
            end: text.len() as u16,
            y: i32::try_from(i64::from(line) * stride).ok()?,
            bold,
            ellipsis: false,
        });
    }
    Some(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coded_controls_keep_low_bytes_and_last_color() {
        let mut out = Vec::new();
        let text = [180, -1, 65, 181, 0, 180, 180, 66, 180, 512];
        assert_eq!(coded(&text, |i, c| out.push((i, c))), Some(0));
        assert_eq!(out, [(2, 255), (4, ORIGINAL), (7, 180)]);
        assert_eq!(coded(&[65, 180], |_, _| {}), None);
        assert_eq!(coded(&[1; 512], |_, _| panic!()), None);
    }
    #[test]
    fn bold_markers_join_runs_and_survive_empty_lines() {
        let mut out = Vec::new();
        let text = [124, 10, 65, 124, 66, 67, 124, 65, 124];
        assert_eq!(
            help(&text, 3, 18, |r| out.push((r.begin, r.end, r.bold, r.y))),
            Some(2)
        );
        assert_eq!(out, [(2, 5, true, 4), (5, 6, false, 4), (7, 9, true, 4)]);
        out.clear();
        assert_eq!(
            help(&[124, 65, 124, 10, 66], 3, 18, |r| out
                .push((r.begin, r.end, r.bold, r.y))),
            Some(2)
        );
        assert_eq!(out, [(1, 3, true, 0), (4, 5, false, 4)]);
    }
    #[test]
    fn truncation_uses_exact_height_and_empty_last_line_does_not_count() {
        let mut out = Vec::new();
        assert_eq!(help(&[65, 10, 66], 3, 17, |r| out.push(r)), Some(1));
        assert!(out[1].ellipsis && out[1].y == 0);
        assert_eq!(help(&[65, 10], 3, 18, |_| {}), Some(1));
        assert_eq!(help(&[10; 4096], 1, 100, |_| panic!()), None);
    }
}
