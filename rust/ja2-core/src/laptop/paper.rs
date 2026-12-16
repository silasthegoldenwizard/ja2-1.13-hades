#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Phase(u16);

impl From<u16> for Phase {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

impl From<Phase> for u16 {
    fn from(value: Phase) -> Self {
        value.0
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Cursor {
    pub page: i32,
    pub row: i32,
    pub y: i32,
    pub width: u16,
    pub phase: Phase,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fit {
    Strict,
    Inclusive,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeightMode {
    Cutoff,
    Before,
    Advance,
}

fn saturate(value: i64) -> i32 {
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

pub fn adjust(mut cursor: Cursor, record: i32, width: i32, delta: i32, limit: i32) -> Cursor {
    if cursor.phase.0 != 0 || record != cursor.row {
        return cursor;
    }

    cursor.width = width as u16;
    // Der Grenzwert als Delta setzt die Position nur abseits des Seitenanfangs.
    if delta == limit {
        if cursor.y != 0 {
            cursor.y = limit;
        }
    } else {
        cursor.y = saturate(i64::from(cursor.y) + i64::from(delta));
    }
    cursor
}

pub fn measure(mut cursor: Cursor, height: u16, limit: i32, base: u16, fit: Fit) -> Cursor {
    let end = i64::from(cursor.y) + i64::from(height);
    let limit = i64::from(limit);

    if cursor.phase.0 != 0 {
        // Der zweite Messwert zählt auch dann, wenn er nicht mehr auf die Seite passt.
        cursor.y = saturate(end);
        cursor.row = saturate(i64::from(cursor.row) + 1);
    } else {
        let fits = match fit {
            Fit::Strict => end < limit,
            Fit::Inclusive => end <= limit,
        };
        if fits {
            cursor.phase = Phase(1);
            return cursor;
        }
        cursor.page = saturate(i64::from(cursor.page) + 1);
        cursor.y = 0;
    }

    cursor.width = base;
    cursor.phase = Phase::default();
    cursor
}

pub fn height(mode: HeightMode, at: i32, size: i32, page: i32, height: u16) -> i32 {
    let at = i64::from(at);
    let end = at + i64::from(height);
    let size = i64::from(size);
    let page = i64::from(page);

    match mode {
        HeightMode::Cutoff => i32::from(end >= (page + 1) * size),
        HeightMode::Before => {
            let boundary = page * size;
            i32::from(end <= boundary && at <= boundary)
        }
        HeightMode::Advance => saturate(end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_break_retry_and_commit() {
        let base = 80;
        let start = Cursor {
            width: base,
            ..Cursor::default()
        };
        assert_eq!(adjust(start, 1, 17, 4, 10), start);

        let cursor = adjust(start, 0, -2, -3, 10);
        assert_eq!((cursor.y, cursor.width), (-3, u16::MAX - 1));
        let cursor = adjust(cursor, 0, 65_539, 4, 10);
        assert_eq!((cursor.y, cursor.width), (1, 3));

        let cursor = measure(cursor, 9, 10, base, Fit::Strict);
        assert_eq!(cursor, Cursor { page: 1, ..start });

        let cursor = adjust(cursor, 0, 23, 10, 10);
        assert_eq!((cursor.y, cursor.width), (0, 23));
        let pending = measure(cursor, 9, 10, base, Fit::Strict);
        assert_eq!(
            pending,
            Cursor {
                phase: Phase(1),
                ..cursor
            }
        );
        assert_eq!(adjust(pending, 0, 90, -4, 10), pending);

        let cursor = measure(pending, 12, 10, base, Fit::Strict);
        assert_eq!(
            cursor,
            Cursor {
                page: 1,
                row: 1,
                y: 12,
                ..start
            }
        );
        let cursor = adjust(cursor, 1, 55, 10, 10);
        assert_eq!((cursor.y, cursor.width), (10, 55));
    }

    #[test]
    fn inclusive_exact_fit_keeps_dirty_width_until_second_measurement() {
        let cursor = Cursor {
            y: -2,
            width: 7,
            ..Cursor::default()
        };
        let pending = measure(cursor, 2, 0, 80, Fit::Inclusive);
        assert_eq!(
            pending,
            Cursor {
                phase: Phase(1),
                ..cursor
            }
        );
        assert_eq!(
            measure(pending, 1, 0, 80, Fit::Inclusive),
            Cursor {
                row: 1,
                y: -1,
                width: 80,
                ..Cursor::default()
            }
        );
    }

    #[test]
    fn cursor_arithmetic_saturates_after_wide_calculation() {
        let cursor = Cursor {
            page: i32::MAX,
            row: i32::MAX,
            y: i32::MAX,
            ..Cursor::default()
        };
        let broken = measure(cursor, 1, i32::MAX, 80, Fit::Inclusive);
        assert_eq!((broken.page, broken.row, broken.y), (i32::MAX, i32::MAX, 0));

        let pending = Cursor {
            phase: Phase(9),
            ..cursor
        };
        let committed = measure(pending, 1, 0, 80, Fit::Strict);
        assert_eq!((committed.row, committed.y), (i32::MAX, i32::MAX));

        let low = Cursor {
            y: i32::MIN,
            ..Cursor::default()
        };
        assert_eq!(adjust(low, 0, 0, -1, 0).y, i32::MIN);
        assert_eq!(adjust(cursor, i32::MAX, 0, 1, 0).y, i32::MAX);
    }

    #[test]
    fn height_boundaries_are_signed_and_wide() {
        assert_eq!(height(HeightMode::Cutoff, -9, 4, -2, 5), 1);
        assert_eq!(height(HeightMode::Cutoff, -9, 4, -2, 4), 0);
        assert_eq!(height(HeightMode::Before, -9, 4, -2, 1), 1);
        assert_eq!(height(HeightMode::Before, -9, 4, -2, 2), 0);
        assert_eq!(
            height(HeightMode::Cutoff, i32::MAX, i32::MAX, i32::MAX, 1),
            0
        );
        assert_eq!(height(HeightMode::Advance, i32::MAX, 0, 0, 1), i32::MAX);
        assert_eq!(height(HeightMode::Advance, -2, 0, 0, 1), -1);
    }
}
