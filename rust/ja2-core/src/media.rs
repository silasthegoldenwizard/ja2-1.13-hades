//! Positions- und Leseplanung der Medienquellen.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadPlan {
    pub total: u64,
    pub position: u32,
    pub count: u32,
    pub first: u32,
    pub following: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    Invalid,
    Eof,
}

pub fn read(
    size: u32,
    position: u32,
    total: u64,
    requested: i32,
    has_destination: bool,
) -> Result<ReadPlan, ReadError> {
    if requested <= 0 || !has_destination {
        return Err(ReadError::Invalid);
    }
    if position >= size {
        return Err(ReadError::Eof);
    }

    let count = (requested as u32).min(size - position);
    // Jeder Dateisprung ist auf i32::MAX begrenzt
    let first = position.min(i32::MAX as u32);
    Ok(ReadPlan {
        total: total.wrapping_add(u64::from(count)),
        position: position + count,
        count,
        first,
        following: position - first,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekOrigin {
    Start,
    Current,
    End,
}

pub fn seek(size: u32, position: u32, offset: i64, origin: SeekOrigin) -> Option<u32> {
    let size = i64::from(size);
    let base = match origin {
        SeekOrigin::Start => 0,
        SeekOrigin::Current => i64::from(position),
        SeekOrigin::End => size,
    };
    if offset < -base || offset > size - base {
        return None;
    }
    Some((base + offset) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_checks_destination_and_count_before_eof() {
        assert_eq!(read(0, 1, 9, 1, false), Err(ReadError::Invalid));
        assert_eq!(read(0, 0, 9, i32::MIN, true), Err(ReadError::Invalid));
        assert_eq!(read(0, 0, 9, 0, true), Err(ReadError::Invalid));
        assert_eq!(read(0, 1, 9, 1, true), Err(ReadError::Eof));
    }

    #[test]
    fn read_at_largest_non_eof_position() {
        let limit = i32::MAX as u32;
        assert_eq!(
            read(u32::MAX, u32::MAX - 1, u64::MAX, i32::MAX, true),
            Ok(ReadPlan {
                total: 0,
                position: u32::MAX,
                count: 1,
                first: limit,
                following: limit,
            })
        );
    }

    #[test]
    fn seek_checks_offset_before_adding() {
        for origin in [SeekOrigin::Start, SeekOrigin::Current, SeekOrigin::End] {
            assert_eq!(seek(u32::MAX, u32::MAX, i64::MIN, origin), None);
            assert_eq!(seek(u32::MAX, u32::MAX, i64::MAX, origin), None);
        }
        let size = i64::from(u32::MAX);
        assert_eq!(seek(u32::MAX, 0, size, SeekOrigin::Start), Some(u32::MAX));
        assert_eq!(seek(u32::MAX, 0, -size, SeekOrigin::End), Some(0));
        assert_eq!(seek(5, 8, -3, SeekOrigin::Current), Some(5));
        assert_eq!(seek(5, 8, -8, SeekOrigin::Current), Some(0));
        assert_eq!(seek(5, 8, -2, SeekOrigin::Current), None);
        assert_eq!(seek(5, 8, -9, SeekOrigin::Current), None);
        assert_eq!(seek(5, 8, 0, SeekOrigin::Start), Some(0));
    }
}
