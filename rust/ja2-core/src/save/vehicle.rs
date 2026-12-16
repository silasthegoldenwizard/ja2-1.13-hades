pub type Seats = [Option<u8>; 10];

const EMPTY: u8 = 200;

pub struct GroupCounts {
    pub stored: u8,
    pub create: u8,
}

pub fn encode(seats: Seats) -> [u8; 10] {
    seats.map(|profile| profile.unwrap_or(EMPTY))
}

pub fn decode(codes: [u8; 10], high: u16, version: u32) -> Seats {
    let sentinel = if version < 86 { 0 } else { EMPTY };
    core::array::from_fn(|k| {
        let code = codes[k];
        (code != sentinel || high & (1 << k) != 0).then_some(code)
    })
}

pub fn valid_count(count: u8) -> bool {
    count <= 10
}

pub fn slot(flag: u8) -> Option<bool> {
    match flag {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

pub fn groups(legacy: bool) -> GroupCounts {
    if legacy {
        GroupCounts {
            stored: 5,
            create: 5,
        }
    } else {
        GroupCounts {
            stored: 10,
            create: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_all_masks() {
        let profiles = [0, 200, 255, 1, 2, 3, 4, 5, 6, 7];
        for mask in 0_u16..1024 {
            let seats = core::array::from_fn(|k| (mask & (1 << k) != 0).then_some(profiles[k]));
            for (k, code) in encode(seats).into_iter().enumerate() {
                assert_eq!(
                    code,
                    if mask & (1 << k) == 0 {
                        200
                    } else {
                        profiles[k]
                    }
                );
            }
        }
    }

    #[test]
    fn decode_all_masks_at_version_boundaries() {
        for (version, sentinel, other) in
            [(0, 0, 200), (85, 0, 200), (86, 200, 0), (u32::MAX, 200, 0)]
        {
            for mask in 0_u16..1024 {
                let expected = core::array::from_fn(|k| (mask & (1 << k) != 0).then_some(sentinel));
                for high in [mask, mask | 0xfc00] {
                    assert_eq!(decode([sentinel; 10], high, version), expected);
                    assert_eq!(decode([other; 10], high, version), [Some(other); 10]);
                }
            }
        }
    }

    #[test]
    fn all_profile_bytes() {
        for profile in 0..=u8::MAX {
            let seats = [Some(profile); 10];
            let codes = encode(seats);
            assert_eq!(codes, [profile; 10]);
            assert_eq!(decode(codes, 0x03ff, 85), seats);
            assert_eq!(decode(codes, 0x03ff, 86), seats);
        }
    }

    #[test]
    fn all_header_bytes() {
        for byte in 0..=u8::MAX {
            assert_eq!(valid_count(byte), (0..=10).contains(&byte));
            assert_eq!(
                slot(byte),
                [Some(false), Some(true)]
                    .get(usize::from(byte))
                    .copied()
                    .flatten()
            );
            let counts = groups(byte != 0);
            assert_eq!(
                (counts.stored, counts.create),
                if byte == 0 { (10, 0) } else { (5, 5) }
            );
        }
    }
}
