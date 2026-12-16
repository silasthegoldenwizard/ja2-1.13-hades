//! STCI metadata and bounded ETRLE subimages following sgp/STCI.cpp.
//! A valid header says nothing about the contents of the compressed streams.

pub const HEADER_SIZE: usize = 64;
const RGB: u32 = 4;
const INDEXED: u32 = 8;
const ZLIB: u32 = 16;
const ETRLE: u32 = 32;
pub const DESCRIPTOR_SIZE: usize = 16;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    ShortHeader,
    BadMagic,
    InvalidFlags,
    InvalidDimensions,
    InvalidDepth,
    InvalidPalette,
    InvalidSubimages,
    InvalidMasks,
    InvalidSize,
    SectionBounds,
    SubimageBounds,
    MissingTerminator,
    RowUnderflow,
    RunOverflow,
    TruncatedLiteral,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Format {
    Indexed {
        colours: u32,
        subimages: u16,
        depths: [u8; 3],
    },
    /// Masks and advisory channel depths in red, green, blue, alpha order.
    Rgb { masks: [u32; 4], depths: [u8; 4] },
}

/// Absolute byte offsets. An absent section starts at the next section.
#[derive(Debug, PartialEq, Eq)]
pub struct Sections {
    pub palette: u32,
    pub subimages: u32,
    pub pixels: u32,
    pub app: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Header {
    pub original_size: u32,
    pub stored_size: u32,
    pub transparent_value: u32,
    pub flags: u32,
    pub width: u16,
    pub height: u16,
    pub depth: u8,
    pub app_data_size: u32,
    pub format: Format,
    pub sections: Sections,
}

/// Only the first 64 bytes are needed. Supply the entire file length separately,
/// including palette, descriptor table, stored pixels and application data.
pub fn decode_header(bytes: &[u8], file_size: usize) -> Result<Header, Error> {
    let h = bytes
        .first_chunk::<HEADER_SIZE>()
        .ok_or(Error::ShortHeader)?;
    if &h[..4] != b"STCI" {
        return Err(Error::BadMagic);
    }
    // FileGetSize and all native section offsets are UINT32.
    let size = u32::try_from(file_size).map_err(|_| Error::SectionBounds)?;
    let advance = |start: u32, length: u32| {
        start
            .checked_add(length)
            .filter(|&end| end <= size)
            .ok_or(Error::SectionBounds)
    };
    let le32 = |i: usize| u32::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3]]);
    let le16 = |i: usize| u16::from_le_bytes([h[i], h[i + 1]]);
    let original_size = le32(4);
    let stored_size = le32(8);
    let flags = le32(16);
    let height = le16(20);
    let width = le16(22);
    let depth = h[44];
    // Bytes 45..48 are padding, including in files with nonzero padding.
    let app_data_size = le32(48);
    let indexed = flags & INDEXED != 0;
    let rgb = flags & RGB != 0;
    let etrle = flags & ETRLE != 0;
    let zlib = flags & ZLIB != 0;
    if indexed == rgb || (etrle && (rgb || zlib)) {
        return Err(Error::InvalidFlags);
    }
    if stored_size == 0 {
        return Err(Error::InvalidSize);
    }
    // ETRLE collections can have a 0x0 canvas and independent frame sizes.
    if !etrle && (width == 0 || height == 0) {
        return Err(Error::InvalidDimensions);
    }

    let palette = HEADER_SIZE as u32;
    let mut subimages = palette;
    let mut pixels = palette;
    let format = if indexed {
        if depth != 8 {
            return Err(Error::InvalidDepth);
        }
        let colours = le32(24);
        if colours != 256 {
            return Err(Error::InvalidPalette);
        }
        let count = le16(28);
        if etrle != (count != 0) {
            return Err(Error::InvalidSubimages);
        }
        subimages = advance(palette, 256 * 3)?;
        // A 16-bit count times 16 always fits in u32.
        pixels = advance(subimages, u32::from(count) * DESCRIPTOR_SIZE as u32)?;
        Format::Indexed {
            colours,
            subimages: count,
            depths: [h[30], h[31], h[32]],
        }
    } else {
        if !matches!(depth, 16 | 24 | 32) {
            return Err(Error::InvalidDepth);
        }
        let masks = [le32(24), le32(28), le32(32), le32(36)];
        let mut used = 0;
        for mask in masks {
            if used & mask != 0 || (depth < 32 && mask >> depth != 0) {
                return Err(Error::InvalidMasks);
            }
            used |= mask;
        }
        if masks[..3].contains(&0) {
            return Err(Error::InvalidMasks);
        }
        Format::Rgb {
            masks,
            depths: [h[40], h[41], h[42], h[43]],
        }
    };

    if !etrle {
        let expected = u32::from(width)
            .checked_mul(u32::from(height))
            .and_then(|n| n.checked_mul(u32::from(depth / 8)))
            .ok_or(Error::InvalidSize)?;
        if original_size != expected || (!zlib && stored_size != expected) {
            return Err(Error::InvalidSize);
        }
    }
    let app = advance(pixels, stored_size)?;
    advance(app, app_data_size)?; // Trailing bytes are permitted.
    Ok(Header {
        original_size,
        stored_size,
        transparent_value: le32(12),
        flags,
        width,
        height,
        depth,
        app_data_size,
        format,
        sections: Sections {
            palette,
            subimages,
            pixels,
            app,
        },
    })
}

/// A logical frame in table order. The encoded span is relative to the pixel
/// section and includes any padding after the last row.
#[derive(Debug, PartialEq, Eq)]
pub struct Subimage<'a> {
    pub data_offset: u32,
    pub data: &'a [u8],
    pub offset_x: i16,
    pub offset_y: i16,
    pub width: u16,
    pub height: u16,
}

/// Read and validate an ETRLE collection from a complete STCI file. Each span is independent:
/// P710 permits shared data, gaps and offsets in any order.
pub fn decode_subimages(bytes: &[u8]) -> Result<Vec<Subimage<'_>>, Error> {
    let h = decode_header(bytes, bytes.len())?;
    if h.flags & ETRLE == 0 {
        return Err(Error::InvalidFlags);
    }
    let start = h.sections.pixels as usize;
    let table = &bytes[h.sections.subimages as usize..start];
    let pixels = &bytes[start..h.sections.app as usize];
    table
        .chunks_exact(DESCRIPTOR_SIZE)
        .map(|record| decode_subimage(record, pixels))
        .collect()
}

/// Check a single wire descriptor against the complete stored pixel section.
/// The native loader reads descriptors incrementally and owns the pixel buffer.
pub fn decode_subimage<'a>(record: &[u8], pixels: &'a [u8]) -> Result<Subimage<'a>, Error> {
    let record: &[u8; DESCRIPTOR_SIZE] = record.try_into().map_err(|_| Error::InvalidSubimages)?;
    let data_offset = u32::from_le_bytes([record[0], record[1], record[2], record[3]]);
    let length = u32::from_le_bytes([record[4], record[5], record[6], record[7]]);
    let end = data_offset
        .checked_add(length)
        .ok_or(Error::SubimageBounds)?;
    let data = pixels
        .get(data_offset as usize..end as usize)
        .ok_or(Error::SubimageBounds)?;
    let frame = Subimage {
        data_offset,
        data,
        offset_x: i16::from_le_bytes([record[8], record[9]]),
        offset_y: i16::from_le_bytes([record[10], record[11]]),
        height: u16::from_le_bytes([record[12], record[13]]),
        width: u16::from_le_bytes([record[14], record[15]]),
    };
    frame.visit_literals(|_, _, _| {})?;
    Ok(frame)
}

impl Subimage<'_> {
    /// Visit opaque runs as (row, column, palette indices). Gaps are transparent.
    /// A literal zero is an opaque pixel. No expanded pixel buffer is allocated.
    pub fn visit_literals(&self, visit: impl FnMut(u16, u16, &[u8])) -> Result<(), Error> {
        self.walk(visit).map(|_| ())
    }

    /// Bytes through the last row terminator. STCI frames allow trailing
    /// padding, whereas a single image loaded into a surface consumes it all.
    pub fn encoded_len(&self) -> Result<usize, Error> {
        self.walk(|_, _, _| {})
    }

    fn walk(&self, mut visit: impl FnMut(u16, u16, &[u8])) -> Result<usize, Error> {
        walk_runs(
            self.width,
            self.height,
            self.data.len(),
            |pos| self.data[pos],
            |row, col, len, literal| {
                if let Some(pos) = literal {
                    visit(row, col, &self.data[pos..pos + usize::from(len)]);
                }
            },
        )
    }
}

/// A missing literal offset denotes a transparent run. Native glyphs may
/// paint its background. Only control bytes are needed to validate a frame.
pub(crate) fn walk_runs(
    width: u16,
    height: u16,
    bytes: usize,
    mut read: impl FnMut(usize) -> u8,
    mut visit: impl FnMut(u16, u16, u16, Option<usize>),
) -> Result<usize, Error> {
    if width == 0 || height == 0 {
        return Ok(0);
    }
    let mut pos = 0;
    for row in 0..height {
        let mut column = 0;
        loop {
            if pos == bytes {
                return Err(Error::MissingTerminator);
            }
            let control = read(pos);
            pos += 1;
            if control == 0 {
                if column != width {
                    return Err(Error::RowUnderflow);
                }
                break;
            }
            let length = u16::from(control & 0x7f);
            if length > width - column {
                return Err(Error::RunOverflow);
            }
            if control & 0x80 == 0 {
                if usize::from(length) > bytes - pos {
                    return Err(Error::TruncatedLiteral);
                }
                visit(row, column, length, Some(pos));
                pos += usize::from(length);
            } else {
                // 0x80 consumes one control byte and advances zero columns.
                visit(row, column, length, None);
            }
            column += length;
        }
    }
    Ok(pos)
}
