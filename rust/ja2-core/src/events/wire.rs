#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClockRecord {
    pub mode: i32,
    pub resolution: u8,
    pub paused: u8,
    pub interrupt: u8,
    pub super_mode: u8,
    pub clock: u32,
    pub rate: u32,
    pub ambient: u8,
    pub env_time: u32,
    pub env_day: u32,
    pub env_light: u8,
    pub query: u32,
    pub locked: u8,
    pub by_player: u8,
    pub clear_flags: u8,
    pub compressed: u8,
    pub previous: u32,
    pub reason: u32,
    pub padding: [u8; 20],
}

impl ClockRecord {
    pub fn encode(self) -> [u8; 62] {
        let mut bytes = [0; 62];
        bytes[0..4].copy_from_slice(&self.mode.to_le_bytes());
        bytes[4] = self.resolution;
        bytes[5] = self.paused;
        bytes[6] = self.interrupt;
        bytes[7] = self.super_mode;
        bytes[8..12].copy_from_slice(&self.clock.to_le_bytes());
        bytes[12..16].copy_from_slice(&self.rate.to_le_bytes());
        bytes[16] = self.ambient;
        bytes[17..21].copy_from_slice(&self.env_time.to_le_bytes());
        bytes[21..25].copy_from_slice(&self.env_day.to_le_bytes());
        bytes[25] = self.env_light;
        bytes[26..30].copy_from_slice(&self.query.to_le_bytes());
        bytes[30] = self.locked;
        bytes[31] = self.by_player;
        bytes[32] = self.clear_flags;
        bytes[33] = self.compressed;
        bytes[34..38].copy_from_slice(&self.previous.to_le_bytes());
        bytes[38..42].copy_from_slice(&self.reason.to_le_bytes());
        bytes[42..62].copy_from_slice(&self.padding);
        bytes
    }

    pub fn decode(bytes: [u8; 62]) -> Self {
        Self {
            mode: i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            resolution: bytes[4],
            paused: bytes[5],
            interrupt: bytes[6],
            super_mode: bytes[7],
            clock: u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            rate: u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
            ambient: bytes[16],
            env_time: u32::from_le_bytes([bytes[17], bytes[18], bytes[19], bytes[20]]),
            env_day: u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]),
            env_light: bytes[25],
            query: u32::from_le_bytes([bytes[26], bytes[27], bytes[28], bytes[29]]),
            locked: bytes[30],
            by_player: bytes[31],
            clear_flags: bytes[32],
            compressed: bytes[33],
            previous: u32::from_le_bytes([bytes[34], bytes[35], bytes[36], bytes[37]]),
            reason: u32::from_le_bytes([bytes[38], bytes[39], bytes[40], bytes[41]]),
            padding: std::array::from_fn(|i| bytes[42 + i]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ClockRecord;

    #[test]
    fn consecutive_bytes_define_wire_offsets() {
        let bytes = std::array::from_fn(|i| i as u8);
        let record = ClockRecord {
            mode: 0x0302_0100,
            resolution: 4,
            paused: 5,
            interrupt: 6,
            super_mode: 7,
            clock: 0x0b0a_0908,
            rate: 0x0f0e_0d0c,
            ambient: 16,
            env_time: 0x1413_1211,
            env_day: 0x1817_1615,
            env_light: 25,
            query: 0x1d1c_1b1a,
            locked: 30,
            by_player: 31,
            clear_flags: 32,
            compressed: 33,
            previous: 0x2524_2322,
            reason: 0x2928_2726,
            padding: [
                42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61,
            ],
        };
        assert_eq!(ClockRecord::decode(bytes), record);
        assert_eq!(record.encode(), bytes);
    }

    #[test]
    fn every_wire_bit_roundtrips() {
        for bit in 0..62 * 8 {
            let mut bytes = [0; 62];
            bytes[bit / 8] = 1 << (bit % 8);
            assert_eq!(ClockRecord::decode(bytes).encode(), bytes);
        }
    }

    #[test]
    fn signed_mode_and_non_boolean_flags_are_raw() {
        let record = ClockRecord {
            mode: i32::MIN + 1,
            resolution: 255,
            paused: 254,
            interrupt: 253,
            super_mode: 252,
            ambient: 251,
            env_light: 250,
            locked: 249,
            by_player: 248,
            clear_flags: 247,
            compressed: 246,
            ..ClockRecord::default()
        };
        let mut bytes = [0; 62];
        bytes[0] = 1;
        bytes[3] = 128;
        bytes[4..8].copy_from_slice(&[255, 254, 253, 252]);
        bytes[16] = 251;
        bytes[25] = 250;
        bytes[30..34].copy_from_slice(&[249, 248, 247, 246]);
        assert_eq!(ClockRecord::decode(bytes), record);
        assert_eq!(record.encode(), bytes);
    }
}
