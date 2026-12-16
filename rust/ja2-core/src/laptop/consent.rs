//! Entscheidung über ein Vertragsangebot. C++ beantwortet die Anfragen einzeln.

const NONE: u8 = 255;
const LEARNED: u8 = 5;

/// Beziehungen in der Reihenfolge der Profilplätze. 255 bezeichnet eine Lücke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relations {
    pub hated: [u8; 6],
    pub buddies: [u8; 6],
    pub tolerance: [i8; 5],
    pub hate_count: i8,
    pub like_count: i8,
    pub hangover: u8,
}

/// Anfrage oder Ergebnis. `detail` enthält je nach Aktion die Profil- oder Zeilen-ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Consent {
    pub action: u8,
    pub hostile: u8,
    pub buddy: u8,
    pub detail: u8,
}

#[repr(u8)]
#[derive(Clone, Copy)]
enum Action {
    Start = 0,
    HatedDead = 1,
    HatedOnTeam = 2,
    BuddyOnTeam = 3,
    BuddyDead = 4,
    GeneralBuddy = 5,
    DeathRate = 6,
    Reputation = 7,
    Accept = 8,
    Reject = 9,
    BuddyOnly = 10,
}

impl Action {
    fn decode(value: u8) -> Option<Self> {
        Some(match value {
            0 => Self::Start,
            1 => Self::HatedDead,
            2 => Self::HatedOnTeam,
            3 => Self::BuddyOnTeam,
            4 => Self::BuddyDead,
            5 => Self::GeneralBuddy,
            6 => Self::DeathRate,
            7 => Self::Reputation,
            8 => Self::Accept,
            9 => Self::Reject,
            10 => Self::BuddyOnly,
            _ => return None,
        })
    }
}

impl Consent {
    fn new(action: Action, hostile: u8, buddy: u8, detail: u8) -> Self {
        Self {
            action: action as u8,
            hostile,
            buddy,
            detail,
        }
    }

    fn plain(action: Action, detail: u8) -> Self {
        Self::new(action, 0, 0, detail)
    }
}

fn eligible(ids: &[u8; 6], count: i8, slot: u8) -> Option<u8> {
    ids.get(usize::from(slot))
        .copied()
        .filter(|&id| id != NONE && (slot != LEARNED || count <= 0))
}

fn next_slot(ids: &[u8; 6], count: i8, from: u8) -> Option<(u8, u8)> {
    (from..=LEARNED).find_map(|slot| eligible(ids, count, slot).map(|id| (slot, id)))
}

fn scan_hated(data: &Relations, from: u8) -> Consent {
    match next_slot(&data.hated, data.hate_count, from) {
        Some((slot, id)) => Consent::new(Action::HatedDead, slot, 0, id),
        None => Consent::plain(Action::GeneralBuddy, 0),
    }
}

fn scan_buddies(data: &Relations, hostile: u8, from: u8) -> Consent {
    match next_slot(&data.buddies, data.like_count, from) {
        Some((slot, id)) => Consent::new(Action::BuddyOnTeam, hostile, slot, id),
        None if hostile == NONE => Consent::plain(Action::Reject, 0),
        None => match data.tolerance.get(usize::from(hostile)) {
            Some(&value) if value >= 24 => Consent::plain(Action::Accept, 14 + hostile),
            Some(_) => Consent::plain(Action::Reject, 8 + hostile),
            None => Consent::plain(Action::Reject, 13),
        },
    }
}

fn valid(data: &Relations, state: Consent, action: Action) -> bool {
    let Consent {
        hostile,
        buddy,
        detail,
        ..
    } = state;
    match action {
        Action::HatedDead | Action::HatedOnTeam => {
            buddy == 0 && eligible(&data.hated, data.hate_count, hostile) == Some(detail)
        }
        Action::BuddyOnTeam | Action::BuddyDead => {
            (hostile == NONE || eligible(&data.hated, data.hate_count, hostile).is_some())
                && eligible(&data.buddies, data.like_count, buddy) == Some(detail)
        }
        Action::GeneralBuddy | Action::DeathRate | Action::Reputation => {
            hostile == 0 && buddy == 0 && detail == 0
        }
        Action::Start | Action::BuddyOnly | Action::Accept | Action::Reject => true,
    }
}

/// Beginnt mit Aktion 0 oder 10. Danach beantwortet `reply` die letzte Anfrage.
/// Ein regulärer Ablauf benötigt höchstens 24 Anfragen.
pub fn step(data: &Relations, state: Consent, reply: bool) -> Consent {
    use Action::*;

    let Some(action) = Action::decode(state.action) else {
        return Consent::plain(Reject, 0);
    };
    if !valid(data, state, action) {
        return Consent::plain(Reject, 0);
    }

    // Bei Platzanfragen sind die verwendeten Platznummern nun geprüft.
    let Consent {
        hostile,
        buddy,
        detail,
        ..
    } = state;
    match action {
        Start if data.hangover > 0 => Consent::plain(Reject, 1),
        Start => scan_hated(data, 0),
        BuddyOnly => scan_buddies(data, NONE, 0),
        HatedDead if reply => scan_hated(data, hostile + 1),
        HatedDead => Consent::new(HatedOnTeam, hostile, 0, detail),
        HatedOnTeam if reply => scan_buddies(data, hostile, 0),
        HatedOnTeam => scan_hated(data, hostile + 1),
        BuddyOnTeam if reply => Consent::new(BuddyDead, hostile, buddy, detail),
        BuddyOnTeam => scan_buddies(data, hostile, buddy + 1),
        BuddyDead if reply => scan_buddies(data, hostile, buddy + 1),
        BuddyDead if hostile == NONE => Consent::plain(Accept, 0),
        BuddyDead => Consent::plain(Accept, 2 + buddy),
        GeneralBuddy if reply => Consent::plain(Accept, 0),
        GeneralBuddy => Consent::plain(DeathRate, 0),
        DeathRate if reply => Consent::plain(Reject, 19),
        DeathRate => Consent::plain(Reputation, 0),
        Reputation if reply => Consent::plain(Reject, 20),
        Reputation => Consent::plain(Accept, 0),
        Accept | Reject => Consent::plain(Reject, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> Relations {
        Relations {
            hated: [255; 6],
            buddies: [255; 6],
            tolerance: [0; 5],
            hate_count: 0,
            like_count: 0,
            hangover: 0,
        }
    }

    fn s(action: u8, hostile: u8, buddy: u8, detail: u8) -> Consent {
        Consent {
            action,
            hostile,
            buddy,
            detail,
        }
    }

    fn plain(action: u8, detail: u8) -> Consent {
        s(action, 0, 0, detail)
    }

    fn trace(data: &Relations, entry: u8, queries: &[(Consent, bool)], end: Consent) {
        let mut state = step(data, plain(entry, 0), false);
        for &(expected, reply) in queries {
            assert_eq!(state, expected);
            state = step(data, state, reply);
        }
        assert_eq!(state, end);
    }

    #[test]
    fn exact_order_with_gaps_and_duplicates() {
        let data = Relations {
            hated: [0, 0, 255, 254, 19, 20],
            buddies: [7, 7, 255, 0, 254, 19],
            ..empty()
        };
        trace(
            &data,
            0,
            &[
                (s(1, 0, 0, 0), true),
                (s(1, 1, 0, 0), false),
                (s(2, 1, 0, 0), false),
                (s(1, 3, 0, 254), false),
                (s(2, 3, 0, 254), true),
                (s(3, 3, 0, 7), false),
                (s(3, 3, 1, 7), true),
                (s(4, 3, 1, 7), true),
                (s(3, 3, 3, 0), false),
                (s(3, 3, 4, 254), true),
                (s(4, 3, 4, 254), false),
            ],
            plain(8, 6),
        );
    }

    #[test]
    fn learned_hate_threshold() {
        for count in [i8::MIN, -1, 0, 1, i8::MAX] {
            let mut data = Relations {
                hate_count: count,
                tolerance: [127; 5],
                ..empty()
            };
            data.hated[5] = 254;
            if count <= 0 {
                trace(
                    &data,
                    0,
                    &[(s(1, 5, 0, 254), false), (s(2, 5, 0, 254), true)],
                    plain(9, 13),
                );
            } else {
                trace(&data, 0, &[(plain(5, 0), true)], plain(8, 0));
            }
        }
    }

    #[test]
    fn learned_buddy_threshold_standalone_and_hangover() {
        for count in [i8::MIN, -1, 0, 1, i8::MAX] {
            let mut data = Relations {
                like_count: count,
                hangover: 1,
                ..empty()
            };
            data.hated[0] = 9;
            data.buddies[5] = 0;
            trace(&data, 0, &[], plain(9, 1));
            if count <= 0 {
                trace(
                    &data,
                    10,
                    &[(s(3, 255, 5, 0), true), (s(4, 255, 5, 0), false)],
                    plain(8, 0),
                );
            } else {
                trace(&data, 10, &[], plain(9, 0));
            }
        }
    }

    #[test]
    fn tolerance_is_signed_and_applies_to_the_hostile_slot() {
        for slot in 0..5_u8 {
            for value in [i8::MIN, -1, 23, 24, i8::MAX] {
                let mut data = empty();
                data.hated[usize::from(slot)] = 42;
                data.tolerance[usize::from(slot)] = value;
                let end = if value >= 24 {
                    plain(8, 14 + slot)
                } else {
                    plain(9, 8 + slot)
                };
                trace(
                    &data,
                    0,
                    &[(s(1, slot, 0, 42), false), (s(2, slot, 0, 42), true)],
                    end,
                );
            }
        }
    }

    #[test]
    fn global_fallback_short_circuits() {
        let data = empty();
        let mut queries = [
            (plain(5, 0), false),
            (plain(6, 0), false),
            (plain(7, 0), false),
        ];
        trace(&data, 0, &queries, plain(8, 0));
        queries[2].1 = true;
        trace(&data, 0, &queries, plain(9, 20));
        queries[1].1 = true;
        trace(&data, 0, &queries[..2], plain(9, 19));
        queries[0].1 = true;
        trace(&data, 0, &queries[..1], plain(8, 0));
    }

    #[test]
    fn malformed_or_terminal_states_reject() {
        let data = Relations {
            hated: [42; 6],
            buddies: [43; 6],
            like_count: 1,
            ..empty()
        };
        for state in [
            plain(255, 0),
            plain(8, 2),
            plain(9, 1),
            s(1, 255, 0, 42),
            s(2, 0, 0, 41),
            s(3, 6, 0, 43),
            s(3, 255, 255, 43),
            s(4, 255, 5, 43),
            plain(6, 1),
        ] {
            for reply in [false, true] {
                assert_eq!(step(&data, state, reply), plain(9, 0));
            }
        }
    }
}
