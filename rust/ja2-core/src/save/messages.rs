#[derive(Debug, PartialEq, Eq)]
pub struct Message {
    pub font: u32,
    pub time: u32,
    pub flags: u32,
    pub color: u16,
    pub begin: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Slot {
    Empty,
    Text,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Movement {
    Down,
    Up,
    End,
}

pub fn length(bytes: u32) -> Option<Slot> {
    match bytes {
        0 => Some(Slot::Empty),
        2..=1024 if bytes & 1 == 0 => Some(Slot::Text),
        _ => None,
    }
}

pub fn encode(message: Message) -> [u8; 28] {
    let mut wire = [0; 28];
    wire[0..4].copy_from_slice(&message.font.to_le_bytes());
    wire[4..8].copy_from_slice(&message.time.to_le_bytes());
    wire[8..12].copy_from_slice(&message.flags.to_le_bytes());
    wire[24..26].copy_from_slice(&message.color.to_le_bytes());
    wire[26] = message.begin;
    wire
}

pub fn decode(wire: &[u8; 28]) -> Message {
    Message {
        font: u32::from_le_bytes([wire[0], wire[1], wire[2], wire[3]]),
        time: u32::from_le_bytes([wire[4], wire[5], wire[6], wire[7]]),
        flags: u32::from_le_bytes([wire[8], wire[9], wire[10], wire[11]]),
        color: u16::from_le_bytes([wire[24], wire[25]]),
        begin: wire[26],
    }
}

pub fn range(start: u8, end: u8) -> u8 {
    end.wrapping_sub(start)
}

pub fn push(start: u8, end: u8) -> (u8, u8) {
    // The caller writes at the old end before publishing these indices.
    let next_end = end.wrapping_add(1);
    let next_start = if next_end == start {
        start.wrapping_add(1)
    } else {
        start
    };
    (next_start, next_end)
}

// The low byte is the result of C++ narrowing to UINT8, even for negatives.
fn narrow(value: i64) -> u8 {
    value as u8
}

pub fn scroll(count: u8, visible: i32, first: u8, lines: u8, action: Movement) -> Option<u8> {
    let count = i64::from(count);
    let visible = i64::from(visible);
    match action {
        Movement::Down => {
            let effective = if i64::from(first) + visible + i64::from(lines) > count {
                narrow(count - i64::from(first) - count.min(visible))
            } else {
                lines
            };
            (effective != 0).then_some(first.wrapping_add(effective))
        }
        Movement::Up => {
            let effective = first.min(lines);
            (effective != 0).then_some(first - effective)
        }
        Movement::End => Some(narrow(count - count.min(visible))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untrusted_lengths() {
        assert_eq!(length(0), Some(Slot::Empty));
        assert_eq!(length(1), None);
        for bytes in 2..=1024 {
            assert_eq!(
                length(bytes),
                if bytes % 2 == 0 {
                    Some(Slot::Text)
                } else {
                    None
                }
            );
        }
        for bytes in [1025, 1026, u32::MAX - 1, u32::MAX] {
            assert_eq!(length(bytes), None);
        }
    }

    #[test]
    fn encode_golden_bytes() {
        assert_eq!(
            encode(Message {
                font: 0x3433_3231,
                time: 0x3837_3635,
                flags: 0x3231_3039,
                color: 0x1234,
                begin: 0xa5,
            }),
            *b"123456789012\0\0\0\0\0\0\0\0\0\0\0\0\x34\x12\xa5\0"
        );
    }

    #[test]
    fn encode_zero_fields() {
        assert_eq!(
            encode(Message {
                font: 0,
                time: 0,
                flags: 0,
                color: 0,
                begin: 0
            }),
            [0; 28]
        );
    }

    #[test]
    fn encode_max_fields() {
        assert_eq!(
            encode(Message {
                font: u32::MAX,
                time: u32::MAX,
                flags: u32::MAX,
                color: u16::MAX,
                begin: u8::MAX,
            }),
            [
                255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn encode_roundtrip() {
        let message = Message {
            font: 17,
            time: 0x8000_0001,
            flags: 0xaabb_ccdd,
            color: 0x8001,
            begin: 0xfe,
        };
        let wire = encode(message);
        assert_eq!(encode(decode(&wire)), wire);
        assert_eq!(decode(&wire).time, 0x8000_0001);
    }

    #[test]
    fn encode_clears_input_padding() {
        let mut wire = *b"123456789012abcdefghijkl\x34\x12\xff\xaa";
        let canonical = *b"123456789012\0\0\0\0\0\0\0\0\0\0\0\0\x34\x12\xff\0";
        assert_eq!(decode(&wire), decode(&canonical));
        assert_eq!(encode(decode(&wire)), canonical);
        wire[12..24].fill(0xff);
        wire[27] = 0x55;
        assert_eq!(encode(decode(&wire)), canonical);
    }

    #[test]
    fn wire_layout() {
        assert_eq!(
            decode(b"abcdefghijklmnopqrstuvwxYZ\xfe!"),
            Message {
                font: 0x6463_6261,
                time: 0x6867_6665,
                flags: 0x6c6b_6a69,
                color: 0x5a59,
                begin: 0xfe,
            }
        );
    }

    #[test]
    fn all_ring_pairs() {
        for start in 0..=u8::MAX {
            for end in 0..=u8::MAX {
                let s = u16::from(start);
                let e = u16::from(end);
                let used = (256 + e - s) % 256;
                assert_eq!(u16::from(range(start, end)), used);
                let (next_start, next_end) = push(start, end);
                let advance = u16::from(used == 255);
                assert_eq!(u16::from(next_start), (s + advance) % 256);
                assert_eq!(u16::from(next_end), (e + 1) % 256);
                assert_eq!(u16::from(range(next_start, next_end)), (used + 1).min(255));
            }
        }
    }

    #[test]
    fn scroll_edges() {
        assert_eq!(scroll(10, 6, 2, 2, Movement::Down), Some(4));
        assert_eq!(scroll(10, 6, 2, 9, Movement::Down), Some(4));
        assert_eq!(scroll(10, 6, 4, 1, Movement::Down), None);
        assert_eq!(scroll(10, 6, 4, 0, Movement::End), Some(4));
        assert_eq!(scroll(10, 6, 20, 1, Movement::Down), Some(4));
        assert_eq!(scroll(10, 6, 3, 9, Movement::Up), Some(0));
        assert_eq!(scroll(10, 6, 0, 9, Movement::Up), None);
        assert_eq!(scroll(10, 6, 3, 0, Movement::Up), None);
        assert_eq!(scroll(0, 9, 0, 1, Movement::Down), None);
        assert_eq!(scroll(0, 9, 0, 0, Movement::End), Some(0));
        assert_eq!(scroll(10, -3, 250, 9, Movement::Down), Some(13));
        assert_eq!(scroll(10, -3, 0, 0, Movement::End), Some(13));
        assert_eq!(scroll(10, i32::MIN, 250, 9, Movement::Down), Some(3));
        assert_eq!(scroll(10, i32::MAX, 250, 9, Movement::Down), Some(0));
        assert_eq!(scroll(10, i32::MIN, 0, 0, Movement::End), Some(10));
        assert_eq!(scroll(10, i32::MAX, 0, 0, Movement::End), Some(0));
    }
}
