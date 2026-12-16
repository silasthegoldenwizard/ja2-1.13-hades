use ja2_core::laptop::document;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[repr(C)]
pub struct Ja2DocumentBlock {
    pub units: [i32; 256],
    pub len: u32,
    pub more: u32,
}

static DOCUMENT: Mutex<document::Document> = Mutex::new(document::Document::new());

fn lock_document() -> MutexGuard<'static, document::Document> {
    DOCUMENT.lock().unwrap_or_else(PoisonError::into_inner)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_document_add(block: Ja2DocumentBlock) -> u32 {
    let more = match block.more {
        0 => false,
        1 => true,
        _ => return 0,
    };
    let Some(units) = usize::try_from(block.len)
        .ok()
        .and_then(|len| block.units.get(..len))
    else {
        return 0;
    };
    lock_document().add(units, more)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_document_read(handle: u32, offset: u64) -> Ja2DocumentBlock {
    match lock_document().read(handle, offset) {
        Some(document::ReadBlock { units, len, more }) => Ja2DocumentBlock { units, len, more },
        None => Ja2DocumentBlock {
            units: [0; 256],
            len: u32::MAX,
            more: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_document_clear() -> u32 {
    lock_document().clear()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_document_head() -> u32 {
    lock_document().head()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_document_next(handle: u32) -> u32 {
    lock_document().next(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_document_lifecycle() {
        ja2_laptop_document_clear();
        let add = |units, len, more| ja2_laptop_document_add(Ja2DocumentBlock { units, len, more });

        assert_eq!(add([-7; 256], 256, 1), 1);
        assert_eq!(ja2_laptop_document_head(), 0);
        let missing = ja2_laptop_document_read(1, 0);
        assert_eq!((missing.len, missing.more), (u32::MAX, 0));
        assert_eq!(missing.units, [0; 256]);

        assert_eq!(add([1; 256], 256, 2), 0);
        assert_eq!(add([1; 256], 257, 0), 0);
        assert_eq!(add([0; 256], 1, 0), 0);
        let mut tail = [0; 256];
        tail[0] = i32::MIN;
        tail[255] = 17;
        assert_eq!(add(tail, 1, 0), 1);
        assert_eq!(add([0; 256], 0, 0), 2);

        assert_eq!(ja2_laptop_document_head(), 1);
        assert_eq!(ja2_laptop_document_next(1), 2);
        assert_eq!(ja2_laptop_document_next(2), 0);
        let first = ja2_laptop_document_read(1, 0);
        assert_eq!((first.len, first.more, first.units), (256, 1, [-7; 256]));
        let last = ja2_laptop_document_read(1, 256);
        tail[255] = 0;
        assert_eq!((last.len, last.more, last.units), (1, 0, tail));

        assert_eq!(ja2_laptop_document_clear(), 2);
        assert_eq!(ja2_laptop_document_head(), 0);
        assert_eq!(ja2_laptop_document_read(1, 0).len, u32::MAX);
    }
}
