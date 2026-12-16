use std::mem::MaybeUninit;

pub const PCX_HEADER_SIZE: usize = 128;
pub const PCX_PALETTE_SIZE: usize = 768;
pub const TGA_HEADER_SIZE: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PcxPlan {
    pub encoded_length: u32,
    pub width: u16,
    pub height: u16,
    pub bytes_per_line: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TgaPlan {
    pub data_offset: u32,
    pub data_length: u32,
    pub row_bytes: u32,
    pub width: u16,
    pub height: u16,
    pub depth: u8,
    pub descriptor: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterError {
    HeaderSize,
    FileSize,
    Unsupported,
    Dimensions,
    Stride,
    EncodedLength,
    OutputSize,
    InvalidRun,
    TruncatedRun,
    ScanlineOverflow,
    ScanlineUnderflow,
    TrailingData,
    RowIndex,
}

fn le16(bytes: &[u8]) -> u16 {
    u16::from_le_bytes([bytes[0], bytes[1]])
}

pub fn parse_pcx_header(header: &[u8], file_size: u64) -> Result<PcxPlan, RasterError> {
    let header: &[u8; PCX_HEADER_SIZE] = header.try_into().map_err(|_| RasterError::HeaderSize)?;
    let fixed = (PCX_HEADER_SIZE + 1 + PCX_PALETTE_SIZE) as u64;
    if file_size < fixed {
        return Err(RasterError::FileSize);
    }
    if header[0] != 10 || header[2] != 1 || header[3] != 8 || header[65] != 1 {
        return Err(RasterError::Unsupported);
    }
    let left = le16(&header[4..6]);
    let top = le16(&header[6..8]);
    let right = le16(&header[8..10]);
    let bottom = le16(&header[10..12]);
    let width = right
        .checked_sub(left)
        .and_then(|extent| extent.checked_add(1))
        .ok_or(RasterError::Dimensions)?;
    let height = bottom
        .checked_sub(top)
        .and_then(|extent| extent.checked_add(1))
        .ok_or(RasterError::Dimensions)?;
    let bytes_per_line = le16(&header[66..68]);
    if bytes_per_line < width {
        return Err(RasterError::Stride);
    }
    let encoded_length = file_size
        .checked_sub(fixed)
        .and_then(|length| u32::try_from(length).ok())
        .filter(|&length| length != 0)
        .ok_or(RasterError::FileSize)?;
    Ok(PcxPlan {
        encoded_length,
        width,
        height,
        bytes_per_line,
    })
}

pub fn decode_pcx(
    encoded: &[u8],
    width: u16,
    height: u16,
    bytes_per_line: u16,
    mut destination: Option<&mut [MaybeUninit<u8>]>,
) -> Result<(), RasterError> {
    if width == 0 || height == 0 {
        return Err(RasterError::Dimensions);
    }
    if bytes_per_line < width {
        return Err(RasterError::Stride);
    }
    if encoded.is_empty() {
        return Err(RasterError::EncodedLength);
    }
    let output_length = usize::from(width)
        .checked_mul(usize::from(height))
        .ok_or(RasterError::OutputSize)?;
    if destination
        .as_ref()
        .is_some_and(|output| output.len() != output_length)
    {
        return Err(RasterError::OutputSize);
    }
    let decoded_length = usize::from(bytes_per_line)
        .checked_mul(usize::from(height))
        .ok_or(RasterError::EncodedLength)?;
    let maximum_decoded = encoded.len().saturating_mul(63);
    if decoded_length > maximum_decoded {
        return Err(RasterError::ScanlineUnderflow);
    }

    let mut offset = 0usize;
    for row in 0..usize::from(height) {
        let mut column = 0usize;
        while column < usize::from(bytes_per_line) {
            let mut value = *encoded.get(offset).ok_or(RasterError::ScanlineUnderflow)?;
            offset += 1;
            let count = if value & 0xc0 == 0xc0 {
                let count = usize::from(value & 0x3f);
                if count == 0 {
                    return Err(RasterError::InvalidRun);
                }
                value = *encoded.get(offset).ok_or(RasterError::TruncatedRun)?;
                offset += 1;
                count
            } else {
                1
            };
            if count > usize::from(bytes_per_line) - column {
                return Err(RasterError::ScanlineOverflow);
            }
            if column < usize::from(width) {
                if let Some(output) = destination.as_deref_mut() {
                    let visible = count.min(usize::from(width) - column);
                    let start = row * usize::from(width) + column;
                    for pixel in &mut output[start..start + visible] {
                        pixel.write(value);
                    }
                }
            }
            column += count;
        }
    }
    if offset != encoded.len() {
        return Err(RasterError::TrailingData);
    }
    Ok(())
}

pub fn parse_tga_header(header: &[u8], file_size: u64) -> Result<TgaPlan, RasterError> {
    let header: &[u8; TGA_HEADER_SIZE] = header.try_into().map_err(|_| RasterError::HeaderSize)?;
    if header[1] > 1 || header[2] != 2 {
        return Err(RasterError::Unsupported);
    }
    let width = le16(&header[12..14]);
    let height = le16(&header[14..16]);
    let depth = header[16];
    let descriptor = header[17];
    if width == 0 || height == 0 {
        return Err(RasterError::Dimensions);
    }
    if (depth != 16 && depth != 24) || descriptor & 0xc0 != 0 {
        return Err(RasterError::Unsupported);
    }
    let pixel_bytes = u64::from(depth / 8);
    let row_bytes = u64::from(width)
        .checked_mul(pixel_bytes)
        .ok_or(RasterError::FileSize)?;
    let data_length = row_bytes
        .checked_mul(u64::from(height))
        .filter(|&length| length <= u64::from(u32::MAX))
        .ok_or(RasterError::FileSize)?;
    let map_bytes = if header[1] == 1 {
        u64::from(le16(&header[5..7]))
            .checked_mul(u64::from(header[7]).div_ceil(8))
            .ok_or(RasterError::FileSize)?
    } else {
        0
    };
    let data_offset = (TGA_HEADER_SIZE as u64)
        .checked_add(u64::from(header[0]))
        .and_then(|offset| offset.checked_add(map_bytes))
        .filter(|&offset| offset <= file_size)
        .ok_or(RasterError::FileSize)?;
    if data_length > file_size - data_offset {
        return Err(RasterError::FileSize);
    }
    Ok(TgaPlan {
        data_offset: u32::try_from(data_offset).map_err(|_| RasterError::FileSize)?,
        data_length: data_length as u32,
        row_bytes: u32::try_from(row_bytes).map_err(|_| RasterError::FileSize)?,
        width,
        height,
        depth,
        descriptor,
    })
}

fn validate_tga_plan(plan: TgaPlan) -> Result<usize, RasterError> {
    if plan.width == 0 || plan.height == 0 {
        return Err(RasterError::Dimensions);
    }
    if (plan.depth != 16 && plan.depth != 24) || plan.descriptor & 0xc0 != 0 {
        return Err(RasterError::Unsupported);
    }
    let row_bytes = usize::from(plan.width)
        .checked_mul(usize::from(plan.depth / 8))
        .ok_or(RasterError::OutputSize)?;
    let output_length = row_bytes
        .checked_mul(usize::from(plan.height))
        .ok_or(RasterError::OutputSize)?;
    if usize::try_from(plan.row_bytes).ok() != Some(row_bytes)
        || usize::try_from(plan.data_length).ok() != Some(output_length)
    {
        return Err(RasterError::OutputSize);
    }
    Ok(row_bytes)
}

pub fn tga_row_extents(plan: TgaPlan, row: u32) -> Result<(usize, usize), RasterError> {
    let row_bytes = validate_tga_plan(plan)?;
    if row >= u32::from(plan.height) {
        return Err(RasterError::RowIndex);
    }
    Ok((row_bytes, plan.data_length as usize))
}

pub fn decode_tga_row(
    plan: TgaPlan,
    row: u32,
    source: &[u8],
    destination: &mut [MaybeUninit<u8>],
) -> Result<(), RasterError> {
    let (row_bytes, output_length) = tga_row_extents(plan, row)?;
    if source.len() != row_bytes || destination.len() != output_length {
        return Err(RasterError::OutputSize);
    }
    let target_y = if plan.descriptor & 0x20 != 0 {
        row as usize
    } else {
        usize::from(plan.height) - row as usize - 1
    };
    let pixel_bytes = usize::from(plan.depth / 8);
    for source_x in 0..usize::from(plan.width) {
        let target_x = if plan.descriptor & 0x10 != 0 {
            usize::from(plan.width) - source_x - 1
        } else {
            source_x
        };
        let source_offset = source_x * pixel_bytes;
        let target_offset = target_y * row_bytes + target_x * pixel_bytes;
        if plan.depth == 24 {
            destination[target_offset].write(source[source_offset + 2]);
            destination[target_offset + 1].write(source[source_offset + 1]);
            destination[target_offset + 2].write(source[source_offset]);
        } else {
            destination[target_offset].write(source[source_offset]);
            destination[target_offset + 1].write(source[source_offset + 1]);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pcx_header(width: u16, height: u16, stride: u16) -> [u8; PCX_HEADER_SIZE] {
        let mut header = [0; PCX_HEADER_SIZE];
        header[..4].copy_from_slice(&[10, 255, 1, 8]);
        header[4..6].copy_from_slice(&7u16.to_le_bytes());
        header[6..8].copy_from_slice(&11u16.to_le_bytes());
        header[8..10].copy_from_slice(&(width + 6).to_le_bytes());
        header[10..12].copy_from_slice(&(height + 10).to_le_bytes());
        header[65] = 1;
        header[66..68].copy_from_slice(&stride.to_le_bytes());
        header
    }

    fn tga_header(depth: u8, descriptor: u8) -> [u8; TGA_HEADER_SIZE] {
        let mut header = [0; TGA_HEADER_SIZE];
        header[0] = 3;
        header[2] = 2;
        header[12..14].copy_from_slice(&3u16.to_le_bytes());
        header[14..16].copy_from_slice(&2u16.to_le_bytes());
        header[16] = depth;
        header[17] = descriptor;
        header
    }

    #[test]
    fn pcx_header_uses_extents_and_wire_stride() {
        let mut header = pcx_header(3, 2, 5);
        let plan = parse_pcx_header(&header, 128 + 9 + 1 + 768).unwrap();
        assert_eq!(
            plan,
            PcxPlan {
                encoded_length: 9,
                width: 3,
                height: 2,
                bytes_per_line: 5,
            }
        );
        header[66..68].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(
            parse_pcx_header(&header, 128 + 9 + 1 + 768),
            Err(RasterError::Stride)
        );
    }

    #[test]
    fn pcx_header_rejects_unrepresentable_extents() {
        let mut header = pcx_header(3, 2, 3);
        header[4..6].copy_from_slice(&0u16.to_le_bytes());
        header[8..10].copy_from_slice(&u16::MAX.to_le_bytes());
        assert_eq!(
            parse_pcx_header(&header, 128 + 1 + 1 + 768),
            Err(RasterError::Dimensions)
        );
        header[8..10].copy_from_slice(&(u16::MAX - 1).to_le_bytes());
        header[66..68].copy_from_slice(&u16::MAX.to_le_bytes());
        assert_eq!(
            parse_pcx_header(&header, 128 + 1 + 1 + 768).unwrap().width,
            u16::MAX
        );
        let mut empty = pcx_header(1, 1, 1);
        assert_eq!(parse_pcx_header(&empty, 897), Err(RasterError::FileSize));
        empty[0] = 0;
        assert_eq!(parse_pcx_header(&empty, 897), Err(RasterError::Unsupported));
    }

    #[test]
    fn pcx_validation_distinguishes_stream_errors() {
        let cases: &[(&[u8], RasterError)] = &[
            (&[0xc0, 1], RasterError::InvalidRun),
            (&[0xc4], RasterError::TruncatedRun),
            (&[0xc5, 1], RasterError::ScanlineOverflow),
            (&[1], RasterError::ScanlineUnderflow),
            (&[0xc4, 1, 2], RasterError::TrailingData),
        ];
        for &(encoded, expected) in cases {
            assert_eq!(decode_pcx(encoded, 4, 1, 4, None), Err(expected));
        }
        assert!(decode_pcx(&[0xff, 7], 63, 1, 63, None).is_ok());
    }

    #[test]
    fn tga_header_accounts_for_id_map_and_trailing_bytes() {
        let mut header = tga_header(24, 0x0f);
        header[1] = 1;
        header[5..7].copy_from_slice(&5u16.to_le_bytes());
        header[7] = 15;
        let plan = parse_tga_header(&header, 18 + 3 + 10 + 18 + 7).unwrap();
        assert_eq!(plan.data_offset, 31);
        assert_eq!(plan.data_length, 18);
        assert_eq!(plan.row_bytes, 9);
        header[1] = 0;
        header[5..8].copy_from_slice(&[0xff, 0xff, 0xff]);
        assert_eq!(
            parse_tga_header(&header, 18 + 3 + 18).unwrap().data_offset,
            21
        );
    }

    #[test]
    fn tga_header_rejects_each_unsupported_class() {
        for (offset, value) in [(1, 2), (2, 10), (16, 32), (17, 0x40), (17, 0x80)] {
            let mut header = tga_header(24, 0);
            header[offset] = value;
            assert_eq!(
                parse_tga_header(&header, 18 + 3 + 18),
                Err(RasterError::Unsupported)
            );
        }
        let header = tga_header(24, 0);
        assert_eq!(
            parse_tga_header(&header, 18 + 3 + 17),
            Err(RasterError::FileSize)
        );
        let mut overflow = tga_header(24, 0);
        overflow[12..14].copy_from_slice(&u16::MAX.to_le_bytes());
        overflow[14..16].copy_from_slice(&u16::MAX.to_le_bytes());
        assert_eq!(
            parse_tga_header(&overflow, u64::from(u32::MAX)),
            Err(RasterError::FileSize)
        );
    }

    #[test]
    fn tga_row_checks_plan_and_extents_before_writing() {
        let plan = parse_tga_header(&tga_header(24, 0), 39).unwrap();
        let mut output = [MaybeUninit::new(0x5a); 18];
        assert_eq!(
            decode_tga_row(plan, 2, &[0; 9], &mut output),
            Err(RasterError::RowIndex)
        );
        let mut invalid = plan;
        invalid.data_length -= 1;
        assert_eq!(
            decode_tga_row(invalid, 0, &[0; 9], &mut output),
            Err(RasterError::OutputSize)
        );
    }
}
