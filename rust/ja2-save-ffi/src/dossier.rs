use ja2_core::save::dossier::{self, Dossier};

#[repr(C)]
pub struct Ja2SaveDossier {
    pub date: u32,
    pub first: [u8; 128],
    pub second: [u8; 128],
    pub code: u8,
    pub format: u8,
    pub read: u8,
    pub reserved: u8,
}

#[repr(C)]
pub struct Ja2SaveDossierBytes {
    pub bytes: [u8; 263],
}

#[no_mangle]
pub extern "C" fn ja2_save_dossier_decode(data: Ja2SaveDossierBytes) -> Ja2SaveDossier {
    let Dossier {
        date,
        first,
        second,
        code,
        format,
        read,
    } = Dossier::decode(data.bytes);
    Ja2SaveDossier {
        date,
        first,
        second,
        code,
        format,
        read,
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_dossier_encode(record: Ja2SaveDossier) -> Ja2SaveDossierBytes {
    let Ja2SaveDossier {
        date,
        first,
        second,
        code,
        format,
        read,
        ..
    } = record;
    Ja2SaveDossierBytes {
        bytes: Dossier {
            date,
            first,
            second,
            code,
            format,
            read,
        }
        .encode(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_dossier_unread(selected: i32, index: i32, read: u8) -> i32 {
    dossier::unread(selected, index, read)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(
            (size_of::<Ja2SaveDossier>(), align_of::<Ja2SaveDossier>()),
            (264, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2SaveDossier, date),
                offset_of!(Ja2SaveDossier, first),
                offset_of!(Ja2SaveDossier, second),
                offset_of!(Ja2SaveDossier, code),
                offset_of!(Ja2SaveDossier, format),
                offset_of!(Ja2SaveDossier, read),
                offset_of!(Ja2SaveDossier, reserved),
            ],
            [0, 4, 132, 260, 261, 262, 263]
        );
        assert_eq!(
            (
                size_of::<Ja2SaveDossierBytes>(),
                align_of::<Ja2SaveDossierBytes>(),
                offset_of!(Ja2SaveDossierBytes, bytes),
            ),
            (263, 1, 0)
        );
    }

    #[test]
    fn codec_exports() {
        let decode: extern "C" fn(Ja2SaveDossierBytes) -> Ja2SaveDossier = ja2_save_dossier_decode;
        let encode: extern "C" fn(Ja2SaveDossier) -> Ja2SaveDossierBytes = ja2_save_dossier_encode;
        let mut bytes = [0xf1; 263];
        bytes[..5].copy_from_slice(&[0xa1, 0x78, 0x56, 0x34, 0xf2]);
        bytes[133..261].fill(0xe1);
        bytes[134] = 0;
        bytes[261..].copy_from_slice(&[0xa2, 0xff]);

        let mut record = decode(Ja2SaveDossierBytes { bytes });
        assert_eq!(record.date, 0xf234_5678);
        assert_eq!(
            [record.code, record.format, record.read, record.reserved],
            [0xa1, 0xa2, 0xff, 0]
        );
        assert_eq!(record.first[..127], [0xf1; 127]);
        assert_eq!(record.first[127], 0);
        assert_eq!(record.second, bytes[133..261]);

        record.first[127] = 0xf1;
        record.reserved = 0xff;
        bytes[132] = 0;
        bytes[134..261].fill(0);
        assert_eq!(encode(record).bytes, bytes);
    }

    #[test]
    fn unread_export() {
        let unread: extern "C" fn(i32, i32, u8) -> i32 = ja2_save_dossier_unread;
        assert_eq!(unread(-1, 0, 255), -1);
        assert_eq!(unread(unread(unread(-1, 1, 0), 2, 0), 3, 128), 2);
    }
}
