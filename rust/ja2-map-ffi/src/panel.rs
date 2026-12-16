use ja2_core::map::panel::{self, GroupAction, Member, Modifier};

#[repr(C)]
pub struct Ja2MapMember {
    pub vehicle: i32,
    pub x: i16,
    pub y: i16,
    pub level: u16,
    pub assignment: i8,
    pub stat: i8,
    pub vehicle_id: i8,
    pub is_vehicle: u8,
}

impl From<Ja2MapMember> for Member {
    fn from(member: Ja2MapMember) -> Self {
        Self {
            vehicle: member.vehicle,
            x: member.x,
            y: member.y,
            level: member.level,
            assignment: member.assignment,
            stat: member.stat,
            vehicle_id: member.vehicle_id,
            is_vehicle: member.is_vehicle != 0,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_rows(resolution: i32, slots: u16) -> u16 {
    panel::rows(resolution, slots)
}

#[no_mangle]
pub extern "C" fn ja2_map_scroll(row: i16, first: u16, visible: u16) -> u16 {
    panel::scroll(row, first, visible)
}

#[no_mangle]
pub extern "C" fn ja2_map_modifier(assignments: u8, ctrl: u8, shift: u8, marked: u8) -> u8 {
    match panel::modifier(assignments != 0, ctrl != 0, shift != 0, marked != 0) {
        Modifier::Pass => 0,
        Modifier::Toggle => 1,
        Modifier::Range => 2,
        Modifier::SelectGroup => 3,
        Modifier::RemoveGroup => 4,
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_group(remove: u8, anchor: Ja2MapMember, row: Ja2MapMember) -> u8 {
    let action = if remove == 0 {
        GroupAction::Select
    } else {
        GroupAction::Remove
    };
    u8::from(panel::group(action, anchor.into(), row.into()))
}
