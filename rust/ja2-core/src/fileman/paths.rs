/// Length of the concatenation, excluding any terminator.
pub fn join_len([prefix, name, suffix]: [usize; 3]) -> Option<usize> {
    let len = prefix.checked_add(name)?.checked_add(suffix)?;
    (len <= isize::MAX as usize).then_some(len)
}

pub fn valid_parts(parts: [&[u8]; 3]) -> bool {
    parts.into_iter().all(|part| !part.contains(&0))
}

pub fn extension(stem_len: usize, capacity: usize, attempt: u32) -> Option<([u8; 4], bool)> {
    if stem_len == 0 || stem_len.checked_add(5)? > capacity {
        return None;
    }
    match attempt {
        0 => Some((*b".mp3", false)),
        1 => Some((*b".ogg", false)),
        2 => Some((*b".wav", true)),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub struct Local {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
    pub epoch: i64,
    pub nanos: i64,
}

pub struct Date {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
    pub epoch: i64,
    pub nanos: i32,
}

pub fn date(local: Local) -> Option<Date> {
    if !(-1899..=8099).contains(&local.year) {
        return None;
    }
    Some(Date {
        year: local.year + 1900,
        month: local.month.checked_add(1)?,
        day: local.day,
        hour: local.hour,
        minute: local.minute,
        second: local.second,
        epoch: local.epoch,
        nanos: local.nanos as i32,
    })
}

pub fn entry(size: u64, length: usize, capacity: usize) -> bool {
    u32::try_from(size).is_ok() && length < capacity
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_and_parts() {
        let max = isize::MAX as usize;
        assert_eq!(join_len([0, 0, 0]), Some(0));
        assert_eq!(join_len([1, 2, 3]), Some(6));
        assert_eq!(join_len([max, 0, 0]), Some(max));
        assert_eq!(join_len([max, 1, 0]), None);
        assert_eq!(join_len([usize::MAX, 1, 0]), None);
        assert!(valid_parts([b"/", b"\xff\\\x80", b""]));
        for parts in [
            [b"\0", b"a", b"b"],
            [b"a", b"\0", b"b"],
            [b"a", b"b", b"\0"],
        ] {
            assert!(!valid_parts(parts.map(|part| part.as_slice())));
        }
    }

    #[test]
    fn extensions_and_entry_limits() {
        assert_eq!(extension(1, 6, 0), Some((*b".mp3", false)));
        assert_eq!(extension(1, 6, 1), Some((*b".ogg", false)));
        assert_eq!(extension(1, 6, 2), Some((*b".wav", true)));
        assert_eq!(extension(1, 6, 3), None);
        assert_eq!(extension(0, 5, 0), None);
        assert_eq!(extension(1, 5, 0), None);
        assert_eq!(extension(usize::MAX, usize::MAX, 0), None);

        let max = u64::from(u32::MAX);
        assert!(entry(max, 0, 1));
        assert!(!entry(max + 1, 0, 1));
        assert!(!entry(max, 1, 1));
        assert!(!entry(0, usize::MAX, usize::MAX));
    }

    #[test]
    fn date_conversion() {
        let mut local = Local {
            year: -1899,
            month: -2,
            day: -3,
            hour: 24,
            minute: 61,
            second: 60,
            epoch: i64::MIN,
            nanos: 0x1_ffff_ffff,
        };
        let result = date(local).unwrap();
        assert_eq!((result.year, result.month, result.day), (1, -1, -3));
        assert_eq!((result.hour, result.minute, result.second), (24, 61, 60));
        assert_eq!((result.epoch, result.nanos), (i64::MIN, -1));

        local.year = 8099;
        assert_eq!(date(local).unwrap().year, 9999);
        local.month = i32::MAX;
        assert!(date(local).is_none());
        local.month = 0;
        for year in [-1900, 8100] {
            local.year = year;
            assert!(date(local).is_none());
        }
    }
}
