use crate::selection::Ja2MapEntries;
use ja2_core::map::highlight::{self, HighlightQuery};

#[no_mangle]
pub extern "C" fn ja2_map_highlight(
    row: i16,
    first: u16,
    slots: u16,
    valid: u8,
    hot: i32,
    destination: i16,
    marks: Ja2MapEntries,
) -> u8 {
    let query = HighlightQuery {
        row,
        first,
        slots,
        valid: valid != 0,
        hot,
        destination,
    };
    u8::from(highlight::highlight(query, &marks.values))
}

#[no_mangle]
pub extern "C" fn ja2_map_refresh(resolution: i32, slots: u16, font: u16, network: u8) -> i16 {
    highlight::refresh(resolution, slots, font, network != 0)
}

#[no_mangle]
pub extern "C" fn ja2_map_arrow_origin(selected: i16, first: u16, visible: u16) -> u16 {
    highlight::arrow_origin(selected, first, visible)
}

#[no_mangle]
pub extern "C" fn ja2_map_arrow_y(row: i32, y: i32, font: u16) -> i16 {
    highlight::arrow_y(row, y, font)
}

#[no_mangle]
pub extern "C" fn ja2_map_arrow_row(marked: u8, group: u8, target_group: u8) -> u8 {
    u8::from(highlight::arrow_row(marked, group, target_group))
}
