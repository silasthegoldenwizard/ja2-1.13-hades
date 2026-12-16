pub fn slots(version: u32) -> u8 {
    if version < 162 {
        0
    } else {
        30
    }
}

pub fn encode(nodes: u32, group: i16) -> ([u8; 4], [u8; 2]) {
    (nodes.to_le_bytes(), group.to_le_bytes())
}

pub fn count(bytes: [u8; 4]) -> u32 {
    u32::from_le_bytes(bytes)
}

pub fn group(bytes: [u8; 2]) -> Option<i16> {
    let id = i16::from_le_bytes(bytes);
    (-1..=255).contains(&id).then_some(id)
}

pub fn node(sector: u32, speed: u8) -> bool {
    sector < 18 * 18 && speed <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_boundary() {
        for version in 0..162 {
            assert_eq!(slots(version), 0);
        }
        for version in [162, 163, u32::MAX] {
            assert_eq!(slots(version), 30);
        }
    }

    #[test]
    fn counts_and_wire_bytes() {
        for (nodes, bytes) in [
            (0, [0, 0, 0, 0]),
            (0x89ab_cdef, [0xef, 0xcd, 0xab, 0x89]),
            (u32::MAX, [0xff; 4]),
        ] {
            assert_eq!(encode(nodes, -2), (bytes, [0xfe, 0xff]));
            assert_eq!(count(bytes), nodes);
        }
        assert_eq!(encode(0, 0x1234).1, [0x34, 0x12]);
        assert_eq!(group([0xff, 0]), Some(255));
        assert_eq!(group([0, 1]), None);
    }

    #[test]
    fn all_group_ids() {
        for id in i16::MIN..=i16::MAX {
            let expected = match id {
                -1..=255 => Some(id),
                _ => None,
            };
            assert_eq!(group(id.to_le_bytes()), expected);
        }
    }

    #[test]
    fn sectors_and_speeds() {
        for speed in u8::MIN..=u8::MAX {
            for sector in 0..324 {
                assert_eq!(node(sector, speed), matches!(speed, 0 | 1));
            }
            assert!(!node(324, speed));
            assert!(!node(u32::MAX, speed));
        }
    }
}
