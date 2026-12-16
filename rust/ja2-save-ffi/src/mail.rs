// mail.rs
use ja2_core::save::mail;

#[repr(C)]
pub struct Ja2MailWire {
    pub bytes: [u8; 52],
}

#[repr(C)]
pub struct Ja2MailRecord {
    pub date: u32,
    pub id: i32,
    pub first: i32,
    pub second: u32,
    pub third: i32,
    pub fourth: i32,
    pub fifth: u32,
    pub sixth: u32,
    pub position: i32,
    pub offset: u16,
    pub length: u16,
    pub destination: i16,
    pub sender: u8,
    pub read: u8,
    pub fresh: u8,
    pub reserved: [u8; 3],
}

#[repr(C)]
pub struct Ja2MailBody {
    pub ok: u32,
    pub bytes: u32,
    pub allocation: u32,
}

#[no_mangle]
pub extern "C" fn ja2_save_mail_count(total: i32, count: u32) -> u32 {
    u32::from(mail::count(total, count))
}

#[no_mangle]
pub extern "C" fn ja2_save_mail_subject(bytes: u32) -> u32 {
    u32::from(mail::subject(bytes))
}

#[no_mangle]
pub extern "C" fn ja2_save_mail_body(total: i32, units: u32) -> Ja2MailBody {
    match mail::body(total, units) {
        Some((bytes, allocation)) => Ja2MailBody {
            ok: 1,
            bytes,
            allocation,
        },
        None => Ja2MailBody {
            ok: 0,
            bytes: 0,
            allocation: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_mail_decode(wire: Ja2MailWire) -> Ja2MailRecord {
    let email = mail::decode(&wire.bytes);
    Ja2MailRecord {
        date: email.date,
        id: email.id,
        first: email.first,
        second: email.second,
        third: email.third,
        fourth: email.fourth,
        fifth: email.fifth,
        sixth: email.sixth,
        position: email.position,
        offset: email.offset,
        length: email.length,
        destination: email.destination,
        sender: email.sender,
        read: email.read,
        fresh: email.fresh,
        reserved: [0; 3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn layout() {
        assert_eq!(
            (size_of::<Ja2MailWire>(), align_of::<Ja2MailWire>()),
            (52, 1)
        );
        assert_eq!(
            (size_of::<Ja2MailBody>(), align_of::<Ja2MailBody>()),
            (12, 4)
        );
        assert_eq!(
            (size_of::<Ja2MailRecord>(), align_of::<Ja2MailRecord>()),
            (48, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2MailBody, ok),
                offset_of!(Ja2MailBody, bytes),
                offset_of!(Ja2MailBody, allocation),
            ],
            [0, 4, 8]
        );
        assert_eq!(
            [
                offset_of!(Ja2MailRecord, date),
                offset_of!(Ja2MailRecord, id),
                offset_of!(Ja2MailRecord, first),
                offset_of!(Ja2MailRecord, second),
                offset_of!(Ja2MailRecord, third),
                offset_of!(Ja2MailRecord, fourth),
                offset_of!(Ja2MailRecord, fifth),
                offset_of!(Ja2MailRecord, sixth),
                offset_of!(Ja2MailRecord, position),
                offset_of!(Ja2MailRecord, offset),
                offset_of!(Ja2MailRecord, length),
                offset_of!(Ja2MailRecord, destination),
                offset_of!(Ja2MailRecord, sender),
                offset_of!(Ja2MailRecord, read),
                offset_of!(Ja2MailRecord, fresh),
                offset_of!(Ja2MailRecord, reserved),
            ],
            [0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 38, 40, 42, 43, 44, 45]
        );
    }

    #[test]
    fn decode_and_validate() {
        let mut bytes = [0; 52];
        bytes[8..16].copy_from_slice(&[1, 2, 3, 0x84, 5, 6, 7, 0x88]);
        bytes[40..42].copy_from_slice(&[0x80, 0xff]);
        bytes[48..50].copy_from_slice(&[0x34, 0x92]);
        let mut other = bytes;
        for i in [5, 6, 7, 42, 43, 50, 51] {
            other[i] = 0xff;
        }
        for bytes in [bytes, other] {
            let record = ja2_save_mail_decode(Ja2MailWire { bytes });
            assert_eq!(record.date, 0x8403_0201);
            assert_eq!(record.id, 0x8807_0605_u32 as i32);
            assert_eq!(record.destination, 0x9234_u16 as i16);
            assert_eq!(
                (record.read, record.fresh, record.reserved),
                (0x80, 0xff, [0; 3])
            );
        }

        assert_eq!(ja2_save_mail_count(-1, 0), 0);
        assert_eq!(ja2_save_mail_count(6, 1), 1);
        assert_eq!(ja2_save_mail_subject(3), 0);
        assert_eq!(ja2_save_mail_subject(256), 1);

        let invalid = ja2_save_mail_body(-1, 0);
        assert_eq!((invalid.ok, invalid.bytes, invalid.allocation), (0, 0, 0));
        let empty = ja2_save_mail_body(0, 0);
        assert_eq!((empty.ok, empty.bytes, empty.allocation), (1, 0, 4));
        let max = ja2_save_mail_body(i32::MAX, (i32::MAX as u32) / 4);
        assert_eq!(
            (max.ok, max.bytes, max.allocation),
            (1, 0x7fff_fffc, 0x8000_0000)
        );
    }
}
