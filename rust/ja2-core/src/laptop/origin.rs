//! Auswahl von Nachrichtenzeilen aus EDT, XML und den ergänzenden Namenstabellen.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Unsupported,
    Supported(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Missing,
    Edt { seek: u32, action: EdtAction },
    Xml { slot: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdtAction {
    Keep,
    ReplaceSingle(u16),
    Clear,
    ReplacePaired(u16),
}

enum Recipe {
    Edt,
    Xml,
    Single(u16),
    Pair(u16),
}

fn recipe(version: u8, length: u16) -> Option<(u16, Recipe)> {
    match (version, length) {
        (0, 165..=168) => Some((2, Recipe::Single(length - 165))),
        (0, 170..=177) => Some((2, Recipe::Pair(length - 170))),
        (0, 178..=254) => Some((2, Recipe::Edt)),
        (0 | 1, _) => Some((length, Recipe::Edt)),
        (18, _) => Some((length, Recipe::Xml)),
        _ => None,
    }
}

pub fn plan(version: u8, length: u16) -> Plan {
    match recipe(version, length) {
        Some((count, _)) => Plan::Supported(count),
        None => Plan::Unsupported,
    }
}

pub fn row(version: u8, length: u16, offset: u16, index: u16) -> Row {
    let Some((count, recipe)) = recipe(version, length) else {
        return Row::Missing;
    };
    if index >= count {
        return Row::Missing;
    }

    let action = match (recipe, index) {
        (Recipe::Xml, _) => return Row::Xml { slot: index },
        (Recipe::Single(slot), 1) => EdtAction::ReplaceSingle(slot),
        (Recipe::Pair(_), 0) => EdtAction::Clear,
        (Recipe::Pair(slot), 1) => EdtAction::ReplacePaired(2 * slot + 1),
        _ => EdtAction::Keep,
    };
    // Erst EDT lesen, danach die Aktion anwenden.
    Row::Edt {
        seek: (u32::from(offset) + u32::from(index)) * 640,
        action,
    }
}

#[cfg(test)]
mod tests {
    use super::{plan, row, EdtAction, Plan, Row};

    #[test]
    fn version_bytes() {
        for version in u8::MIN..=u8::MAX {
            let (expected_plan, expected_row) = match version {
                0 | 1 => (
                    Plan::Supported(1),
                    Row::Edt {
                        seek: 640,
                        action: EdtAction::Keep,
                    },
                ),
                18 => (Plan::Supported(1), Row::Xml { slot: 0 }),
                _ => (Plan::Unsupported, Row::Missing),
            };
            assert_eq!(plan(version, 1), expected_plan);
            assert_eq!(row(version, 1, 1, 0), expected_row);
            assert_eq!(row(version, 1, 1, 1), Row::Missing);
        }
        assert_eq!(plan(0, 0), Plan::Supported(0));
    }

    #[test]
    fn legacy_edges() {
        use EdtAction::{Clear, Keep, ReplacePaired, ReplaceSingle};

        for (length, count, first, second) in [
            (164, 164, Keep, Keep),
            (165, 2, Keep, ReplaceSingle(0)),
            (168, 2, Keep, ReplaceSingle(3)),
            (169, 169, Keep, Keep),
            (170, 2, Clear, ReplacePaired(1)),
            (177, 2, Clear, ReplacePaired(15)),
            (178, 2, Keep, Keep),
            (254, 2, Keep, Keep),
            (255, 255, Keep, Keep),
        ] {
            assert_eq!(plan(0, length), Plan::Supported(count));
            assert_eq!(row(0, length, 7, count), Row::Missing);
            assert_eq!(
                row(0, length, 7, 0),
                Row::Edt {
                    seek: 4480,
                    action: first
                }
            );
            assert_eq!(
                row(0, length, 7, 1),
                Row::Edt {
                    seek: 5120,
                    action: second
                }
            );
            assert_eq!(plan(1, length), Plan::Supported(length));
            assert_eq!(plan(18, length), Plan::Supported(length));
        }
    }

    #[test]
    fn wide_indices() {
        let max = u16::MAX;
        assert_eq!(
            row(1, max, max, max - 1),
            Row::Edt {
                seek: 83_884_160,
                action: EdtAction::Keep,
            }
        );
        assert_eq!(row(18, max, max, max - 1), Row::Xml { slot: max - 1 });
        for version in [0, 1, 18] {
            assert_eq!(row(version, max, max, max), Row::Missing);
        }
    }
}
