#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Start = 0,
    Single = 1,
    Read = 2,
    Probe = 3,
    Override = 4,
    Done = 5,
    Invalid = 6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    pub index: usize,
    pub step: Step,
    pub found: bool,
}

/// Bestimmt den nächsten Profilindex und merkt sich frühere Lesefehler.
///
/// Bit 0 wählt das Zusammenführen, Bit 1 den Konstruktor ohne Override.
/// Fehlende Dateien einer registrierten Gruppe zählen als erfolgreicher Leerschritt.
pub fn next(remaining: usize, phase: u8, found: bool, mode: u8, loaded: bool) -> Layer {
    let merge = mode & 1 != 0;
    let alternate = mode & 2 != 0;
    let found = match (mode, phase) {
        (0..=3, 0) if merge => true,
        (0..=3, 0) => {
            return Layer {
                index: 0,
                step: Step::Single,
                found: false,
            };
        }
        (0..=3, 1) if !merge && remaining == 0 => loaded,
        (0..=3, 2) if merge => found && loaded,
        (3, 3) if !found => false,
        _ => {
            return Layer {
                index: 0,
                step: Step::Invalid,
                found: false,
            }
        }
    };

    if remaining > 0 {
        Layer {
            index: remaining - 1,
            step: if alternate && !found {
                Step::Probe
            } else {
                Step::Read
            },
            found,
        }
    } else {
        Layer {
            index: 0,
            step: if alternate {
                Step::Done
            } else {
                Step::Override
            },
            found,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{next, Layer, Step};

    #[test]
    fn merged_sources() {
        for (mode, terminal) in [(1, Step::Override), (3, Step::Done)] {
            for count in 0..=5 {
                for mut sources in 0..3_usize.pow(count) {
                    let mut layer = next(count as usize, 0, false, mode, false);
                    let mut failed = false;
                    for index in (0..count as usize).rev() {
                        let expected = if mode == 3 && failed {
                            Step::Probe
                        } else {
                            Step::Read
                        };
                        assert_eq!(
                            layer,
                            Layer {
                                index,
                                step: expected,
                                found: !failed
                            }
                        );
                        let loaded = sources % 3 != 2;
                        sources /= 3;
                        failed |= !loaded;
                        layer = next(layer.index, layer.step as u8, layer.found, mode, loaded);
                    }
                    assert_eq!(
                        layer,
                        Layer {
                            index: 0,
                            step: terminal,
                            found: !failed
                        }
                    );
                }
            }
        }
    }

    #[test]
    fn single_source() {
        for (mode, terminal) in [(0, Step::Override), (2, Step::Done)] {
            assert_eq!(
                next(0, 0, false, mode, false),
                Layer {
                    index: 0,
                    step: Step::Single,
                    found: false
                },
            );
            for found in [false, true] {
                for loaded in [false, true] {
                    assert_eq!(
                        next(0, 1, found, mode, loaded),
                        Layer {
                            index: 0,
                            step: terminal,
                            found: loaded
                        },
                    );
                }
            }
        }
    }

    #[test]
    fn maximum_first_step() {
        for mode in [1, 3] {
            assert_eq!(
                next(usize::MAX, 0, false, mode, false),
                Layer {
                    index: usize::MAX - 1,
                    step: Step::Read,
                    found: true
                },
            );
        }
    }

    #[test]
    fn malformed_inputs() {
        let invalid = Layer {
            index: 0,
            step: Step::Invalid,
            found: false,
        };
        for mode in 0..=3 {
            for phase in [4, 5, 6, u8::MAX] {
                assert_eq!(next(0, phase, true, mode, true), invalid);
            }
        }
        for mode in [0, 2] {
            assert_eq!(next(1, 1, false, mode, true), invalid);
            assert_eq!(next(0, 2, true, mode, true), invalid);
        }
        for mode in [1, 3] {
            assert_eq!(next(0, 1, false, mode, true), invalid);
        }
        for mode in [0, 1, 2] {
            assert_eq!(next(0, 3, false, mode, true), invalid);
        }
        assert_eq!(next(0, 3, true, 3, true), invalid);
        for mode in [4, u8::MAX] {
            assert_eq!(next(0, 0, false, mode, false), invalid);
        }
    }
}
