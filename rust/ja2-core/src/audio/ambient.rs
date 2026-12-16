//! Binäre Umgebungsklänge und ihre Zeitfenster in Spielminuten.

use crate::daylight::{DAWN_START, DAY_START, DUSK_START, NIGHT_START};

const PREFIX: &[u8; 8] = b"AMBIENT\\";

pub const FILE_PATH_SIZE: usize = 16;
pub const RECORD_SIZE: usize = 116;
pub const FILENAME_SIZE: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmbientRecord {
    pub min_time: u32,
    pub max_time: u32,
    pub category: u8,
    pub filename: [u8; FILENAME_SIZE],
    pub padding: [u8; 3],
    pub volume: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmbientPeriod {
    pub start: u32,
    pub length: u32,
}

/// Liefert den .BAD-Pfad als nullterminiertes, mit Nullen aufgefülltes Bytefeld.
pub fn file_path(id: u8) -> [u8; FILE_PATH_SIZE] {
    let digits = [b'0' + id / 100, b'0' + id / 10 % 10, b'0' + id % 10];
    let number = match id {
        0..=9 => &digits[2..],
        10..=99 => &digits[1..],
        _ => &digits[..],
    };
    let mut path = [0; FILE_PATH_SIZE];
    let end = PREFIX.len() + number.len();
    path[..PREFIX.len()].copy_from_slice(PREFIX);
    path[PREFIX.len()..end].copy_from_slice(number);
    path[end..end + 4].copy_from_slice(b".bad");
    path
}

/// Dekodiert genau einen vollständigen Datensatz. Der Name muss samt
/// Verzeichnispräfix und NUL in das ursprüngliche Namensfeld passen.
pub fn decode_record(raw: &[u8]) -> Option<AmbientRecord> {
    let raw: &[u8; RECORD_SIZE] = raw.try_into().ok()?;
    let mut filename: [u8; FILENAME_SIZE] = raw[9..109].try_into().ok()?;
    let name_len = filename.iter().position(|&byte| byte == 0)?;
    if PREFIX.len() + name_len >= filename.len() {
        return None;
    }

    // Auch nach dem Voranstellen des Verzeichnisses bleiben die Bytes
    // hinter dem neuen NUL aus der Datei erhalten.
    filename.copy_within(..=name_len, PREFIX.len());
    filename[..PREFIX.len()].copy_from_slice(PREFIX);

    Some(AmbientRecord {
        min_time: u32::from_le_bytes(raw[..4].try_into().ok()?),
        max_time: u32::from_le_bytes(raw[4..8].try_into().ok()?),
        category: raw[8],
        filename,
        padding: raw[109..112].try_into().ok()?,
        volume: u32::from_le_bytes(raw[112..].try_into().ok()?),
    })
}

const MINUTES_PER_DAY: u32 = 24 * 60;

/// Liefert Beginn und Dauer in Minuten. Die Nacht reicht über Mitternacht.
pub fn period(category: u8) -> Option<AmbientPeriod> {
    let (start, end) = match category {
        0 => (DAWN_START, DAY_START),
        1 => (DAY_START, DUSK_START),
        2 => (DUSK_START, NIGHT_START),
        3 => (NIGHT_START, MINUTES_PER_DAY + DAWN_START),
        _ => return None,
    };
    Some(AmbientPeriod {
        start,
        length: end - start,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_cover_every_id() {
        for id in u8::MIN..=u8::MAX {
            let path = file_path(id);
            let expected = format!("AMBIENT\\{id}.bad");
            assert_eq!(&path[..expected.len()], expected.as_bytes());
            assert!(path[expected.len()..].iter().all(|&byte| byte == 0));
        }
    }

    #[test]
    fn periods_cover_every_category() {
        let expected = [(407, 18), (425, 832), (1257, 18), (1275, 572)];
        for category in u8::MIN..=u8::MAX {
            assert_eq!(
                period(category).map(|value| (value.start, value.length)),
                expected.get(usize::from(category)).copied()
            );
        }
    }

    #[test]
    fn record_preserves_binary_values_tail_and_padding() {
        let mut wire = [0xA5; RECORD_SIZE];
        wire[..4].copy_from_slice(&[0x78, 0x56, 0x34, 0xF2]);
        wire[4..8].copy_from_slice(&[3, 2, 1, 0]);
        wire[8] = 0xFE;
        wire[9..13].copy_from_slice(&[0xFF, b'/', 0x80, 0]);
        wire[21..25].copy_from_slice(&[0xE9, 0, 0x81, 0x7F]);
        wire[109..112].copy_from_slice(&[0xAB, 0, 0xCD]);
        wire[112..].copy_from_slice(&[0xEF, 0xCD, 0xAB, 0x89]);

        let record = decode_record(&wire).unwrap();
        assert_eq!(record.min_time, 0xF234_5678);
        assert_eq!(record.max_time, 0x0001_0203);
        assert_eq!(record.category, 0xFE);
        assert_eq!(&record.filename[..12], b"AMBIENT\\\xFF/\x80\0");
        assert_eq!(&record.filename[12..], &wire[21..109]);
        assert_eq!(record.padding, [0xAB, 0, 0xCD]);
        assert_eq!(record.volume, 0x89AB_CDEF);
    }

    #[test]
    fn record_checks_filename_bounds() {
        let mut wire = [b'x'; RECORD_SIZE];
        assert_eq!(decode_record(&wire), None);

        for length in [92, 99] {
            wire[9 + length] = 0;
            assert_eq!(decode_record(&wire), None);
            wire[9 + length] = b'x';
        }

        wire[9 + 91] = 0;
        let record = decode_record(&wire).unwrap();
        assert_eq!(&record.filename[..8], b"AMBIENT\\");
        assert_eq!(&record.filename[8..99], &[b'x'; 91]);
        assert_eq!(record.filename[99], 0);

        wire[9] = 0;
        let record = decode_record(&wire).unwrap();
        assert_eq!(&record.filename[..9], b"AMBIENT\\\0");
        assert_eq!(&record.filename[9..], &wire[18..109]);
    }

    #[test]
    fn record_requires_exact_wire_size() {
        let wire = [0; RECORD_SIZE + 1];
        for size in 0..RECORD_SIZE {
            assert_eq!(decode_record(&wire[..size]), None);
        }
        assert!(decode_record(&wire[..RECORD_SIZE]).is_some());
        assert_eq!(decode_record(&wire), None);
    }
}
