//! Lebensdauer von Bildpaletten ohne Abhängigkeit von engineeigenen Zeigern.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Glow {
    Green,
    Blue,
    Yellow,
    Red,
}

impl Glow {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Green),
            1 => Some(Self::Blue),
            2 => Some(Self::Yellow),
            3 => Some(Self::Red),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CreationRecipe {
    pub scales: [u16; 16],
    pub glow: [u8; 3],
}

pub const fn creation_recipe(glow: Glow) -> CreationRecipe {
    let glow = match glow {
        Glow::Green => [0, 255, 0],
        Glow::Blue => [0, 0, 255],
        Glow::Yellow => [255, 255, 0],
        Glow::Red => [255, 0, 0],
    };
    CreationRecipe {
        scales: [
            0, 293, 281, 268, 255, 195, 165, 135, 105, 75, 45, 36, 27, 18, 9, 0,
        ],
        glow,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    Destroy,
    Replace,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ownership {
    Private,
    Shared,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Base {
    Absent,
    Separate,
    Slot(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    ClearDuplicate(usize),
    ReleaseTable(usize),
    ReplaceAlias(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Finish {
    NoBase,
    ReleaseBase,
    NoSeparateRelease,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plan<const N: usize> {
    pub actions: [Option<Action>; N],
    pub finish: Finish,
}

/// Nur beim Abbau eigener Tabellen enthält die Eingabe alle Plätze.
/// Ein Wechsel braucht nur die Basistreffer, eine Leihe nur den ersten davon.
/// Die Slotnummern sind hier nullbasiert.
pub fn plan<const N: usize>(
    operation: Operation,
    ownership: Ownership,
    slots: [Option<usize>; N],
    base: Base,
) -> Option<Plan<N>> {
    // Jeder Verweis bezeichnet den ersten Slot seiner Klasse.
    if let Base::Slot(first) = base {
        if slots.get(first).copied().flatten() != Some(first) {
            return None;
        }
    }

    for (index, &slot) in slots.iter().enumerate() {
        let Some(first) = slot else {
            continue;
        };
        if first > index || slots.get(first).copied().flatten() != Some(first) {
            return None;
        }
        match (operation, ownership) {
            (_, Ownership::Shared) if base != Base::Slot(index) => return None,
            (Operation::Replace, Ownership::Private) if base != Base::Slot(first) => {
                return None;
            }
            _ => {}
        }
    }

    let finish = match (base, operation, ownership) {
        (Base::Absent, _, _) => Finish::NoBase,
        (Base::Separate, _, _) | (Base::Slot(_), Operation::Replace, Ownership::Private) => {
            Finish::ReleaseBase
        }
        (Base::Slot(_), _, _) => Finish::NoSeparateRelease,
    };

    let mut actions = [None; N];
    let mut next = actions.iter_mut();
    match (operation, ownership) {
        (_, Ownership::Shared) => {}
        (Operation::Replace, Ownership::Private) => {
            for (index, slot) in slots.iter().enumerate() {
                if slot.is_some() {
                    *next.next()? = Some(Action::ReplaceAlias(index));
                }
            }
        }
        (Operation::Destroy, Ownership::Private) => {
            // Die bereits geprüften Erstplätze sind gültige Indizes.
            // Rückwärts verketten, damit die Freigabe je Klasse von links nach rechts läuft.
            let mut following = [None; N];
            for (index, &slot) in slots.iter().enumerate().rev() {
                if let Some(first) = slot {
                    if first != index {
                        following[index] = following[first];
                        following[first] = Some(index);
                    }
                }
            }
            for (first, &slot) in slots.iter().enumerate() {
                if slot != Some(first) {
                    continue;
                }
                let mut alias = following[first];
                while let Some(index) = alias {
                    *next.next()? = Some(Action::ClearDuplicate(index));
                    alias = following[index];
                }
                *next.next()? = Some(Action::ReleaseTable(first));
            }
        }
    }

    Some(Plan { actions, finish })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::{ClearDuplicate, ReleaseTable, ReplaceAlias};

    #[test]
    fn erzeugungsrezepte_sind_vollstaendig_und_typisiert() {
        let expected = [
            (Glow::Green, [0, 255, 0]),
            (Glow::Blue, [0, 0, 255]),
            (Glow::Yellow, [255, 255, 0]),
            (Glow::Red, [255, 0, 0]),
        ];
        let scales = [
            0, 293, 281, 268, 255, 195, 165, 135, 105, 75, 45, 36, 27, 18, 9, 0,
        ];
        for (index, (glow, rgb)) in expected.into_iter().enumerate() {
            assert_eq!(Glow::from_u8(index as u8), Some(glow));
            assert_eq!(creation_recipe(glow), CreationRecipe { scales, glow: rgb });
        }
        for invalid in 4..=u8::MAX {
            assert_eq!(Glow::from_u8(invalid), None);
        }
    }

    #[test]
    fn leere_und_unmoegliche_plaetze() {
        let run = |slots, base| plan(Operation::Destroy, Ownership::Private, slots, base);
        assert!(run([None], Base::Slot(usize::MAX)).is_none());
        assert!(run([Some(usize::MAX)], Base::Separate).is_none());
        let empty = plan(Operation::Destroy, Ownership::Private, [], Base::Separate);
        assert_eq!(empty.map(|p| p.finish), Some(Finish::ReleaseBase));
    }

    #[test]
    fn alle_vierplaetzigen_belegungen() {
        // Werte 1 bis 4 stehen für unabhängige Besitzer, 0 bedeutet leer.
        for mut code in 0..5usize.pow(4) {
            let ids: [usize; 4] = core::array::from_fn(|_| {
                let id = code % 5;
                code /= 5;
                id
            });
            for old in 0..=5 {
                let first = |id| {
                    if id == 0 {
                        None
                    } else {
                        ids.iter().position(|&x| x == id)
                    }
                };
                let base = if old == 0 {
                    Base::Absent
                } else {
                    first(old).map_or(Base::Separate, Base::Slot)
                };
                let destroy =
                    plan(Operation::Destroy, Ownership::Private, ids.map(first), base).unwrap();
                let mut pending = ids;
                let mut expected = [None; 4];
                let mut n = 0;
                for i in 0..4 {
                    let owner = pending[i];
                    if owner == 0 {
                        continue;
                    }
                    for (j, slot) in pending.iter_mut().enumerate().skip(i + 1) {
                        if *slot == owner {
                            *slot = 0;
                            expected[n] = Some(ClearDuplicate(j));
                            n += 1;
                        }
                    }
                    expected[n] = Some(ReleaseTable(i));
                    n += 1;
                }
                assert_eq!(destroy.actions, expected);
                assert_eq!(
                    destroy.finish,
                    if old == 0 {
                        Finish::NoBase
                    } else if ids.contains(&old) {
                        Finish::NoSeparateRelease
                    } else {
                        Finish::ReleaseBase
                    }
                );
                let aliases = ids.map(|id| if id == old { first(old) } else { None });
                let change = plan(Operation::Replace, Ownership::Private, aliases, base).unwrap();
                let mut events = ids
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| old != 0 && **id == old)
                    .map(|(i, _)| ReplaceAlias(i));
                assert_eq!(change.actions, core::array::from_fn(|_| events.next()));
                assert_eq!(
                    change.finish,
                    if old == 0 {
                        Finish::NoBase
                    } else {
                        Finish::ReleaseBase
                    }
                );
                let borrowed = core::array::from_fn::<_, 4, _>(|i| first(old).filter(|&j| j == i));
                for op in [Operation::Destroy, Operation::Replace] {
                    let shared = plan(op, Ownership::Shared, borrowed, base).unwrap();
                    assert_eq!(shared.actions, [None; 4]);
                    assert_eq!(shared.finish, destroy.finish);
                }
            }
        }
    }
}
