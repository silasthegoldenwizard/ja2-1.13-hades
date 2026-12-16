//! JA2-specific decisions around the PNG decoder and indexed JPC frames.
//! libpng owns decompression, CRC checks, filters and pixel layout.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidHeader,
    InvalidChunk,
    InvalidOffset,
    InvalidLayout,
    TooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub width: u16,
    pub height: u16,
    pub channels: u8,
}

pub fn header(file: &[u8]) -> Result<Header, Error> {
    let h = file.get(..33).ok_or(Error::InvalidHeader)?;
    if &h[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" || h[24] != 8 {
        return Err(Error::InvalidHeader);
    }
    let dimension = |at| {
        let n = u32::from_be_bytes([h[at], h[at + 1], h[at + 2], h[at + 3]]);
        u16::try_from(n)
            .ok()
            .filter(|&v| v != 0)
            .ok_or(Error::InvalidHeader)
    };
    let width = dimension(16usize)?;
    let height = dimension(20usize)?;
    let (channels, bytes) = match h[25] {
        3 => (1, 1),
        2 => (3, 2),
        6 => (4, 4),
        _ => return Err(Error::InvalidHeader),
    };
    // RGB is published as RGB565, so the file limit uses two bytes per pixel.
    (u32::from(width) * u32::from(height))
        .checked_mul(bytes)
        .ok_or(Error::TooLarge)?;
    Ok(Header {
        width,
        height,
        channels,
    })
}

/// Reproduce the engine's post-decode walk. The unit is checked but does
/// not scale the signed offsets. Chunks after IEND are ignored.
pub fn offsets(file: &[u8]) -> Result<(i16, i16), Error> {
    let mut rest = file.get(8..).ok_or(Error::InvalidChunk)?;
    let mut found = None;
    while !rest.is_empty() {
        let (prefix, body) = rest.split_at_checked(8).ok_or(Error::InvalidChunk)?;
        let size = u32::from_be_bytes([prefix[0], prefix[1], prefix[2], prefix[3]]) as usize;
        let (data, trailer) = body.split_at_checked(size).ok_or(Error::InvalidChunk)?;
        rest = trailer.get(4..).ok_or(Error::InvalidChunk)?;
        match &prefix[4..] {
            b"oFFs" => {
                if found.is_some() || data.len() != 9 || data[8] > 1 {
                    return Err(Error::InvalidOffset);
                }
                let coordinate = |at: usize| {
                    let value =
                        i32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
                    i16::try_from(value).map_err(|_| Error::InvalidOffset)
                };
                found = Some((coordinate(0)?, coordinate(4)?));
            }
            b"IEND" if size != 0 => return Err(Error::InvalidChunk),
            b"IEND" => break,
            _ => {}
        }
    }
    Ok(found.unwrap_or_default())
}

fn runs(mut row: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    std::iter::from_fn(move || {
        let zero = *row.first()? == 0;
        let len = row
            .iter()
            .take(127)
            .take_while(|&&v| (v == 0) == zero)
            .count();
        let (span, rest) = row.split_at(len);
        row = rest;
        Some(if zero {
            (0x80 | len as u8, &[][..])
        } else {
            (len as u8, span)
        })
    })
}

/// Index zero is transparent in JA2's PNG encoder, unlike a literal zero
/// already present in an encoded STCI frame.
pub fn etrle_size(pixels: &[u8], width: u16, height: u16) -> Result<u32, Error> {
    let width = usize::from(width);
    if width == 0 || height == 0 || pixels.len() != width * usize::from(height) {
        return Err(Error::InvalidLayout);
    }
    let mut size = u32::from(height);
    for row in pixels.chunks_exact(width) {
        for (_, literal) in runs(row) {
            size = size
                .checked_add(1 + literal.len() as u32)
                .ok_or(Error::TooLarge)?;
        }
    }
    Ok(size)
}

/// Measure the entire frame before touching the destination.
pub fn encode_etrle(
    pixels: &[u8],
    width: u16,
    height: u16,
    output: &mut [u8],
) -> Result<u32, Error> {
    let size = etrle_size(pixels, width, height)?;
    if output.len() != size as usize {
        return Err(Error::InvalidLayout);
    }
    let mut at = 0;
    for row in pixels.chunks_exact(usize::from(width)) {
        for (control, literal) in runs(row) {
            output[at] = control;
            at += 1;
            output[at..at + literal.len()].copy_from_slice(literal);
            at += literal.len();
        }
        output[at] = 0;
        at += 1;
    }
    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stci::Subimage;

    fn file(w: u32, h: u32, kind: u8) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(w.to_be_bytes());
        bytes.extend(h.to_be_bytes());
        bytes.extend([8, kind, 0, 0, 0, 0, 0, 0, 0]);
        bytes
    }

    fn chunk(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut out = (data.len() as u32).to_be_bytes().to_vec();
        out.extend(name);
        out.extend(data);
        out.extend([0; 4]);
        out
    }

    fn location(x: i32, y: i32, unit: u8) -> Vec<u8> {
        let mut v = x.to_be_bytes().to_vec();
        v.extend(y.to_be_bytes());
        v.push(unit);
        chunk(b"oFFs", &v)
    }

    #[test]
    fn header_bounds_depend_on_published_depth() {
        for (kind, channels, max_height) in [(2, 3, 32768), (3, 1, 65535), (6, 4, 16384)] {
            let f = file(65535, max_height, kind);
            assert_eq!(
                header(&f),
                Ok(Header {
                    width: 65535,
                    height: max_height as u16,
                    channels
                })
            );
            for n in 0..33 {
                assert!(header(&f[..n]).is_err());
            }
            assert!(header(&file(65535, max_height + 1, kind)).is_err());
            for (w, h) in [(65536, 1), (0, 1), (1, 0), (1, 65536)] {
                assert!(header(&file(w, h, kind)).is_err());
            }
            for at in (0..16).chain([24]) {
                let mut other = f.clone();
                other[at] ^= 1;
                assert!(header(&other).is_err());
            }
        }
        for kind in (0..=255).filter(|v| !matches!(v, 2 | 3 | 6)) {
            assert!(header(&file(1, 1, kind)).is_err());
        }
    }

    #[test]
    fn signed_offsets_are_unique_and_end_at_iend() {
        let base = file(1, 1, 3);
        assert_eq!(offsets(&base), Ok((0, 0)));
        for unit in 0..=1 {
            let offset = location(-32768, 32767, unit);
            let mut good = base.clone();
            good.extend(chunk(b"IDAT", &[9, 8, 7]));
            good.extend(&offset);
            assert_eq!(offsets(&good), Ok((-32768, 32767)));
            assert_eq!(
                offsets(&[&good[..], &offset].concat()),
                Err(Error::InvalidOffset)
            );
            good.extend(chunk(b"IEND", &[]));
            good.extend(offset);
            assert_eq!(offsets(&good), Ok((-32768, 32767)));
        }
        for invalid in [
            location(-32769, 0, 1),
            location(0, 32768, 1),
            location(2, 3, 2),
            chunk(b"oFFs", &[0; 8]),
            chunk(b"IEND", &[7]),
            vec![255; 15],
        ] {
            assert!(offsets(&[&base[..], &invalid].concat()).is_err());
        }
        let off = location(1, -2, 0);
        for n in 1..off.len() {
            assert!(offsets(&[&base[..], &off[..n]].concat()).is_err());
        }
    }

    #[test]
    fn exact_runs_and_atomic_capacity_rejection() {
        let mut row = vec![0; 128];
        row.extend([9; 128]);
        let mut expected = vec![255, 129, 127];
        expected.extend([9; 127]);
        expected.extend([1, 9, 0]);
        let mut output = vec![0xaa; expected.len()];
        assert!(encode_etrle(&row, 256, 1, &mut output[1..]).is_err());
        assert_eq!(output, vec![0xaa; expected.len()]);
        assert_eq!(
            encode_etrle(&row, 256, 1, &mut output).unwrap() as usize,
            expected.len()
        );
        assert_eq!(output, expected);
        assert!(etrle_size(&row, 0, 1).is_err());
        assert!(etrle_size(&row, 1, 255).is_err());
    }

    #[test]
    fn all_two_row_patterns_round_trip_through_the_stci_reader() {
        for pattern in 0..4096 {
            let raw: Vec<u8> = (0..12)
                .map(|i| if pattern & (1 << i) == 0 { 0 } else { 255 - i })
                .collect();
            let mut data = vec![0; etrle_size(&raw, 6, 2).unwrap() as usize];
            encode_etrle(&raw, 6, 2, &mut data).unwrap();
            let frame = Subimage {
                width: 6,
                height: 2,
                offset_x: 0,
                offset_y: 0,
                data_offset: 0,
                data: &data,
            };
            assert_eq!(frame.encoded_len(), Ok(data.len()));
            let mut decoded = vec![0; 12];
            frame
                .visit_literals(|y, x, literal| {
                    assert!(!literal.contains(&0));
                    let at = usize::from(y * 6 + x);
                    decoded[at..at + literal.len()].copy_from_slice(literal);
                })
                .unwrap();
            assert_eq!(decoded, raw);
        }
    }
}
