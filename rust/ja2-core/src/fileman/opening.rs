use super::registry::InsertOutcome;
use super::{open, Mode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Denied,
    Top,
    Named,
    Write,
    Probe,
}

/// Der Profilzustand ist 0 für fehlend oder leer, 1 für nicht leer und 2 vor der Prüfung.
/// Nur nach `Probe` liest der Aufrufer das erste Zeichen und entscheidet mit 0 oder 1.
pub fn plan(options: u32, next: u64, profile: u8) -> Plan {
    match open(options, next, matches!(profile, 1 | 2)) {
        None => Plan::Denied,
        Some(Mode::TopmostRead) => Plan::Top,
        Some(Mode::NamedRead) if profile == 2 => Plan::Probe,
        Some(Mode::NamedRead) => Plan::Named,
        Some(Mode::FirstWritableProfile) => Plan::Write,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Missing,
    Inserted,
    Duplicate,
    NoMemory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Publication {
    pub next: u64,
    pub id: u32,
    pub status: Status,
}

/// Maßgeblich ist der aktuelle Zähler nach dem Öffnen im Dateidienst.
/// Verschachtelte Aufrufe können ihn über die anfängliche Grenze hinaus bewegen.
pub fn publish<T>(
    next: u64,
    value: Option<T>,
    insert: impl FnOnce(u32, T) -> InsertOutcome,
) -> Publication {
    let Some(value) = value else {
        return Publication {
            next,
            id: 0,
            status: Status::Missing,
        };
    };

    let id = next as u32;
    let next = next.wrapping_add(1);
    let (id, status) = match insert(id, value) {
        InsertOutcome::Inserted => (id, Status::Inserted),
        InsertOutcome::Duplicate => (id, Status::Duplicate),
        InsertOutcome::NoMemory => (0, Status::NoMemory),
    };
    Publication { next, id, status }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_pair_leaves_counter_and_registry_untouched() {
        let mut called = false;
        let result = publish(u64::MAX, None::<()>, |_, _| {
            called = true;
            InsertOutcome::Inserted
        });
        assert!(!called);
        assert_eq!(
            result,
            Publication {
                next: u64::MAX,
                id: 0,
                status: Status::Missing
            },
        );
    }

    #[test]
    fn no_memory_consumes_id_but_returns_zero() {
        let result = publish(41, Some(()), |id, ()| {
            assert_eq!(id, 41);
            InsertOutcome::NoMemory
        });
        assert_eq!(
            result,
            Publication {
                next: 42,
                id: 0,
                status: Status::NoMemory
            }
        );
    }

    #[test]
    fn duplicate_and_insertion_report_the_same_id_including_zero() {
        for id in [0, 42] {
            let next = u64::from(id);
            let inserted = publish(next, Some(()), |_, ()| InsertOutcome::Inserted);
            let duplicate = publish(next, Some(()), |_, ()| InsertOutcome::Duplicate);
            assert_eq!(
                inserted,
                Publication {
                    next: next + 1,
                    id,
                    status: Status::Inserted
                }
            );
            assert_eq!(
                duplicate,
                Publication {
                    next: next + 1,
                    id,
                    status: Status::Duplicate
                }
            );
        }
    }

    #[test]
    fn publication_uses_current_counter_without_rechecking_open_limit() {
        let limit = u64::from(u32::MAX);
        for (next, id, advanced) in [
            (limit - 1, u32::MAX - 1, limit),
            (limit, u32::MAX, limit + 1),
            (limit + 1, 0, limit + 2),
            (u64::MAX, u32::MAX, 0),
        ] {
            let result = publish(next, Some(()), |assigned, ()| {
                assert_eq!(assigned, id);
                InsertOutcome::Inserted
            });
            assert_eq!(
                result,
                Publication {
                    next: advanced,
                    id,
                    status: Status::Inserted
                }
            );
        }
    }

    #[test]
    fn probe_only_for_named_read_and_lazy_resolution_matches_eager_open() {
        let limit = u64::from(u32::MAX);
        for next in [0, limit - 1, limit, limit + 1] {
            for options in 0..8 {
                let lazy = plan(options, next, 2);
                assert_eq!(
                    lazy == Plan::Probe,
                    open(options, next, true) == Some(Mode::NamedRead)
                );
                for has_profile in [false, true] {
                    let eager = match open(options, next, has_profile) {
                        None => Plan::Denied,
                        Some(Mode::TopmostRead) => Plan::Top,
                        Some(Mode::NamedRead) => Plan::Named,
                        Some(Mode::FirstWritableProfile) => Plan::Write,
                    };
                    let resolved = match lazy {
                        Plan::Probe => plan(options, next, u8::from(has_profile)),
                        ready => ready,
                    };
                    assert_eq!(resolved, eager);
                }
            }
        }
    }
}
