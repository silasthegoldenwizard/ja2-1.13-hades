//! Reine Pfadbildung und Übergänge für den Schattentabellen-Cache.

pub const NAME_CAPACITY: usize = 32;
pub const PATH_CAPACITY: usize = 48;
pub const TABLE_BYTES: u16 = 512;
const TABLE_COUNT: u8 = 16;

/// Der erste Punkt beendet den Namen. Vor dem NUL dürfen beliebige Bytes stehen.
pub fn shade_path(name: &[u8; NAME_CAPACITY]) -> Option<[u8; PATH_CAPACITY]> {
    const PREFIX: &[u8] = b"ShadeTables\\";
    const SUFFIX: &[u8] = b"sha\0";

    const _: () = assert!(PREFIX.len() + NAME_CAPACITY - 1 + SUFFIX.len() <= PATH_CAPACITY);

    let end = name.iter().position(|&byte| byte == 0)?;
    let dot = name[..end].iter().position(|&byte| byte == b'.')?;
    let stem = &name[..=dot];
    let suffix_start = PREFIX.len() + stem.len();

    let mut path = [0; PATH_CAPACITY];
    path[..PREFIX.len()].copy_from_slice(PREFIX);
    path[PREFIX.len()..suffix_start].copy_from_slice(stem);
    path[suffix_start..suffix_start + SUFFIX.len()].copy_from_slice(SUFFIX);
    Some(path)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Load,
    Save,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Slot(u8);

impl Slot {
    pub const FIRST: Self = Self(0);

    pub fn new(index: u8) -> Option<Self> {
        (index < TABLE_COUNT).then_some(Self(index))
    }

    pub fn index(self) -> u8 {
        self.0
    }

    fn next(self) -> Option<Self> {
        Self::new(self.0 + 1)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Previous {
    Start,
    Exists(bool),
    Open(bool),
    Read { slot: Slot, ok: bool, count: u32 },
    // Jede normale Rückkehr von FileWrite zählt, unabhängig von ihrem Ergebnis.
    Write(Slot),
    Close(bool),
    CloseFail,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Exists,
    Open,
    Read(Slot),
    Write(Slot),
    Close,
    // Nach einem Lesefehler trotzdem das Handle schließen.
    CloseFail,
    // C++ übernimmt bzw. verwirft alle 16 Tabellen in Slot-Reihenfolge.
    Publish,
    Discard,
    Reject,
    // C++ führt FileClose(0) und die Assertion aus und liefert FALSE.
    FailedCreate,
    Saved,
}

pub fn step(kind: Kind, previous: Previous) -> Option<Action> {
    let action = match (kind, previous) {
        (Kind::Load, Previous::Start) => Action::Exists,
        (Kind::Save, Previous::Start) | (Kind::Load, Previous::Exists(true)) => Action::Open,
        (Kind::Load, Previous::Exists(false) | Previous::Open(false)) => Action::Reject,
        (Kind::Save, Previous::Open(false)) => Action::FailedCreate,
        (Kind::Load, Previous::Open(true)) => Action::Read(Slot::FIRST),
        (Kind::Save, Previous::Open(true)) => Action::Write(Slot::FIRST),
        (
            Kind::Load,
            Previous::Read {
                slot,
                ok: true,
                count,
            },
        ) if count == u32::from(TABLE_BYTES) => slot.next().map_or(Action::Close, Action::Read),
        (Kind::Load, Previous::Read { .. }) => Action::CloseFail,
        (Kind::Save, Previous::Write(slot)) => slot.next().map_or(Action::Close, Action::Write),
        (Kind::Load, Previous::Close(true)) => Action::Publish,
        (Kind::Load, Previous::Close(false) | Previous::CloseFail) => Action::Discard,
        (Kind::Save, Previous::Close(true)) => Action::Saved,
        _ => return None,
    };
    Some(action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfad_verwendet_rohe_bytes_und_den_ersten_punkt_vor_nul() {
        let mut name = [0xff; NAME_CAPACITY];
        name[..7].copy_from_slice(b"\xfe.a.b\0.");
        let path = shade_path(&name).unwrap();
        let expected = b"ShadeTables\\\xfe.sha\0";
        assert_eq!(&path[..expected.len()], expected);
        assert!(path[expected.len()..].iter().all(|&byte| byte == 0));

        name[..4].copy_from_slice(b"a\0b.");
        assert_eq!(shade_path(&name), None);
    }

    #[test]
    fn punkt_am_letzten_nutzbaren_platz() {
        let mut name = [b'x'; NAME_CAPACITY];
        name[30] = b'.';
        name[31] = 0;
        let mut expected = [0; PATH_CAPACITY];
        expected[..12].copy_from_slice(b"ShadeTables\\");
        expected[12..43].copy_from_slice(&name[..31]);
        expected[43..47].copy_from_slice(b"sha\0");
        assert_eq!(shade_path(&name), Some(expected));

        name[31] = b'.';
        assert_eq!(shade_path(&name), None);
    }

    #[test]
    fn lesefehler_erfordern_schliessen_und_verwerfen() {
        for (ok, count) in [(false, 512), (true, 511), (true, 513), (true, u32::MAX)] {
            assert_eq!(
                step(
                    Kind::Load,
                    Previous::Read {
                        slot: Slot::FIRST,
                        ok,
                        count,
                    },
                ),
                Some(Action::CloseFail)
            );
        }
        assert_eq!(step(Kind::Load, Previous::CloseFail), Some(Action::Discard));
        assert_eq!(
            step(Kind::Load, Previous::Close(false)),
            Some(Action::Discard)
        );
        assert_eq!(step(Kind::Save, Previous::Close(false)), None);
        assert_eq!(Slot::new(16), None);
    }
}
