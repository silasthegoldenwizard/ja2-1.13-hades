use ja2_core::laptop::paper;

#[repr(C)]
pub struct Ja2PaperCursor {
    pub page: i32,
    pub row: i32,
    pub y: i32,
    pub width: u16,
    pub pending: u16,
}

impl From<Ja2PaperCursor> for paper::Cursor {
    fn from(value: Ja2PaperCursor) -> Self {
        Self {
            page: value.page,
            row: value.row,
            y: value.y,
            width: value.width,
            phase: value.pending.into(),
        }
    }
}

impl From<paper::Cursor> for Ja2PaperCursor {
    fn from(value: paper::Cursor) -> Self {
        Self {
            page: value.page,
            row: value.row,
            y: value.y,
            width: value.width,
            pending: value.phase.into(),
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_paper_adjust(
    cursor: Ja2PaperCursor,
    record: i32,
    width: i32,
    delta: i32,
    limit: i32,
) -> Ja2PaperCursor {
    paper::adjust(cursor.into(), record, width, delta, limit).into()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_paper_measure(
    cursor: Ja2PaperCursor,
    height: u16,
    limit: i32,
    base: u16,
    strict: u8,
) -> Ja2PaperCursor {
    let fit = if strict == 0 {
        paper::Fit::Inclusive
    } else {
        paper::Fit::Strict
    };
    paper::measure(cursor.into(), height, limit, base, fit).into()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_paper_height(
    mode: u8,
    at: i32,
    size: i32,
    page: i32,
    height: u16,
) -> i32 {
    let mode = match mode {
        0 => paper::HeightMode::Cutoff,
        1 => paper::HeightMode::Before,
        2 => paper::HeightMode::Advance,
        _ => return 0,
    };
    paper::height(mode, at, size, page, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_mode_mapping() {
        assert_eq!(ja2_laptop_paper_height(0, 5, 8, 0, 3), 1);
        assert_eq!(ja2_laptop_paper_height(1, 5, 8, 1, 3), 1);
        assert_eq!(ja2_laptop_paper_height(2, 5, 8, 1, 3), 8);
        for mode in [3, u8::MAX] {
            assert_eq!(ja2_laptop_paper_height(mode, 5, 8, 1, 3), 0);
        }
    }

    #[test]
    fn noncanonical_pending_survives_adjust_and_commits() {
        let cursor = Ja2PaperCursor {
            page: 2,
            row: 3,
            y: 4,
            width: 5,
            pending: u16::MAX,
        };
        let cursor = ja2_laptop_paper_adjust(cursor, 3, 6, 7, 8);
        assert_eq!((cursor.y, cursor.width, cursor.pending), (4, 5, u16::MAX));
        let cursor = ja2_laptop_paper_measure(cursor, 9, 8, 80, 2);
        assert_eq!((cursor.page, cursor.row, cursor.y), (2, 4, 13));
        assert_eq!((cursor.width, cursor.pending), (80, 0));
    }
}
