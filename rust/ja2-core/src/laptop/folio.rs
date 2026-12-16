//! Seiten einer geöffneten Nachricht. Die Zeilenkennungen beginnen bei eins.
const SLOTS: usize = 100;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Page {
    pub first: u32,
    pub last: u32,
    pub following: bool,
}

pub struct Pages {
    slots: [(u32, u32); SLOTS],
    count: usize,
}

impl Pages {
    pub const fn new() -> Self {
        Self {
            slots: [(0, 0); SLOTS],
            count: 0,
        }
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }

    pub fn append(&mut self, index: i32, first: u32, last: u32, rows: usize) -> bool {
        let Ok(index) = usize::try_from(index) else {
            return false;
        };
        // Der letzte Platz bleibt als Endmarker frei.
        if index != self.count || index >= SLOTS - 1 {
            return false;
        }

        let in_range = |row| usize::try_from(row).is_ok_and(|row| row <= rows);
        if first == 0 || (last != 0 && last < first) || !in_range(first) || !in_range(last) {
            return false;
        }

        // Eine kurze Seite nennt die letzte Zeile, eine volle die erste der Folgeseite.
        self.slots[index] = (first, if last == first { 0 } else { last });
        self.count += 1;
        true
    }

    pub fn get(&self, index: i32) -> Page {
        let Ok(index) = usize::try_from(index) else {
            return Page::default();
        };
        if index >= self.count {
            return Page::default();
        }
        let (first, last) = self.slots[index];
        Page {
            first,
            last,
            following: self.slots[index + 1].0 != 0,
        }
    }
}

impl Default for Pages {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{Page, Pages};

    #[test]
    fn invalid_and_duplicate_appends_leave_pages_unchanged() {
        let mut pages = Pages::default();
        for (index, first, last) in [
            (-1, 1, 0),
            (i32::MAX, 1, 0),
            (1, 1, 0),
            (0, 0, 1),
            (0, 3, 2),
            (0, 5, 0),
            (0, 1, 5),
        ] {
            assert!(!pages.append(index, first, last, 4));
            assert_eq!(pages.get(0), Page::default());
        }
        assert!(!pages.append(0, 0, 0, 0));
        assert!(pages.append(0, 1, 0, 4));
        assert!(!pages.append(0, 2, 0, 4));
        assert!(!pages.append(1, 0, 0, 4));
        assert_eq!(pages.get(0).first, 1);
        assert!(pages.append(1, 4, 4, 4));
        assert_eq!(
            pages.get(0),
            Page {
                first: 1,
                last: 0,
                following: true
            }
        );
        assert_eq!(
            pages.get(1),
            Page {
                first: 4,
                last: 0,
                following: false
            }
        );
    }

    #[test]
    fn short_page_keeps_last_without_requiring_adjacency() {
        let mut pages = Pages::new();
        assert!(pages.append(0, 2, 4, 12));
        assert_eq!(
            pages.get(0),
            Page {
                first: 2,
                last: 4,
                following: false
            }
        );
        assert_eq!(pages.get(1), Page::default());
        assert!(pages.append(1, 9, 0, 12));
        assert_eq!(
            pages.get(0),
            Page {
                first: 2,
                last: 4,
                following: true
            }
        );
    }

    #[test]
    fn capacity_marker_and_clear() {
        let mut pages = Pages::new();
        for index in 0..99 {
            assert!(pages.append(index, 1, 2, 2));
        }
        assert!(!pages.append(99, 1, 2, 2));
        for index in 0..99 {
            assert_eq!(
                pages.get(index),
                Page {
                    first: 1,
                    last: 2,
                    following: index < 98
                }
            );
        }
        for index in [i32::MIN, -1, 99, 100, i32::MAX] {
            assert_eq!(pages.get(index), Page::default());
        }
        pages.clear();
        for index in 0..100 {
            assert_eq!(pages.get(index), Page::default());
        }
        assert!(pages.append(0, 1, 0, 1));
        assert!(!pages.get(0).following);
    }
}
