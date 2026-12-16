#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Payload {
    EmptyPlayer,
    PlayerMembers,
    NonPlayer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Layout {
    pub team: u8,
    pub payload: Payload,
}

pub fn encode(value: u32) -> [u8; 4] {
    value.to_le_bytes()
}

pub fn decode(bytes: [u8; 4]) -> Option<u8> {
    u8::try_from(u32::from_le_bytes(bytes)).ok()
}

pub fn layout(team: u8, size: u16, version: u32) -> Option<Layout> {
    let team = if version < 161 {
        match team {
            0 => 1,
            1 => 0,
            _ => return None,
        }
    } else if team <= 10 {
        team
    } else {
        return None;
    };

    let payload = match (team, size) {
        (0, 0) => Payload::EmptyPlayer,
        (0, _) => Payload::PlayerMembers,
        _ => Payload::NonPlayer,
    };
    Some(Layout { team, payload })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_full_width_little_endian() {
        assert_eq!(encode(0x1234_5678), [0x78, 0x56, 0x34, 0x12]);
        assert_eq!(encode(u32::MAX), [255; 4]);
    }

    #[test]
    fn decodes_every_byte_value() {
        for value in u8::MIN..=u8::MAX {
            assert_eq!(decode([value, 0, 0, 0]), Some(value));
            assert_eq!(encode(u32::from(value)), [value, 0, 0, 0]);
        }
    }

    #[test]
    fn rejects_words_with_nonzero_high_bytes() {
        for bytes in [[0, 1, 0, 0], [255, 0, 1, 0], [1, 0, 0, 1], [255; 4]] {
            assert_eq!(decode(bytes), None);
        }
    }

    #[test]
    fn checks_all_teams_at_version_boundary() {
        for version in [0, 160, 161, u32::MAX] {
            for team in u8::MIN..=u8::MAX {
                let normalized = match (version, team) {
                    (0..=160, 0) => Some(1),
                    (0..=160, 1) => Some(0),
                    (161..=u32::MAX, 0..=10) => Some(team),
                    _ => None,
                };
                for size in [0, 1, 255, 256, u16::MAX] {
                    let expected = normalized.map(|team| Layout {
                        team,
                        payload: if team != 0 {
                            Payload::NonPlayer
                        } else if size == 0 {
                            Payload::EmptyPlayer
                        } else {
                            Payload::PlayerMembers
                        },
                    });
                    assert_eq!(layout(team, size, version), expected);
                }
            }
        }
    }
}
