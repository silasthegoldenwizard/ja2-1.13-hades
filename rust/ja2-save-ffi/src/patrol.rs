use ja2_core::save::patrol;

#[repr(C)]
pub struct Ja2PatrolCount {
    pub bytes: [u8; 4],
}

#[repr(C)]
pub struct Ja2PatrolId {
    pub bytes: [u8; 2],
}

#[repr(C)]
pub struct Ja2PatrolRecord {
    pub count: Ja2PatrolCount,
    pub group: Ja2PatrolId,
}

#[repr(C)]
pub struct Ja2PatrolGroup {
    pub id: i16,
    pub valid: u8,
}

#[no_mangle]
pub extern "C" fn ja2_save_patrol_slots(version: u32) -> u8 {
    patrol::slots(version)
}

#[no_mangle]
pub extern "C" fn ja2_save_patrol_encode(nodes: u32, group: i16) -> Ja2PatrolRecord {
    let (count, group) = patrol::encode(nodes, group);
    Ja2PatrolRecord {
        count: Ja2PatrolCount { bytes: count },
        group: Ja2PatrolId { bytes: group },
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_patrol_count(count: Ja2PatrolCount) -> u32 {
    patrol::count(count.bytes)
}

#[no_mangle]
pub extern "C" fn ja2_save_patrol_group(group: Ja2PatrolId) -> Ja2PatrolGroup {
    match patrol::group(group.bytes) {
        Some(id) => Ja2PatrolGroup { id, valid: 1 },
        None => Ja2PatrolGroup { id: 0, valid: 0 },
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_patrol_node(sector: u32, speed: u8) -> u8 {
    u8::from(patrol::node(sector, speed))
}
