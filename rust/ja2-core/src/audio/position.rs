//! Zehn Plätze für räumliche Tonquellen. Besitz und Wiedergabe bleiben
//! beim Aufrufer, der zwischen Schritten weitere Rückrufe erhalten kann.

pub const CAPACITY: u32 = 10;
const FAN: u32 = 5001;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Slots {
    pub count: u32,
    pub occupied: u32,
}

impl Slots {
    pub fn reserve(&mut self) -> Option<u32> {
        if self.count > CAPACITY {
            return None;
        }
        if let Some(slot) = (0..self.count).find(|i| self.occupied & (1 << i) == 0) {
            return Some(slot);
        }
        if self.count == CAPACITY {
            return None;
        }
        let index = self.count;
        self.count += 1;
        Some(index)
    }

    pub fn recount(&mut self) {
        if self.count > CAPACITY {
            return;
        }
        let bits = self.occupied & ((1 << self.count) - 1);
        // Ohne belegten Eintrag bleibt die frühere Suchgrenze erhalten.
        if bits != 0 {
            self.count = u32::BITS - bits.leading_zeros();
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Source {
    pub allocated: bool,
    pub inactive: bool,
    pub playing: bool,
    pub track: u32,
    pub actor: bool,
    pub stationary: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Create { enabled: bool },
    Pause,
    Move(i32),
    Start,
    Refresh,
    Mix { hidden: bool, volume: i8 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Idle,
    Create { inactive: bool },
    Pause,
    Stop,
    Move(i32),
    StartFan,
    Start(u32),
    Measure,
    Mix(i8),
}

impl Source {
    pub fn advance(self, event: Event) -> Action {
        match event {
            Event::Create { enabled } => Action::Create { inactive: !enabled },
            _ if !self.allocated => Action::Idle,
            Event::Pause if self.playing => Action::Stop,
            Event::Pause => Action::Pause,
            Event::Move(grid) => Action::Move(grid),
            Event::Start if self.inactive && self.track == FAN => Action::StartFan,
            Event::Start if self.inactive => Action::Start(self.track),
            Event::Refresh if self.playing && !self.inactive => Action::Measure,
            Event::Mix { hidden, mut volume } if self.playing && !self.inactive => {
                if self.actor && hidden {
                    volume = volume.min(10);
                }
                if self.stationary {
                    volume = volume.max(5);
                }
                Action::Mix(volume)
            }
            _ => Action::Idle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holes_are_reused_without_extending_the_range() {
        for count in 0..=10 {
            for occupied in 0..1024 {
                let mut slots = Slots { count, occupied };
                let mask = occupied & ((1 << count) - 1);
                let free = mask.trailing_ones();
                let next = slots.reserve();
                assert_eq!(next, (free < 10).then_some(free));
                assert_eq!(slots.count, count.max((free + 1).min(10)));
                let mut used = Slots { count, occupied };
                used.recount();
                assert_eq!(
                    used.count,
                    (0..count)
                        .rev()
                        .find(|i| mask & (1 << i) != 0)
                        .map_or(count, |i| i + 1)
                );
            }
        }
    }

    fn source() -> Source {
        Source {
            allocated: true,
            inactive: false,
            playing: true,
            track: 3,
            actor: false,
            stationary: false,
        }
    }

    #[test]
    fn start_is_triggered_only_by_activation_of_an_inactive_slot() {
        let active = source();
        assert_eq!(active.advance(Event::Start), Action::Idle);
        assert_eq!(active.advance(Event::Pause), Action::Stop);
        let stopped = Source {
            playing: false,
            inactive: true,
            ..active
        };
        assert_eq!(stopped.advance(Event::Pause), Action::Pause);
        assert_eq!(stopped.advance(Event::Start), Action::Start(3));
        assert_eq!(
            Source {
                track: 5001,
                ..stopped
            }
            .advance(Event::Start),
            Action::StartFan
        );
        let failed = Source {
            inactive: false,
            ..stopped
        };
        assert_eq!(failed.advance(Event::Start), Action::Idle);
        assert_eq!(failed.advance(Event::Refresh), Action::Idle);
        assert_eq!(failed.advance(Event::Move(-1)), Action::Move(-1));
    }

    #[test]
    fn volume_limits_do_not_reinterpret_negative_values() {
        for volume in i8::MIN..=i8::MAX {
            let rule = Event::Mix {
                hidden: true,
                volume,
            };
            for (actor, stationary, value) in [
                (false, false, volume),
                (true, false, volume.min(10)),
                (false, true, volume.max(5)),
                (true, true, volume.clamp(5, 10)),
            ] {
                assert_eq!(
                    Source {
                        actor,
                        stationary,
                        ..source()
                    }
                    .advance(rule),
                    Action::Mix(value)
                );
            }
        }
    }
}
