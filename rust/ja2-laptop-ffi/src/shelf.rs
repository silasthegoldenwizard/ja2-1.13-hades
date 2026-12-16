//! C-Schnittstelle zur globalen Dokumentablage.

use ja2_core::laptop::shelf;
use std::sync::{Mutex, MutexGuard, PoisonError};

static SHELF: Mutex<shelf::Shelf> = Mutex::new(shelf::Shelf::new());

fn lock() -> MutexGuard<'static, shelf::Shelf> {
    SHELF.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Dokumentdeskriptor im C-Layout.
#[repr(C)]
pub struct Ja2ShelfItem {
    pub name: [i32; 17],
    pub path: [u8; 129],
    pub at_init: u8,
    pub font: u8,
    pub color: u8,
    pub background: u8,
    pub code: u8,
}

/// Folgecursor und Code sind ohne Treffer beide null.
#[repr(C)]
pub struct Ja2ShelfInitial {
    pub next: u64,
    pub code: u8,
}

/// Fügt einen Deskriptor als Wert ein.
#[no_mangle]
pub extern "C" fn ja2_laptop_shelf_push(item: Ja2ShelfItem) -> u64 {
    lock().push(shelf::Entry {
        name: item.name,
        path: item.path,
        at_init: item.at_init,
        font: item.font,
        color: item.color,
        background: item.background,
        code: item.code,
    })
}

/// Kopiert den ersten Treffer oder liefert einen Nulldeskriptor.
#[no_mangle]
pub extern "C" fn ja2_laptop_shelf_find(code: u8) -> Ja2ShelfItem {
    let entry = lock().find(code).copied();
    match entry {
        Some(e) => Ja2ShelfItem {
            name: e.name,
            path: e.path,
            at_init: e.at_init,
            font: e.font,
            color: e.color,
            background: e.background,
            code: e.code,
        },
        None => Ja2ShelfItem {
            name: [0; 17],
            path: [0; 129],
            at_init: 0,
            font: 0,
            color: 0,
            background: 0,
            code: 0,
        },
    }
}

/// Sucht ab dem angegebenen Cursor.
#[no_mangle]
pub extern "C" fn ja2_laptop_shelf_initial(start: u64) -> Ja2ShelfInitial {
    let result = lock().initial(start);
    let (next, code) = result.unwrap_or((0, 0));
    Ja2ShelfInitial { next, code }
}

/// Leert die globale Ablage und gibt die bisherige Anzahl zurück.
#[no_mangle]
pub extern "C" fn ja2_laptop_shelf_clear() -> u64 {
    let mut old = std::mem::take(&mut *lock());
    old.clear()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_round_trip() {
        ja2_laptop_shelf_clear();
        let mut item = ja2_laptop_shelf_find(100);
        item.name[0] = 1;
        item.path[127] = 42;
        item.code = 100;
        item.at_init = 255;
        let total = ja2_laptop_shelf_push(item);
        let found = ja2_laptop_shelf_find(100);
        let initial = ja2_laptop_shelf_initial(0);
        let cleared = ja2_laptop_shelf_clear();
        assert_eq!(
            (total, found.path[127], initial.next, initial.code, cleared),
            (1, 42, 1, 100, 1)
        );
        assert_eq!(ja2_laptop_shelf_find(100).name, [0; 17]);
    }
}
