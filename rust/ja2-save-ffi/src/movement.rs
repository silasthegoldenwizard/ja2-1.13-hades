use ja2_core::save::movement::{self, Payload};

#[repr(C)]
pub struct Ja2MovementWord {
    pub bytes: [u8; 4],
}

#[repr(C)]
pub struct Ja2MovementValue {
    pub value: u8,
    pub valid: u8,
}

#[repr(C)]
pub struct Ja2MovementLayout {
    pub team: u8,
    pub payload: u8,
}

#[no_mangle]
pub extern "C" fn ja2_save_movement_encode(value: u32) -> Ja2MovementWord {
    Ja2MovementWord {
        bytes: movement::encode(value),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_movement_decode(word: Ja2MovementWord) -> Ja2MovementValue {
    match movement::decode(word.bytes) {
        Some(value) => Ja2MovementValue { value, valid: 1 },
        None => Ja2MovementValue { value: 0, valid: 0 },
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_movement_layout(team: u8, size: u16, version: u32) -> Ja2MovementLayout {
    match movement::layout(team, size, version) {
        Some(layout) => Ja2MovementLayout {
            team: layout.team,
            payload: match layout.payload {
                Payload::EmptyPlayer => 0,
                Payload::PlayerMembers => 1,
                Payload::NonPlayer => 2,
            },
        },
        None => Ja2MovementLayout {
            team: 0,
            payload: 255,
        },
    }
}
