use super::valid;
use ja2_formats::ini::runtime::{self, Command, DisplayTarget, WindowMode};

pub const JA2_CMD_INVALID: u32 = 0;
pub const JA2_CMD_HELP: u32 = 1;
pub const JA2_CMD_CHECK: u32 = 2;
pub const JA2_CMD_PROFILE: u32 = 3;
pub const JA2_CMD_TEMP: u32 = 4;
pub const JA2_CMD_SETTINGS: u32 = 5;
pub const JA2_CMD_ASSETS: u32 = 6;
pub const JA2_CMD_NO_SOUND: u32 = 7;
pub const JA2_CMD_WINDOW: u32 = 8;
pub const JA2_CMD_FULL: u32 = 9;
pub const JA2_CMD_SET: u32 = 10;
pub const JA2_CMD_UNKNOWN: u32 = 11;

#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ja2IniCommand {
    pub key: usize,
    pub value: usize,
    pub action: u32,
    pub duplicate: u32,
}

/// # Safety
/// If `arg` is non-null, `length` fits in `isize`, and the address plus
/// `length` does not overflow, the caller must provide a live, initialized,
/// readable byte range of that length within one allocation. The bytes
/// must not be mutated during the call. The pointer is not retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_ini_command(
    arg: *const u8,
    length: usize,
    roots: u32,
) -> Ja2IniCommand {
    if !valid(arg, length) {
        return Ja2IniCommand::default();
    }
    let arg = if length == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(arg, length) }
    };

    let mut result = Ja2IniCommand::default();
    result.action = match runtime::command(arg, roots) {
        Command::Invalid => JA2_CMD_INVALID,
        Command::Help => JA2_CMD_HELP,
        Command::Check => JA2_CMD_CHECK,
        Command::Profile { duplicate } => {
            result.duplicate = u32::from(duplicate);
            JA2_CMD_PROFILE
        }
        Command::Temp { duplicate } => {
            result.duplicate = u32::from(duplicate);
            JA2_CMD_TEMP
        }
        Command::Settings { duplicate } => {
            result.duplicate = u32::from(duplicate);
            JA2_CMD_SETTINGS
        }
        Command::Assets => JA2_CMD_ASSETS,
        Command::NoSound => JA2_CMD_NO_SOUND,
        Command::Window => JA2_CMD_WINDOW,
        Command::Full => JA2_CMD_FULL,
        Command::Set { key, value } => {
            result.key = key;
            result.value = value;
            JA2_CMD_SET
        }
        Command::Unknown => JA2_CMD_UNKNOWN,
    };
    result
}

#[no_mangle]
pub extern "C" fn ja2_ini_window_mode(requested: i64) -> u32 {
    match runtime::window_mode(requested) {
        Some(WindowMode::Windowed) => 1,
        Some(WindowMode::Borderless) => 2,
        None => 0,
    }
}

/// # Safety
/// If `data` is non-null, `length` fits in `isize`, and the address plus
/// `length` does not overflow, the caller must provide a live, initialized,
/// readable byte range of that length within one allocation. The bytes
/// must not be mutated during the call. The pointer is not retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_ini_display_target(data: *const u8, length: usize) -> u32 {
    if !valid(data, length) {
        return 0;
    }
    let data = if length == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, length) }
    };
    match runtime::display_target(data) {
        Some(DisplayTarget::Primary) => 1,
        Some(DisplayTarget::Upper) => 2,
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_ini_ui_scale(scale: i64) -> u32 {
    runtime::ui_scale(scale).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn command_layout_and_actions() {
        assert_eq!(std::mem::size_of::<Ja2IniCommand>(), 24);
        assert_eq!(std::mem::align_of::<Ja2IniCommand>(), 8);
        assert_eq!(std::mem::offset_of!(Ja2IniCommand, key), 0);
        assert_eq!(std::mem::offset_of!(Ja2IniCommand, value), 8);
        assert_eq!(std::mem::offset_of!(Ja2IniCommand, action), 16);
        assert_eq!(std::mem::offset_of!(Ja2IniCommand, duplicate), 20);

        let cases: &[(&[u8], u32)] = &[
            (b"--help", 1),
            (b"-h", 1),
            (b"--check-profile", 2),
            (b"--profile", 3),
            (b"--temp", 4),
            (b"--settings", 5),
            (b"--assets", 6),
            (b"/NOSOUND", 7),
            (b"/WINDOW", 8),
            (b"/FULLSCREEN", 9),
            (b"--bogus", 11),
            (b"--help\0", 0),
        ];
        for &(arg, action) in cases {
            assert_eq!(
                unsafe { ja2_ini_command(arg.as_ptr(), arg.len(), 0) },
                Ja2IniCommand {
                    action,
                    ..Ja2IniCommand::default()
                }
            );
        }

        let arg = b"--\xff:\xfe=x";
        assert_eq!(
            unsafe { ja2_ini_command(arg.as_ptr(), arg.len(), 7) },
            Ja2IniCommand {
                key: 2,
                value: 4,
                action: 10,
                duplicate: 0,
            }
        );
    }

    #[test]
    fn duplicate_root_bits_and_invalid_masks() {
        let cases: &[(&[u8], u32, u32)] = &[
            (b"--profile", 1, 3),
            (b"--temp", 2, 4),
            (b"--settings", 4, 5),
        ];
        for &(arg, bit, action) in cases {
            for roots in 0..=7 {
                assert_eq!(
                    unsafe { ja2_ini_command(arg.as_ptr(), arg.len(), roots) },
                    Ja2IniCommand {
                        action,
                        duplicate: u32::from(roots & bit != 0),
                        ..Ja2IniCommand::default()
                    }
                );
            }
            assert_eq!(
                unsafe { ja2_ini_command(arg.as_ptr(), arg.len(), bit | 8) },
                Ja2IniCommand::default()
            );
        }

        let arg = b"--assets";
        assert_eq!(
            unsafe { ja2_ini_command(arg.as_ptr(), arg.len(), 7) },
            Ja2IniCommand {
                action: 6,
                ..Ja2IniCommand::default()
            }
        );
    }

    #[test]
    fn raw_range_checks_and_empty_input() {
        let live = b"x".as_ptr();
        for (data, length) in [
            (ptr::null(), 0),
            (ptr::null(), 1),
            (live, isize::MAX as usize + 1),
            (ptr::without_provenance(usize::MAX), 1),
        ] {
            assert_eq!(
                unsafe { ja2_ini_command(data, length, 0) },
                Ja2IniCommand::default()
            );
            assert_eq!(unsafe { ja2_ini_display_target(data, length) }, 0);
        }

        assert_eq!(
            unsafe { ja2_ini_command(live, 0, 0) },
            Ja2IniCommand {
                action: 11,
                ..Ja2IniCommand::default()
            }
        );
        assert_eq!(unsafe { ja2_ini_display_target(live, 0) }, 0);
    }

    #[test]
    fn presentation_return_values() {
        for (input, expected) in [(0, 2), (1, 1), (-1, 0), (2, 0), (i64::MAX, 0)] {
            assert_eq!(ja2_ini_window_mode(input), expected);
        }

        let targets: &[(&[u8], u32)] = &[
            (b"primary", 1),
            (b"upper", 2),
            (b"Upper", 0),
            (b"upper\0", 0),
            (b"\xff", 0),
        ];
        for &(data, expected) in targets {
            assert_eq!(
                unsafe { ja2_ini_display_target(data.as_ptr(), data.len()) },
                expected
            );
        }

        for input in 1..=4 {
            assert_eq!(ja2_ini_ui_scale(input), input as u32);
        }
        for input in [i64::MIN, 0, 5, i64::MAX] {
            assert_eq!(ja2_ini_ui_scale(input), 0);
        }
    }
}
