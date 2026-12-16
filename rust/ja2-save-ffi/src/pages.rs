use ja2_core::save::pages::{Book, Page};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2SavePage {
    pub offset: u32,
    pub write_offset: u32,
    pub last_index: u32,
    pub allowed: u32,
}

impl From<Page> for Ja2SavePage {
    fn from(page: Page) -> Self {
        Self {
            offset: page.offset,
            write_offset: page.write_offset,
            last_index: page.last_index,
            allowed: u32::from(page.allowed),
        }
    }
}

fn book(finance: u8) -> Book {
    if finance == 0 {
        Book::History
    } else {
        Book::Finance
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_history_page(size: u32, page: u32) -> Ja2SavePage {
    Book::History.page(size, page).into()
}

#[no_mangle]
pub extern "C" fn ja2_save_finance_page(size: u32, page: u32) -> Ja2SavePage {
    Book::Finance.page(size, page).into()
}

#[no_mangle]
pub extern "C" fn ja2_save_ledger_count(size: i32, finance: u8) -> u32 {
    book(finance).count(size)
}

#[no_mangle]
pub extern "C" fn ja2_save_ledger_last(count: u32, finance: u8) -> u32 {
    book(finance).last(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn layout() {
        assert_eq!(size_of::<Ja2SavePage>(), 16);
        assert_eq!(align_of::<Ja2SavePage>(), 4);
        assert_eq!(offset_of!(Ja2SavePage, offset), 0);
        assert_eq!(offset_of!(Ja2SavePage, write_offset), 4);
        assert_eq!(offset_of!(Ja2SavePage, last_index), 8);
        assert_eq!(offset_of!(Ja2SavePage, allowed), 12);
    }

    #[test]
    fn page_exports() {
        let history: extern "C" fn(u32, u32) -> Ja2SavePage = ja2_save_history_page;
        let finance: extern "C" fn(u32, u32) -> Ja2SavePage = ja2_save_finance_page;

        assert_eq!([263, 264, 265].map(|n| history(n, 2).allowed), [0, 0, 1]);
        assert_eq!([241, 242, 243].map(|n| finance(n, 2).allowed), [0, 0, 1]);
        assert_eq!(history(265, 2).write_offset, 268);
        assert_eq!(finance(243, 2).write_offset, 242);
        assert_eq!(
            finance(4, u32::MAX),
            Ja2SavePage {
                offset: 4_294_966_824,
                write_offset: 4_294_966_824,
                last_index: 324_829_459,
                allowed: 1,
            }
        );
        assert_eq!(finance(5, u32::MAX).allowed, 0);
        assert_eq!(history(u32::MAX, u32::MAX).offset, 4_294_966_768);
    }

    #[test]
    fn ledger_exports() {
        let count: extern "C" fn(i32, u8) -> u32 = ja2_save_ledger_count;
        let last: extern "C" fn(u32, u8) -> u32 = ja2_save_ledger_last;

        assert_eq!([11, 12, 13].map(|n| count(n, 0)), [0, 1, 1]);
        assert_eq!([14, 15, 16].map(|n| count(n, 255)), [0, 1, 1]);
        assert_eq!(count(-1, 0), 1_431_655_765);
        assert_eq!(count(-1, 255), 1_227_133_513);
        assert_eq!(last(0, 0), 0);
        assert_eq!(last(0, 255), 252_645_135);
        assert_eq!([17, 18, 19].map(|n| last(n, 255)), [0, 1, 1]);
    }
}
