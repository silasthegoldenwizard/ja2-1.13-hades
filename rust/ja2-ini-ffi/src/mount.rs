use ja2_formats::ini::mount::{self, Action, VirtualPath};

pub const JA2_MOUNT_INVALID: u32 = 0;
pub const JA2_MOUNT_READ_FILE: u32 = 1;
pub const JA2_MOUNT_LIST_PROFILES: u32 = 2;
pub const JA2_MOUNT_READ_PROFILE: u32 = 3;
pub const JA2_MOUNT_ADD_WRITABLE: u32 = 4;
pub const JA2_MOUNT_ADD_READONLY: u32 = 5;
pub const JA2_MOUNT_READ_LOCATION: u32 = 6;
pub const JA2_MOUNT_DEFAULT_WRITABLE: u32 = 7;
pub const JA2_MOUNT_MOUNT: u32 = 8;
pub const JA2_MOUNT_EXCLUSIVE: u32 = 9;
pub const JA2_MOUNT_NO_FILES: u32 = 10;
pub const JA2_MOUNT_FILE_ERROR: u32 = 11;
pub const JA2_MOUNT_NO_PROFILES: u32 = 12;
pub const JA2_MOUNT_DUPLICATE: u32 = 13;
pub const JA2_MOUNT_NO_LOCATIONS: u32 = 14;
pub const JA2_MOUNT_MOUNT_ERROR: u32 = 15;

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Ja2IniMount {
    pub action: u32,
    pub writable: u32,
}

#[no_mangle]
pub extern "C" fn ja2_ini_mount(phase: u8, writable_seen: u8, result: u8, more: u8) -> Ja2IniMount {
    let Some((action, writable)) = mount::step(phase, writable_seen, result, more) else {
        return Ja2IniMount {
            action: JA2_MOUNT_INVALID,
            writable: 0,
        };
    };

    let action = match action {
        Action::ReadFile => JA2_MOUNT_READ_FILE,
        Action::ListProfiles => JA2_MOUNT_LIST_PROFILES,
        Action::ReadProfile => JA2_MOUNT_READ_PROFILE,
        Action::AddWritable => JA2_MOUNT_ADD_WRITABLE,
        Action::AddReadonly => JA2_MOUNT_ADD_READONLY,
        Action::ReadLocation => JA2_MOUNT_READ_LOCATION,
        Action::DefaultWritable => JA2_MOUNT_DEFAULT_WRITABLE,
        Action::Mount => JA2_MOUNT_MOUNT,
        Action::Exclusive => JA2_MOUNT_EXCLUSIVE,
        Action::NoFiles => JA2_MOUNT_NO_FILES,
        Action::FileError => JA2_MOUNT_FILE_ERROR,
        Action::NoProfiles => JA2_MOUNT_NO_PROFILES,
        Action::Duplicate => JA2_MOUNT_DUPLICATE,
        Action::NoLocations => JA2_MOUNT_NO_LOCATIONS,
        Action::MountError => JA2_MOUNT_MOUNT_ERROR,
    };
    Ja2IniMount {
        action,
        writable: u32::from(writable),
    }
}

/// # Safety
/// If `data` is non-null and the range is representable and non-wrapping,
/// it must contain `length` live, readable, initialized bytes from one allocation.
/// The bytes must not be mutated during the call. The pointer is not retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_ini_virtual_path(data: *const u8, length: usize) -> u32 {
    if !super::valid(data, length) {
        return 3;
    }

    let path = if length == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, length) }
    };
    match mount::virtual_path(path) {
        VirtualPath::Accepted => 0,
        VirtualPath::RootedOrColon => 1,
        VirtualPath::DotDot => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_abi() {
        assert_eq!(ja2_ini_mount(255, 1, 0, 0), Ja2IniMount::default());
        assert_eq!(ja2_ini_mount(7, 1, 1, 1), Ja2IniMount::default());
        assert_eq!(
            ja2_ini_mount(3, 0, 1, 0),
            Ja2IniMount {
                action: 4,
                writable: 1
            }
        );
        assert_eq!(
            ja2_ini_mount(7, 1, 0, 0),
            Ja2IniMount {
                action: 15,
                writable: 1
            }
        );
    }

    #[test]
    fn virtual_path_abi() {
        let byte = b"x";
        let wrapping = std::ptr::without_provenance::<u8>(usize::MAX);
        unsafe {
            assert_eq!(ja2_ini_virtual_path(std::ptr::null(), 0), 3);
            assert_eq!(
                ja2_ini_virtual_path(byte.as_ptr(), isize::MAX as usize + 1),
                3
            );
            assert_eq!(ja2_ini_virtual_path(wrapping, 2), 3);
            assert_eq!(ja2_ini_virtual_path(byte.as_ptr(), 0), 0);
            assert_eq!(ja2_ini_virtual_path(b"../:".as_ptr(), 4), 1);
            assert_eq!(ja2_ini_virtual_path(b"..".as_ptr(), 2), 2);
        }
    }
}
