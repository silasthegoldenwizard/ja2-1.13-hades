use ja2_core::laptop::inbox::{Inbox, Step, EMPTY_ID, PAGE_SIZE};
use std::sync::{Mutex, MutexGuard, PoisonError};

static INBOX: Mutex<Inbox> = Mutex::new(Inbox::new());

#[repr(C)]
pub struct Ja2InboxPage {
    pub ids: [i32; 18],
    pub index: i32,
}

fn inbox() -> MutexGuard<'static, Inbox> {
    INBOX.lock().unwrap_or_else(PoisonError::into_inner)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_inbox_clear() -> i32 {
    inbox().clear();
    -1
}

#[no_mangle]
pub extern "C" fn ja2_laptop_inbox_add(id: i32) -> i32 {
    inbox().add(id).unwrap_or(-2)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_inbox_page(current: i32, hit: u8) -> Ja2InboxPage {
    match inbox().page(current, hit != 0) {
        Some((index, ids)) => Ja2InboxPage { ids, index },
        None => Ja2InboxPage {
            ids: [EMPTY_ID; PAGE_SIZE],
            index: -1,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_inbox_step(current: i32, op: u8) -> i32 {
    let step = match op {
        0 => Step::Clamp,
        1 => Step::Next,
        2 => Step::Previous,
        _ => Step::Stay,
    };
    inbox().step(current, step)
}

#[cfg(test)]
mod tests {
    use super::{
        ja2_laptop_inbox_add, ja2_laptop_inbox_clear, ja2_laptop_inbox_page, ja2_laptop_inbox_step,
    };

    #[test]
    fn abi_inbox_lifecycle() {
        assert_eq!(ja2_laptop_inbox_clear(), -1);
        let empty = ja2_laptop_inbox_page(i32::MAX, 255);
        assert_eq!(empty.index, -1);
        assert_eq!(empty.ids, [-1; 18]);
        assert_eq!(ja2_laptop_inbox_step(i32::MAX, 0), -1);
        assert_eq!(ja2_laptop_inbox_step(-2, 1), -1);

        assert_eq!(ja2_laptop_inbox_add(-1), 0);
        assert_eq!(ja2_laptop_inbox_page(0, 0).ids, [-1; 18]);
        for id in 0..18 {
            assert_eq!(ja2_laptop_inbox_add(id), 0);
        }
        assert_eq!(ja2_laptop_inbox_add(-1), 1);
        assert_eq!(ja2_laptop_inbox_page(1, 0).ids, [-1; 18]);
        assert_eq!(ja2_laptop_inbox_add(i32::MIN), 1);
        assert_eq!(ja2_laptop_inbox_add(i32::MAX), 1);

        let first = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];
        let mut last = [-1; 18];
        last[0] = i32::MIN;
        last[1] = i32::MAX;
        let display = ja2_laptop_inbox_page(i32::MAX, 0);
        assert_eq!(display.index, 0);
        assert_eq!(display.ids, first);
        let mouse = ja2_laptop_inbox_page(i32::MIN, 255);
        assert_eq!(mouse.index, 1);
        assert_eq!(mouse.ids, last);
        assert_eq!(ja2_laptop_inbox_page(0, 255).ids, first);
        assert_eq!(ja2_laptop_inbox_page(1, 0).index, 1);

        assert_eq!(ja2_laptop_inbox_step(i32::MAX, 0), 1);
        assert_eq!(ja2_laptop_inbox_step(i32::MIN, 0), i32::MIN);
        assert_eq!(ja2_laptop_inbox_step(0, 1), 1);
        assert_eq!(ja2_laptop_inbox_step(i32::MAX, 1), i32::MAX);
        assert_eq!(ja2_laptop_inbox_step(i32::MAX, 2), i32::MAX - 1);
        assert_eq!(ja2_laptop_inbox_step(i32::MIN, 2), i32::MIN);
        assert_eq!(ja2_laptop_inbox_step(1, 255), 1);

        assert_eq!(ja2_laptop_inbox_clear(), -1);
        let cleared = ja2_laptop_inbox_page(1, 0);
        assert_eq!(cleared.index, -1);
        assert_eq!(cleared.ids, [-1; 18]);
        assert_eq!(ja2_laptop_inbox_add(-8), 0);
        let reused = ja2_laptop_inbox_page(1, 1);
        let mut expected = [-1; 18];
        expected[0] = -8;
        assert_eq!(reused.index, 0);
        assert_eq!(reused.ids, expected);
        assert_eq!(mouse.ids, last);
        assert_eq!(ja2_laptop_inbox_clear(), -1);
    }
}
