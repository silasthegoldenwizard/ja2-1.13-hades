use ja2_core::input::buttons::style::{self, CreateKind, Edit, IconText, Style};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2GuiStyle {
    pub flags: u32,
    pub font: u16,
    pub fore: i16,
    pub shadow: i16,
    pub down: i16,
    pub down_shadow: i16,
    pub hover: i16,
    pub hover_shadow: i16,
    pub width: i16,
    pub align: i8,
    pub x: i8,
    pub y: i8,
    pub sub_x: i8,
    pub sub_y: i8,
    pub shift: u8,
    pub multi: u8,
    pub disabled: i8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2GuiEdit {
    pub font: u32,
    pub a: i16,
    pub b: i16,
    pub c: i16,
    pub d: i16,
    pub x: i8,
    pub y: i8,
    pub value: u8,
    pub op: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2GuiCreate {
    pub image: u32,
    pub flags: u32,
    pub width: u16,
    pub height: u16,
    pub valid: u32,
}

impl From<Ja2GuiStyle> for Style {
    fn from(raw: Ja2GuiStyle) -> Self {
        Self {
            flags: raw.flags,
            font: raw.font,
            up: (raw.fore, raw.shadow),
            down: (raw.down, raw.down_shadow),
            hover: (raw.hover, raw.hover_shadow),
            width: raw.width,
            align: raw.align,
            offset: (raw.x, raw.y),
            sub_offset: (raw.sub_x, raw.sub_y),
            shift: raw.shift,
            multi: raw.multi,
            disabled: raw.disabled,
        }
    }
}

impl From<Style> for Ja2GuiStyle {
    fn from(style: Style) -> Self {
        Self {
            flags: style.flags,
            font: style.font,
            fore: style.up.0,
            shadow: style.up.1,
            down: style.down.0,
            down_shadow: style.down.1,
            hover: style.hover.0,
            hover_shadow: style.hover.1,
            width: style.width,
            align: style.align,
            x: style.offset.0,
            y: style.offset.1,
            sub_x: style.sub_offset.0,
            sub_y: style.sub_offset.1,
            shift: style.shift,
            multi: style.multi,
            disabled: style.disabled,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_style(state: Ja2GuiStyle, edit: Ja2GuiEdit) -> Ja2GuiStyle {
    let edit = match edit.op {
        0 => Edit::Install,
        1 => Edit::TextChanged,
        2 => Edit::RemoveText,
        3 => Edit::Disabled(edit.x),
        4 => Edit::Width(edit.a),
        5 => Edit::Font(edit.font),
        6 => Edit::Multi(edit.value),
        7 => Edit::Up(edit.a, edit.b),
        8 => Edit::Down(edit.a, edit.b),
        9 => Edit::Hover(edit.a, edit.b),
        10 => Edit::Align(edit.x),
        11 => Edit::Offset(edit.x, edit.y, edit.value),
        12 => Edit::SubOffset(edit.x, edit.y, edit.value),
        13 | 14 => Edit::RegisterText {
            font: edit.font,
            up: (edit.a, edit.b),
            icon: (edit.op == 14).then_some(IconText {
                down: (edit.c, edit.d),
                align: edit.x,
            }),
        },
        _ => return state,
    };
    Style::from(state).apply(edit).into()
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_create(
    kind: u8,
    image: u32,
    flags: u32,
    font: u32,
    width: i16,
    height: i16,
) -> Ja2GuiCreate {
    let kind = match kind {
        0 => CreateKind::Text,
        1 => CreateKind::Quick,
        2 => CreateKind::IconAndText,
        3 => CreateKind::HotSpot,
        _ => return Ja2GuiCreate::default(),
    };
    let Some(plan) = style::plan_create(kind, image, flags, font, width, height) else {
        return Ja2GuiCreate::default();
    };
    Ja2GuiCreate {
        image: plan.image,
        flags: plan.flags,
        width: plan.width,
        height: plan.height,
        valid: 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, size_of};

    const DIRTY: u32 = 1024;
    const FLAGS: u32 = !DIRTY;
    const ALLOWED: u32 = 4 | 512 | 4096 | 8192 | 32768;
    const DEFAULT: Ja2GuiStyle = Ja2GuiStyle {
        flags: FLAGS,
        font: 0,
        fore: 0,
        shadow: -1,
        down: -1,
        down_shadow: -1,
        hover: -1,
        hover_shadow: -1,
        width: -1,
        align: 0,
        x: -1,
        y: -1,
        sub_x: 0,
        sub_y: 0,
        shift: 1,
        multi: 0,
        disabled: 1,
    };
    const EDITED: Ja2GuiStyle = Ja2GuiStyle {
        flags: u32::MAX,
        font: u16::MAX,
        fore: i16::MIN,
        shadow: i16::MAX,
        down: 6,
        down_shadow: 7,
        hover: 8,
        hover_shadow: 9,
        width: i16::MAX,
        align: -1,
        x: i8::MIN,
        y: i8::MAX,
        sub_x: i8::MAX,
        sub_y: i8::MIN,
        shift: 254,
        multi: u8::MAX,
        disabled: 3,
    };

    fn edit(op: u8) -> Ja2GuiEdit {
        Ja2GuiEdit {
            op,
            ..Ja2GuiEdit::default()
        }
    }

    #[test]
    fn abi_layout_and_extreme_values() {
        assert_eq!(
            (size_of::<Ja2GuiStyle>(), align_of::<Ja2GuiStyle>()),
            (28, 4)
        );
        assert_eq!((size_of::<Ja2GuiEdit>(), align_of::<Ja2GuiEdit>()), (16, 4));
        assert_eq!(
            (size_of::<Ja2GuiCreate>(), align_of::<Ja2GuiCreate>()),
            (16, 4)
        );
        let state = Ja2GuiStyle {
            disabled: i8::MIN,
            align: i8::MAX,
            ..EDITED
        };
        assert_eq!(Ja2GuiStyle::from(Style::from(state)), state);
        assert_eq!(ja2_input_gui_style(state, edit(u8::MAX)), state);
    }

    #[test]
    fn install_replace_and_remove_text() {
        let installed = ja2_input_gui_style(EDITED, edit(0));
        assert_eq!(
            installed,
            Ja2GuiStyle {
                flags: EDITED.flags,
                ..DEFAULT
            }
        );

        let clean = Ja2GuiStyle {
            flags: FLAGS,
            ..EDITED
        };
        assert_eq!(ja2_input_gui_style(clean, edit(1)), EDITED);
        assert_eq!(
            ja2_input_gui_style(clean, edit(2)),
            Ja2GuiStyle {
                flags: FLAGS | DIRTY,
                multi: EDITED.multi,
                disabled: EDITED.disabled,
                ..DEFAULT
            }
        );
    }

    #[test]
    fn sequential_display_edits() {
        let mut state = DEFAULT;
        for raw in [
            Ja2GuiEdit { x: 3, ..edit(3) },
            Ja2GuiEdit {
                a: i16::MAX,
                ..edit(4)
            },
            Ja2GuiEdit {
                font: u32::from(u16::MAX),
                ..edit(5)
            },
            Ja2GuiEdit {
                value: u8::MAX,
                ..edit(6)
            },
            Ja2GuiEdit {
                a: i16::MIN,
                b: i16::MAX,
                ..edit(7)
            },
            Ja2GuiEdit {
                a: 6,
                b: 7,
                ..edit(8)
            },
            Ja2GuiEdit {
                a: 8,
                b: 9,
                ..edit(9)
            },
            Ja2GuiEdit { x: -1, ..edit(10) },
            Ja2GuiEdit {
                x: i8::MIN,
                y: i8::MAX,
                value: u8::MAX,
                ..edit(11)
            },
            Ja2GuiEdit {
                x: i8::MAX,
                y: i8::MIN,
                value: 254,
                ..edit(12)
            },
        ] {
            state.flags &= !DIRTY;
            state = ja2_input_gui_style(state, raw);
            assert_eq!(state.flags, FLAGS | DIRTY, "op {}", raw.op);
            if raw.op == 11 {
                assert_eq!(state.shift, u8::MAX);
                assert_eq!((state.sub_x, state.sub_y), (0, 0));
            }
        }
        assert_eq!(state, EDITED);
    }

    #[test]
    fn invalid_controls_and_alignment_normalization() {
        let state = Ja2GuiStyle {
            flags: FLAGS,
            ..EDITED
        };
        for raw in [
            Ja2GuiEdit { x: -1, ..edit(3) },
            Ja2GuiEdit { x: 4, ..edit(3) },
            Ja2GuiEdit { a: 0, ..edit(4) },
            Ja2GuiEdit {
                a: i16::MIN,
                ..edit(4)
            },
            Ja2GuiEdit {
                font: 65536,
                ..edit(5)
            },
            Ja2GuiEdit {
                font: 65536,
                ..edit(13)
            },
            Ja2GuiEdit {
                font: u32::MAX,
                ..edit(14)
            },
            edit(15),
        ] {
            assert_eq!(ja2_input_gui_style(state, raw), state, "{raw:?}");
        }

        for (x, align) in [(i8::MIN, 0), (-1, -1), (0, 0), (1, 1), (i8::MAX, 0)] {
            assert_eq!(
                ja2_input_gui_style(state, Ja2GuiEdit { x, ..edit(10) }),
                Ja2GuiStyle { align, ..EDITED }
            );
        }
        assert_eq!(
            ja2_input_gui_style(state, Ja2GuiEdit { a: -1, ..edit(4) }),
            Ja2GuiStyle {
                width: -1,
                ..EDITED
            }
        );
        assert_eq!(
            ja2_input_gui_style(state, edit(3)),
            Ja2GuiStyle {
                disabled: 0,
                ..EDITED
            }
        );
    }

    #[test]
    fn registration_changes_only_its_fields_and_preserves_flags() {
        for flags in [FLAGS, FLAGS | DIRTY] {
            let state = Ja2GuiStyle { flags, ..EDITED };
            let raw = Ja2GuiEdit {
                font: 42,
                a: -7,
                b: 8,
                c: 9,
                d: 10,
                x: i8::MIN,
                ..edit(13)
            };
            let generic = Ja2GuiStyle {
                font: 42,
                fore: -7,
                shadow: 8,
                ..state
            };
            assert_eq!(ja2_input_gui_style(state, raw), generic);
            assert_eq!(
                ja2_input_gui_style(state, Ja2GuiEdit { op: 14, ..raw }),
                Ja2GuiStyle {
                    down: 9,
                    down_shadow: 10,
                    align: i8::MIN,
                    ..generic
                }
            );
        }
    }

    #[test]
    fn constructor_plans_normalize_only_the_selected_kind() {
        for (kind, image, flags, font, width, height, expected) in [
            (
                0,
                u32::MAX,
                ALLOWED,
                65535,
                i16::MIN,
                i16::MIN,
                (0, ALLOWED | 32, 4, 3),
            ),
            (0, 39, 0, 0, i16::MAX, i16::MAX, (39, 32, 32767, 32767)),
            (
                1,
                u32::MAX,
                ALLOWED,
                u32::MAX,
                i16::MIN,
                i16::MAX,
                (u32::MAX, ALLOWED, 0, 0),
            ),
            (
                2,
                i32::MAX as u32,
                ALLOWED | 65536,
                65535,
                i16::MIN,
                i16::MAX,
                (i32::MAX as u32, ALLOWED | 65536, 0, 0),
            ),
            (
                3,
                7,
                u32::MAX,
                u32::MAX,
                0,
                i16::MAX,
                (u32::MAX, 64, 0, 32767),
            ),
        ] {
            let (out_image, out_flags, out_width, out_height) = expected;
            assert_eq!(
                ja2_input_gui_create(kind, image, flags, font, width, height),
                Ja2GuiCreate {
                    image: out_image,
                    flags: out_flags,
                    width: out_width,
                    height: out_height,
                    valid: 1,
                }
            );
        }
    }

    #[test]
    fn invalid_constructor_plans_are_all_zero() {
        for (kind, image, flags, font, width, height) in [
            (0, u32::MAX - 1, 0, 0, 4, 3),
            (0, 40, 0, 0, 4, 3),
            (0, 0, 0, 65536, 4, 3),
            (0, 0, 65536, 0, 4, 3),
            (1, 0, DIRTY, 0, 0, 0),
            (1, 0, 65536, 0, 0, 0),
            (2, i32::MAX as u32 + 1, 0, 0, 0, 0),
            (2, 0, 32, 0, 0, 0),
            (2, 0, 0, 65536, 0, 0),
            (3, 0, 0, 0, -1, 0),
            (3, 0, 0, 0, 0, -1),
            (u8::MAX, 0, 0, 0, 0, 0),
        ] {
            assert_eq!(
                ja2_input_gui_create(kind, image, flags, font, width, height),
                Ja2GuiCreate::default(),
                "kind {kind}, image {image}, flags {flags}, font {font}, size {width}x{height}"
            );
        }
    }
}
