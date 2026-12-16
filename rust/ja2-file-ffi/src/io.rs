use crate::registry::{lookup, Ja2FileEntry, EMPTY};
use ja2_core::fileman::io::{self, Completion, Request};

pub const JA2_FILE_IO_DENIED: u32 = 0;
pub const JA2_FILE_IO_EMPTY: u32 = 1;
pub const JA2_FILE_IO_READ: u32 = 2;
pub const JA2_FILE_IO_WRITE: u32 = 3;
pub const JA2_FILE_IO_EXCESS: u32 = 4;
pub const JA2_FILE_IO_SHORT: u32 = 5;
pub const JA2_FILE_IO_EXACT: u32 = 6;

#[repr(C)]
pub struct Ja2FileIoPlan {
    pub entry: Ja2FileEntry,
    pub action: u32,
}

#[repr(C)]
pub struct Ja2FileIoResult {
    pub status: u32,
    pub count: u32,
}

/// C++ hält die rekursive Sperre über Planung, Dateizugriff und Abschluss.
/// Die Registereinträge enthalten geliehene Adressen, Rust dereferenziert sie nie.
#[no_mangle]
pub extern "C" fn ja2_file_begin_io(
    id: u32,
    write_request: u8,
    has_buffer: u8,
    bytes: u32,
) -> Ja2FileIoPlan {
    let (entry, action) = match io::begin(
        lookup(id),
        |entry| entry.write != 0,
        write_request != 0,
        has_buffer != 0,
        bytes,
    ) {
        Request::Denied => (EMPTY, JA2_FILE_IO_DENIED),
        Request::Empty => (EMPTY, JA2_FILE_IO_EMPTY),
        Request::Read(entry) => (entry, JA2_FILE_IO_READ),
        Request::Write(entry) => (entry, JA2_FILE_IO_WRITE),
    };
    Ja2FileIoPlan { entry, action }
}

#[no_mangle]
pub extern "C" fn ja2_file_finish_io(bytes: u32, actual: usize) -> Ja2FileIoResult {
    let (status, count) = match io::complete(bytes, actual) {
        Completion::Short(count) => (JA2_FILE_IO_SHORT, count),
        Completion::Exact(count) => (JA2_FILE_IO_EXACT, count),
        Completion::Excess => (JA2_FILE_IO_EXCESS, 0),
    };
    Ja2FileIoResult { status, count }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_reports_status_and_count_without_using_registry() {
        for (actual, status, count) in [
            (4, JA2_FILE_IO_SHORT, 4),
            (5, JA2_FILE_IO_EXACT, 5),
            (6, JA2_FILE_IO_EXCESS, 0),
        ] {
            let result = ja2_file_finish_io(5, actual);
            assert_eq!((result.status, result.count), (status, count));
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn finish_returns_zero_count_on_high_bit_excess() {
        let result = ja2_file_finish_io(5, (1usize << 32) + 5);
        assert_eq!((result.status, result.count), (JA2_FILE_IO_EXCESS, 0));
    }
}
