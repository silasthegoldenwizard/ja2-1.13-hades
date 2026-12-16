use ja2_core::map::selection::{self, Selection, Walk};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2MapEntries {
    pub values: [u8; 260],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2MapCounts {
    pub total: u16,
    pub multiple: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2MapWalk {
    pub order: [u16; 260],
    pub count: u16,
}

#[no_mangle]
pub extern "C" fn ja2_map_select(
    command: u8,
    first: i16,
    last: i16,
    before: Ja2MapEntries,
) -> Ja2MapEntries {
    let command = match command {
        0 => Selection::Set(first),
        1 => Selection::Clear(first),
        2 => Selection::Toggle(first),
        3 => Selection::Range(first, last),
        4 => Selection::Only(first),
        _ => return before,
    };
    Ja2MapEntries {
        values: selection::select(before.values, command),
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_counts(entries: Ja2MapEntries, slots: u16) -> Ja2MapCounts {
    let result = selection::counts(&entries.values, slots);
    Ja2MapCounts {
        total: result.total,
        multiple: u8::from(result.multiple),
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_walk(command: u8, current: i16, slots: u16) -> Ja2MapWalk {
    let command = match command {
        0 => Walk::Next(current),
        1 => Walk::First,
        2 => Walk::Last,
        3 => Walk::Previous(current),
        _ => {
            return Ja2MapWalk {
                order: [0; 260],
                count: 0,
            }
        }
    };
    let result = selection::walk(command, slots);
    Ja2MapWalk {
        order: result.order,
        count: result.count,
    }
}
