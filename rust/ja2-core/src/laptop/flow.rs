//! Zerlegt bereits formatierte Texte in die Zeilen der P710-Listen.

pub trait Host {
    fn width(&mut self, text: &[i32]) -> i16;
    fn append(&mut self, text: &[i32]) -> bool;
    fn diagnostic(&mut self, suffix: &[i32], width: u16);
}

const CAPACITY: usize = 1024;
const BREAK: i32 = 177;
const SPACE: i32 = 32;

/// Meldet Erfolg und die von P710 nach einer Diagnose neu berechnete Breite.
/// Schon angehängte Zeilen räumt bei einem Fehler der Aufrufer auf.
pub fn lines(
    text: &[i32],
    width: u16,
    single: bool,
    chinese: bool,
    host: &mut impl Host,
) -> (bool, u16) {
    if text.len() >= CAPACITY || text.contains(&0) {
        return (false, width);
    }

    let mut source = [0; CAPACITY];
    source[..text.len()].copy_from_slice(text);
    let source = &mut source[..=text.len()];
    let mut reported = width;
    let result = if single {
        single_lines(source, width, host)
    } else {
        word_lines(source, width, chinese, host, &mut reported)
    };
    (result.is_some(), reported)
}

fn symbol_width(host: &mut impl Host, symbol: i32) -> u16 {
    let text = if symbol == 0 {
        &[]
    } else {
        std::slice::from_ref(&symbol)
    };
    host.width(text) as u16
}

fn terminated(text: &[i32]) -> Option<&[i32]> {
    text.get(..text.iter().position(|&symbol| symbol == 0)?)
}

fn punctuation(symbol: i32) -> bool {
    matches!(
        symbol,
        0xff0c
            | 0x3002
            | 0xff1b
            | 0x201d
            | 0x2019
            | 0xff1a
            | 0x3001
            | 0x3f
            | 0xff1f
            | 0x29
            | 0xff09
    )
}

fn single_lines(source: &[i32], limit: u16, host: &mut impl Host) -> Option<()> {
    let mut start = 0;
    let mut pixels = 0_u16;
    for (index, &symbol) in source.iter().enumerate() {
        let symbol = if symbol == BREAK { 0 } else { symbol };
        pixels = pixels.wrapping_add(symbol_width(host, symbol));
        if symbol == 0 {
            return host.append(source.get(start..index)?).then_some(());
        }
        if pixels >= limit {
            start = {
                let end = index + 1;
                host.append(source.get(start..end)?).then_some(())?;
                end
            };
            pixels = 0;
        }
    }
    None
}

fn word_lines(
    source: &mut [i32],
    width: u16,
    chinese: bool,
    host: &mut impl Host,
    reported: &mut u16,
) -> Option<()> {
    let mut dest = [0; CAPACITY];
    let (mut cursor, mut dst) = (0_i32, 0_usize);
    let mut pixels = 0_u16;
    let mut limit = width;
    let mut wide = false;
    let mut counter = 0;
    let mut furthest_start = 0;
    let mut retreats_left = source.len();

    loop {
        counter += 1;
        // Auch beim Zurückspringen zählt jeder Durchlauf mit.
        if counter > 300 {
            counter = 0;
            limit = limit.wrapping_add(1);
        }

        let symbol = source.get_mut(usize::try_from(cursor).ok()?)?;
        let forced = *symbol == BREAK;
        if forced {
            *symbol = 0;
        }
        let symbol = *symbol;
        *dest.get_mut(dst)? = symbol;
        pixels = pixels.wrapping_add(symbol_width(host, symbol));

        if symbol == 0 && !forced {
            return host.append(dest.get(..dst)?).then_some(());
        }

        if (pixels > limit || forced) && (!chinese || !punctuation(symbol)) {
            if wide {
                *dest.get_mut(dst)? = SPACE;
            }
            let last = dst;
            if !forced {
                loop {
                    let back = *dest.get(dst)?;
                    if back == SPACE || cursor <= 0 || dst == 0 || (chinese && back >= 255) {
                        break;
                    }
                    pixels = pixels.wrapping_sub(symbol_width(host, back));
                    cursor -= 1;
                    dst -= 1;
                }
                let back = *dest.get(dst)?;
                if chinese && back > 255 {
                    if punctuation(back) || back == 44 {
                        dst += 1;
                    } else {
                        cursor -= 1;
                    }
                }
                if dst == 0 {
                    dst = last;
                    cursor += i32::try_from(last).ok()? - 1;
                }
                *dest.get_mut(dst)? = 0;
            }

            let line = terminated(&dest)?;
            if !line.is_empty() {
                host.append(line).then_some(())?;
                pixels = 0;
                dst = 0;
                cursor += 1;
                if cursor > furthest_start {
                    furthest_start = cursor;
                    retreats_left = source.len();
                }

                let suffix = terminated(source.get(usize::try_from(cursor).ok()?..)?)?;

                if i32::from(host.width(suffix)) < i32::from(limit) {
                    let next_break = suffix.iter().position(|&ch| ch == BREAK);
                    host.append(suffix.get(..next_break.unwrap_or(suffix.len()))?)
                        .then_some(())?;
                    if forced || next_break.is_some() {
                        host.append(&[SPACE]).then_some(())?;
                    }
                    return Some(());
                }
            } else {
                let suffix = terminated(source.get(usize::try_from(cursor).ok()?..)?)?;

                // Ohne Fortschritt darf die Diagnose nur bis zum Textanfang zurücklaufen.
                retreats_left = retreats_left.checked_sub(1)?;
                host.diagnostic(suffix, limit);
                limit = (host.width(suffix) as u16).wrapping_add(1);
                *reported = limit;
                wide = true;
            }
            continue;
        }

        cursor += 1;
        dst += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder {
        appended: Vec<Vec<i32>>,
        measured: Vec<Vec<i32>>,
        diagnostics: Vec<(Vec<i32>, u16)>,
        fail_at: Option<usize>,
    }

    impl Host for Recorder {
        fn width(&mut self, text: &[i32]) -> i16 {
            assert!(!text.contains(&0));
            self.measured.push(text.to_vec());
            text.len() as i16
        }

        fn append(&mut self, text: &[i32]) -> bool {
            assert!(!text.contains(&0));
            self.appended.push(text.to_vec());
            self.fail_at != Some(self.appended.len())
        }

        fn diagnostic(&mut self, suffix: &[i32], width: u16) {
            assert!(!suffix.contains(&0));
            self.diagnostics.push((suffix.to_vec(), width));
        }
    }

    #[test]
    fn append_failure_keeps_latest_report() {
        let mut host = Recorder {
            fail_at: Some(1),
            ..Recorder::default()
        };
        assert_eq!(lines(&[BREAK, 65], 9, false, false, &mut host), (false, 1));
        assert_eq!(host.diagnostics, [(vec![], 9)]);
        assert_eq!(host.appended, [vec![]]);
        assert_eq!(host.measured, [vec![], vec![], vec![]]);
    }

    #[test]
    fn single_break_and_empty_line() {
        let mut host = Recorder::default();
        assert_eq!(
            lines(&[-7, BREAK, 66], 1, true, false, &mut host),
            (true, 1)
        );
        assert_eq!(host.appended, [vec![-7], vec![]]);
        assert_eq!(host.measured, [vec![-7], vec![]]);

        let mut host = Recorder::default();
        assert_eq!(lines(&[], 9, true, false, &mut host), (true, 9));
        assert_eq!(host.appended, [vec![]]);
        assert_eq!(host.measured, [vec![]]);
    }

    #[test]
    fn word_split_with_future_break_and_strict_comparison() {
        let mut host = Recorder::default();
        let text = [65, 66, 67, SPACE, 68, 69, BREAK, 70];
        assert_eq!(lines(&text, 5, false, false, &mut host), (true, 5));
        assert_eq!(host.appended, [vec![65, 66, 67], vec![68, 69], vec![SPACE]]);

        let mut host = Recorder::default();
        let text = [65, 66, SPACE, 68, 69, BREAK, 70];
        assert_eq!(lines(&text, 4, false, false, &mut host), (true, 4));
        assert_eq!(
            host.appended,
            [vec![65, 66], vec![68, 69], vec![70], vec![SPACE]]
        );
    }

    #[test]
    fn chinese_punctuation_stays_with_preceding_character() {
        let mut host = Recorder::default();
        let text = [0x4e00, 0xff0c, 0x4e01];
        assert_eq!(lines(&text, 1, false, true, &mut host), (true, 1));
        assert_eq!(host.appended, [vec![0x4e00, 0xff0c], vec![0x4e01]]);
    }

    #[test]
    fn maximum_input_and_invalid_cursor() {
        let mut host = Recorder::default();
        let text = [65; CAPACITY];
        assert_eq!(
            lines(&text[..1023], 1023, false, false, &mut host),
            (true, 1023)
        );
        assert_eq!(host.appended, [vec![65; 1023]]);
        assert_eq!(host.measured.len(), CAPACITY);
        assert_eq!(host.measured.last(), Some(&vec![]));
        assert_eq!(lines(&text, 1024, false, false, &mut host), (false, 1024));

        let mut host = Recorder::default();
        assert_eq!(lines(&[65], 0, false, false, &mut host), (false, 0));
        assert!(host.appended.is_empty());
        assert!(host.diagnostics.is_empty());
    }
}
