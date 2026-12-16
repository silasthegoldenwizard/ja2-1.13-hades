//! Pro Aufruf wird ein Zeichenschritt ausgegeben. Der Aufrufer liefert
//! nach der Ausführung die aktuelle Balkenbelegung für den nächsten Schritt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect<T> {
    pub left: T,
    pub top: T,
    pub right: T,
    pub bottom: T,
}

impl From<Rect<u16>> for Rect<i32> {
    fn from(rect: Rect<u16>) -> Self {
        Self {
            left: i32::from(rect.left),
            top: i32::from(rect.top),
            right: i32::from(rect.right),
            bottom: i32::from(rect.bottom),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Color {
    fn packed(self) -> u32 {
        u32::from(self.red) | (u32::from(self.green) << 8) | (u32::from(self.blue) << 16)
    }

    fn map(self, shade: impl Fn(u8) -> u8) -> Self {
        Self {
            red: shade(self.red),
            green: shade(self.green),
            blue: shade(self.blue),
        }
    }
}

pub struct Shades {
    pub normal: u32,
    pub light: u32,
    pub dark: u32,
}

pub fn shades(color: Color) -> Shades {
    Shades {
        normal: color.packed(),
        light: color
            .map(|v| (f64::from(v) * 1.33).min(255.0) as u8)
            .packed(),
        dark: color.map(|v| (f64::from(v) * 0.75) as u8).packed(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PanelAction {
    Stop = 0,
    PanelLight = 1,
    PanelDark = 2,
    PanelCenter = 3,
    InvalidatePanel = 4,
    Title = 5,
    Restore = 6,
    Message = 7,
    Hint = 8,
    Fill = 21,
    Border = 22,
    Inset = 23,
    InnerFill = 24,
    InvalidateBar = 25,
    Queue = 26,
    End = 27,
    Refresh = 28,
}

#[derive(Clone, Copy)]
pub enum Previous {
    StartPanel,
    PanelLight,
    PanelDark,
    PanelCenter,
    InvalidatePanel,
    Title,
    Restore,
    Message,
    StartFill,
    Border,
    Inset,
    Filled,
    InvalidateBar,
    Queue,
    End,
    Stop,
}

impl From<u8> for Previous {
    fn from(code: u8) -> Self {
        match code {
            0 => Self::StartPanel,
            1 => Self::PanelLight,
            2 => Self::PanelDark,
            3 => Self::PanelCenter,
            4 => Self::InvalidatePanel,
            5 => Self::Title,
            6 => Self::Restore,
            7 => Self::Message,
            20 => Self::StartFill,
            21 | 24 => Self::Filled,
            22 => Self::Border,
            23 => Self::Inset,
            25 => Self::InvalidateBar,
            26 => Self::Queue,
            27 => Self::End,
            _ => Self::Stop,
        }
    }
}

pub struct Flags {
    pub panel: bool,
    pub title: bool,
    pub display: bool,
    pub message: bool,
    pub restore: bool,
    pub hints: bool,
    pub border: bool,
}

pub struct Input {
    pub end: i32,
    pub bar: Rect<u16>,
    pub panel: Rect<u16>,
    pub hint: u16,
    pub previous: Previous,
    pub flags: Flags,
    pub offset: u8,
    pub color: Color,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    pub action: PanelAction,
    pub rect: Rect<i32>,
    pub rgb: u32,
}

impl Command {
    fn empty(action: PanelAction) -> Self {
        Self::at_top(action, 0)
    }

    fn at_top(action: PanelAction, top: i32) -> Self {
        Self::area(
            action,
            Rect {
                left: 0,
                top,
                right: 0,
                bottom: 0,
            },
        )
    }

    fn area(action: PanelAction, rect: Rect<i32>) -> Self {
        Self {
            action,
            rect,
            rgb: 0,
        }
    }

    fn colored(action: PanelAction, rect: Rect<i32>, color: Color) -> Self {
        Self {
            action,
            rect,
            rgb: color.packed(),
        }
    }
}

fn hint(input: &Input, text_top: i32) -> Command {
    if input.flags.hints && input.hint != 0 {
        Command::at_top(PanelAction::Hint, i32::from((text_top - 100) as u16))
    } else {
        Command::empty(PanelAction::Stop)
    }
}

pub fn paint(input: Input) -> Command {
    use PanelAction as A;
    use Previous as P;

    let bar = Rect::<i32>::from(input.bar);
    let panel = Rect::<i32>::from(input.panel);
    let offset = i32::from(input.offset);
    let text_top = bar.bottom + offset;
    let message = || {
        Command::area(
            A::Message,
            Rect {
                left: bar.left,
                top: text_top,
                right: 0,
                bottom: 0,
            },
        )
    };
    let inset = || Rect {
        left: bar.left + 2,
        top: bar.top + 2,
        right: bar.right - 2,
        bottom: bar.bottom - 2,
    };

    match input.previous {
        P::StartPanel if input.flags.panel => Command::area(A::PanelLight, panel),
        P::PanelLight => Command::area(
            A::PanelDark,
            Rect {
                left: panel.left + 1,
                top: panel.top + 1,
                ..panel
            },
        ),
        P::PanelDark => Command::area(
            A::PanelCenter,
            Rect {
                left: panel.left + 1,
                top: panel.top + 1,
                right: panel.right - 1,
                bottom: panel.bottom - 1,
            },
        ),
        P::PanelCenter => Command::area(A::InvalidatePanel, panel),
        P::InvalidatePanel if input.flags.title => {
            Command::at_top(A::Title, i32::from((panel.top + offset) as u16))
        }
        P::StartPanel | P::InvalidatePanel | P::Title => {
            if !input.flags.display || !input.flags.message {
                hint(&input, text_top)
            } else if input.flags.restore {
                // Die Schrifthöhe addiert erst C++.
                Command::area(
                    A::Restore,
                    Rect {
                        left: i32::from(input.bar.left as i16),
                        top: i32::from(input.bar.bottom as i16),
                        right: i32::from((bar.right - bar.left) as i16),
                        bottom: offset,
                    },
                )
            } else {
                message()
            }
        }
        P::Restore => message(),
        P::Message => hint(&input, text_top),
        P::StartFill if input.flags.border => Command::colored(
            A::Border,
            bar,
            Color {
                red: 160,
                green: 160,
                blue: 160,
            },
        ),
        P::StartFill => Command::colored(
            A::Fill,
            Rect {
                right: input.end,
                ..bar
            },
            input.color,
        ),
        P::Border => Command::area(A::Inset, inset()),
        P::Inset => Command::colored(
            A::InnerFill,
            Rect {
                right: input.end,
                ..inset()
            },
            Color {
                red: 72,
                green: 155,
                blue: 24,
            },
        ),
        P::Filled => Command::area(A::InvalidateBar, bar),
        P::InvalidateBar => Command::empty(A::Queue),
        P::Queue => Command::empty(A::End),
        P::End => Command::empty(A::Refresh),
        P::Stop => Command::empty(A::Stop),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_color_channel() {
        for value in 0..=u8::MAX {
            for shift in [0, 8, 16] {
                let result = shades(Color {
                    red: if shift == 0 { value } else { 0 },
                    green: if shift == 8 { value } else { 0 },
                    blue: if shift == 16 { value } else { 0 },
                });
                let n = u32::from(value);
                assert_eq!(result.normal, n << shift);
                assert_eq!(result.light, (n * 133 / 100).min(255) << shift);
                assert_eq!(result.dark, (n * 75 / 100) << shift);
            }
        }
    }

    fn input(code: u8) -> Input {
        Input {
            end: i32::MIN,
            bar: Rect {
                left: 40_000,
                top: 65_535,
                right: 0,
                bottom: 65_535,
            },
            panel: Rect {
                left: 65_535,
                top: 65_535,
                right: 0,
                bottom: 0,
            },
            hint: 1,
            previous: code.into(),
            flags: Flags {
                panel: true,
                title: true,
                display: true,
                message: true,
                restore: true,
                hints: true,
                border: true,
            },
            offset: 2,
            color: Color {
                red: 1,
                green: 2,
                blue: 3,
            },
        }
    }

    #[test]
    fn sequences_and_legacy_casts() {
        let mut code = 0;
        for expected in [1, 2, 3, 4, 5, 6, 7, 8, 0] {
            code = paint(input(code)).action as u8;
            assert_eq!(code, expected);
        }
        assert_eq!(
            paint(input(2)).rect,
            Rect {
                left: 65_536,
                top: 65_536,
                right: -1,
                bottom: -1,
            }
        );
        assert_eq!(paint(input(4)), Command::at_top(PanelAction::Title, 1));
        assert_eq!(
            paint(input(5)).rect,
            Rect {
                left: -25_536,
                top: -1,
                right: 25_536,
                bottom: 2,
            }
        );
        assert_eq!(paint(input(6)).rect.top, 65_537);
        assert_eq!(paint(input(7)), Command::at_top(PanelAction::Hint, 65_437));

        let mut code = 20;
        for expected in [22, 23, 24, 25, 26, 27, 28, 0] {
            code = paint(input(code)).action as u8;
            assert_eq!(code, expected);
        }
        assert_eq!(paint(input(22)).rect.right, -2);
        assert_eq!(paint(input(23)).rect.right, i32::MIN);
        assert_eq!(paint(input(23)).rgb, 0x18_9b_48);
    }

    #[test]
    fn skipped_steps_and_unknown_code() {
        let mut state = input(0);
        state.flags.panel = false;
        state.flags.display = false;
        state.bar.bottom = 0;
        assert_eq!(paint(state), Command::at_top(PanelAction::Hint, 65_438));

        let mut state = input(4);
        state.flags.title = false;
        state.flags.restore = false;
        assert_eq!(paint(state).action, PanelAction::Message);

        let mut state = input(7);
        state.hint = 0;
        assert_eq!(paint(state), Command::empty(PanelAction::Stop));

        let mut state = input(20);
        state.flags.border = false;
        assert_eq!(
            paint(state),
            Command {
                action: PanelAction::Fill,
                rect: Rect {
                    left: 40_000,
                    top: 65_535,
                    right: i32::MIN,
                    bottom: 65_535
                },
                rgb: 0x03_02_01,
            }
        );
        assert_eq!(paint(input(21)).action, PanelAction::InvalidateBar);
        assert_eq!(paint(input(255)), Command::empty(PanelAction::Stop));
    }
}
