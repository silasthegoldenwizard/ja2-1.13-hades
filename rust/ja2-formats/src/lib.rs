//! Read-only JA2 archive, image and text formats.
#![forbid(unsafe_code)]

pub mod encrypted_text;
pub mod font;
pub mod ini;
pub mod native_format;
pub mod native_text;
pub mod pcx_tga;
pub mod png;
pub mod stci;
pub mod xml_language;
pub mod xml_list;
pub mod xml_load;
pub mod xml_map;
pub mod xml_pair;
pub mod xml_post;
pub mod xml_record;
pub mod xml_table;
pub mod xml_text;

pub use encrypted_text::{decode_encrypted_utf16le, EncryptedTextError};
pub use native_format::{
    host_format, host_format_into, host_format_length, validate_host_format, NativeFormatError,
    NativeFormatWidth, ValidatedNativeFormat,
};
pub use native_text::{
    decode_fixed_utf16le_name, native_wide_bytes_to_utf16le, native_wide_bytes_to_utf8,
    native_wide_to_utf16le, native_wide_to_utf8, utf16le_to_native_wide, utf8_to_native_wide,
    NativeTextError,
};
pub use xml_pair::{
    xml_pair_event, XmlPairAction, XmlPairError, XmlPairEvent, XmlPairParts, XmlPairRejection,
    XmlPairSchema, XmlPairState, XML_PAIR_BYTE_CAPACITY, XML_PAIR_ENTRY_COUNT,
    XML_PAIR_FIRST_CAPACITY, XML_PAIR_SECOND_CAPACITY,
};
pub use xml_record::{
    xml_record_event, CampaignRecord, ImpVoiceRecord, LoadScreenRecord, OldAimRecord,
    XmlRecordAction, XmlRecordError, XmlRecordEvent, XmlRecordParts, XmlRecordRejection,
    XmlRecordSchema, XmlRecordState, XmlRecordValue, CAMPAIGN_ENTRY_COUNT, CAMPAIGN_TEXT_CAPACITY,
    CAMPAIGN_TEXT_COUNT, IMP_VOICE_NAME_CAPACITY, LOAD_SCREEN_ENTRY_COUNT,
    LOAD_SCREEN_NAME_CAPACITY, OLD_AIM_BIO_CAPACITY, OLD_AIM_ENTRY_COUNT, OLD_AIM_NAME_CAPACITY,
    OLD_AIM_NICKNAME_CAPACITY, XML_RECORD_BYTE_CAPACITY,
};
pub use xml_table::{
    xml_table_event, XmlTableAction, XmlTableError, XmlTableEvent, XmlTableParts,
    XmlTableRejection, XmlTableSchema, XmlTableState, XML_TABLE_BYTE_CAPACITY,
    XML_TABLE_ENTRY_COUNT, XML_TABLE_TEXT_CAPACITY,
};
pub use xml_text::{
    xml_text_data, xml_text_end, xml_text_start, XmlTextAction, XmlTextData, XmlTextEnd,
    XmlTextError, XmlTextStage, XmlTextStart, XmlTextState, XmlTextTag,
};

use std::collections::BTreeMap;
use std::ops::Range;

pub const SLF_HEADER_SIZE: usize = 532;
pub const SLF_RECORD_SIZE: usize = 280;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    ShortHeader,
    InvalidDirectory,
    MissingNul,
    InvalidUtf8,
    InvalidExtent,
    DuplicatePath,
    NotFound,
}

#[derive(Debug)]
pub struct Entry<'a> {
    /// Includes the library prefix and preserves case.
    pub path: String,
    pub offset: usize,
    pub length: usize,
    data: &'a [u8],
}

pub struct Slf<'a> {
    entries: BTreeMap<String, Entry<'a>>,
}

fn terminated(field: &[u8]) -> Result<&[u8], Error> {
    let end = field
        .iter()
        .position(|&b| b == 0)
        .ok_or(Error::MissingNul)?;
    Ok(&field[..end])
}

pub struct RawHeader<'a> {
    pub prefix: &'a [u8],
    pub directory_offset: usize,
    pub entry_count: u32,
}

pub struct RawEntry<'a> {
    pub name: &'a [u8],
    pub offset: u32,
    pub length: u32,
}

pub fn decode_header(bytes: &[u8], archive_size: usize) -> Result<RawHeader<'_>, Error> {
    let header = bytes
        .first_chunk::<SLF_HEADER_SIZE>()
        .ok_or(Error::ShortHeader)?;
    let count = i32::from_le_bytes(header[512..516].try_into().unwrap());
    let size = usize::try_from(count)
        .ok()
        .and_then(|n| n.checked_mul(SLF_RECORD_SIZE))
        .ok_or(Error::InvalidDirectory)?;
    let directory_offset = archive_size
        .checked_sub(size)
        .filter(|&n| n >= SLF_HEADER_SIZE)
        .ok_or(Error::InvalidDirectory)?;
    terminated(&header[..256])?;
    Ok(RawHeader {
        prefix: terminated(&header[256..512])?,
        directory_offset,
        entry_count: count as u32,
    })
}

pub fn decode_entry(bytes: &[u8]) -> Result<Option<RawEntry<'_>>, Error> {
    let record = bytes
        .first_chunk::<SLF_RECORD_SIZE>()
        .ok_or(Error::InvalidDirectory)?;
    if record[264] != 0 {
        return Ok(None);
    }
    Ok(Some(RawEntry {
        name: terminated(&record[..256])?,
        offset: u32::from_le_bytes(record[256..260].try_into().unwrap()),
        length: u32::from_le_bytes(record[260..264].try_into().unwrap()),
    }))
}

impl RawEntry<'_> {
    pub fn extent(&self, directory_offset: usize) -> Result<Range<usize>, Error> {
        let offset = self.offset as usize;
        let end = offset
            .checked_add(self.length as usize)
            .ok_or(Error::InvalidExtent)?;
        if offset < SLF_HEADER_SIZE || end > directory_offset {
            return Err(Error::InvalidExtent);
        }
        Ok(offset..end)
    }
}

fn path(raw: &str) -> String {
    let mut parts = Vec::new();
    for part in raw.split(['/', '\\']) {
        match part {
            "" | "." => continue,
            ".." if parts.last().is_some_and(|&prev| prev != "..") => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

impl<'a> Slf<'a> {
    pub fn open(bytes: &'a [u8]) -> Result<Self, Error> {
        let header = decode_header(bytes, bytes.len())?;
        let prefix = std::str::from_utf8(header.prefix).map_err(|_| Error::InvalidUtf8)?;
        let mut entries = BTreeMap::new();
        for record in bytes[header.directory_offset..].chunks_exact(SLF_RECORD_SIZE) {
            let Some(entry) = decode_entry(record)? else {
                continue;
            };
            let filename = std::str::from_utf8(entry.name).map_err(|_| Error::InvalidUtf8)?;
            let extent = entry.extent(header.directory_offset)?;
            let path = path(&format!("{prefix}/{filename}"));
            let key = path.to_ascii_uppercase();
            let entry = Entry {
                path,
                offset: extent.start,
                length: extent.len(),
                data: &bytes[extent],
            };
            if entries.insert(key, entry).is_some() {
                return Err(Error::DuplicatePath);
            }
        }
        Ok(Self { entries })
    }

    /// Active entries in ASCII-folded path order.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = &Entry<'a>> {
        self.entries.values()
    }

    /// Match bfVFS's C-locale lookup for ordinary relative paths.
    pub fn read(&self, query: &str) -> Result<&'a [u8], Error> {
        self.entries
            .get(&path(query).to_ascii_uppercase())
            .map(|entry| entry.data)
            .ok_or(Error::NotFound)
    }
}
