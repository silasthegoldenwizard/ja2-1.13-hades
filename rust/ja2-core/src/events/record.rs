//! Die 15 Nutzbytes zwischen dem Verkettungsfeld und dem reservierten Bereich.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub stamp: u32,
    pub param: u32,
    pub offset: u32,
    pub event: u8,
    pub callback: u8,
    pub flags: u8,
}

impl Record {
    pub fn encode(self) -> [u8; 15] {
        let [s0, s1, s2, s3] = self.stamp.to_le_bytes();
        let [p0, p1, p2, p3] = self.param.to_le_bytes();
        let [o0, o1, o2, o3] = self.offset.to_le_bytes();
        [
            s0,
            s1,
            s2,
            s3,
            p0,
            p1,
            p2,
            p3,
            o0,
            o1,
            o2,
            o3,
            self.event,
            self.callback,
            self.flags,
        ]
    }

    pub fn decode(bytes: [u8; 15]) -> Self {
        let [s0, s1, s2, s3, p0, p1, p2, p3, o0, o1, o2, o3, event, callback, flags] = bytes;
        Self {
            stamp: u32::from_le_bytes([s0, s1, s2, s3]),
            param: u32::from_le_bytes([p0, p1, p2, p3]),
            offset: u32::from_le_bytes([o0, o1, o2, o3]),
            event,
            callback,
            flags,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Record;

    const ZERO: Record = Record {
        stamp: 0,
        param: 0,
        offset: 0,
        event: 0,
        callback: 0,
        flags: 0,
    };

    fn check(value: Record, bytes: [u8; 15]) {
        assert_eq!(value.encode(), bytes);
        assert_eq!(Record::decode(bytes), value);
    }

    #[test]
    fn golden() {
        check(
            Record {
                stamp: 0x1234_5678,
                param: 0x90ab_cdef,
                offset: 0xfe01_807f,
                event: 0x93,
                callback: 0x4d,
                flags: 0xa6,
            },
            [
                0x78, 0x56, 0x34, 0x12, 0xef, 0xcd, 0xab, 0x90, 0x7f, 0x80, 0x01, 0xfe, 0x93, 0x4d,
                0xa6,
            ],
        );
    }

    #[test]
    fn isolated_bits() {
        for bit in 0..120 {
            let mut bytes = [0; 15];
            bytes[bit / 8] = 1 << (bit % 8);
            let mut value = ZERO;
            match bit {
                0..=31 => value.stamp = 1 << bit,
                32..=63 => value.param = 1 << (bit - 32),
                64..=95 => value.offset = 1 << (bit - 64),
                96..=103 => value.event = 1 << (bit - 96),
                104..=111 => value.callback = 1 << (bit - 104),
                _ => value.flags = 1 << (bit - 112),
            }
            check(value, bytes);
        }
    }

    #[test]
    fn all_byte_codes() {
        for code in u8::MIN..=u8::MAX {
            let mut bytes = [0; 15];
            bytes[12] = code;
            check(
                Record {
                    event: code,
                    ..ZERO
                },
                bytes,
            );
            bytes[12] = 0;
            bytes[13] = code;
            check(
                Record {
                    callback: code,
                    ..ZERO
                },
                bytes,
            );
            bytes[13] = 0;
            bytes[14] = code;
            check(
                Record {
                    flags: code,
                    ..ZERO
                },
                bytes,
            );
        }
    }
}
