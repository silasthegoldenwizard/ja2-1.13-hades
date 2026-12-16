//! Nummerierung, Textpositionen und Mausbereiche der Dokumentenliste.

pub const CHUNK_CAPACITY: usize = 32;

/// Ergebnis der Suche in einem Archivblock.
#[derive(Debug, PartialEq, Eq)]
pub enum Insert {
    Existing(u32),
    Next(u32),
    InvalidCount,
}

/// Sucht nur im belegten Präfix und liefert den ersten Treffer.
pub fn insert(
    code: u8,
    ids: &[u32; CHUNK_CAPACITY],
    codes: &[u8; CHUNK_CAPACITY],
    count: u32,
) -> Insert {
    if count > CHUNK_CAPACITY as u32 {
        return Insert::InvalidCount;
    }
    let n = count as usize;
    if let Some(i) = codes[..n].iter().position(|&stored| stored == code) {
        return Insert::Existing(ids[i]);
    }
    Insert::Next(ids[..n].last().map_or(0, |id| id.wrapping_add(1)))
}

fn origin(x: i32, y: i32, index: u32) -> (i64, i64) {
    (i64::from(x) + 126, i64::from(y) + i64::from(index) * 12)
}

fn signed_coord(value: i64) -> i32 {
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// Liefert links, Grundlinie, Auswahl und Kennung eines ursprünglichen Dokuments.
pub fn row(x: i32, y: i32, index: u32, selected: i32, code: u8) -> (i32, i32, bool, bool) {
    let (left, y) = origin(x, y, index);
    (
        signed_coord(left),
        signed_coord(y + 88),
        u32::try_from(selected) == Ok(index),
        code <= 6,
    )
}

/// Liefert links, oben, rechts und unten als jeweils untere 16 Bit.
pub fn region(x: i32, y: i32, index: u32) -> (u16, u16, u16, u16) {
    let (left, y) = origin(x, y, index);
    let top = y + 90;
    (
        left as u16,
        top as u16,
        (left + 100) as u16,
        (top + 12) as u16,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_match_and_stale_tail() {
        let mut ids = [999; CHUNK_CAPACITY];
        let mut codes = [9; CHUNK_CAPACITY];
        ids[..3].copy_from_slice(&[41, 73, 12]);
        codes[..3].copy_from_slice(&[4, 4, 5]);

        assert_eq!(insert(4, &ids, &codes, 3), Insert::Existing(41));
        assert_eq!(insert(9, &ids, &codes, 3), Insert::Next(13));
        assert_eq!(insert(9, &ids, &codes, 0), Insert::Next(0));
    }

    #[test]
    fn id_wrap_and_invalid_count() {
        let ids = [u32::MAX; CHUNK_CAPACITY];
        let codes = [0; CHUNK_CAPACITY];
        assert_eq!(insert(1, &ids, &codes, 32), Insert::Next(0));
        assert_eq!(insert(0, &ids, &codes, 33), Insert::InvalidCount);
    }

    #[test]
    fn position_at_27() {
        assert_eq!(row(10, 20, 27, 27, 6), (136, 432, true, true));
        assert_eq!(region(10, 20, 27), (136, 434, 236, 446));
    }

    #[test]
    fn extreme_coordinates() {
        assert_eq!(
            row(i32::MAX, i32::MIN, u32::MAX, -1, 7),
            (i32::MAX, i32::MAX, false, false)
        );
        assert_eq!(region(i32::MAX, i32::MIN, u32::MAX), (125, 78, 225, 90));
    }
}
