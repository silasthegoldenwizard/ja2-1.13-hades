#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Invalid,
    Help,
    Check,
    Profile { duplicate: bool },
    Temp { duplicate: bool },
    Settings { duplicate: bool },
    Assets,
    NoSound,
    Window,
    Full,
    Set { key: usize, value: usize },
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowMode {
    Windowed,
    Borderless,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayTarget {
    Primary,
    Upper,
}

pub fn command(arg: &[u8], roots: u32) -> Command {
    if roots & !0b111 != 0 || arg.contains(&0) {
        return Command::Invalid;
    }

    match arg {
        b"--help" | b"-h" => Command::Help,
        b"--check-profile" => Command::Check,
        b"--profile" => Command::Profile {
            duplicate: roots & 0b001 != 0,
        },
        b"--temp" => Command::Temp {
            duplicate: roots & 0b010 != 0,
        },
        b"--settings" => Command::Settings {
            duplicate: roots & 0b100 != 0,
        },
        b"--assets" => Command::Assets,
        b"/NOSOUND" => Command::NoSound,
        b"/WINDOW" => Command::Window,
        b"/FULLSCREEN" => Command::Full,
        _ => {
            let (key, rest) = match arg {
                [b'-', b'-', rest @ ..] => (2, rest),
                [b'-' | b'/', rest @ ..] => (1, rest),
                _ => return Command::Unknown,
            };
            match rest.iter().position(|&byte| matches!(byte, b'=' | b':')) {
                Some(delimiter) if delimiter != 0 && delimiter + 1 < rest.len() => Command::Set {
                    key,
                    value: key + delimiter + 1,
                },
                _ => Command::Unknown,
            }
        }
    }
}

pub fn window_mode(requested: i64) -> Option<WindowMode> {
    match requested {
        1 => Some(WindowMode::Windowed),
        0 => Some(WindowMode::Borderless),
        _ => None,
    }
}

pub fn display_target(data: &[u8]) -> Option<DisplayTarget> {
    match data {
        b"primary" => Some(DisplayTarget::Primary),
        b"upper" => Some(DisplayTarget::Upper),
        _ => None,
    }
}

pub fn ui_scale(scale: i64) -> Option<u32> {
    match scale {
        1..=4 => Some(scale as u32),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_options_and_independent_root_bits() {
        let exact: &[(&[u8], Command)] = &[
            (b"--help", Command::Help),
            (b"-h", Command::Help),
            (b"--check-profile", Command::Check),
            (b"--assets", Command::Assets),
            (b"/NOSOUND", Command::NoSound),
            (b"/WINDOW", Command::Window),
            (b"/FULLSCREEN", Command::Full),
        ];
        for roots in 0..=7 {
            for &(arg, expected) in exact {
                assert_eq!(command(arg, roots), expected);
            }
            assert_eq!(
                command(b"--profile", roots),
                Command::Profile {
                    duplicate: roots & 1 != 0,
                }
            );
            assert_eq!(
                command(b"--temp", roots),
                Command::Temp {
                    duplicate: roots & 2 != 0,
                }
            );
            assert_eq!(
                command(b"--settings", roots),
                Command::Settings {
                    duplicate: roots & 4 != 0,
                }
            );
        }
    }

    #[test]
    fn assignments_use_raw_offsets_and_the_first_delimiter() {
        let cases: &[(&[u8], usize, usize)] = &[
            (b"--KEY=VALUE", 2, 6),
            (b"-A:B=C", 1, 3),
            (b"/A=B:C", 1, 3),
            (b"--\xff:\xfe", 2, 4),
            (b"---=x", 2, 4),
            (b"--profile=x", 2, 10),
            (b"/WINDOW:0", 1, 8),
            (b"--X==", 2, 4),
        ];
        for &(arg, key, value) in cases {
            assert_eq!(command(arg, 7), Command::Set { key, value });
        }
    }

    #[test]
    fn unknown_is_distinct_from_invalid() {
        let unknown: &[&[u8]] = &[
            b"",
            b"-",
            b"--",
            b"/",
            b"--HELP",
            b"/window",
            b"--assets ",
            b"KEY=VALUE",
            b"--=x",
            b"-:x",
            b"/A=",
            b"--A:",
            b"--A",
        ];
        for &arg in unknown {
            assert_eq!(command(arg, 0), Command::Unknown);
        }
        for arg in [b"\0".as_slice(), b"--help\0", b"--X=a\0b"] {
            assert_eq!(command(arg, 0), Command::Invalid);
        }
        for roots in [8, 9, 1 << 31, u32::MAX] {
            assert_eq!(command(b"--help", roots), Command::Invalid);
            assert_eq!(command(b"", roots), Command::Invalid);
        }
    }

    #[test]
    fn presentation_choices_are_exact() {
        assert_eq!(window_mode(1), Some(WindowMode::Windowed));
        assert_eq!(window_mode(0), Some(WindowMode::Borderless));
        for value in [i64::MIN, -1, 2, i64::MAX] {
            assert_eq!(window_mode(value), None);
        }

        assert_eq!(display_target(b"primary"), Some(DisplayTarget::Primary));
        assert_eq!(display_target(b"upper"), Some(DisplayTarget::Upper));
        for data in [b"".as_slice(), b"Primary", b"UPPER", b"upper\0", b"\xff"] {
            assert_eq!(display_target(data), None);
        }

        for value in 1..=4 {
            assert_eq!(ui_scale(value), Some(value as u32));
        }
        for value in [i64::MIN, -1, 0, 5, i64::MAX] {
            assert_eq!(ui_scale(value), None);
        }
    }
}
