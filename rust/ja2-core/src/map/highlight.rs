use super::selection::{Entries, CAPACITY};

#[derive(Clone, Copy)]
pub struct HighlightQuery {
    pub row: i16,
    pub first: u16,
    pub slots: u16,
    pub valid: bool,
    pub hot: i32,
    pub destination: i16,
}

fn marked(marks: &Entries, index: i16) -> bool {
    usize::try_from(index)
        .ok()
        .and_then(|index| marks.get(index))
        .is_some_and(|&value| value != 0)
}

fn legacy_index(first: u16, row: i8) -> i16 {
    (i32::from(first) + i32::from(row)) as i16
}

pub fn highlight(query: HighlightQuery, marks: &Entries) -> bool {
    let HighlightQuery {
        row,
        first,
        slots,
        valid,
        hot,
        destination,
    } = query;

    let Ok(unsigned_row) = u16::try_from(row) else {
        return false;
    };
    let index = usize::from(first) + usize::from(unsigned_row);
    if !valid || unsigned_row >= slots || usize::from(slots) > CAPACITY || index >= CAPACITY {
        return false;
    }

    if (hot != -1 && marked(marks, legacy_index(first, hot as i8)))
        || (destination != -1 && marked(marks, destination))
    {
        marked(marks, legacy_index(first, row as i8))
    } else {
        hot == i32::from(row) || usize::try_from(destination) == Ok(index)
    }
}

fn line_height(font: u16) -> i64 {
    i64::from(font) + 2
}

pub fn refresh(resolution: i32, slots: u16, font: u16, network: bool) -> i16 {
    let height = ((i64::from(slots) + 1) * line_height(font) + 1) as i16;
    let (offline_cap, online_cap) = if (0..2).contains(&resolution) {
        (224, 131)
    } else if resolution < 5 {
        (340, 249)
    } else {
        (510, 415)
    };
    height.min(if network { online_cap } else { offline_cap })
}

pub fn arrow_y(row: i32, y: i32, font: u16) -> i16 {
    (i64::from(y) + i64::from(row) * line_height(font) - 1) as i16
}

pub fn arrow_origin(selected: i16, first: u16, visible: u16) -> u16 {
    let selected = i32::from(selected);
    let visible = i32::from(visible);
    if selected - i32::from(first) >= visible {
        (selected - visible + 1) as u16
    } else {
        first
    }
}

pub fn arrow_row(marked: u8, group: u8, target_group: u8) -> bool {
    marked == 1 || (group != 0 && group == target_group)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_uses_signed_offsets_and_absolute_destination() {
        let mut marks: Entries = [0; CAPACITY];
        marks[129] = 255;
        marks[2] = 2;
        let query = HighlightQuery {
            row: 128,
            first: 130,
            slots: 129,
            valid: true,
            hot: 255,
            destination: -1,
        };
        assert!(highlight(query, &marks));
        assert!(highlight(
            HighlightQuery {
                hot: -1,
                destination: 129,
                ..query
            },
            &marks,
        ));
        assert!(!highlight(
            HighlightQuery {
                row: 0,
                destination: 130,
                ..query
            },
            &marks,
        ));
        assert!(highlight(
            HighlightQuery {
                hot: 128,
                first: 0,
                ..query
            },
            &marks,
        ));
        assert!(!highlight(
            HighlightQuery {
                hot: 384,
                first: 0,
                ..query
            },
            &marks,
        ));
        assert!(highlight(
            HighlightQuery {
                hot: -1,
                destination: 258,
                ..query
            },
            &marks,
        ));
    }

    #[test]
    fn highlight_rejects_invalid_rows() {
        let marks: Entries = [1; CAPACITY];
        let query = HighlightQuery {
            row: 1,
            first: 0,
            slots: 2,
            valid: true,
            hot: 1,
            destination: -1,
        };
        assert!(highlight(query, &marks));
        for invalid in [
            HighlightQuery { row: -1, ..query },
            HighlightQuery { row: 2, ..query },
            HighlightQuery {
                valid: false,
                ..query
            },
            HighlightQuery {
                slots: 261,
                ..query
            },
            HighlightQuery {
                first: 259,
                ..query
            },
            HighlightQuery {
                first: u16::MAX,
                ..query
            },
        ] {
            assert!(!highlight(invalid, &marks));
        }
    }

    #[test]
    fn refresh_caps_after_signed_truncation() {
        for (resolution, offline, online) in [
            (-1, 340, 249),
            (0, 224, 131),
            (1, 224, 131),
            (2, 340, 249),
            (4, 340, 249),
            (5, 510, 415),
        ] {
            assert_eq!(refresh(resolution, 100, 10, false), offline);
            assert_eq!(refresh(resolution, 100, 10, true), online);
        }
        assert_eq!(refresh(0, 127, 254, false), -32767);
        assert_eq!(refresh(5, u16::MAX, u16::MAX, false), 1);
    }

    #[test]
    fn arrow_offset_and_signed_coordinates() {
        assert_eq!(arrow_origin(2, 4, 5), 4);
        assert_eq!(arrow_origin(8, 4, 5), 4);
        assert_eq!(arrow_origin(9, 4, 5), 5);
        assert_eq!(arrow_origin(9, 4, 0), 10);
        assert_eq!(arrow_y(-2, 10, 4), -3);
        assert_eq!(arrow_y(65535, 0, u16::MAX), -2);
        assert_eq!(arrow_y(i32::MIN, i32::MAX, u16::MAX), -2);
    }

    #[test]
    fn arrow_flags_and_nonzero_groups() {
        assert!(arrow_row(1, 0, 0));
        assert!(arrow_row(255, 3, 3));
        assert!(arrow_row(0, 3, 3));
        assert!(!arrow_row(2, 3, 4));
        assert!(!arrow_row(0, 0, 0));
    }
}
