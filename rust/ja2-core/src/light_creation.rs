use crate::light_sprite::{Position, ACTIVE};

pub const MAX_SPRITES: i32 = 4096;
pub const MAX_TEMPLATES: i32 = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Aborted;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Probe {
    Vacant,
    Different,
    Match,
}

pub trait Host {
    fn flags(&mut self, slot: i32) -> u32;
    fn initialize(&mut self, slot: i32, position: Position, light_type: u32);
    fn probe(&mut self, template: i32) -> Result<Probe, Aborted>;
    fn load(&mut self) -> Result<i32, Aborted>;
}

fn get_free(host: &mut impl Host) -> Option<i32> {
    (0..MAX_SPRITES).find(|&slot| host.flags(slot) & ACTIVE == 0)
}

fn load_cached_template(host: &mut impl Host, has_name: bool) -> Result<i32, Aborted> {
    if !has_name {
        return Ok(-1);
    }
    for template in 0..MAX_TEMPLATES {
        if host.probe(template)? == Probe::Match {
            return Ok(template);
        }
    }
    host.load()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Commit {
    pub slot: i32,
    pub template_index: i32,
    pub flags_or: u32,
    pub answer: i32,
}

/// Der freie Platz wird vor der Namenssuche genullt und initialisiert.
/// Bei einer Ausnahme bleibt es dabei. Ein gewöhnlicher Ladefehler
/// schreibt noch den ungültigen Vorlagenindex in diesen Platz.
pub fn create(
    host: &mut impl Host,
    has_name: bool,
    light_type: u32,
    cols: i32,
    rows: i32,
) -> Result<Option<Commit>, Aborted> {
    let Some(slot) = get_free(host) else {
        return Ok(None);
    };
    let position = Position {
        x: (cols as i16).wrapping_add(1),
        y: (rows as i16).wrapping_add(1),
    };
    host.initialize(slot, position, light_type);
    let template_index = load_cached_template(host, has_name)?;
    let loaded = template_index != -1;
    Ok(Some(Commit {
        slot,
        template_index,
        flags_or: if loaded { ACTIVE } else { 0 },
        answer: if loaded { slot } else { -1 },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        calls: Vec<(&'static str, i32)>,
        full: bool,
        hit: bool,
        abort_probe: bool,
        load_result: Option<i32>,
        initialized: bool,
    }

    impl Host for Fake {
        fn flags(&mut self, slot: i32) -> u32 {
            self.calls.push(("flags", slot));
            if self.full || slot == 0 {
                ACTIVE
            } else {
                2
            }
        }
        fn initialize(&mut self, slot: i32, position: Position, light_type: u32) {
            assert_eq!(position, Position { x: i16::MIN, y: 0 });
            assert_eq!(light_type, 7);
            self.calls.push(("init", slot));
            self.initialized = true;
        }
        fn probe(&mut self, template: i32) -> Result<Probe, Aborted> {
            self.calls.push(("probe", template));
            assert!(self.initialized);
            match template {
                0 => Ok(Probe::Vacant),
                1 if self.abort_probe => Err(Aborted),
                1 if self.hit => Ok(Probe::Match),
                _ => Ok(Probe::Different),
            }
        }
        fn load(&mut self) -> Result<i32, Aborted> {
            self.calls.push(("load", 0));
            self.load_result.ok_or(Aborted)
        }
    }

    #[test]
    fn first_free_then_first_cache_hit() {
        let mut host = Fake {
            hit: true,
            ..Fake::default()
        };
        assert_eq!(
            create(&mut host, true, 7, 32767, i32::MAX),
            Ok(Some(Commit {
                slot: 1,
                template_index: 1,
                flags_or: ACTIVE,
                answer: 1
            }))
        );
        assert_eq!(
            host.calls,
            [
                ("flags", 0),
                ("flags", 1),
                ("init", 1),
                ("probe", 0),
                ("probe", 1),
            ]
        );
    }

    #[test]
    fn full_and_null_have_different_write_plans() {
        let mut host = Fake {
            full: true,
            ..Fake::default()
        };
        assert_eq!(create(&mut host, false, 7, 32767, i32::MAX), Ok(None));
        assert!(host
            .calls
            .iter()
            .copied()
            .eq((0..MAX_SPRITES).map(|i| ("flags", i))));
        let mut host = Fake::default();
        assert_eq!(
            create(&mut host, false, 7, 32767, i32::MAX),
            Ok(Some(Commit {
                slot: 1,
                template_index: -1,
                flags_or: 0,
                answer: -1
            }))
        );
        assert_eq!(host.calls, [("flags", 0), ("flags", 1), ("init", 1)]);
    }

    #[test]
    fn load_failure_commits_but_abort_does_not() {
        for load_result in [Some(-1), None] {
            let mut host = Fake {
                load_result,
                ..Fake::default()
            };
            let result = create(&mut host, true, 7, 32767, i32::MAX);
            assert!(host.calls[3..].iter().copied().eq((0..MAX_TEMPLATES)
                .map(|i| ("probe", i))
                .chain([("load", 0)])));
            assert_eq!(
                result,
                match load_result {
                    Some(_) => Ok(Some(Commit {
                        slot: 1,
                        template_index: -1,
                        flags_or: 0,
                        answer: -1,
                    })),
                    None => Err(Aborted),
                }
            );
        }
        let mut host = Fake {
            abort_probe: true,
            ..Fake::default()
        };
        assert_eq!(create(&mut host, true, 7, 32767, i32::MAX), Err(Aborted));
        assert_eq!(
            host.calls,
            [
                ("flags", 0),
                ("flags", 1),
                ("init", 1),
                ("probe", 0),
                ("probe", 1),
            ]
        );
    }

    #[test]
    fn loaded_template_determines_activation() {
        let mut host = Fake {
            load_result: Some(31),
            ..Fake::default()
        };
        assert_eq!(
            create(&mut host, true, 7, 32767, i32::MAX),
            Ok(Some(Commit {
                slot: 1,
                template_index: 31,
                flags_or: ACTIVE,
                answer: 1
            }))
        );
        assert_eq!(host.calls.last(), Some(&("load", 0)));
    }
}
