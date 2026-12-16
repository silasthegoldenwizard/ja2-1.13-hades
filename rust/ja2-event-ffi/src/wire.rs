use ja2_core::events::wire::ClockRecord;

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Ja2EventClockFields {
    pub mode: i32,
    pub clock: u32,
    pub rate: u32,
    pub env_time: u32,
    pub env_day: u32,
    pub query: u32,
    pub previous: u32,
    pub reason: u32,
    pub resolution: u8,
    pub paused: u8,
    pub interrupt: u8,
    pub super_mode: u8,
    pub ambient: u8,
    pub env_light: u8,
    pub locked: u8,
    pub by_player: u8,
    pub clear_flags: u8,
    pub compressed: u8,
    pub padding: [u8; 20],
    pub reserved: [u8; 2],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Ja2EventClockBytes {
    pub bytes: [u8; 62],
}

#[no_mangle]
pub extern "C" fn ja2_event_clock_encode(fields: Ja2EventClockFields) -> Ja2EventClockBytes {
    let record = ClockRecord {
        mode: fields.mode,
        resolution: fields.resolution,
        paused: fields.paused,
        interrupt: fields.interrupt,
        super_mode: fields.super_mode,
        clock: fields.clock,
        rate: fields.rate,
        ambient: fields.ambient,
        env_time: fields.env_time,
        env_day: fields.env_day,
        env_light: fields.env_light,
        query: fields.query,
        locked: fields.locked,
        by_player: fields.by_player,
        clear_flags: fields.clear_flags,
        compressed: fields.compressed,
        previous: fields.previous,
        reason: fields.reason,
        padding: fields.padding,
    };
    Ja2EventClockBytes {
        bytes: record.encode(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_clock_decode(data: Ja2EventClockBytes) -> Ja2EventClockFields {
    let record = ClockRecord::decode(data.bytes);
    Ja2EventClockFields {
        mode: record.mode,
        clock: record.clock,
        rate: record.rate,
        env_time: record.env_time,
        env_day: record.env_day,
        query: record.query,
        previous: record.previous,
        reason: record.reason,
        resolution: record.resolution,
        paused: record.paused,
        interrupt: record.interrupt,
        super_mode: record.super_mode,
        ambient: record.ambient,
        env_light: record.env_light,
        locked: record.locked,
        by_player: record.by_player,
        clear_flags: record.clear_flags,
        compressed: record.compressed,
        padding: record.padding,
        reserved: [0; 2],
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ja2_event_clock_decode, ja2_event_clock_encode, Ja2EventClockBytes, Ja2EventClockFields,
    };
    use std::mem::size_of;

    #[test]
    fn abi_sizes_and_roundtrip() {
        assert_eq!(size_of::<Ja2EventClockFields>(), 64);
        assert_eq!(size_of::<Ja2EventClockBytes>(), 62);

        let fields = Ja2EventClockFields {
            mode: -2,
            clock: 0x0403_0201,
            rate: 2,
            env_time: 3,
            env_day: 4,
            query: 5,
            previous: 6,
            reason: 7,
            resolution: 246,
            paused: 247,
            interrupt: 248,
            super_mode: 249,
            ambient: 250,
            env_light: 251,
            locked: 252,
            by_player: 253,
            clear_flags: 254,
            compressed: 255,
            padding: [0xa5; 20],
            reserved: [0x12, 0x34],
        };
        let data = ja2_event_clock_encode(fields);
        assert_eq!(&data.bytes[..4], &[0xfe, 0xff, 0xff, 0xff]);
        assert_eq!(&data.bytes[8..12], &[1, 2, 3, 4]);
        assert_eq!(&data.bytes[42..], &[0xa5; 20]);
        assert_eq!(
            ja2_event_clock_decode(data),
            Ja2EventClockFields {
                reserved: [0; 2],
                ..fields
            }
        );
    }
}
