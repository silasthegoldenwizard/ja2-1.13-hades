//! Zeigerfreie C-ABI für einzelne Schritte der Palettenschattierung.

use ja2_core::shade_bank::{step, Action, Kind, Previous, ShadePlan};
use std::mem::{align_of, offset_of, size_of};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2ShadeEntry {
    pub slot: u8,
    pub level: u8,
    pub mono: u8,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2ShadePlan {
    pub action: u8,
    pub bank: u8,
    pub current: u8,
    pub glow: u8,
    pub entries: [Ja2ShadeEntry; 16],
}

const _: () = {
    assert!(size_of::<Ja2ShadeEntry>() == 3);
    assert!(align_of::<Ja2ShadeEntry>() == 1);
    assert!(offset_of!(Ja2ShadeEntry, slot) == 0);
    assert!(offset_of!(Ja2ShadeEntry, level) == 1);
    assert!(offset_of!(Ja2ShadeEntry, mono) == 2);

    assert!(size_of::<Ja2ShadePlan>() == 52);
    assert!(align_of::<Ja2ShadePlan>() == 1);
    assert!(offset_of!(Ja2ShadePlan, action) == 0);
    assert!(offset_of!(Ja2ShadePlan, bank) == 1);
    assert!(offset_of!(Ja2ShadePlan, current) == 2);
    assert!(offset_of!(Ja2ShadePlan, glow) == 3);
    assert!(offset_of!(Ja2ShadePlan, entries) == 4);
};

// Der Index ist der ABI-Aktionswert minus eins.
const ACTIONS: [Action; 10] = [
    Action::Load,
    Action::Base,
    Action::Save,
    Action::SkipSave,
    Action::Count,
    Action::Second,
    Action::Third,
    Action::Direct,
    Action::Finalize,
    Action::Done,
];

fn decode_kind(kind: u8) -> Option<Kind> {
    match kind {
        0 => Some(Kind::Terrain),
        1 => Some(Kind::Soldier),
        2 => Some(Kind::Corpse),
        3 => Some(Kind::Direct),
        _ => None,
    }
}

fn decode_previous(previous: u8) -> Option<Previous> {
    if previous == 0 {
        Some(Previous::Start)
    } else {
        ACTIONS
            .get(usize::from(previous - 1))
            .copied()
            .map(Previous::After)
    }
}

impl From<ShadePlan> for Ja2ShadePlan {
    fn from(plan: ShadePlan) -> Self {
        let mut result = Self {
            action: ACTIONS
                .iter()
                .position(|&action| action == plan.action)
                .map_or(0, |index| index as u8 + 1),
            current: plan.current.unwrap_or(u8::MAX),
            glow: plan.glow.unwrap_or(u8::MAX),
            ..Self::default()
        };

        if let Some(bank) = plan.bank {
            result.bank = bank.light_bank;
            result.entries = bank.entries.map(|entry| Ja2ShadeEntry {
                slot: entry.slot,
                level: entry.level,
                mono: u8::from(entry.mono),
            });
        }

        result
    }
}

/// Liefert die nächste Aktion oder bei einem Protokollfehler 52 Nullbytes.
/// `previous` ist beim Start null, danach die zuletzt ausgeführte Aktion.
/// Für Aktionen 2, 6, 7 und 8 verarbeitet der Adapter alle Einträge in
/// Reihenfolge. Er liest pro Eintrag die Skala, konvertiert und setzt den Zielzeiger.
/// Die Plätze sind nur bei Aktion 8 relativ zum angegebenen Startplatz.
/// Nach Aktion 10 endet der Ablauf ohne weiteren Aufruf.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_shade_step(kind: u8, previous: u8, reply: u8) -> Ja2ShadePlan {
    let (Some(kind), Some(previous)) = (decode_kind(kind), decode_previous(previous)) else {
        return Ja2ShadePlan::default();
    };

    step(kind, previous, reply).map_or_else(Ja2ShadePlan::default, Ja2ShadePlan::from)
}

#[cfg(test)]
mod tests {
    use super::{ja2_palette_shade_step, Ja2ShadeEntry, Ja2ShadePlan};

    #[test]
    fn aktionswerte_und_unbelegte_felder_entsprechen_der_abi() {
        for (kind, previous, reply, action, current, glow) in [
            (0, 0, 0, 1, 255, 255),
            (0, 2, 0, 3, 255, 255),
            (0, 2, 2, 4, 255, 255),
            (0, 1, 1, 5, 255, 255),
            (0, 3, 0, 5, 255, 255),
            (0, 4, 0, 5, 255, 255),
            (1, 2, 0, 5, 255, 255),
            (0, 7, 0, 9, 4, 0),
            (1, 5, 255, 9, 4, 255),
            (0, 9, 0, 10, 255, 255),
            (1, 9, 0, 10, 255, 255),
            (2, 2, 0, 10, 255, 255),
            (3, 8, 0, 10, 255, 255),
        ] {
            assert_eq!(
                ja2_palette_shade_step(kind, previous, reply),
                Ja2ShadePlan {
                    action,
                    bank: 0,
                    current,
                    glow,
                    entries: [Ja2ShadeEntry::default(); 16],
                },
            );
        }
    }

    #[test]
    fn bankplaene_enthalten_genau_die_vorgesehenen_slots() {
        for (kind, previous, reply, action, bank, first_slot) in [
            (0, 1, 0, 2, 0, 0),
            (1, 0, 0, 2, 0, 0),
            (2, 0, 0, 2, 0, 0),
            (0, 5, 2, 6, 1, 16),
            (1, 6, 0, 7, 2, 32),
            (3, 0, 0, 8, 0, 0),
        ] {
            assert_eq!(
                ja2_palette_shade_step(kind, previous, reply),
                Ja2ShadePlan {
                    action,
                    bank,
                    current: 255,
                    glow: 255,
                    entries: std::array::from_fn(|level| Ja2ShadeEntry {
                        slot: first_slot + level as u8,
                        level: level as u8,
                        mono: u8::from(level == 0),
                    }),
                },
            );
        }
    }

    #[test]
    fn fehler_liefern_ausschliesslich_nullfelder() {
        for (kind, previous, reply) in [
            (4, 0, 0),
            (255, 0, 0),
            (0, 11, 0),
            (0, 255, 0),
            (0, 10, 0),
            (0, 0, 4),
            (0, 1, 2),
            (1, 3, 0),
            (2, 5, 2),
            (3, 8, 1),
        ] {
            assert_eq!(
                ja2_palette_shade_step(kind, previous, reply),
                Ja2ShadePlan::default(),
            );
        }
    }
}
