use ja2_core::audio::ambient;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2AudioAmbientFile {
    pub bytes: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2AudioAmbientWire {
    pub bytes: [u8; 116],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2AudioAmbientRecord {
    pub min_time: u32,
    pub max_time: u32,
    pub category: u8,
    pub filename: [u8; 100],
    pub padding: [u8; 3],
    pub volume: u32,
    pub ok: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2AudioAmbientPeriod {
    pub start: u32,
    pub length: u32,
}

#[no_mangle]
pub extern "C" fn ja2_audio_ambient_file(id: u8) -> Ja2AudioAmbientFile {
    Ja2AudioAmbientFile {
        bytes: ambient::file_path(id),
    }
}

/// Erwartet einen vollständig eingelesenen Rohsatz. Bei Ablehnung sind alle Felder null.
#[no_mangle]
pub extern "C" fn ja2_audio_ambient_record(raw: Ja2AudioAmbientWire) -> Ja2AudioAmbientRecord {
    match ambient::decode_record(&raw.bytes) {
        Some(record) => Ja2AudioAmbientRecord {
            min_time: record.min_time,
            max_time: record.max_time,
            category: record.category,
            filename: record.filename,
            padding: record.padding,
            volume: record.volume,
            ok: 1,
        },
        None => Ja2AudioAmbientRecord {
            min_time: 0,
            max_time: 0,
            category: 0,
            filename: [0; 100],
            padding: [0; 3],
            volume: 0,
            ok: 0,
        },
    }
}

/// Unbekannte Kategorien liefern eine Dauer von null und erzeugen kein Ereignis.
#[no_mangle]
pub extern "C" fn ja2_audio_ambient_period(category: u8) -> Ja2AudioAmbientPeriod {
    match ambient::period(category) {
        Some(period) => Ja2AudioAmbientPeriod {
            start: period.start,
            length: period.length,
        },
        None => Ja2AudioAmbientPeriod {
            start: 0,
            length: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(size_of::<Ja2AudioAmbientFile>(), 16);
        assert_eq!(align_of::<Ja2AudioAmbientFile>(), 1);
        assert_eq!(offset_of!(Ja2AudioAmbientFile, bytes), 0);

        assert_eq!(size_of::<Ja2AudioAmbientWire>(), 116);
        assert_eq!(align_of::<Ja2AudioAmbientWire>(), 1);
        assert_eq!(offset_of!(Ja2AudioAmbientWire, bytes), 0);

        assert_eq!(size_of::<Ja2AudioAmbientRecord>(), 120);
        assert_eq!(align_of::<Ja2AudioAmbientRecord>(), 4);
        assert_eq!(offset_of!(Ja2AudioAmbientRecord, min_time), 0);
        assert_eq!(offset_of!(Ja2AudioAmbientRecord, max_time), 4);
        assert_eq!(offset_of!(Ja2AudioAmbientRecord, category), 8);
        assert_eq!(offset_of!(Ja2AudioAmbientRecord, filename), 9);
        assert_eq!(offset_of!(Ja2AudioAmbientRecord, padding), 109);
        assert_eq!(offset_of!(Ja2AudioAmbientRecord, volume), 112);
        assert_eq!(offset_of!(Ja2AudioAmbientRecord, ok), 116);

        assert_eq!(size_of::<Ja2AudioAmbientPeriod>(), 8);
        assert_eq!(align_of::<Ja2AudioAmbientPeriod>(), 4);
        assert_eq!(offset_of!(Ja2AudioAmbientPeriod, start), 0);
        assert_eq!(offset_of!(Ja2AudioAmbientPeriod, length), 4);
    }

    #[test]
    fn abi_paths_and_periods() {
        assert_eq!(ja2_audio_ambient_file(0).bytes, *b"AMBIENT\\0.bad\0\0\0");
        assert_eq!(ja2_audio_ambient_file(255).bytes, *b"AMBIENT\\255.bad\0");
        for (category, (start, length)) in [(407, 18), (425, 832), (1257, 18), (1275, 572)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                ja2_audio_ambient_period(category as u8),
                Ja2AudioAmbientPeriod { start, length }
            );
        }
        assert_eq!(
            ja2_audio_ambient_period(255),
            Ja2AudioAmbientPeriod {
                start: 0,
                length: 0
            }
        );
    }

    #[test]
    fn abi_maps_success_and_zeroes_every_field_on_failure() {
        let mut raw = Ja2AudioAmbientWire { bytes: [0xFF; 116] };
        raw.bytes[4..8].copy_from_slice(&[4, 3, 2, 1]);
        raw.bytes[8] = 0x81;
        raw.bytes[10] = 0;
        raw.bytes[19] = 0x80;
        raw.bytes[109..112].copy_from_slice(&[1, 0, 2]);
        raw.bytes[112..].copy_from_slice(&[8, 7, 6, 5]);

        let mut filename = [0xFF; 100];
        filename[..10].copy_from_slice(b"AMBIENT\\\xFF\0");
        filename[10] = 0x80;
        assert_eq!(
            ja2_audio_ambient_record(raw),
            Ja2AudioAmbientRecord {
                min_time: u32::MAX,
                max_time: 0x0102_0304,
                category: 0x81,
                filename,
                padding: [1, 0, 2],
                volume: 0x0506_0708,
                ok: 1,
            }
        );

        raw.bytes[10] = 0xFF;
        assert_eq!(
            ja2_audio_ambient_record(raw),
            Ja2AudioAmbientRecord {
                min_time: 0,
                max_time: 0,
                category: 0,
                filename: [0; 100],
                padding: [0; 3],
                volume: 0,
                ok: 0,
            }
        );
    }
}
