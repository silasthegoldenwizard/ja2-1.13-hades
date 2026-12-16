//! Postfachregeln ohne Speicheranforderungen.
const ID_LIMIT: i32 = 4000;
const CLEAR_TYPE: u8 = 1;
const UNLINK: u8 = 2;
const LINK_PREV: u8 = 4;
const UPDATE_HEAD: u8 = 8;
const LINK_NEXT: u8 = 16;

/// Liefert Höchstwert und ersten Treffer im aktiven Präfix.
pub fn scan(ids: [i32; 32], count: u32, wanted: i32, highest: i32) -> (i32, i32) {
    let Some(active) = usize::try_from(count).ok().and_then(|n| ids.get(..n)) else {
        return (-1, -1);
    };
    let mut highest = highest.max(0);
    let mut found = -1;
    for (index, &id) in active.iter().enumerate() {
        highest = highest.max(id);
        if wanted != -1 && found == -1 && id == wanted {
            found = index as i32;
        }
    }
    (highest, found)
}

/// Eingabewerte für einen neuen Kopf.
pub struct Input {
    pub subject: [i32; 128],
    pub highest: i32,
    pub offset: i32,
    pub length: i32,
    pub date: i32,
    pub nonempty: bool,
    pub read: u8,
}

/// Die Kennung −1 zeigt eine Ablehnung an.
pub struct Header {
    pub subject: [i32; 128],
    pub id: i32,
    pub date: u32,
    pub offset: u16,
    pub length: u16,
    pub read: u8,
    pub fresh: u8,
}

const REJECTED: Header = Header {
    subject: [0; 128],
    id: -1,
    date: 0,
    offset: 0,
    length: 0,
    read: 0,
    fresh: 0,
};

/// Prüft ID und NUL-Abschluss, ohne die Betreffwörter umzudeuten.
pub fn header(input: Input) -> Header {
    let id = if input.nonempty {
        let Some(id) = input
            .highest
            .max(0)
            .checked_add(1)
            .filter(|&id| id < ID_LIMIT)
        else {
            return REJECTED;
        };
        id
    } else {
        0
    };
    let Some(end) = input.subject.iter().position(|&word| word == 0) else {
        return REJECTED;
    };
    let mut subject = [0; 128];
    subject[..end].copy_from_slice(&input.subject[..end]);
    Header {
        subject,
        id,
        date: input.date as u32,
        offset: input.offset as u16,
        length: input.length as u16,
        read: input.read,
        fresh: 1,
    }
}

/// Bestimmt die Löschaktionen. Zeiger bleiben beim Aufrufer.
pub fn remove(id: i32, nonempty: bool, found: bool, prev: bool, next: bool) -> u8 {
    if !nonempty || !(0..ID_LIMIT).contains(&id) {
        return 0;
    }
    let mut mask = CLEAR_TYPE;
    if found {
        mask |= UNLINK | if prev { LINK_PREV } else { UPDATE_HEAD };
        if next {
            mask |= LINK_NEXT;
        }
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_limits_and_matches() {
        let mut ids = [88; 32];
        ids[..5].copy_from_slice(&[-7, -1, -7, 12, 12]);
        assert_eq!(scan(ids, 5, -7, -9), (12, 0));
        assert_eq!(scan(ids, 5, 12, 20), (20, 3));
        assert_eq!(scan(ids, 5, -1, 0), (12, -1));
        assert_eq!(scan(ids, 5, 88, 0), (12, -1));
        assert_eq!(scan(ids, 32, 88, 0), (88, 5));
        assert_eq!(scan(ids, 0, 88, -5), (0, -1));
        assert_eq!(scan(ids, 33, 88, 99), (-1, -1));
    }

    #[test]
    fn header_bounds_and_conversions() {
        let mut subject = [-7; 128];
        subject[127] = 0;
        let make = |subject, highest, nonempty| {
            header(Input {
                subject,
                highest,
                nonempty,
                offset: -1,
                length: 65_543,
                date: -1,
                read: 255,
            })
        };
        let h = make(subject, 3998, true);
        assert_eq!(h.subject, subject);
        assert_eq!(
            (h.id, h.date, h.offset, h.length),
            (3999, u32::MAX, u16::MAX, 7)
        );
        assert_eq!((h.read, h.fresh), (255, 1));
        subject[1] = 0;
        let h = make(subject, i32::MIN, true);
        assert_eq!((h.id, h.subject[0]), (1, -7));
        assert_eq!(&h.subject[1..], &[0; 127]);
        assert_eq!(make(subject, i32::MAX, false).id, 0);
        for h in [
            make(subject, 3999, true),
            make(subject, i32::MAX, true),
            make([1; 128], 0, false),
        ] {
            assert_eq!(h.id, -1);
            assert_eq!(h.subject, [0; 128]);
            assert_eq!(
                (h.date, h.offset, h.length, h.read, h.fresh),
                (0, 0, 0, 0, 0)
            );
        }
    }

    #[test]
    fn removal_masks() {
        for (prev, next, mask) in [
            (false, false, 11),
            (false, true, 27),
            (true, false, 7),
            (true, true, 23),
        ] {
            assert_eq!(remove(3999, true, true, prev, next), mask);
            assert_eq!(remove(0, true, false, prev, next), 1);
        }
        assert_eq!(remove(0, false, true, true, true), 0);
        for id in [-1, 4000, i32::MAX] {
            assert_eq!(remove(id, true, true, true, true), 0);
        }
    }
}
