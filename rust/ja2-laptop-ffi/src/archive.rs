//! C-Schnittstelle für die Archivregeln.

use ja2_core::laptop::archive;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Ja2ArchiveBlock {
    pub ids: [u32; 32],
    pub codes: [u8; 32],
    pub count: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Ja2ArchiveInsert {
    pub found: u32,
    pub id: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Ja2ArchiveRow {
    pub left: i32,
    pub baseline: i32,
    pub highlight: u8,
    pub vanilla: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Ja2ArchiveRegion {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
}

/// Liefert 0 für eine freie Position, 1 für einen Treffer und 2 bei ungültiger Größe.
#[no_mangle]
pub extern "C" fn ja2_laptop_archive_insert(code: u8, block: Ja2ArchiveBlock) -> Ja2ArchiveInsert {
    match archive::insert(code, &block.ids, &block.codes, block.count) {
        archive::Insert::Existing(id) => Ja2ArchiveInsert { found: 1, id },
        archive::Insert::Next(id) => Ja2ArchiveInsert { found: 0, id },
        archive::Insert::InvalidCount => Ja2ArchiveInsert { found: 2, id: 0 },
    }
}

/// Berechnet Textposition und Darstellungsmerkmale.
#[no_mangle]
pub extern "C" fn ja2_laptop_archive_row(
    x: i32,
    y: i32,
    index: u32,
    selected: i32,
    code: u8,
) -> Ja2ArchiveRow {
    let (left, baseline, highlight, vanilla) = archive::row(x, y, index, selected, code);
    Ja2ArchiveRow {
        left,
        baseline,
        highlight: u8::from(highlight),
        vanilla: u8::from(vanilla),
    }
}

/// Berechnet die Ecken der Mausregion.
#[no_mangle]
pub extern "C" fn ja2_laptop_archive_region(x: i32, y: i32, index: u32) -> Ja2ArchiveRegion {
    let (left, top, right, bottom) = archive::region(x, y, index);
    Ja2ArchiveRegion {
        left,
        top,
        right,
        bottom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_statuses_by_value() {
        let call: extern "C" fn(u8, Ja2ArchiveBlock) -> Ja2ArchiveInsert =
            ja2_laptop_archive_insert;
        let mut block = Ja2ArchiveBlock {
            ids: [42; 32],
            codes: [6; 32],
            count: 1,
        };
        let hit = call(6, block);
        let miss = call(7, block);
        block.count = 33;
        let invalid = call(6, block);
        assert_eq!((hit.found, hit.id), (1, 42));
        assert_eq!((miss.found, miss.id), (0, 43));
        assert_eq!((invalid.found, invalid.id), (2, 0));
    }

    #[test]
    fn row_and_region_by_value() {
        let row = ja2_laptop_archive_row(10, 20, 27, 27, 7);
        assert_eq!(
            (row.left, row.baseline, row.highlight, row.vanilla),
            (136, 432, 1, 0)
        );
        let region = ja2_laptop_archive_region(10, 20, 27);
        assert_eq!(
            (region.left, region.top, region.right, region.bottom),
            (136, 434, 236, 446)
        );
    }
}
