use super::letter::letters;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2FolioPage {
    pub first: u32,
    pub last: u32,
    pub following: u8,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_folio_append(index: i32, first: u32, last: u32) -> u8 {
    u8::from(letters().append_page(index, first, last))
}

#[no_mangle]
pub extern "C" fn ja2_laptop_folio_get(index: i32) -> Ja2FolioPage {
    let page = letters().page(index);
    Ja2FolioPage {
        first: page.first,
        last: page.last,
        following: u8::from(page.following),
    }
}
