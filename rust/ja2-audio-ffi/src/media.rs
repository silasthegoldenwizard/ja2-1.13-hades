//! Wertbasierte Schnittstelle der Audio- und Videodecoder.

use ja2_core::media::{self, ReadError, SeekOrigin};

const AVSEEK_SIZE: i32 = 0x10000;
const AVSEEK_FORCE: i32 = 0x20000;

#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub struct Ja2MediaRead {
    pub total: u64,
    pub position: u32,
    pub count: u32,
    pub first: u32,
    pub following: u32,
    pub status: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub struct Ja2MediaSeek {
    pub value: i64,
    pub position: u32,
    pub status: u32,
}

const _: [(); 32] = [(); std::mem::size_of::<Ja2MediaRead>()];
const _: [(); 16] = [(); std::mem::size_of::<Ja2MediaSeek>()];

// Bei Dateien zuerst first auch bei null anwenden und dann following nur bei Bedarf
// Der Aufrufer übernimmt position und total erst nach erfolgreichem Lesen
#[no_mangle]
pub extern "C" fn ja2_audio_media_read(
    size: u32,
    position: u32,
    total: u64,
    requested: i32,
    has_destination: u8,
) -> Ja2MediaRead {
    match media::read(size, position, total, requested, has_destination != 0) {
        Ok(plan) => Ja2MediaRead {
            total: plan.total,
            position: plan.position,
            count: plan.count,
            first: plan.first,
            following: plan.following,
            status: 0,
            reserved: 0,
        },
        Err(error) => Ja2MediaRead {
            total,
            position,
            count: 0,
            first: 0,
            following: 0,
            status: match error {
                ReadError::Invalid => 1,
                ReadError::Eof => 2,
            },
            reserved: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_media_seek(
    size: u32,
    position: u32,
    offset: i64,
    whence: i32,
) -> Ja2MediaSeek {
    if whence & AVSEEK_SIZE != 0 {
        return Ja2MediaSeek {
            value: i64::from(size),
            position,
            status: 2,
        };
    }

    let origin = match whence & !AVSEEK_FORCE {
        0 => Some(SeekOrigin::Start),
        1 => Some(SeekOrigin::Current),
        2 => Some(SeekOrigin::End),
        _ => None,
    };
    match origin.and_then(|origin| media::seek(size, position, offset, origin)) {
        Some(target) => Ja2MediaSeek {
            value: i64::from(target),
            position: target,
            status: 0,
        },
        None => Ja2MediaSeek {
            value: 0,
            position,
            status: 1,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_status_and_destination_conversion() {
        for (requested, destination, status) in [(1, 0, 1), (-1, 1, 1), (1, 1, 2)] {
            assert_eq!(
                ja2_audio_media_read(4, 4, 17, requested, destination),
                Ja2MediaRead {
                    total: 17,
                    position: 4,
                    count: 0,
                    first: 0,
                    following: 0,
                    status,
                    reserved: 0,
                }
            );
        }
        let plan = ja2_audio_media_read(4, 0, 0, 8, u8::MAX);
        assert_eq!((plan.status, plan.count, plan.reserved), (0, 4, 0));
        assert_eq!((plan.first, plan.following), (0, 0));
    }

    #[test]
    fn file_seek_chunks() {
        let limit = i32::MAX as u32;
        for (position, following) in [(limit, 0), (limit + 1, 1), (u32::MAX - 1, limit)] {
            let plan = ja2_audio_media_read(u32::MAX, position, 0, 1, 1);
            assert_eq!(
                (plan.status, plan.first, plan.following),
                (0, limit, following)
            );
        }
    }

    #[test]
    fn size_query_wins_and_force_is_ignored() {
        assert_eq!(
            ja2_audio_media_seek(u32::MAX - 1, u32::MAX, i64::MIN, -1),
            Ja2MediaSeek {
                value: i64::from(u32::MAX - 1),
                position: u32::MAX,
                status: 2,
            }
        );
        for (offset, whence) in [
            (0, AVSEEK_FORCE | 3),
            (0, 0x40000),
            (i64::MIN, 1),
            (i64::MAX, 2),
        ] {
            assert_eq!(
                ja2_audio_media_seek(5, 8, offset, whence),
                Ja2MediaSeek {
                    value: 0,
                    position: 8,
                    status: 1,
                }
            );
        }
        assert_eq!(
            ja2_audio_media_seek(5, 8, -3, AVSEEK_FORCE | 1),
            Ja2MediaSeek {
                value: 5,
                position: 5,
                status: 0,
            }
        );
    }

    #[test]
    fn rewind_preserves_total_and_next_read_wraps() {
        let first = ja2_audio_media_read(6, 0, u64::MAX - 4, 3, 1);
        assert_eq!(
            (first.status, first.position, first.total),
            (0, 3, u64::MAX - 1)
        );
        let rewind = ja2_audio_media_seek(6, first.position, -6, AVSEEK_FORCE | 2);
        assert_eq!((rewind.status, rewind.value, rewind.position), (0, 0, 0));
        let second = ja2_audio_media_read(6, rewind.position, first.total, 8, 1);
        assert_eq!(
            (second.status, second.count, second.position, second.total),
            (0, 6, 6, 4)
        );
        let eof = ja2_audio_media_read(6, second.position, second.total, 1, 1);
        assert_eq!((eof.status, eof.position, eof.total), (2, 6, 4));
    }
}
