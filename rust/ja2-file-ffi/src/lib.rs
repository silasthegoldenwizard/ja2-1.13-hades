//! Value decisions and non-owning file metadata for the native adapter.

#![deny(unsafe_op_in_unsafe_fn)]

mod io;
mod paths;
mod query;
mod registry;
mod search;

use ja2_core::fileman::{self, opening};

pub const JA2_FILE_OPEN_DENIED: u32 = 0;
pub const JA2_FILE_OPEN_TOPMOST_READ: u32 = 1;
pub const JA2_FILE_OPEN_NAMED_READ: u32 = 2;
pub const JA2_FILE_OPEN_FIRST_WRITABLE: u32 = 3;
pub const JA2_FILE_OPEN_PROBE: u32 = 4;
pub const JA2_FILE_PROFILE_UNREAD: u8 = 2;

pub const JA2_FILE_ORIGIN_BEGIN: u32 = 0;
pub const JA2_FILE_ORIGIN_CURRENT: u32 = 1;
pub const JA2_FILE_ORIGIN_END: u32 = 2;

#[no_mangle]
pub extern "C" fn ja2_file_open(options: u32, next: u64, profile: u8) -> u32 {
    match opening::plan(options, next, profile) {
        opening::Plan::Denied => JA2_FILE_OPEN_DENIED,
        opening::Plan::Top => JA2_FILE_OPEN_TOPMOST_READ,
        opening::Plan::Named => JA2_FILE_OPEN_NAMED_READ,
        opening::Plan::Write => JA2_FILE_OPEN_FIRST_WRITABLE,
        opening::Plan::Probe => JA2_FILE_OPEN_PROBE,
    }
}

#[no_mangle]
pub extern "C" fn ja2_file_size(value: u64) -> u32 {
    fileman::size(value)
}
