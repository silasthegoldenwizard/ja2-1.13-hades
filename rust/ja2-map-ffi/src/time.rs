use ja2_core::map::time as clock;

#[repr(C)]
pub struct Ja2MapTimeClick {
    pub action: u8,
    pub dirty: u8,
}

#[repr(C)]
pub struct Ja2MapTimeFlash {
    pub green: u8,
    pub update: u8,
}

#[no_mangle]
pub extern "C" fn ja2_map_time_click(control: u8, reason: i32, flags: u32) -> Ja2MapTimeClick {
    let control = match control {
        0 => clock::Control::Label,
        1 => clock::Control::Faster,
        2 => clock::Control::Slower,
        _ => clock::Control::Unknown,
    };
    let result = clock::click(control, reason, flags);
    Ja2MapTimeClick {
        action: result.action as u8,
        dirty: u8::from(result.dirty),
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_time_guard(help: u8, destination: i16, air: u8, militia: u8) -> u8 {
    clock::guard(help != 0, destination, air != 0, militia != 0) as u8
}

#[no_mangle]
pub extern "C" fn ja2_map_time_mask(allowed: u8, in_map: u8, created: u8) -> u8 {
    clock::mask(allowed != 0, in_map != 0, created != 0) as u8
}

#[no_mangle]
pub extern "C" fn ja2_map_time_enabled(more: u8, active: u8, mode: i32) -> u8 {
    u8::from(clock::enabled(more != 0, active != 0, mode))
}

#[no_mangle]
pub extern "C" fn ja2_map_time_flash(
    mode: i32,
    paused: u8,
    green: u8,
    now: u32,
    since: u32,
) -> Ja2MapTimeFlash {
    let result = clock::flash(mode, paused != 0, green != 0, now, since);
    Ja2MapTimeFlash {
        green: u8::from(result.green),
        update: u8::from(result.update),
    }
}
