//! Zustandsloser Ablauf für Palettenschattierungen.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Terrain,
    Soldier,
    Corpse,
    Direct,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Load,
    Base,
    Save,
    SkipSave,
    Count,
    Second,
    Third,
    Direct,
    Finalize,
    Done,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Previous {
    Start,
    After(Action),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShadeEntry {
    pub slot: u8,
    pub level: u8,
    pub mono: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShadeBank {
    pub light_bank: u8,
    pub entries: [ShadeEntry; 16],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShadePlan {
    pub action: Action,
    pub bank: Option<ShadeBank>,
    pub current: Option<u8>,
    pub glow: Option<u8>,
}

impl ShadeBank {
    fn new(light_bank: u8, first_slot: u8) -> Self {
        Self {
            light_bank,
            entries: std::array::from_fn(|level| ShadeEntry {
                slot: first_slot + level as u8,
                level: level as u8,
                mono: level == 0,
            }),
        }
    }
}

/// Wählt genau die nächste Aktion. `None` steht für eine ungültige Eingabe.
/// Der Aufrufer liefert die Rückmeldung erst nach Abschluss der vorigen Aktion.
/// Beim Start von Gelände bedeuten Bit 0 und 1 globalen und lokalen Zwang
/// zum Neuaufbau. Nach der ersten Bank zeigt Bit 1 eine aktive Tönung an.
///
/// Der Adapter verarbeitet Bankeinträge der Reihe nach. Er liest
/// pro Eintrag die Skala, konvertiert und belegt sofort den Zielplatz.
/// Nur bei `Direct` addiert er den vom Aufrufer vorgegebenen Startplatz.
pub fn step(kind: Kind, previous: Previous, reply: u8) -> Option<ShadePlan> {
    use Action::{Base, Count, Done, Finalize, Load, Save, Second, SkipSave, Third};
    use Kind::{Corpse, Soldier, Terrain};
    use Previous::{After, Start};

    let action = match (kind, previous, reply) {
        (Terrain, Start, 0) => Load,
        (Terrain, Start, 1..=3) | (Soldier | Corpse, Start, 0) | (Terrain, After(Load), 0) => Base,
        (Kind::Direct, Start, 0) => Action::Direct,
        (Terrain, After(Base), 0) => Save,
        (Terrain, After(Base), 1..=3) => SkipSave,
        (Terrain, After(Load), 1)
        | (Terrain, After(Save | SkipSave), 0)
        | (Soldier, After(Base), 0) => Count,
        (Terrain | Soldier, After(Count), 2) => Second,
        (Terrain | Soldier, After(Second), 0) => Third,
        (Terrain | Soldier, After(Count), _) | (Terrain | Soldier, After(Third), 0) => Finalize,
        (Terrain | Soldier, After(Finalize), 0)
        | (Corpse, After(Base), 0)
        | (Kind::Direct, After(Action::Direct), 0) => Done,
        _ => return None,
    };

    let bank = match action {
        Base | Action::Direct => Some(ShadeBank::new(0, 0)),
        Second => Some(ShadeBank::new(1, 16)),
        Third => Some(ShadeBank::new(2, 32)),
        _ => None,
    };

    Some(ShadePlan {
        action,
        bank,
        current: (action == Finalize).then_some(4),
        glow: (action == Finalize && kind == Terrain).then_some(0),
    })
}

#[cfg(test)]
mod tests {
    use super::{step, Action, Kind, Previous, ShadeEntry, ShadePlan};
    use Action::{Base, Count, Done, Finalize, Load, Save, Second, SkipSave, Third};
    use Kind::{Corpse, Soldier, Terrain};
    use Previous::{After, Start};

    fn expect(kind: Kind, previous: Previous, reply: u8, action: Action) -> ShadePlan {
        let plan = step(kind, previous, reply).unwrap();
        assert_eq!(plan.action, action);
        plan
    }

    #[test]
    fn gelaende_liest_force_und_speicherentscheidung_getrennt() {
        expect(Terrain, Start, 0, Load);
        expect(Terrain, After(Load), 1, Count);
        expect(Terrain, After(Load), 0, Base);

        for bits in 1..=3 {
            expect(Terrain, Start, bits, Base);
            expect(Terrain, After(Base), bits, SkipSave);
        }

        expect(Terrain, After(Base), 0, Save);
        expect(Terrain, After(Save), 0, Count);
        expect(Terrain, After(SkipSave), 0, Count);
    }

    #[test]
    fn nur_genau_zwei_farben_erzeugen_zwei_weitere_banken() {
        for kind in [Terrain, Soldier] {
            for count in 0..=u8::MAX {
                let next = if count == 2 { Second } else { Finalize };
                expect(kind, After(Count), count, next);
            }
            expect(kind, After(Second), 0, Third);
            expect(kind, After(Third), 0, Finalize);
            expect(kind, After(Finalize), 0, Done);
        }
    }

    #[test]
    fn bankeintraege_sind_geordnet_und_nur_stufe_null_ist_mono() {
        for (kind, previous, reply, action, light_bank, first_slot) in [
            (Terrain, After(Load), 0, Base, 0, 0),
            (Soldier, Start, 0, Base, 0, 0),
            (Corpse, Start, 0, Base, 0, 0),
            (Soldier, After(Count), 2, Second, 1, 16),
            (Terrain, After(Second), 0, Third, 2, 32),
            (Kind::Direct, Start, 0, Action::Direct, 0, 0),
        ] {
            let plan = expect(kind, previous, reply, action);
            assert_eq!((plan.current, plan.glow), (None, None));
            let bank = plan.bank.unwrap();
            assert_eq!(bank.light_bank, light_bank);
            assert_eq!(
                bank.entries,
                std::array::from_fn(|level| ShadeEntry {
                    slot: first_slot + level as u8,
                    level: level as u8,
                    mono: level == 0,
                }),
            );
        }
    }

    #[test]
    fn abschluss_ist_abhaengig_von_der_art() {
        expect(Soldier, After(Base), 0, Count);
        for (kind, glow) in [(Terrain, Some(0)), (Soldier, None)] {
            assert_eq!(
                expect(kind, After(Count), 1, Finalize),
                ShadePlan {
                    action: Finalize,
                    bank: None,
                    current: Some(4),
                    glow,
                },
            );
        }

        for (kind, previous) in [(Corpse, Base), (Kind::Direct, Action::Direct)] {
            let plan = expect(kind, After(previous), 0, Done);
            assert_eq!((plan.bank, plan.current, plan.glow), (None, None, None));
        }
    }

    #[test]
    fn fremde_aktionen_und_ungueltige_antworten_werden_abgewiesen() {
        for (kind, previous, reply) in [
            (Terrain, Start, 4),
            (Terrain, After(Load), 2),
            (Terrain, After(Base), 4),
            (Terrain, After(Save), 1),
            (Terrain, After(SkipSave), 1),
            (Terrain, After(Second), 1),
            (Terrain, After(Third), 1),
            (Terrain, After(Finalize), 1),
            (Terrain, After(Action::Direct), 0),
            (Soldier, Start, 1),
            (Soldier, After(Base), 1),
            (Soldier, After(Load), 0),
            (Soldier, After(Save), 0),
            (Corpse, After(Base), 1),
            (Corpse, After(Count), 2),
            (Corpse, After(Finalize), 0),
            (Kind::Direct, Start, 1),
            (Kind::Direct, After(Base), 0),
            (Kind::Direct, After(Action::Direct), 1),
        ] {
            assert_eq!(step(kind, previous, reply), None);
        }

        for kind in [Terrain, Soldier, Corpse, Kind::Direct] {
            assert_eq!(step(kind, After(Done), 0), None);
        }
    }
}
