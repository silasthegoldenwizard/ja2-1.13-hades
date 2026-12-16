#![deny(unsafe_op_in_unsafe_fn)]

use ja2_formats::{decode_entry, decode_header, SLF_HEADER_SIZE, SLF_RECORD_SIZE};

pub const JA2_SLF_OK: u32 = 0;
pub const JA2_SLF_INVALID: u32 = 1;
pub const JA2_SLF_INACTIVE: u32 = 2;

#[repr(C)]
pub struct Ja2SlfHeader {
    pub directory_offset: usize,
    pub entry_count: u32,
}

#[repr(C)]
pub struct Ja2SlfEntry {
    pub offset: u32,
    pub length: u32,
}

#[doc = include_str!("../ABI.md")]
#[no_mangle]
pub unsafe extern "C" fn ja2_slf_decode_header(
    data: *const u8,
    len: usize,
    archive_size: usize,
    out: *mut Ja2SlfHeader,
) -> u32 {
    if len != SLF_HEADER_SIZE || data.is_null() || out.is_null() {
        return JA2_SLF_INVALID;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let Ok(header) = decode_header(bytes, archive_size) else {
        return JA2_SLF_INVALID;
    };
    unsafe {
        out.write(Ja2SlfHeader {
            directory_offset: header.directory_offset,
            entry_count: header.entry_count,
        });
    }
    JA2_SLF_OK
}

#[doc = include_str!("../ABI.md")]
#[no_mangle]
pub unsafe extern "C" fn ja2_slf_decode_entry(
    data: *const u8,
    len: usize,
    directory_offset: usize,
    out: *mut Ja2SlfEntry,
) -> u32 {
    if len != SLF_RECORD_SIZE || data.is_null() || out.is_null() {
        return JA2_SLF_INVALID;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    match decode_entry(bytes) {
        Ok(Some(entry)) if entry.extent(directory_offset).is_ok() => {
            unsafe {
                out.write(Ja2SlfEntry {
                    offset: entry.offset,
                    length: entry.length,
                });
            }
            JA2_SLF_OK
        }
        Ok(None) => JA2_SLF_INACTIVE,
        _ => JA2_SLF_INVALID,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn header_checks_buffer_and_file_size() {
        let header = [0; SLF_HEADER_SIZE];
        let mut out = Ja2SlfHeader {
            directory_offset: usize::MAX,
            entry_count: u32::MAX,
        };
        unsafe {
            assert_eq!(
                ja2_slf_decode_header(ptr::null(), header.len(), header.len(), &mut out),
                JA2_SLF_INVALID
            );
            assert_eq!(
                ja2_slf_decode_header(header.as_ptr(), header.len(), header.len(), ptr::null_mut()),
                JA2_SLF_INVALID
            );
            assert_eq!(
                ja2_slf_decode_header(header.as_ptr(), header.len() - 1, header.len(), &mut out),
                JA2_SLF_INVALID
            );
            assert_eq!(
                ja2_slf_decode_header(header.as_ptr(), header.len(), header.len() - 1, &mut out),
                JA2_SLF_INVALID
            );
            assert_eq!(out.directory_offset, usize::MAX);
            assert_eq!(
                ja2_slf_decode_header(header.as_ptr(), header.len(), header.len(), &mut out),
                JA2_SLF_OK
            );
        }
        assert_eq!((out.directory_offset, out.entry_count), (header.len(), 0));
    }

    #[test]
    fn entry_distinguishes_invalid_inactive_and_valid() {
        let mut record = [0; SLF_RECORD_SIZE];
        let mut out = Ja2SlfEntry {
            offset: u32::MAX,
            length: u32::MAX,
        };
        let directory = SLF_HEADER_SIZE + 1;
        unsafe {
            assert_eq!(
                ja2_slf_decode_entry(record.as_ptr(), record.len(), directory, &mut out),
                JA2_SLF_INVALID
            );
            record[264] = 255;
            assert_eq!(
                ja2_slf_decode_entry(record.as_ptr(), record.len(), directory, &mut out),
                JA2_SLF_INACTIVE
            );
            assert_eq!((out.offset, out.length), (u32::MAX, u32::MAX));
            record[264] = 0;
            record[256..260].copy_from_slice(&(SLF_HEADER_SIZE as u32).to_le_bytes());
            record[260..264].copy_from_slice(&1u32.to_le_bytes());
            assert_eq!(
                ja2_slf_decode_entry(record.as_ptr(), record.len(), directory, &mut out),
                JA2_SLF_OK
            );
        }
        assert_eq!((out.offset, out.length), (SLF_HEADER_SIZE as u32, 1));
    }
}
