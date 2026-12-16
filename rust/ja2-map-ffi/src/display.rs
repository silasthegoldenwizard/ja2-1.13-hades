use super::Ja2MapFilters;
use ja2_core::map::{display, Filters};

#[repr(C)]
pub struct Ja2MapDisplay {
    pub mode: u8,
    pub clear: u8,
    pub write: u16,
    pub on: u16,
    pub follow: u8,
    pub dirty: u8,
}

#[no_mangle]
pub extern "C" fn ja2_map_display(command: u8, mode: u8, before: Ja2MapFilters) -> Ja2MapDisplay {
    let update = display::update(command, mode, Filters::from_bytes(before.into()));
    Ja2MapDisplay {
        mode: update.mode,
        clear: update.clear,
        write: update.write,
        on: update.on,
        follow: update.follow,
        dirty: update.dirty,
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_air_action(
    entering: u8,
    selected: i32,
    helicopter: u8,
    arrival: u8,
) -> u8 {
    display::air_action(entering, selected, helicopter, arrival) as u8
}
