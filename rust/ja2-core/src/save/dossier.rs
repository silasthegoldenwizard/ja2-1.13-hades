#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dossier {
    pub date: u32,
    pub first: [u8; 128],
    pub second: [u8; 128],
    pub code: u8,
    pub format: u8,
    pub read: u8,
}

impl Dossier {
    pub fn decode(data: [u8; 263]) -> Self {
        let mut first = [0; 128];
        let mut second = [0; 128];

        for (path, bytes) in [(&mut first, &data[5..133]), (&mut second, &data[133..261])] {
            path.copy_from_slice(bytes);
            if !path.contains(&0) {
                path[127] = 0;
            }
        }

        Self {
            date: u32::from_le_bytes([data[1], data[2], data[3], data[4]]),
            first,
            second,
            code: data[0],
            format: data[261],
            read: data[262],
        }
    }

    pub fn encode(self) -> [u8; 263] {
        fn write_path(out: &mut [u8], path: &[u8; 128]) {
            let len = path.iter().position(|&byte| byte == 0).unwrap_or(127);
            out[..len].copy_from_slice(&path[..len]);
        }

        let mut data = [0; 263];
        data[0] = self.code;
        data[1..5].copy_from_slice(&self.date.to_le_bytes());
        write_path(&mut data[5..133], &self.first);
        write_path(&mut data[133..261], &self.second);
        data[261] = self.format;
        data[262] = self.read;
        data
    }
}

pub fn unread(selected: i32, index: i32, read: u8) -> i32 {
    if read == 0 {
        index
    } else {
        selected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_boundaries_and_path_rules() {
        let mut raw = [0xfe; 263];
        raw[..5].copy_from_slice(&[0x81, 0x98, 0xba, 0xdc, 0xfe]);
        raw[5..133].fill(0x80);
        raw[6] = 0;
        raw[261..].copy_from_slice(&[0x82, 0xff]);

        let record = Dossier::decode(raw);
        assert_eq!(record.date, 0xfedc_ba98);
        assert_eq!(
            [record.code, record.format, record.read],
            [0x81, 0x82, 0xff]
        );
        assert_eq!(record.first, raw[5..133]);
        assert_eq!(record.second[..127], [0xfe; 127]);
        assert_eq!(record.second[127], 0);

        let mut expected = raw;
        expected[6..133].fill(0);
        expected[260] = 0;
        assert_eq!(record.encode(), expected);
        assert_eq!(
            Dossier {
                second: [0xfe; 128],
                ..record
            }
            .encode(),
            expected
        );
    }

    #[test]
    fn last_unread_wins() {
        assert_eq!(unread(-1, 0, 0x80), -1);
        let reads = [255, 0, 1, 0, 128];
        assert_eq!(
            (0..).zip(reads).fold(-1, |selected, (index, read)| {
                unread(selected, index, read)
            }),
            3
        );
    }
}
