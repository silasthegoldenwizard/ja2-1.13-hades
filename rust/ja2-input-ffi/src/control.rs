use super::Ja2InputGuiState;
use ja2_core::input::buttons::control::{self, ControlOp, PaintOp, RegionAction};

#[repr(C)]
pub struct Ja2ButtonControl {
    pub state: Ja2InputGuiState,
    pub hidden: u8,
    pub was_enabled: u8,
    pub clear_anchor: u8,
    pub clear_previous: u8,
    pub region: u32,
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_control(
    state: Ja2InputGuiState,
    hidden: u8,
    anchored: u8,
    previous: u8,
    anchor_on: u8,
    op: u8,
) -> Ja2ButtonControl {
    let op = match op {
        0 => ControlOp::Enable,
        1 => ControlOp::Disable,
        2 => ControlOp::Hide,
        3 => ControlOp::Show,
        4 => ControlOp::Remove,
        _ => ControlOp::NoChange,
    };
    let result = control::control(
        state.into(),
        hidden != 0,
        anchored != 0,
        previous != 0,
        anchor_on != 0,
        op,
    );
    Ja2ButtonControl {
        state: result.state.into(),
        hidden: u8::from(result.hidden),
        was_enabled: u8::from(result.was_enabled),
        clear_anchor: u8::from(result.clear_anchor),
        clear_previous: u8::from(result.clear_previous),
        region: match result.region {
            RegionAction::None => 0,
            RegionAction::Enable => 1,
            RegionAction::Disable => 2,
            RegionAction::Remove => 3,
        },
    }
}

#[repr(C)]
pub struct Ja2ButtonPaint {
    pub flags: u32,
    pub previous: u32,
    pub draw: u32,
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_paint(flags: u32, previous: u32, op: u8) -> Ja2ButtonPaint {
    let op = match op {
        0 => PaintOp::MarkDirty,
        1 => PaintOp::ClearDirty,
        2 => PaintOp::ForceUndirty,
        3 => PaintOp::Prepare,
        4 => PaintOp::DrawSucceeded,
        _ => PaintOp::NoChange,
    };
    let result = control::paint(flags, previous, op);
    Ja2ButtonPaint {
        flags: result.flags,
        previous: result.previous,
        draw: u32::from(result.draw),
    }
}

#[repr(C)]
pub struct Ja2ButtonPlacement {
    pub flags: u32,
    pub right: u16,
    pub bottom: u16,
    pub valid: u32,
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_place(
    x: i16,
    y: i16,
    width: u32,
    height: u32,
    priority: i16,
    kind: u32,
    movement: u8,
    click: u8,
) -> Ja2ButtonPlacement {
    match control::place(
        (x, y),
        (width, height),
        priority,
        kind,
        movement != 0,
        click != 0,
    ) {
        Some(result) => Ja2ButtonPlacement {
            flags: result.flags,
            right: result.right,
            bottom: result.bottom,
            valid: 1,
        },
        None => Ja2ButtonPlacement {
            flags: 0,
            right: 0,
            bottom: 0,
            valid: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        macro_rules! layout {
            ($ty:ty, $size:literal, $($field:ident: $offset:literal),+ $(,)?) => {
                assert_eq!((size_of::<$ty>(), align_of::<$ty>()), ($size, 4));
                assert_eq!([$(offset_of!($ty, $field)),+], [$($offset),+]);
            };
        }
        layout!(Ja2InputGuiState, 8, flags: 0, old: 4, active: 5, pressed: 6, prepress: 7);
        layout!(Ja2ButtonControl, 16, state: 0, hidden: 8, was_enabled: 9,
            clear_anchor: 10, clear_previous: 11, region: 12);
        layout!(Ja2ButtonPaint, 12, flags: 0, previous: 4, draw: 8);
        layout!(Ja2ButtonPlacement, 12, flags: 0, right: 4, bottom: 6, valid: 8);
    }

    #[test]
    fn noncanonical_booleans_and_raw_toggle_bytes() {
        let state = Ja2InputGuiState {
            flags: 1,
            old: 7,
            active: 9,
            pressed: 2,
            prepress: 255,
        };
        let result = ja2_input_gui_control(state, 3, 4, 5, 6, 255);
        assert_eq!((result.state.old, result.state.active), (7, 9));
        assert_eq!(
            (result.hidden, result.state.pressed, result.state.prepress),
            (1, 1, 1)
        );
        assert_eq!(
            (
                result.was_enabled,
                result.clear_anchor,
                result.clear_previous
            ),
            (1, 0, 0)
        );
    }

    #[test]
    fn geometry_boundaries() {
        let ok = ja2_input_gui_place(32767, 1, 0, 32766, -1, 0x8000_0000, 2, 255);
        assert_eq!(
            (ok.flags, ok.right, ok.bottom, ok.valid),
            (0x8000_0419, 32767, 32767, 1)
        );
        for (x, y, w, h, p) in [
            (-1, 0, 0, 0, 0),
            (0, -1, 0, 0, 0),
            (32767, 0, 1, 0, 0),
            (0, 0, 0, u32::MAX, 0),
            (0, 0, 0, 0, -2),
            (0, 0, 0, 0, 128),
        ] {
            let bad = ja2_input_gui_place(x, y, w, h, p, !0, 2, 255);
            assert_eq!((bad.flags, bad.right, bad.bottom, bad.valid), (0, 0, 0, 0));
        }
    }
}
