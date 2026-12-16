#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ReadFile,
    ListProfiles,
    ReadProfile,
    AddWritable,
    AddReadonly,
    ReadLocation,
    DefaultWritable,
    Mount,
    Exclusive,
    NoFiles,
    FileError,
    NoProfiles,
    Duplicate,
    NoLocations,
    MountError,
}

fn finish_profile(writable: bool, remaining: bool) -> Action {
    if remaining {
        Action::ReadProfile
    } else if writable {
        Action::Mount
    } else {
        Action::DefaultWritable
    }
}

pub fn step(phase: u8, writable_seen: u8, result: u8, more: u8) -> Option<(Action, bool)> {
    use Action::*;

    if writable_seen > 1 || result > 1 || more > 1 {
        return None;
    }

    let writable = writable_seen == 1;
    let action = match (phase, writable, result == 1, more == 1) {
        (0, false, false, true) => ReadFile,
        (0, false, false, false) => NoFiles,
        (1, false, false, _) => FileError,
        (1, false, true, true) => ReadFile,
        (1, false, true, false) => ListProfiles,
        (2, false, false, true) => ReadProfile,
        (2, false, false, false) => NoProfiles,
        (3, _, false, false) => AddReadonly,
        (3, false, true, false) => AddWritable,
        (3, true, true, false) => Duplicate,
        (4, _, false, true) | (5, _, _, true) => ReadLocation,
        (4, _, false, false) => NoLocations,
        (5, _, remaining, false) | (6, true, false, remaining) => {
            finish_profile(writable, remaining)
        }
        (7, true, true, false) => Exclusive,
        (7, true, false, false) => MountError,
        _ => return None,
    };
    Some((
        action,
        writable || matches!(action, AddWritable | DefaultWritable),
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtualPath {
    Accepted,
    RootedOrColon,
    DotDot,
}

fn separator(byte: u8) -> bool {
    matches!(byte, b'/' | b'\\')
}

pub fn virtual_path(path: &[u8]) -> VirtualPath {
    if path.first().copied().is_some_and(separator) || path.contains(&b':') {
        VirtualPath::RootedOrColon
    } else if path
        .split(|&byte| separator(byte))
        .any(|part| part == b"..")
    {
        VirtualPath::DotDot
    } else {
        VirtualPath::Accepted
    }
}

#[cfg(test)]
mod tests {
    use super::{step, virtual_path, Action, Action::*, VirtualPath::*};

    fn sequence(steps: &[(u8, u8, u8, Action, bool)]) {
        let mut writable = false;
        for &(phase, result, more, action, next_writable) in steps {
            assert_eq!(
                step(phase, u8::from(writable), result, more),
                Some((action, next_writable))
            );
            writable = next_writable;
        }
    }

    #[test]
    fn mount_with_default_writable() {
        sequence(&[
            (0, 0, 1, ReadFile, false),
            (1, 1, 1, ReadFile, false),
            (1, 1, 0, ListProfiles, false),
            (2, 0, 1, ReadProfile, false),
            (3, 0, 0, AddReadonly, false),
            (4, 0, 1, ReadLocation, false),
            (5, 1, 1, ReadLocation, false),
            (5, 1, 0, ReadProfile, false),
            (3, 0, 0, AddReadonly, false),
            (4, 0, 1, ReadLocation, false),
            (5, 0, 0, DefaultWritable, true),
            (7, 1, 0, Exclusive, true),
        ]);
    }

    #[test]
    fn mount_with_declared_writable() {
        sequence(&[
            (0, 0, 1, ReadFile, false),
            (1, 1, 0, ListProfiles, false),
            (2, 0, 1, ReadProfile, false),
            (3, 1, 0, AddWritable, true),
            (6, 0, 1, ReadProfile, true),
            (3, 0, 0, AddReadonly, true),
            (4, 0, 1, ReadLocation, true),
            (5, 0, 0, Mount, true),
            (7, 0, 0, MountError, true),
        ]);
        assert_eq!(step(6, 1, 0, 0), Some((Mount, true)));
    }

    #[test]
    fn errors_preserve_writable() {
        assert_eq!(step(0, 0, 0, 0), Some((NoFiles, false)));
        assert_eq!(step(1, 0, 0, 1), Some((FileError, false)));
        assert_eq!(step(2, 0, 0, 0), Some((NoProfiles, false)));
        assert_eq!(step(3, 1, 1, 0), Some((Duplicate, true)));
        for writable in 0..=1 {
            assert_eq!(step(4, writable, 0, 0), Some((NoLocations, writable == 1)));
        }
    }

    #[test]
    fn rejects_invalid_inputs() {
        for (phase, writable, result, more) in [
            (8, 0, 0, 0),
            (255, 0, 0, 0),
            (0, 1, 0, 0),
            (1, 1, 1, 0),
            (2, 1, 0, 0),
            (0, 0, 1, 0),
            (2, 0, 1, 0),
            (3, 0, 0, 1),
            (4, 1, 1, 0),
            (6, 0, 0, 0),
            (6, 1, 1, 0),
            (7, 0, 1, 0),
            (7, 1, 1, 1),
            (3, 2, 0, 0),
            (1, 0, 255, 0),
            (5, 1, 0, 2),
        ] {
            assert_eq!(step(phase, writable, result, more), None);
        }
    }

    #[test]
    fn portable_virtual_names() {
        for (path, expected) in [
            (&b""[..], Accepted),
            (b"a//./b\\.../..x/x..", Accepted),
            (b"a/\0..\xff/..\0", Accepted),
            (b"/a/..", RootedOrColon),
            (b"\\a", RootedOrColon),
            (b"C:relative", RootedOrColon),
            (b"../a\0:b", RootedOrColon),
            (b"..", DotDot),
            (b"../a", DotDot),
            (b"a/..", DotDot),
            (b"a\\../b", DotDot),
            (b"a\0/..\\b", DotDot),
        ] {
            assert_eq!(virtual_path(path), expected, "{path:?}");
        }
    }
}
