//! Die Engine behält Zeiger und Füllbytes. Nur die sechs Werte wechseln die Sprache.

use ja2_core::events::record;

#[repr(C)]
pub struct Ja2EventRecord {
    pub stamp: u32,
    pub param: u32,
    pub offset: u32,
    pub event: u8,
    pub callback: u8,
    pub flags: u8,
    pub reserved: u8,
}

#[repr(C)]
pub struct Ja2EventPayload {
    pub bytes: [u8; 15],
}

#[no_mangle]
pub extern "C" fn ja2_event_record_encode(value: Ja2EventRecord) -> Ja2EventPayload {
    Ja2EventPayload {
        bytes: record::Record {
            stamp: value.stamp,
            param: value.param,
            offset: value.offset,
            event: value.event,
            callback: value.callback,
            flags: value.flags,
        }
        .encode(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_record_decode(payload: Ja2EventPayload) -> Ja2EventRecord {
    let value = record::Record::decode(payload.bytes);
    Ja2EventRecord {
        stamp: value.stamp,
        param: value.param,
        offset: value.offset,
        event: value.event,
        callback: value.callback,
        flags: value.flags,
        reserved: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(
            (size_of::<Ja2EventRecord>(), align_of::<Ja2EventRecord>()),
            (16, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2EventRecord, stamp),
                offset_of!(Ja2EventRecord, param),
                offset_of!(Ja2EventRecord, offset),
                offset_of!(Ja2EventRecord, event),
                offset_of!(Ja2EventRecord, callback),
                offset_of!(Ja2EventRecord, flags),
                offset_of!(Ja2EventRecord, reserved),
            ],
            [0, 4, 8, 12, 13, 14, 15],
        );
        assert_eq!(
            (size_of::<Ja2EventPayload>(), align_of::<Ja2EventPayload>()),
            (15, 1)
        );
        assert_eq!(offset_of!(Ja2EventPayload, bytes), 0);
    }

    #[test]
    fn abi_values() {
        let bytes = [
            0x19, 0xb2, 0x03, 0xd4, 0x55, 0x86, 0x67, 0xf8, 0x09, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
            0xff,
        ];
        for reserved in [0, 0xa5] {
            let encoded = ja2_event_record_encode(Ja2EventRecord {
                stamp: 0xd403_b219,
                param: 0xf867_8655,
                offset: 0xccbb_aa09,
                event: 0xdd,
                callback: 0xee,
                flags: 0xff,
                reserved,
            });
            assert_eq!(encoded.bytes, bytes);
        }
        let decoded = ja2_event_record_decode(Ja2EventPayload { bytes });
        assert_eq!(
            (decoded.stamp, decoded.param, decoded.offset),
            (0xd403_b219, 0xf867_8655, 0xccbb_aa09),
        );
        assert_eq!(
            (
                decoded.event,
                decoded.callback,
                decoded.flags,
                decoded.reserved
            ),
            (0xdd, 0xee, 0xff, 0),
        );
    }
}
