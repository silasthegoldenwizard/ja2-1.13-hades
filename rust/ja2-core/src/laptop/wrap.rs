/// Betriebsart der P710-Textausgabe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Draw,
    Pages,
    Height,
}

/// Ausgangswerte für einen Durchlauf.
#[derive(Clone, Copy)]
pub struct Style {
    pub mode: Mode,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub gap: u8,
    pub font: i32,
    pub bold: i32,
    pub color: u8,
    pub chinese: bool,
    pub no_shadow: bool,
}

/// Registerstand beim Zeichnen einer Zeile.
#[derive(Clone, Copy)]
pub struct Draw {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub font: i32,
    pub color: u8,
    pub centered: bool,
}

/// Die Textausschnitte für Messung und Ausgabe enthalten keine Abschlussnull.
pub trait Host {
    fn height(&mut self, font: i32) -> u16;
    fn width(&mut self, text: &[i32], font: i32) -> u16;
    fn shadow(&mut self, shade: u8);
    fn draw(&mut self, text: &[i32], args: Draw);
}

const SMALL: usize = 640;

/// Verarbeitet P710-Text. NUL im Eingabetext oder fehlender Arbeitsspeicher
/// führen vor dem ersten Host-Aufruf zu `None`.
pub fn run(text: &[i32], style: Style, host: &mut impl Host) -> Option<u16> {
    let cap = text.len().checked_add(2)?;
    let total = cap.checked_mul(2)?;
    if text.contains(&0) {
        return None;
    }
    if text.len() <= SMALL {
        let mut stack = [0; 2 * (SMALL + 2)];
        Some(layout(text, style, host, &mut stack[..total], cap))
    } else {
        let mut heap = Vec::new();
        heap.try_reserve_exact(total).ok()?;
        heap.resize(total, 0);
        Some(layout(text, style, host, &mut heap, cap))
    }
}

fn layout(
    text: &[i32],
    style: Style,
    host: &mut impl Host,
    scratch: &mut [i32],
    cap: usize,
) -> u16 {
    let (word, line) = scratch.split_at_mut(cap);
    let mut state = State {
        style,
        host,
        word,
        line,
        dest: 0,
        len: 0,
        lines: 1,
        line_width: 0,
        bold: false,
        draw: Draw {
            x: style.x,
            y: style.y,
            width: style.width,
            font: style.font,
            color: style.color,
            centered: false,
        },
    };
    state.host.height(style.font);
    let mut previous = 0;
    for c in text.iter().copied().chain(core::iter::once(0)) {
        state.input(c, previous);
        previous = c;
    }
    if style.mode == Mode::Height {
        state.host.shadow(2);
    } else {
        state.emit(state.draw.color);
    }
    let step = state
        .host
        .height(style.font)
        .wrapping_add(u16::from(style.gap));
    state.lines.wrapping_mul(step)
}

struct State<'a, H> {
    style: Style,
    host: &'a mut H,
    word: &'a mut [i32],
    line: &'a mut [i32],
    dest: usize,
    len: usize,
    lines: u16,
    line_width: u16,
    bold: bool,
    draw: Draw,
}

impl<H: Host> State<'_, H> {
    fn input(&mut self, c: i32, previous: i32) {
        let mode = self.style.mode;
        let draw_chinese = self.style.chinese && mode == Mode::Draw;
        let wide = self.style.chinese && mode == Mode::Height && c > 255;
        if c != 0 && c != 32 && !(draw_chinese && c >= 255 || wide) {
            self.push(c);
            return;
        }

        if draw_chinese {
            self.word[self.dest] = c;
            self.dest += usize::from(c != 0);
        }
        let code = self.word[0];
        if self.dest != 0 && (177..=181).contains(&code) {
            self.control(code);
            self.dest = 0;
            self.len = 0;
            return;
        }

        if wide && self.dest != 0 {
            // Erst das alte Wort, dann dasselbe Eingabezeichen als eigenes Wort.
            self.normal(c, previous);
        }
        if wide {
            self.push(c);
        }
        self.normal(c, c);
    }

    fn push(&mut self, c: i32) {
        self.word[self.dest] = c;
        self.dest += 1;
    }

    fn emit(&mut self, color: u8) {
        if self.style.mode == Mode::Height {
            return;
        }
        let bracket = self.style.mode == Mode::Draw && self.style.no_shadow;
        if bracket {
            self.host.shadow(0);
        }
        self.host
            .draw(&self.line[..self.len], Draw { color, ..self.draw });
        if bracket {
            self.host.shadow(2);
        }
    }

    fn advance(&mut self) {
        let step = self
            .host
            .height(self.draw.font)
            .wrapping_add(u16::from(self.style.gap));
        self.draw.y = self.draw.y.wrapping_add(step);
        self.lines = self.lines.wrapping_add(1);
        self.draw.x = self.style.x;
    }

    fn control(&mut self, code: i32) {
        match code {
            179 => {
                if self.draw.centered {
                    self.emit(self.draw.color);
                    self.advance();
                }
                self.draw.centered = !self.draw.centered;
                self.line_width = 0;
            }
            177 => {
                self.emit(self.draw.color);
                self.advance();
                self.line_width = 0;
                self.draw.width = self.style.width;
            }
            _ => {
                self.emit(if code == 178 {
                    self.style.color
                } else {
                    self.draw.color
                });
                if code == 180 {
                    // P710 überschreibt die gelesene Farbe in allen drei Varianten.
                    self.draw.color = 184;
                }
                let width = self.host.width(&self.line[..self.len], self.draw.font);
                self.draw.x = self.draw.x.wrapping_add(width);
                self.draw.width = self.draw.width.wrapping_sub(self.line_width);
                if code == 178 {
                    self.bold = !self.bold;
                    self.draw.font = if self.bold {
                        self.style.bold
                    } else {
                        self.style.font
                    };
                    if self.bold {
                        self.host.shadow(0);
                    }
                } else if code == 181 {
                    self.draw.color = self.style.color;
                }
            }
        }
    }

    fn normal(&mut self, c: i32, punctuation: i32) {
        let mode = self.style.mode;
        let font = self.draw.font;
        // Jedes Eingabezeichen liefert höchstens eine Zelle. Hinzu kommen
        // das letzte Leerzeichen und der NUL-Abschluss.
        self.word[self.dest] = 0;
        let width = self.host.width(&self.word[..self.dest], font);
        if !self.style.chinese || (mode != Mode::Draw && c <= 255) {
            self.push(32);
            self.word[self.dest] = 0;
        }

        let sum = u32::from(self.line_width) + u32::from(width);
        let limit = u32::from(self.style.width);
        let fits =
            sum < limit || (mode == Mode::Height && sum == limit) || keeps_line(mode, punctuation);
        if fits {
            let width = self.host.width(&self.word[..self.dest], font);
            self.line_width = self.line_width.wrapping_add(width);
            let end = self.len + self.dest;
            self.line[self.len..end].copy_from_slice(&self.word[..self.dest]);
            self.len = end;
        } else {
            self.emit(self.draw.color);
            self.advance();
            self.len = self.dest;
            self.line[..self.len].copy_from_slice(&self.word[..self.dest]);
            self.line_width = self.host.width(&self.line[..self.len], font);
            self.draw.width = self.style.width;
        }
        self.dest = 0;
    }
}

fn keeps_line(mode: Mode, c: i32) -> bool {
    // Die Seitenanzeige prüft nur das trennende Leerzeichen oder die Abschlussnull.
    mode == Mode::Height
        && matches!(
            c,
            0xff0c | 0x2c | 0x3002 | 0xff1b | 0x201d | 0x2019 | 0xff1a | 0x29 | 0xff09
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    enum Event {
        Height(i32),
        Width(Vec<i32>, i32),
        Shadow(u8),
        Paint(Vec<i32>, u16, u16, u16, i32, u8, bool),
    }
    use Event::*;

    #[derive(Default)]
    struct Trace(Vec<Event>);

    impl Host for Trace {
        fn height(&mut self, font: i32) -> u16 {
            self.0.push(Height(font));
            (font as u16).wrapping_add(2)
        }
        fn width(&mut self, text: &[i32], font: i32) -> u16 {
            self.0.push(Width(text.to_vec(), font));
            text.len() as u16
        }
        fn shadow(&mut self, shade: u8) {
            self.0.push(Shadow(shade));
        }
        fn draw(&mut self, text: &[i32], a: Draw) {
            self.0.push(Paint(
                text.to_vec(),
                a.x,
                a.y,
                a.width,
                a.font,
                a.color,
                a.centered,
            ));
        }
    }

    fn style(mode: Mode) -> Style {
        Style {
            mode,
            x: 10,
            y: 20,
            width: 40,
            gap: 1,
            font: 1,
            bold: 2,
            color: 7,
            chinese: false,
            no_shadow: false,
        }
    }

    #[test]
    fn empty_and_invalid() {
        let mut host = Trace::default();
        let s = Style {
            no_shadow: true,
            ..style(Mode::Draw)
        };
        assert_eq!(run(&[65, 0, 66], s, &mut host), None);
        assert!(host.0.is_empty());
        assert_eq!(run(&[], s, &mut host), Some(4));
        assert_eq!(
            host.0,
            [
                Height(1),
                Width(vec![], 1),
                Width(vec![32], 1),
                Shadow(0),
                Paint(vec![32], 10, 20, 40, 1, 7, false),
                Shadow(2),
                Height(1),
            ]
        );
    }

    #[test]
    fn exact_width() {
        for mode in [Mode::Draw, Mode::Pages, Mode::Height] {
            let mut host = Trace::default();
            let s = Style {
                width: 3,
                no_shadow: true,
                ..style(mode)
            };
            let mut expected = vec![Height(1), Width(vec![65, 66, 67], 1)];
            let result = if mode == Mode::Height {
                expected.extend([Width(vec![65, 66, 67, 32], 1), Shadow(2)]);
                4
            } else {
                let bracket = if mode == Mode::Draw {
                    vec![Shadow(0)]
                } else {
                    vec![]
                };
                let after = if mode == Mode::Draw {
                    vec![Shadow(2)]
                } else {
                    vec![]
                };
                expected.extend(bracket.iter().map(|_| Shadow(0)));
                expected.push(Paint(vec![], 10, 20, 3, 1, 7, false));
                expected.extend(after.iter().map(|_| Shadow(2)));
                expected.extend([Height(1), Width(vec![65, 66, 67, 32], 1)]);
                expected.extend(bracket);
                expected.push(Paint(vec![65, 66, 67, 32], 10, 24, 3, 1, 7, false));
                expected.extend(after);
                8
            };
            expected.push(Height(1));
            assert_eq!(run(&[65, 66, 67], s, &mut host), Some(result));
            assert_eq!(host.0, expected);
        }
    }

    #[test]
    fn controls_keep_width_and_force_legacy_color() {
        let text = [
            65, 66, 32, 180, 32, 67, 32, 178, 32, 68, 32, 181, 32, 179, 32, 69, 32, 177, 32, 70,
            32, 179,
        ];
        let mut host = Trace::default();
        assert_eq!(run(&text, style(Mode::Draw), &mut host), Some(12));
        host.0.retain(|e| !matches!(e, Width(..)));
        assert_eq!(
            host.0,
            [
                Height(1),
                Paint(vec![65, 66, 32], 10, 20, 40, 1, 7, false),
                Paint(vec![67, 32], 13, 20, 37, 1, 7, false),
                Shadow(0),
                Paint(vec![68, 32], 15, 20, 32, 2, 184, false),
                Paint(vec![69, 32], 17, 20, 25, 2, 7, true),
                Height(2),
                Paint(vec![70, 32], 10, 25, 40, 2, 7, true),
                Height(2),
                Paint(vec![], 10, 30, 40, 2, 7, false),
                Height(1),
            ]
        );
    }

    #[test]
    fn chinese_boundaries_and_retry() {
        for (mode, expected) in [
            (
                Mode::Draw,
                vec![vec![255], vec![255], vec![256], vec![256], vec![], vec![]],
            ),
            (
                Mode::Height,
                vec![vec![255], vec![255], vec![256], vec![256], vec![], vec![32]],
            ),
            (Mode::Pages, vec![vec![255, 256], vec![255, 256, 32]]),
        ] {
            let mut host = Trace::default();
            let s = Style {
                chinese: true,
                ..style(mode)
            };
            assert_eq!(run(&[255, 256], s, &mut host), Some(4));
            let measured: Vec<_> = host
                .0
                .into_iter()
                .filter_map(|e| match e {
                    Width(text, _) => Some(text),
                    _ => None,
                })
                .collect();
            assert_eq!(measured, expected);
        }
        let mut host = Trace::default();
        let s = Style {
            chinese: true,
            width: 0,
            ..style(Mode::Height)
        };
        assert_eq!(run(&[44, 256], s, &mut host), Some(12));
        assert_eq!(
            host.0,
            [
                Height(1),
                Width(vec![44], 1),
                Width(vec![44], 1),
                Width(vec![256], 1),
                Height(1),
                Width(vec![256], 1),
                Width(vec![], 1),
                Height(1),
                Width(vec![32], 1),
                Shadow(2),
                Height(1),
            ]
        );
    }

    #[test]
    fn long_word_uses_usize_prefixes() {
        let text = vec![-1; 65_537];
        let mut host = Trace::default();
        let s = Style {
            width: 3,
            ..style(Mode::Pages)
        };
        assert_eq!(run(&text, s, &mut host), Some(4));
        let mut expected = text;
        expected.push(32);
        assert_eq!(host.0[3], Paint(expected, 10, 20, 3, 1, 7, false));
    }
}
