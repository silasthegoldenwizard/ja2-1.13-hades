use ja2_core::input::buttons::caption::{self, Colors, WrapScan, WrapStep};

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2CaptionColors {
    pub fore: i16,
    pub shadow: i16,
    pub down_fore: i16,
    pub down_shadow: i16,
    pub hover_fore: i16,
    pub hover_shadow: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2CaptionInk {
    pub fore: i16,
    pub shadow: i16,
    pub change_fore: u8,
    pub change_shadow: u8,
    pub rgb: u8,
    pub rgb_shadow: u8,
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_ink(
    flags: u32,
    hover: u8,
    colors: Ja2CaptionColors,
) -> Ja2CaptionInk {
    let ink = caption::ink(
        flags,
        hover != 0,
        Colors {
            fore: colors.fore,
            shadow: colors.shadow,
            down_fore: colors.down_fore,
            down_shadow: colors.down_shadow,
            hover_fore: colors.hover_fore,
            hover_shadow: colors.hover_shadow,
        },
    );
    Ja2CaptionInk {
        fore: ink.fore,
        shadow: ink.shadow,
        change_fore: u8::from(ink.change_fore),
        change_shadow: u8::from(ink.change_shadow),
        rgb: u8::from(ink.rgb),
        rgb_shadow: u8::from(ink.rgb_shadow),
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2WrapScan {
    pub cursor: usize,
    pub space: usize,
    pub used: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2WrapStep {
    pub scan: Ja2WrapScan,
    pub end: usize,
    pub next: usize,
    pub action: u8,
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_wrap(
    state: Ja2WrapScan,
    remaining: usize,
    code: u32,
    limit: i16,
    measured: u8,
    advance: i16,
) -> Ja2WrapStep {
    let scan = WrapScan {
        cursor: state.cursor,
        space: state.space,
        used: state.used,
    };
    let mut out = Ja2WrapStep {
        scan: state,
        end: 0,
        next: 0,
        action: 0,
    };
    match caption::wrap(
        scan,
        remaining,
        code,
        limit,
        (measured != 0).then_some(advance),
    ) {
        WrapStep::Invalid => {}
        WrapStep::Measure => out.action = 1,
        WrapStep::Continue(scan) => {
            out.action = 2;
            out.scan = Ja2WrapScan {
                cursor: scan.cursor,
                space: scan.space,
                used: scan.used,
            };
        }
        WrapStep::Emit { end, next } => {
            out.action = 3;
            out.end = end;
            out.next = next;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ink_bytes() {
        let colors = Ja2CaptionColors {
            fore: i16::MAX,
            shadow: i16::MIN,
            down_fore: -2,
            down_shadow: -1,
            hover_fore: -1,
            hover_shadow: i16::MIN,
        };
        assert_eq!(
            ja2_input_gui_ink(0x1_0003, 255, colors),
            Ja2CaptionInk {
                fore: -2,
                shadow: i16::MIN,
                change_fore: 1,
                change_shadow: 1,
                rgb: 0,
                rgb_shadow: 0,
            }
        );
        assert_eq!(
            ja2_input_gui_ink(0x1_0003, 0, colors),
            Ja2CaptionInk {
                fore: -2,
                shadow: i16::MIN,
                change_fore: 1,
                change_shadow: 0,
                rgb: 1,
                rgb_shadow: 1,
            }
        );
    }

    #[test]
    fn measurement_and_bounds() {
        let initial = Ja2WrapScan::default();
        let request = ja2_input_gui_wrap(initial, 2, 65, i16::MAX, 0, i16::MIN);
        assert_eq!(
            request,
            Ja2WrapStep {
                scan: initial,
                end: 0,
                next: 0,
                action: 1
            }
        );
        let first = ja2_input_gui_wrap(request.scan, 2, 65, i16::MIN, 255, i16::MAX);
        assert_eq!(
            first,
            Ja2WrapStep {
                scan: Ja2WrapScan {
                    cursor: 1,
                    space: 0,
                    used: i32::from(i16::MAX)
                },
                end: 0,
                next: 0,
                action: 2,
            }
        );
        let second = ja2_input_gui_wrap(first.scan, 2, 32, 0, 1, i16::MIN);
        assert_eq!(
            second,
            Ja2WrapStep {
                scan: Ja2WrapScan {
                    cursor: 2,
                    space: 1,
                    used: -1
                },
                end: 0,
                next: 0,
                action: 2,
            }
        );

        let edge = Ja2WrapScan {
            cursor: usize::MAX - 1,
            space: 0,
            used: i32::MAX,
        };
        let emit = Ja2WrapStep {
            scan: edge,
            end: edge.cursor,
            next: usize::MAX,
            action: 3,
        };
        assert_eq!(
            ja2_input_gui_wrap(edge, usize::MAX, 32, i16::MAX, 1, 1),
            emit
        );
        assert_eq!(
            ja2_input_gui_wrap(edge, usize::MAX, 10, i16::MIN, 0, 0),
            emit
        );
        let end = Ja2WrapScan {
            cursor: usize::MAX,
            ..edge
        };
        assert_eq!(
            ja2_input_gui_wrap(end, usize::MAX, 0, 0, 0, 0),
            Ja2WrapStep {
                scan: end,
                end: usize::MAX,
                next: usize::MAX,
                action: 3,
            }
        );
    }

    #[test]
    fn invalid_preserves_state() {
        let zero = Ja2WrapScan::default();
        let at_one = Ja2WrapScan { cursor: 1, ..zero };
        for (scan, remaining, code, advance) in [
            (zero, 0, 0, 0),
            (Ja2WrapScan { cursor: 2, ..zero }, 1, 0, 0),
            (Ja2WrapScan { space: 1, ..at_one }, 2, 65, 0),
            (zero, 1, 0, 0),
            (at_one, 1, 65, 0),
            (
                Ja2WrapScan {
                    used: i32::MIN,
                    ..at_one
                },
                2,
                65,
                -1,
            ),
            (
                Ja2WrapScan {
                    used: i32::MAX,
                    ..zero
                },
                1,
                65,
                1,
            ),
        ] {
            assert_eq!(
                ja2_input_gui_wrap(scan, remaining, code, 1, 1, advance),
                Ja2WrapStep {
                    scan,
                    end: 0,
                    next: 0,
                    action: 0
                }
            );
        }
    }

    #[cfg(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_pointer_width = "64"
    ))]
    #[test]
    fn abi_layout() {
        use std::mem::{align_of, offset_of, size_of};

        macro_rules! layout {
            ($ty:ty, $size:expr, $align:expr, $($field:ident => $offset:expr),+ $(,)?) => {
                assert_eq!((size_of::<$ty>(), align_of::<$ty>()), ($size, $align));
                assert_eq!([$(offset_of!($ty, $field)),+], [$($offset),+]);
            };
        }
        layout!(Ja2CaptionColors, 12, 2,
            fore => 0, shadow => 2, down_fore => 4, down_shadow => 6,
            hover_fore => 8, hover_shadow => 10);
        layout!(Ja2CaptionInk, 8, 2,
            fore => 0, shadow => 2, change_fore => 4, change_shadow => 5, rgb => 6, rgb_shadow => 7);
        layout!(Ja2WrapScan, 24, 8, cursor => 0, space => 8, used => 16);
        layout!(Ja2WrapStep, 48, 8, scan => 0, end => 24, next => 32, action => 40);
    }
}
