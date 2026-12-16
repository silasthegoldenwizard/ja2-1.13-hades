//! Keyboard, mouse and input ring bindings.

#![deny(unsafe_op_in_unsafe_fn)]

mod canvas;
mod caption;
mod clip;
mod confine;
mod control;
mod coords;
mod decor;
mod flow;
mod focus;
mod help;
mod keyboard;
mod parts;
mod pick;
mod pictures;
mod region;
mod registry;
mod ring;
mod style;
mod sweep;

use ja2_core::input::{buttons, layout, mouse, queue};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Ja2InputButton {
    pub accepted: u32,
    pub pressed: u32,
    pub event: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Ja2InputWheel {
    pub accepted: u32,
    pub delta: i32,
    pub event: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Ja2InputReleases {
    pub events: [u16; 256],
    pub params: [u32; 256],
    pub count: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Ja2InputReset {
    pub keys: [u8; 256],
    pub translation: [u16; 256],
    pub pending: Ja2InputReleases,
    pub buttons: u8,
    pub flush: u8,
}

#[no_mangle]
pub extern "C" fn ja2_input_button(button: u8, down: u8, was: u8, inside: u8) -> Ja2InputButton {
    match mouse::button(button, down != 0, was != 0, inside != 0) {
        Some((pressed, event)) => Ja2InputButton {
            accepted: 1,
            pressed: u32::from(pressed),
            event: u32::from(event),
        },
        None => Ja2InputButton {
            accepted: 0,
            pressed: 0,
            event: 0,
        },
    }
}

/// The caller checks the pointer position before calling this function.
#[no_mangle]
pub extern "C" fn ja2_input_wheel(y: f32, flipped: u8) -> Ja2InputWheel {
    match mouse::wheel(y, flipped != 0) {
        Some((delta, event)) => Ja2InputWheel {
            accepted: 1,
            delta,
            event: u32::from(event),
        },
        None => Ja2InputWheel {
            accepted: 0,
            delta: 0,
            event: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_is_mouse(event: u16) -> u32 {
    u32::from(mouse::is_mouse(event))
}

/// Returns enqueue candidates. The caller clears state and manages the queue.
#[no_mangle]
pub extern "C" fn ja2_input_release(state: Ja2InputReset) -> Ja2InputReleases {
    let pending = (state.flush != 0).then_some(mouse::Pending {
        events: &state.pending.events,
        params: &state.pending.params,
        count: state.pending.count,
    });
    let releases = mouse::release(&state.keys, &state.translation, state.buttons, pending);
    let pairs = releases.as_slice();
    let mut out = Ja2InputReleases {
        events: [0; 256],
        params: [0; 256],
        count: pairs.len() as u32,
    };
    for (i, &(event, param)) in pairs.iter().enumerate() {
        out.events[i] = event;
        out.params[i] = param;
    }
    out
}

#[repr(C)]
pub struct Ja2InputAction {
    pub mask: u16,
    pub direction: i16,
    pub reason: i32,
    pub extended: u32,
}

#[repr(C)]
pub struct Ja2InputReplay {
    pub buttons: u16,
    pub forward: u16,
}

#[repr(C)]
pub struct Ja2InputPointer {
    pub x: i16,
    pub y: i16,
    pub buttons: u16,
    pub wheel: i16,
}

#[repr(C)]
pub struct Ja2InputMotion {
    pub pointer: Ja2InputPointer,
    pub moved: u32,
    pub update: u32,
    pub release_anchor: u32,
}

#[no_mangle]
pub extern "C" fn ja2_input_action(event: u16) -> Ja2InputAction {
    let action = mouse::action(event);
    Ja2InputAction {
        mask: action.mask,
        direction: action.direction,
        reason: action.reason,
        extended: u32::from(action.extended),
    }
}

/// A suppressed event clears `forward` but leaves `buttons` unchanged.
#[no_mangle]
pub extern "C" fn ja2_input_replay(event: u16, buttons: u16) -> Ja2InputReplay {
    let next = mouse::replay(event, buttons);
    Ja2InputReplay {
        buttons: next.unwrap_or(buttons),
        forward: u16::from(next.is_some()),
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_motion(
    event: u16,
    prior: Ja2InputPointer,
    x: u16,
    y: u16,
    left: u8,
    right: u8,
    refresh: u8,
) -> Ja2InputMotion {
    let prior = mouse::Pointer {
        x: prior.x,
        y: prior.y,
        buttons: prior.buttons,
        wheel: prior.wheel,
    };
    let m = mouse::motion(event, prior, x, y, left != 0, right != 0, refresh != 0);
    Ja2InputMotion {
        pointer: Ja2InputPointer {
            x: m.pointer.x,
            y: m.pointer.y,
            buttons: m.pointer.buttons,
            wheel: m.pointer.wheel,
        },
        moved: u32::from(m.moved),
        update: u32::from(m.update),
        release_anchor: u32::from(m.release_anchor),
    }
}

/// Returns one if the packed point is inside the inclusive bounds, otherwise zero.
#[no_mangle]
pub extern "C" fn ja2_input_inside(
    packed: u32,
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
) -> u32 {
    u32::from(queue::inside(packed, left, top, right, bottom))
}

#[repr(C)]
pub struct Ja2InputGuiState {
    pub flags: u32,
    pub old: u8,
    pub active: u8,
    pub pressed: u8,
    pub prepress: u8,
}

#[repr(C)]
pub struct Ja2InputGuiPress {
    pub state: Ja2InputGuiState,
    pub anchor: u8,
    pub sound_before: u8,
    pub stop: u8,
    pub callback: u8,
}

#[repr(C)]
pub struct Ja2InputGuiAnchor {
    pub flags: u32,
    pub sound: u32,
}

impl From<Ja2InputGuiState> for buttons::State {
    fn from(state: Ja2InputGuiState) -> Self {
        Self {
            flags: state.flags,
            old: state.old,
            active: state.active,
            pressed: state.pressed != 0,
            prepress: state.prepress != 0,
        }
    }
}

impl From<buttons::State> for Ja2InputGuiState {
    fn from(state: buttons::State) -> Self {
        Self {
            flags: state.flags,
            old: state.old,
            active: state.active,
            pressed: u8::from(state.pressed),
            prepress: u8::from(state.prepress),
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_press(
    state: Ja2InputGuiState,
    reason: u32,
    standard: u8,
    previous: u8,
    has_callback: u8,
) -> Ja2InputGuiPress {
    let result = buttons::press(
        state.into(),
        reason,
        standard != 0,
        previous != 0,
        has_callback != 0,
    );
    Ja2InputGuiPress {
        state: result.state.into(),
        anchor: u8::from(result.anchor),
        sound_before: u8::from(result.sound_before),
        stop: u8::from(result.stop),
        callback: u8::from(result.callback),
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_sound(flags: u32, reason: u32, sound_before: u8) -> u8 {
    buttons::sound(flags, reason, sound_before != 0) as u8
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_cancel(state: Ja2InputGuiState) -> Ja2InputGuiState {
    buttons::cancel(state.into()).into()
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_leave(state: Ja2InputGuiState, reason: u32) -> Ja2InputGuiState {
    buttons::leave(state.into(), reason).into()
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_anchor(flags: u32, reason: u32, anchored: u8) -> Ja2InputGuiAnchor {
    let result = buttons::anchor(flags, reason, anchored != 0);
    Ja2InputGuiAnchor {
        flags: result.flags,
        sound: result.sound as u32,
    }
}

#[repr(C)]
pub struct Ja2InputArea {
    pub x: i16,
    pub y: i16,
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

#[repr(C)]
pub struct Ja2InputClip {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct Ja2InputPoint {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct Ja2InputLabel {
    pub wrap: i16,
    pub pixels: i16,
    pub height: u16,
    pub clip_right: u16,
    pub dx: i8,
    pub dy: i8,
    pub sub_x: i8,
    pub sub_y: i8,
    pub align: i8,
    pub shift: u8,
}

#[repr(C)]
pub struct Ja2InputIcon {
    pub width: u16,
    pub height: u16,
    pub offset_x: i16,
    pub offset_y: i16,
    pub dx: i8,
    pub dy: i8,
    pub shift: u8,
}

#[repr(C)]
pub struct Ja2InputFrames {
    pub gray: i32,
    pub off: i32,
    pub off_hover: i32,
    pub on: i32,
    pub on_hover: i32,
}

macro_rules! layout_conversion {
    ($from:ty => $to:ty { $($field:ident),+ } $(with $flag:ident)?) => {
        impl From<$from> for $to {
            fn from(value: $from) -> Self {
                Self {
                    $($field: value.$field,)+
                    $($flag: value.$flag != 0,)?
                }
            }
        }
    };
}

layout_conversion!(Ja2InputArea => layout::Area { x, y, left, top, right, bottom });
layout_conversion!(Ja2InputClip => layout::Clip { left, top, right, bottom });
layout_conversion!(layout::Clip => Ja2InputClip { left, top, right, bottom });
layout_conversion!(layout::Point => Ja2InputPoint { x, y });
layout_conversion!(Ja2InputLabel => layout::Label {
    wrap, pixels, height, clip_right, dx, dy, sub_x, sub_y, align
} with shift);
layout_conversion!(Ja2InputIcon => layout::Icon { width, height, offset_x, offset_y, dx, dy } with shift);
layout_conversion!(Ja2InputFrames => layout::Frames { gray, off, off_hover, on, on_hover });

#[no_mangle]
pub extern "C" fn ja2_input_gui_clip(
    area: Ja2InputArea,
    outer: Ja2InputClip,
    width: u16,
    height: u16,
    icon: u8,
) -> Ja2InputClip {
    layout::gui_clip(area.into(), outer.into(), width, height, icon != 0).into()
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_label(area: Ja2InputArea, label: Ja2InputLabel) -> Ja2InputPoint {
    layout::gui_label(area.into(), label.into()).into()
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_line(wrap: i16, pixels: i16, align: i8) -> i32 {
    layout::gui_line(wrap, pixels, align)
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_icon(area: Ja2InputArea, icon: Ja2InputIcon) -> Ja2InputPoint {
    layout::gui_icon(area.into(), icon.into()).into()
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_frame(
    flags: u32,
    hover: u8,
    left: u8,
    frames: Ja2InputFrames,
) -> i32 {
    layout::gui_frame(flags, hover != 0, left != 0, frames.into())
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_skin(flags: u32, hover: u8, available: u8) -> u32 {
    layout::gui_skin(flags, hover != 0, available)
}
