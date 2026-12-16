//! C++ owns the resources and serializes compound operations with its recursive
//! lock. Rust stores metadata only and never invokes backend code.

use ja2_core::fileman::registry::{HasContext, Table};
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

#[repr(C)]
pub struct Ja2FileEntry {
    pub context: *mut c_void,
    pub operations: *const c_void,
    pub write: u8,
    pub last: u8,
}

pub(crate) const EMPTY: Ja2FileEntry = Ja2FileEntry {
    context: ptr::null_mut(),
    operations: ptr::null(),
    write: 0,
    last: 0,
};

/// `AtomicPtr` makes the opaque addresses transferable without integer casts.
/// The mutex provides synchronization. The pointers are never dereferenced.
struct Token {
    context: AtomicPtr<c_void>,
    operations: AtomicPtr<c_void>,
    write: u8,
}

impl HasContext for Token {
    type Context = *mut c_void;

    fn context(&self) -> Self::Context {
        self.context.load(Ordering::Relaxed)
    }
}

impl Token {
    fn entry(&self, last: bool) -> Ja2FileEntry {
        Ja2FileEntry {
            context: self.context(),
            operations: self.operations.load(Ordering::Relaxed).cast_const(),
            write: self.write,
            last: u8::from(last),
        }
    }
}

static REGISTRY: Mutex<Table<Token>> = Mutex::new(Table::new());

fn registry() -> MutexGuard<'static, Table<Token>> {
    REGISTRY.lock().unwrap_or_else(PoisonError::into_inner)
}

pub const JA2_FILE_MISSING: u32 = 0;
pub const JA2_FILE_INSERTED: u32 = 1;
pub const JA2_FILE_DUPLICATE: u32 = 2;
pub const JA2_FILE_NO_MEMORY: u32 = 3;

#[repr(C)]
pub struct Ja2FilePublication {
    pub next: u64,
    pub id: u32,
    pub status: u32,
}

/// Die Tabelle übernimmt nur die Adressen. Beide Objekte gehören weiterhin dem Dateidienst.
#[no_mangle]
pub extern "C" fn ja2_file_publish(
    next: u64,
    context: *mut c_void,
    operations: *const c_void,
    write: u8,
) -> Ja2FilePublication {
    use ja2_core::fileman::opening::{publish, Status};

    let value = if context.is_null() || operations.is_null() {
        None
    } else {
        Some(Token {
            context: AtomicPtr::new(context),
            operations: AtomicPtr::new(operations.cast_mut()),
            write,
        })
    };

    let result = publish(next, value, |id, token| registry().insert(id, token));
    Ja2FilePublication {
        next: result.next,
        id: result.id,
        status: match result.status {
            Status::Missing => JA2_FILE_MISSING,
            Status::Inserted => JA2_FILE_INSERTED,
            Status::Duplicate => JA2_FILE_DUPLICATE,
            Status::NoMemory => JA2_FILE_NO_MEMORY,
        },
    }
}

pub(crate) fn lookup(id: u32) -> Option<Ja2FileEntry> {
    registry().get(id).map(|token| token.entry(false))
}

/// Removes only this handle. `last` reports whether any aliases remain.
#[no_mangle]
pub extern "C" fn ja2_file_remove(id: u32) -> Ja2FileEntry {
    let mut table = registry();
    let Some(token) = table.remove(id) else {
        return EMPTY;
    };
    token.entry(!table.contains_context(token.context()))
}

#[no_mangle]
pub extern "C" fn ja2_file_contains(context: *mut c_void) -> u32 {
    u32::from(registry().contains_context(context))
}

#[no_mangle]
pub extern "C" fn ja2_file_invalidate(context: *mut c_void) -> usize {
    registry().invalidate_context(context)
}

/// Removes the lowest handle and all of its aliases before returning.
#[no_mangle]
pub extern "C" fn ja2_file_pop() -> Ja2FileEntry {
    registry()
        .pop_context()
        .map_or(EMPTY, |token| token.entry(true))
}

#[cfg(test)]
mod abi_integration {
    use super::*;

    fn entry(id: u32) -> Ja2FileEntry {
        lookup(id).unwrap_or(EMPTY)
    }

    fn check(
        entry: Ja2FileEntry,
        context: *mut c_void,
        operations: *const c_void,
        write: u8,
        last: u8,
    ) {
        assert_eq!(entry.context, context);
        assert_eq!(entry.operations, operations);
        assert_eq!(entry.write, write);
        assert_eq!(entry.last, last);
    }

    fn check_empty(entry: Ja2FileEntry) {
        check(entry, ptr::null_mut(), ptr::null(), 0, 0);
    }

    // Keep all global-registry checks in one sequential test.
    #[test]
    fn abi_roundtrip_and_alias_lifecycle() {
        let mut a = 11_u8;
        let mut b = 22_u8;
        let read_ops = 33_u8;
        let write_ops = 44_u8;
        let a = ptr::addr_of_mut!(a).cast::<c_void>();
        let b = ptr::addr_of_mut!(b).cast::<c_void>();
        let read_ops = ptr::addr_of!(read_ops).cast::<c_void>();
        let write_ops = ptr::addr_of!(write_ops).cast::<c_void>();

        check_empty(ja2_file_pop());
        assert_eq!(ja2_file_publish(20, ptr::null_mut(), read_ops, 0).status, 0);
        assert_eq!(ja2_file_publish(20, a, ptr::null(), 0).status, 0);
        check_empty(entry(20));

        assert_eq!(ja2_file_publish(20, a, read_ops, 0).status, 1);
        let duplicate = ja2_file_publish(20, b, write_ops, 1);
        assert_eq!(
            (duplicate.next, duplicate.id, duplicate.status),
            (21, 20, JA2_FILE_DUPLICATE)
        );
        check(entry(20), a, read_ops, 0, 0);
        assert_eq!(ja2_file_publish(2, a, write_ops, 1).status, 1);
        assert_eq!(ja2_file_publish(15, b, read_ops, 0).status, 1);
        check(ja2_file_remove(20), a, read_ops, 0, 0);
        check_empty(ja2_file_remove(20));
        assert_eq!(ja2_file_contains(a), 1);

        assert_eq!(ja2_file_publish(30, a, read_ops, 0).status, 1);
        check(ja2_file_pop(), a, write_ops, 1, 1);
        check_empty(entry(2));
        check_empty(entry(30));
        assert_eq!(ja2_file_contains(a), 0);
        check(ja2_file_remove(15), b, read_ops, 0, 1);

        let wrapped = ja2_file_publish(1u64 << 32, b, read_ops, 0);
        assert_eq!(
            (wrapped.next, wrapped.id, wrapped.status),
            ((1u64 << 32) + 1, 0, JA2_FILE_INSERTED)
        );
        assert_eq!(
            ja2_file_publish(u64::from(u32::MAX), b, write_ops, 1).status,
            1
        );
        assert_eq!(ja2_file_publish(1, a, read_ops, 0).status, 1);
        ja2_file_invalidate(b);
        check_empty(entry(0));
        check_empty(entry(u32::MAX));
        assert_eq!(ja2_file_contains(b), 0);
        check(ja2_file_pop(), a, read_ops, 0, 1);
        check_empty(ja2_file_pop());
    }
}
