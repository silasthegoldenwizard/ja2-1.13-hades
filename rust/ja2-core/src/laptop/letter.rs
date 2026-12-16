use super::folio::{Page, Pages};

#[derive(Default)]
pub struct Letters {
    pages: Pages,
    rows: Vec<[i32; 640]>,
}

impl Letters {
    pub const fn new() -> Self {
        Self {
            pages: Pages::new(),
            rows: Vec::new(),
        }
    }

    pub fn add(&mut self, mut line: [i32; 640]) -> u32 {
        let Some(nul) = line.iter().position(|&unit| unit == 0) else {
            return 0;
        };
        let Some(handle) = insertion_handle(self.rows.len()) else {
            return 0;
        };
        if self.rows.try_reserve(1).is_err() {
            return 0;
        }

        line[nul + 1..].fill(0);
        self.rows.push(line);
        handle
    }

    pub fn read(&self, handle: u32) -> Option<([i32; 640], u32)> {
        let index = usize::try_from(handle.checked_sub(1)?).ok()?;
        let text = *self.rows.get(index)?;
        let next = if index + 1 < self.rows.len() {
            handle + 1
        } else {
            0
        };
        Some((text, next))
    }

    pub fn append_page(&mut self, index: i32, first: u32, last: u32) -> bool {
        self.pages.append(index, first, last, self.rows.len())
    }

    pub fn page(&self, index: i32) -> Page {
        self.pages.get(index)
    }

    pub fn clear(&mut self) -> u32 {
        self.pages.clear();
        let count = self.rows.len() as u32;
        self.rows = Vec::new();
        count
    }
}

fn insertion_handle(len: usize) -> Option<u32> {
    u32::try_from(len).ok()?.checked_add(1)
}

pub fn fits(position: i32, height: u16, limit: i32) -> bool {
    i64::from(position) + i64::from(height) <= i64::from(limit)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Layout {
    pub top: i32,
    pub total: i32,
    pub single: bool,
}

pub fn layout(measured: i32, font: u16, minimum: u16, limit: i32) -> Layout {
    let measured = i64::from(measured.max(0));
    let font = i64::from(font.max(1));
    let minimum = i64::from(minimum);
    let limit = i64::from(limit);

    let top = ((261 - measured) / 2).max(0);
    let height = if measured / font < minimum {
        font * minimum
    } else {
        measured
    };
    let total = height.min(limit) + 10;

    Layout {
        top: top as i32,
        total: total.min(i64::from(i32::MAX)) as i32,
        single: total < limit,
    }
}

pub fn buttons(show: bool, count: i32, current: i32, following: bool) -> u8 {
    if !show || count <= 2 {
        return 0;
    }
    4 | u8::from(current != 0) | (u8::from(following) << 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_tail_and_clear() {
        let mut letters = Letters::new();
        assert_eq!(letters.add([1; 640]), 0);
        assert_eq!(letters.read(0), None);
        assert_eq!(letters.read(1), None);
        assert_eq!(letters.read(u32::MAX), None);

        let mut last_nul = [i32::MIN; 640];
        last_nul[639] = 0;
        assert_eq!(letters.add(last_nul), 1);

        let mut dirty_tail = [i32::MAX; 640];
        dirty_tail[0] = -7;
        dirty_tail[1] = 0;
        assert_eq!(letters.add(dirty_tail), 2);
        let mut clean = [0; 640];
        clean[0] = -7;
        assert_eq!(letters.read(1), Some((last_nul, 2)));
        assert_eq!(letters.read(2), Some((clean, 0)));
        assert_eq!(letters.add([1; 640]), 0);
        assert_eq!(letters.read(2), Some((clean, 0)));

        assert_eq!(letters.clear(), 2);
        assert_eq!(letters.rows.capacity(), 0);
        assert_eq!(letters.read(1), None);
        assert_eq!(letters.clear(), 0);
        assert_eq!(letters.add([0; 640]), 1);
        assert_eq!(letters.read(1), Some(([0; 640], 0)));
    }

    #[test]
    fn copied_row_survives_storage_growth() {
        let mut letters = Letters::new();
        let mut line = [0; 640];
        line[0] = i32::MIN;
        assert_eq!(letters.add(line), 1);
        let snapshot = letters.read(1);
        let capacity = letters.rows.capacity();

        for _ in 0..capacity {
            assert_ne!(letters.add([0; 640]), 0);
        }

        assert!(letters.rows.capacity() > capacity);
        assert_eq!(letters.read(1), Some((line, 2)));
        assert_eq!(snapshot, Some((line, 0)));
    }

    #[test]
    fn handle_limit() {
        if let Ok(max) = usize::try_from(u32::MAX) {
            assert_eq!(insertion_handle(max - 1), Some(u32::MAX));
            assert_eq!(insertion_handle(max), None);
        }
    }

    #[test]
    fn exact_fit_and_layout_boundaries() {
        assert!(fits(-5, 8, 3));
        assert!(!fits(-5, 8, 2));
        assert!(fits(i32::MAX, 0, i32::MAX));
        assert!(!fits(i32::MAX, 1, i32::MAX));

        assert_eq!(
            layout(29, 10, 3, 41),
            Layout {
                top: 116,
                total: 40,
                single: true
            }
        );
        assert_eq!(
            layout(30, 10, 3, 40),
            Layout {
                top: 115,
                total: 40,
                single: false
            }
        );
        assert_eq!(
            layout(31, 10, 3, 100),
            Layout {
                top: 115,
                total: 41,
                single: true
            }
        );
        assert_eq!(
            layout(300, 10, 0, 100),
            Layout {
                top: 0,
                total: 110,
                single: false
            }
        );
        assert_eq!(
            layout(-1, 0, 3, 50),
            Layout {
                top: 130,
                total: 13,
                single: true
            }
        );
        assert_eq!(
            layout(0, u16::MAX, u16::MAX, i32::MAX),
            Layout {
                top: 130,
                total: i32::MAX,
                single: false
            }
        );
        assert_eq!(layout(0, 1, 0, i32::MIN).total, i32::MIN + 10);
    }
}
