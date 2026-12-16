use ja2_core::save::roster::{self, Position};

#[repr(C)]
pub struct Ja2RosterSlots {
    pub count: u8,
    pub full: u8,
    pub first: i8,
}

#[repr(C)]
pub struct Ja2RosterRows {
    pub first: i8,
    pub empty: i8,
    pub last: u8,
}

#[repr(C)]
pub struct Ja2RosterPosition {
    pub x: i16,
    pub y: i16,
    pub z: i8,
    pub moving: u8,
}

impl From<Ja2RosterPosition> for Position {
    fn from(value: Ja2RosterPosition) -> Self {
        Self {
            x: value.x,
            y: value.y,
            z: value.z,
            moving: value.moving,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_roster_slots(mask: u16, limit: u8) -> Ja2RosterSlots {
    let slots = roster::slots(mask, limit);
    Ja2RosterSlots {
        count: slots.count,
        full: u8::from(slots.full),
        first: slots.first.map_or(-1, |i| i as i8),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_roster_rows(mask: u64) -> Ja2RosterRows {
    let rows = roster::rows(mask);
    Ja2RosterRows {
        first: rows.first.map_or(-1, |i| i as i8),
        empty: rows.empty.map_or(-1, |i| i as i8),
        last: rows.last.unwrap_or(0),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_roster_sector(
    member: Ja2RosterPosition,
    assignment: i8,
    has_leader: u8,
    leader: Ja2RosterPosition,
) -> u8 {
    u8::from(roster::sector(
        member.into(),
        assignment,
        (has_leader != 0).then(|| leader.into()),
    ))
}
