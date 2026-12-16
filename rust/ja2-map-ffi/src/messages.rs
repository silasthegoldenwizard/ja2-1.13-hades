use ja2_core::map::messages::{self, Action};

#[repr(C)]
pub struct Ja2MapMessageBar {
    pub up: u8,
    pub down: u8,
    pub enabled: u8,
    pub offset: u8,
}

#[repr(C)]
pub struct Ja2MapMessageButton {
    pub action: u8,
    pub lines: u8,
    pub dirty: u8,
}

#[no_mangle]
pub extern "C" fn ja2_map_message_bar(count: u8, visible: u8, first: u8) -> Ja2MapMessageBar {
    let bar = messages::bar(count, visible, first);
    Ja2MapMessageBar {
        up: u8::from(bar.up),
        down: u8::from(bar.down),
        enabled: u8::from(bar.enabled),
        offset: bar.offset,
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_message_target(
    count: u8,
    visible: u8,
    first: u8,
    mouse_y: i32,
    top: i32,
) -> i16 {
    const NO_TARGET: i16 = -1;
    messages::target(count, visible, first, mouse_y, top).map_or(NO_TARGET, i16::from)
}

#[no_mangle]
pub extern "C" fn ja2_map_message_button(
    reason: i32,
    up: u8,
    visible: u8,
    flags: u32,
    area: u32,
    now: u32,
    last: u32,
) -> Ja2MapMessageButton {
    let button = messages::button(reason, up != 0, visible, flags, area, now, last);
    Ja2MapMessageButton {
        action: match button.action {
            Action::NoOp => 0,
            Action::Press => 1,
            Action::Release => 2,
            Action::Repeat => 3,
        },
        lines: button.lines,
        dirty: u8::from(button.dirty),
    }
}
