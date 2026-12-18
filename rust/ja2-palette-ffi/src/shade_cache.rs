//! Zeigerfreie C-ABI für den Schattencache. C++ besitzt Handle, Tabellen und Speicher.

use ja2_core::shade_cache::{shade_path, step, Action, Kind, Previous, Slot, TABLE_BYTES};
use std::mem::{offset_of, size_of};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2ShadeName {
    pub bytes: [u8; 32],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2ShadePath {
    pub bytes: [u8; 48],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2ShadeCacheStep {
    pub action: u8,
    pub slot: u8,
    pub bytes: u16,
}

const _: () = {
    assert!(size_of::<Ja2ShadeName>() == 32);
    assert!(size_of::<Ja2ShadePath>() == 48);
    assert!(size_of::<Ja2ShadeCacheStep>() == 4);
    assert!(offset_of!(Ja2ShadeCacheStep, action) == 0);
    assert!(offset_of!(Ja2ShadeCacheStep, slot) == 1);
    assert!(offset_of!(Ja2ShadeCacheStep, bytes) == 2);
};

// C++ kopiert den Namen bis einschließlich NUL in ein vorinitialisiertes Feld.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_shade_path(name: Ja2ShadeName) -> Ja2ShadePath {
    Ja2ShadePath {
        bytes: shade_path(&name.bytes).unwrap_or([0; 48]),
    }
}

fn decode_previous(previous: u8, slot: u8, status: u8, count: u32) -> Option<Previous> {
    if status > 1 || (!matches!(previous, 3 | 4) && slot != 0) || (previous != 3 && count != 0) {
        return None;
    }

    let ok = status == 1;
    Some(match previous {
        0 if !ok => Previous::Start,
        1 => Previous::Exists(ok),
        2 => Previous::Open(ok),
        3 => Previous::Read {
            slot: Slot::new(slot)?,
            ok,
            count,
        },
        4 if !ok => Previous::Write(Slot::new(slot)?),
        5 => Previous::Close(ok),
        6 => Previous::CloseFail,
        _ => return None,
    })
}

impl From<Action> for Ja2ShadeCacheStep {
    fn from(action: Action) -> Self {
        let (action, slot, bytes) = match action {
            Action::Exists => (1, 0, 0),
            Action::Open => (2, 0, 0),
            Action::Read(slot) => (3, slot.index(), TABLE_BYTES),
            Action::Write(slot) => (4, slot.index(), TABLE_BYTES),
            Action::Close => (5, 0, 0),
            Action::CloseFail => (6, 0, 0),
            Action::Publish => (7, 0, 0),
            Action::Discard => (8, 0, 0),
            Action::Reject => (9, 0, 0),
            Action::FailedCreate => (10, 0, 0),
            Action::Saved => (11, 0, 0),
        };
        Self {
            action,
            slot,
            bytes,
        }
    }
}

// C++ meldet die ausgeführte Aktion mit deren Slot zurück.
// Read umfasst Allokation und Lesen. Write meldet bei normaler Rückkehr (0, 0).
// Save-Ausnahmen bleiben in C++. Nach terminalen Aktionen erfolgt kein Rückruf.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_shade_cache(
    kind: u8,
    previous: u8,
    slot: u8,
    status: u8,
    count: u32,
) -> Ja2ShadeCacheStep {
    let kind = match kind {
        0 => Kind::Load,
        1 => Kind::Save,
        _ => return Ja2ShadeCacheStep::default(),
    };

    decode_previous(previous, slot, status, count)
        .and_then(|previous| step(kind, previous))
        .map_or_else(Ja2ShadeCacheStep::default, Ja2ShadeCacheStep::from)
}

#[cfg(test)]
mod tests {
    use super::{ja2_palette_shade_cache as cache, *};

    fn reply(kind: u8, issued: Ja2ShadeCacheStep, status: u8, count: u32) -> Ja2ShadeCacheStep {
        cache(kind, issued.action, issued.slot, status, count)
    }

    fn expected(action: u8, slot: u8, bytes: u16) -> Ja2ShadeCacheStep {
        Ja2ShadeCacheStep {
            action,
            slot,
            bytes,
        }
    }

    #[test]
    fn vollstaendige_ablaufe_mit_16_tabellen() {
        for (kind, transfer, status, count, terminal) in [(0, 3, 1, 512, 7), (1, 4, 0, 0, 11)] {
            let mut issued = cache(kind, 0, 0, 0, 0);
            if kind == 0 {
                assert_eq!(issued, expected(1, 0, 0));
                issued = reply(kind, issued, 1, 0);
            }

            assert_eq!(issued, expected(2, 0, 0));
            issued = reply(kind, issued, 1, 0);
            for slot in 0..16 {
                assert_eq!(issued, expected(transfer, slot, 512));
                issued = reply(kind, issued, status, count);
            }

            assert_eq!(issued, expected(5, 0, 0));
            assert_eq!(reply(kind, issued, 1, 0), expected(terminal, 0, 0));
        }
    }

    #[test]
    fn abbrueche_und_schliessfolgen() {
        assert_eq!(cache(0, 1, 0, 0, 0), expected(9, 0, 0));
        assert_eq!(cache(0, 2, 0, 0, 0), expected(9, 0, 0));
        assert_eq!(cache(1, 2, 0, 0, 0), expected(10, 0, 0));
        assert_eq!(cache(0, 5, 0, 0, 0), expected(8, 0, 0));

        for (slot, status, count) in [(0, 0, 512), (2, 1, 511), (15, 1, u32::MAX)] {
            let issued = cache(0, 3, slot, status, count);
            assert_eq!(issued, expected(6, 0, 0));
            for close_status in 0..=1 {
                assert_eq!(reply(0, issued, close_status, 0), expected(8, 0, 0));
            }
        }
    }

    #[test]
    fn ungueltige_abi_felder_und_aktionen() {
        for (kind, previous, slot, status, count) in [
            (2, 0, 0, 0, 0),
            (0, 0, 0, 1, 0),
            (0, 0, 1, 0, 0),
            (0, 0, 0, 0, 1),
            (0, 1, 1, 1, 0),
            (0, 2, 0, 1, 512),
            (0, 3, 16, 1, 512),
            (0, 3, 0, 2, 512),
            (1, 4, 16, 0, 0),
            (1, 4, 0, 1, 0),
            (1, 4, 0, 0, 512),
            (1, 5, 0, 0, 0),
            (0, 6, 1, 0, 0),
            (0, 6, 0, 2, 0),
            (1, 1, 0, 1, 0),
            (1, 3, 0, 1, 512),
            (0, 4, 0, 0, 0),
            (1, 6, 0, 1, 0),
        ] {
            assert_eq!(
                cache(kind, previous, slot, status, count),
                expected(0, 0, 0)
            );
        }

        for previous in 7..=u8::MAX {
            for kind in 0..=1 {
                assert_eq!(cache(kind, previous, 0, 0, 0), expected(0, 0, 0));
            }
        }
    }

    #[test]
    fn pfadfehler_liefert_ein_vollstaendiges_nullfeld() {
        let mut bytes = [b'.'; 32];
        assert_eq!(
            ja2_palette_shade_path(Ja2ShadeName { bytes }).bytes,
            [0; 48]
        );
        bytes[0] = 0;
        assert_eq!(
            ja2_palette_shade_path(Ja2ShadeName { bytes }).bytes,
            [0; 48]
        );
    }
}
