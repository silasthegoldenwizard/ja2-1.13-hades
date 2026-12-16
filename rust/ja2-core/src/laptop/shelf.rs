//! Geordnete Ablage zusätzlicher Mod-Dokumente.

/// Dokumentdeskriptor mit unveränderten Rohdaten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: [i32; 17],
    pub path: [u8; 129],
    pub at_init: u8,
    pub font: u8,
    pub color: u8,
    pub background: u8,
    pub code: u8,
}

/// Die Ablage bewahrt die Einfügereihenfolge und doppelte Codes.
#[derive(Default)]
pub struct Shelf {
    entries: Vec<Entry>,
}

impl Shelf {
    /// Erstellt eine leere Ablage ohne Allokation.
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Gibt die neue Anzahl zurück, bei Ablehnung oder Speicherfehler null.
    pub fn push(&mut self, entry: Entry) -> u64 {
        if !(100..=199).contains(&entry.code)
            || entry.name[0] == 0
            || entry.name[16] != 0
            || entry.path[128] != 0
            || entry.font > 25
            || self.entries.try_reserve(1).is_err()
        {
            return 0;
        }
        self.entries.push(entry);
        self.entries.len() as u64
    }

    /// Liefert den ersten Eintrag mit diesem Code.
    pub fn find(&self, code: u8) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.code == code)
    }

    /// Sucht ab `start` (inklusiv) und liefert Folgecursor und Code.
    pub fn initial(&self, start: u64) -> Option<(u64, u8)> {
        let offset = usize::try_from(start).ok()?;
        self.entries
            .get(offset..)?
            .iter()
            .enumerate()
            .find_map(|(index, entry)| {
                (entry.at_init != 0).then_some((start + index as u64 + 1, entry.code))
            })
    }

    /// Gibt den Speicher frei und liefert die bisherige Anzahl.
    pub fn clear(&mut self) -> u64 {
        std::mem::take(&mut self.entries).len() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, Shelf};

    fn item(code: u8) -> Entry {
        let mut name = [0; 17];
        name[0] = -1;
        name[15] = 42;
        let mut path = [0; 129];
        path[127] = 255;
        Entry {
            name,
            path,
            at_init: 0,
            font: 25,
            color: 255,
            background: 7,
            code,
        }
    }

    #[test]
    fn duplicate_first_and_raw_tails() {
        let mut shelf = Shelf::new();
        let first = item(100);
        let second = Entry {
            at_init: 255,
            font: 0,
            color: 3,
            ..first
        };
        assert_eq!(shelf.push(first), 1);
        assert_eq!(shelf.push(second), 2);
        assert_eq!(shelf.find(100), Some(&first));
        assert_eq!(shelf.initial(0), Some((2, 100)));
        assert_eq!(shelf.initial(1), Some((2, 100)));
        assert_eq!(shelf.initial(2), None);
    }

    #[test]
    fn three_hundred_in_order() {
        let mut shelf = Shelf::new();
        for i in 0..300 {
            let mut entry = item(100 + (i % 100) as u8);
            entry.at_init = if i == 0 || i >= 200 { 255 } else { 0 };
            assert_eq!(shelf.push(entry), i + 1);
        }
        assert_eq!(shelf.initial(0), Some((1, 100)));
        let mut cursor = 1;
        for i in 200..300 {
            assert_eq!(shelf.initial(cursor), Some((i + 1, 100 + (i % 100) as u8)));
            cursor = i + 1;
        }
        assert_eq!(shelf.initial(cursor), None);
        assert_eq!(shelf.initial(u64::MAX), None);
    }

    #[test]
    fn malformed_entries_and_reset() {
        let mut shelf = Shelf::new();
        let valid = item(199);
        assert_eq!(shelf.push(valid), 1);
        let mut bad_name = valid;
        bad_name.name[16] = 1;
        let mut bad_path = valid;
        bad_path.path[128] = 1;
        for bad in [
            item(99),
            item(200),
            bad_name,
            bad_path,
            Entry {
                name: [0; 17],
                ..valid
            },
            Entry { font: 26, ..valid },
        ] {
            assert_eq!(shelf.push(bad), 0);
        }
        assert_eq!(shelf.find(199), Some(&valid));
        assert_eq!(shelf.clear(), 1);
        assert_eq!(shelf.entries.capacity(), 0);
        assert_eq!(shelf.find(199), None);
        assert_eq!(shelf.initial(0), None);
        assert_eq!(shelf.clear(), 0);
        assert_eq!(shelf.push(valid), 1);
    }
}
