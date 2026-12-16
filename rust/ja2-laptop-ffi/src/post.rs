//! C-Schnittstelle für Postfachoperationen mit Speicherverwaltung in C++.
use ja2_core::laptop::post;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PostIds {
    pub ids: [i32; 32],
    pub count: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PostScan {
    pub highest: i32,
    pub found: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PostInput {
    pub subject: [i32; 128],
    pub highest: i32,
    pub offset: i32,
    pub length: i32,
    pub date: i32,
    pub nonempty: u8,
    pub read: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PostHeader {
    pub subject: [i32; 128],
    pub id: i32,
    pub date: u32,
    pub offset: u16,
    pub length: u16,
    pub read: u8,
    pub fresh: u8,
}

/// Wertübergabe für einen Suchblock.
#[no_mangle]
pub extern "C" fn ja2_laptop_post_scan(
    chunk: Ja2PostIds,
    wanted: i32,
    highest: i32,
) -> Ja2PostScan {
    let (highest, found) = post::scan(chunk.ids, chunk.count, wanted, highest);
    Ja2PostScan { highest, found }
}

/// Wertübergabe für einen neuen Kopf.
#[no_mangle]
pub extern "C" fn ja2_laptop_post_header(input: Ja2PostInput) -> Ja2PostHeader {
    let h = post::header(post::Input {
        subject: input.subject,
        highest: input.highest,
        offset: input.offset,
        length: input.length,
        date: input.date,
        nonempty: input.nonempty != 0,
        read: input.read,
    });
    Ja2PostHeader {
        subject: h.subject,
        id: h.id,
        date: h.date,
        offset: h.offset,
        length: h.length,
        read: h.read,
        fresh: h.fresh,
    }
}

/// Jedes von null verschiedene Flag gilt als wahr.
#[no_mangle]
pub extern "C" fn ja2_laptop_post_remove(
    id: i32,
    nonempty: u8,
    found: u8,
    prev: u8,
    next: u8,
) -> u8 {
    post::remove(id, nonempty != 0, found != 0, prev != 0, next != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn abi_by_value() {
        let scan: extern "C" fn(Ja2PostIds, i32, i32) -> Ja2PostScan = ja2_laptop_post_scan;
        let header: extern "C" fn(Ja2PostInput) -> Ja2PostHeader = ja2_laptop_post_header;
        let remove: extern "C" fn(i32, u8, u8, u8, u8) -> u8 = ja2_laptop_post_remove;
        assert_eq!(size_of::<Ja2PostIds>(), 132);
        assert_eq!(size_of::<Ja2PostScan>(), 8);
        assert_eq!(size_of::<Ja2PostInput>(), 532);
        assert_eq!(size_of::<Ja2PostHeader>(), 528);
        let s = scan(
            Ja2PostIds {
                ids: [-2; 32],
                count: 1,
            },
            -2,
            -4,
        );
        assert_eq!((s.highest, s.found), (0, 0));
        let h = header(Ja2PostInput {
            subject: [0; 128],
            highest: 1,
            offset: -1,
            length: 2,
            date: -1,
            nonempty: 9,
            read: 255,
        });
        assert_eq!(
            (h.id, h.date, h.offset, h.length, h.read, h.fresh),
            (2, u32::MAX, u16::MAX, 2, 255, 1)
        );
        assert_eq!(remove(0, 2, 3, 4, 255), 23);
        assert_eq!(remove(0, 2, 0, 4, 255), 1);
    }
}
