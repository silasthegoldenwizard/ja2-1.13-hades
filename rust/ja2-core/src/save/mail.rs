// save/mail.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Email {
    pub offset: u16,
    pub length: u16,
    pub sender: u8,
    pub date: u32,
    pub id: i32,
    pub first: i32,
    pub second: u32,
    pub third: i32,
    pub fourth: i32,
    pub fifth: u32,
    pub sixth: u32,
    pub read: u8,
    pub fresh: u8,
    pub position: i32,
    pub destination: i16,
}

pub const fn decode(wire: &[u8; 52]) -> Email {
    Email {
        offset: u16::from_le_bytes([wire[0], wire[1]]),
        length: u16::from_le_bytes([wire[2], wire[3]]),
        sender: wire[4],
        date: u32::from_le_bytes([wire[8], wire[9], wire[10], wire[11]]),
        id: i32::from_le_bytes([wire[12], wire[13], wire[14], wire[15]]),
        first: i32::from_le_bytes([wire[16], wire[17], wire[18], wire[19]]),
        second: u32::from_le_bytes([wire[20], wire[21], wire[22], wire[23]]),
        third: i32::from_le_bytes([wire[24], wire[25], wire[26], wire[27]]),
        fourth: i32::from_le_bytes([wire[28], wire[29], wire[30], wire[31]]),
        fifth: u32::from_le_bytes([wire[32], wire[33], wire[34], wire[35]]),
        sixth: u32::from_le_bytes([wire[36], wire[37], wire[38], wire[39]]),
        read: wire[40],
        fresh: wire[41],
        position: i32::from_le_bytes([wire[44], wire[45], wire[46], wire[47]]),
        destination: i16::from_le_bytes([wire[48], wire[49]]),
    }
}

pub const fn count(total: i32, count: u32) -> bool {
    total >= 0 && count <= (total as u32) / 6
}

pub const fn subject(bytes: u32) -> bool {
    bytes >= 2 && bytes <= 256 && (bytes & 1) == 0
}

pub const fn body(total: i32, units: u32) -> Option<(u32, u32)> {
    if total < 0 || units > (i32::MAX as u32) / 4 || units > (total as u32) / 4 {
        return None;
    }
    Some((units * 4, (units + 1) * 4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_fields_without_reading_gaps() {
        let wire = core::array::from_fn(|i| 0x80 + i as u8);
        let expected = Email {
            offset: 0x8180,
            length: 0x8382,
            sender: 0x84,
            date: 0x8b8a_8988,
            id: 0x8f8e_8d8c_u32 as i32,
            first: 0x9392_9190_u32 as i32,
            second: 0x9796_9594,
            third: 0x9b9a_9998_u32 as i32,
            fourth: 0x9f9e_9d9c_u32 as i32,
            fifth: 0xa3a2_a1a0,
            sixth: 0xa7a6_a5a4,
            read: 0xa8,
            fresh: 0xa9,
            position: 0xafae_adac_u32 as i32,
            destination: 0xb1b0_u16 as i16,
        };
        let mut other = wire;
        for i in [5, 6, 7, 42, 43, 50, 51] {
            other[i] ^= 0xff;
        }
        assert_eq!(decode(&wire), expected);
        assert_eq!(decode(&other), expected);
    }

    #[test]
    fn validation_bounds() {
        assert!(!count(-1, 0));
        assert!(count(0, 0));
        assert!(count(12, 2));
        assert!(!count(11, 2));

        for bytes in [0, 1, 3, 255, 257, 258] {
            assert!(!subject(bytes));
        }
        assert!(subject(2));
        assert!(subject(256));

        assert_eq!(body(-1, 0), None);
        assert_eq!(body(0, 0), Some((0, 4)));
        assert_eq!(body(7, 2), None);
        assert_eq!(body(8, 2), Some((8, 12)));
        let max_units = (i32::MAX as u32) / 4;
        assert_eq!(body(i32::MAX, max_units), Some((0x7fff_fffc, 0x8000_0000)));
        assert_eq!(body(i32::MAX, max_units + 1), None);
        assert_eq!(body(i32::MAX, u32::MAX), None);
    }
}
