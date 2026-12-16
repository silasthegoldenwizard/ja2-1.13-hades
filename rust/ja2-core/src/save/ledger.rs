#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct History {
    pub code: u8,
    pub secondary: u8,
    pub date: u32,
    pub x: i16,
    pub y: i16,
    pub z: i8,
    pub color: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finance {
    pub code: u8,
    pub secondary: u8,
    pub date: u32,
    pub amount: i32,
    pub balance: i32,
}

fn read_bytes<const N: usize>(source: &[u8]) -> [u8; N] {
    let mut bytes = [0; N];
    bytes.copy_from_slice(source);
    bytes
}

impl History {
    pub fn encode(self) -> [u8; 12] {
        let mut bytes = [0; 12];
        bytes[0] = self.code;
        bytes[1] = self.secondary;
        bytes[2..6].copy_from_slice(&self.date.to_le_bytes());
        bytes[6..8].copy_from_slice(&self.x.to_le_bytes());
        bytes[8..10].copy_from_slice(&self.y.to_le_bytes());
        bytes[10] = self.z.to_le_bytes()[0];
        bytes[11] = self.color;
        bytes
    }

    pub fn decode(bytes: [u8; 12]) -> Self {
        Self {
            code: bytes[0],
            secondary: bytes[1],
            date: u32::from_le_bytes(read_bytes(&bytes[2..6])),
            x: i16::from_le_bytes(read_bytes(&bytes[6..8])),
            y: i16::from_le_bytes(read_bytes(&bytes[8..10])),
            z: i8::from_le_bytes([bytes[10]]),
            color: bytes[11],
        }
    }
}

impl Finance {
    pub fn encode(self) -> [u8; 14] {
        let mut bytes = [0; 14];
        bytes[0] = self.code;
        bytes[1] = self.secondary;
        bytes[2..6].copy_from_slice(&self.date.to_le_bytes());
        bytes[6..10].copy_from_slice(&self.amount.to_le_bytes());
        bytes[10..14].copy_from_slice(&self.balance.to_le_bytes());
        bytes
    }

    pub fn decode(bytes: [u8; 14], full_file: bool) -> Self {
        let date = u32::from_le_bytes(read_bytes(&bytes[2..6]));
        Self {
            code: bytes[0],
            secondary: bytes[1],
            date: if full_file {
                date.wrapping_add(1500)
            } else {
                date
            },
            amount: i32::from_le_bytes(read_bytes(&bytes[6..10])),
            balance: i32::from_le_bytes(read_bytes(&bytes[10..14])),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Finance, History};

    #[test]
    fn signed_extremes() {
        let history = History::decode([0, 0, 0, 0, 0, 0, 0, 128, 255, 127, 128, 0]);
        assert_eq!(
            (history.x, history.y, history.z),
            (i16::MIN, i16::MAX, i8::MIN)
        );

        let finance = Finance::decode([0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 127], false);
        assert_eq!((finance.amount, finance.balance), (i32::MIN, i32::MAX));
    }

    #[test]
    fn explicit_byte_fixture() {
        let history = History {
            code: 0xa1,
            secondary: 0xb2,
            date: 0x0102_0304,
            x: 0x1234,
            y: -2,
            z: -3,
            color: 0xc3,
        };
        let bytes = [0xa1, 0xb2, 4, 3, 2, 1, 0x34, 0x12, 0xfe, 0xff, 0xfd, 0xc3];
        assert_eq!(history.encode(), bytes);
        assert_eq!(History::decode(bytes), history);
    }

    #[test]
    fn bit_roundtrips() {
        for byte in u8::MIN..=u8::MAX {
            let history = [byte, !byte, 1, 2, 4, 8, byte, 0x80, 0xff, byte, byte, !byte];
            let finance = [
                !byte, byte, 1, 2, 4, 8, byte, 0x55, 0xaa, 0x80, 0xff, byte, 0, 0x7f,
            ];
            assert_eq!(History::decode(history).encode(), history);
            assert_eq!(Finance::decode(finance, false).encode(), finance);
        }
    }

    #[test]
    fn date_rollover() {
        let bytes = [9, 8, 0x24, 0xfa, 0xff, 0xff, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(Finance::decode(bytes, false).date, u32::MAX - 1499);
        let full = Finance::decode(bytes, true);
        assert_eq!(full.date, 0);
        assert_eq!(full.encode(), [9, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(Finance::decode(full.encode(), true).date, 1500);
    }
}
