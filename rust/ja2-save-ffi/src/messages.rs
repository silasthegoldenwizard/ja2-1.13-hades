use ja2_core::save::messages;

#[repr(C)]
pub struct Ja2MessageWire {
    pub bytes: [u8; 28],
}

#[repr(C)]
pub struct Ja2Message {
    pub font: u32,
    pub time: u32,
    pub flags: u32,
    pub color: u16,
    pub begin: u8,
    pub reserved: u8,
}

#[repr(C)]
pub struct Ja2MessageRing {
    pub start: u8,
    pub end: u8,
}

#[no_mangle]
pub extern "C" fn ja2_save_message_length(bytes: u32) -> u32 {
    match messages::length(bytes) {
        None => 0,
        Some(messages::Slot::Empty) => 1,
        Some(messages::Slot::Text) => 2,
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_message_encode(message: Ja2Message) -> Ja2MessageWire {
    Ja2MessageWire {
        bytes: messages::encode(messages::Message {
            font: message.font,
            time: message.time,
            flags: message.flags,
            color: message.color,
            begin: message.begin,
        }),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_message_decode(wire: Ja2MessageWire) -> Ja2Message {
    let message = messages::decode(&wire.bytes);
    Ja2Message {
        font: message.font,
        time: message.time,
        flags: message.flags,
        color: message.color,
        begin: message.begin,
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_message_range(start: u8, end: u8) -> u8 {
    messages::range(start, end)
}

#[no_mangle]
pub extern "C" fn ja2_save_message_push(start: u8, end: u8) -> Ja2MessageRing {
    let (start, end) = messages::push(start, end);
    Ja2MessageRing { start, end }
}

#[no_mangle]
pub extern "C" fn ja2_save_message_scroll(
    count: u8,
    visible: i32,
    first: u8,
    lines: u8,
    action: u8,
) -> u32 {
    let movement = match action {
        0 => messages::Movement::Down,
        1 => messages::Movement::Up,
        2 => messages::Movement::End,
        _ => return u32::MAX,
    };
    messages::scroll(count, visible, first, lines, movement).map_or(u32::MAX, u32::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(
            (size_of::<Ja2MessageWire>(), align_of::<Ja2MessageWire>()),
            (28, 1)
        );
        assert_eq!((size_of::<Ja2Message>(), align_of::<Ja2Message>()), (16, 4));
        assert_eq!(
            (size_of::<Ja2MessageRing>(), align_of::<Ja2MessageRing>()),
            (2, 1)
        );
        assert_eq!(offset_of!(Ja2MessageWire, bytes), 0);
        assert_eq!(
            [
                offset_of!(Ja2Message, font),
                offset_of!(Ja2Message, time),
                offset_of!(Ja2Message, flags),
                offset_of!(Ja2Message, color),
                offset_of!(Ja2Message, begin),
                offset_of!(Ja2Message, reserved),
            ],
            [0, 4, 8, 12, 14, 15]
        );
        assert_eq!(offset_of!(Ja2MessageRing, start), 0);
        assert_eq!(offset_of!(Ja2MessageRing, end), 1);
    }

    #[test]
    fn encode_abi_roundtrip() {
        let encode: extern "C" fn(Ja2Message) -> Ja2MessageWire = ja2_save_message_encode;
        let decode: extern "C" fn(Ja2MessageWire) -> Ja2Message = ja2_save_message_decode;
        let fields = (0x3433_3231, 0xf837_3635, 0x3231_3039, 0x1234, 0xa5);
        let golden = *b"1234567\xf89012\0\0\0\0\0\0\0\0\0\0\0\0\x34\x12\xa5\0";
        for reserved in [0, 0xe7] {
            let wire = encode(Ja2Message {
                font: fields.0,
                time: fields.1,
                flags: fields.2,
                color: fields.3,
                begin: fields.4,
                reserved,
            });
            assert_eq!(wire.bytes, golden);
            let message = decode(wire);
            assert_eq!(
                (
                    message.font,
                    message.time,
                    message.flags,
                    message.color,
                    message.begin
                ),
                fields
            );
            assert_eq!(message.reserved, 0);
        }
    }

    #[test]
    fn decode_and_length() {
        let message = ja2_save_message_decode(Ja2MessageWire {
            bytes: *b"123456789012abcdefghijkl\x34\x12\xff\xaa",
        });
        assert_eq!(message.font, 0x3433_3231);
        assert_eq!(message.time, 0x3837_3635);
        assert_eq!(message.flags, 0x3231_3039);
        assert_eq!(message.color, 0x1234);
        assert_eq!(message.begin, 0xff);
        assert_eq!(message.reserved, 0);
        for (bytes, expected) in [(0, 1), (2, 2), (3, 0), (1024, 2), (1026, 0), (u32::MAX, 0)] {
            assert_eq!(ja2_save_message_length(bytes), expected);
        }
    }

    #[test]
    fn ring_and_scroll() {
        assert_eq!(ja2_save_message_range(0, 255), 255);
        let ring = ja2_save_message_push(0, 255);
        assert_eq!((ring.start, ring.end), (1, 0));
        assert_eq!(ja2_save_message_range(ring.start, ring.end), 255);
        assert_eq!(ja2_save_message_scroll(10, 6, 4, 1, 0), u32::MAX);
        assert_eq!(ja2_save_message_scroll(10, 6, 4, 0, 2), 4);
        assert_eq!(ja2_save_message_scroll(10, 6, 20, 1, 0), 4);
        assert_eq!(ja2_save_message_scroll(10, -3, 250, 9, 0), 13);
        assert_eq!(ja2_save_message_scroll(10, i32::MIN, 250, 9, 0), 3);
        assert_eq!(ja2_save_message_scroll(10, i32::MAX, 250, 9, 0), 0);
    }
}
