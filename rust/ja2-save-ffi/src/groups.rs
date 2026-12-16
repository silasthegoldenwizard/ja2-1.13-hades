use ja2_core::save::groups::GroupIds;

#[repr(C)]
pub struct Ja2GroupMask {
    pub words: [u32; 8],
}

#[repr(C)]
pub struct Ja2GroupAllocation {
    pub mask: Ja2GroupMask,
    pub id: u8,
}

#[no_mangle]
pub extern "C" fn ja2_save_group_capacity(mask: Ja2GroupMask, required: u16) -> u8 {
    u8::from(GroupIds::from_words(mask.words).has_capacity(required))
}

#[no_mangle]
pub extern "C" fn ja2_save_group_allocate(mask: Ja2GroupMask) -> Ja2GroupAllocation {
    let mut ids = GroupIds::from_words(mask.words);
    let id = ids.allocate().map_or(0, u8::from);
    Ja2GroupAllocation {
        mask: Ja2GroupMask {
            words: ids.into_words(),
        },
        id,
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_group_mark(mask: Ja2GroupMask, id: u8, present: u8) -> Ja2GroupMask {
    let mut ids = GroupIds::from_words(mask.words);
    ids.mark(id, present != 0);
    Ja2GroupMask {
        words: ids.into_words(),
    }
}
