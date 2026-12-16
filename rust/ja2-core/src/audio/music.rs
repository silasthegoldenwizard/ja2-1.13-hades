//! Zustandsübergänge der Musiksteuerung. Externe Aufrufe erfolgen zwischen den Schritten.

const NONE: u32 = u32::MAX;
const RESTORE: u8 = 1;
const MENU: u8 = 2;
const QUIET: u8 = 3;
const ALERT: u8 = 4;
const ACTION: u8 = 5;
const VICTORY: u8 = 6;
const DEATH: u8 = 7;
const LAPTOP: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub handle: u32,
    pub volume: u32,
    pub playing: u8,
    pub fade_in: u8,
    pub fade_out: u8,
    pub ended: u8,
    pub mode: u8,
    pub old: u8,
    pub previous: u8,
    pub victory: i8,
    pub death: i8,
    pub creature: u8,
    pub speed: i8,
    pub suppress: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    BeforePlay,
    Opened(u32),
    Stopped,
    Callback,
    Volume(u32),
    Mode { mode: u8, force: bool },
    ModeDone,
    Select,
    Night { list: u8, available: bool },
    Played { list: u8, surface: bool },
    BeginFade,
    Fade { current: u32, inward: bool },
    FadeDone { value: u32, inward: bool },
    End { game_screen: bool },
    AfterUnload,
    EndDone,
    Speed(i8),
    Creature(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Idle,
    Stop,
    Set(u32),
    Start,
    Play(u8),
    CheckNight(u8),
    ReadIn,
    ReadOut,
    SetAndStop,
    Unload,
    Quiet,
    Clear,
    Force(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub state: State,
    pub action: Action,
    pub result: bool,
}

impl State {
    fn choose(&mut self) -> Action {
        let list = match self.mode {
            MENU => 0,
            LAPTOP => 1,
            QUIET | ALERT if self.creature != 0 => 9,
            ACTION if self.creature != 0 => 10,
            QUIET => 2,
            ALERT => 5,
            ACTION => 6,
            VICTORY => 7,
            DEATH => 8,
            _ => {
                if self.handle != NONE {
                    self.fade_out = 1;
                }
                return Action::Idle;
            }
        };
        self.speed = self.volume as i8;
        if matches!(list, 5 | 6) {
            Action::CheckNight(list)
        } else {
            Action::Play(list)
        }
    }

    fn mode(&mut self, mode: u8, force: bool) -> Action {
        let requested = if mode == RESTORE {
            if matches!(self.previous, VICTORY | DEATH) {
                self.previous = QUIET;
            }
            self.previous
        } else {
            // Der Vorgänger wechselt auch bei erneuter Wahl desselben Modus.
            self.previous = self.old;
            mode
        };
        if !force && self.old == requested {
            // Ein weiterer Moduswechsel kann noch auf den Titelstart warten.
            self.old = self.mode;
            return Action::Idle;
        }
        self.mode = requested;
        self.victory = 0;
        self.death = 0;
        if self.handle == NONE {
            Action::Start
        } else {
            self.fade_out = 1;
            self.old = self.mode;
            Action::Idle
        }
    }

    pub fn advance(mut self, event: Event) -> Step {
        use Action as A;
        let mut result = true;
        let action = match event {
            Event::BeforePlay if self.playing != 0 && self.handle != NONE => A::Stop,
            Event::BeforePlay => A::Idle,
            Event::Opened(id) => {
                self.handle = id;
                result = id != NONE;
                if result {
                    self.ended = 0;
                    self.playing = 1;
                    self.fade_in = 1;
                }
                A::Idle
            }
            Event::Stopped => {
                self.playing = 0;
                self.handle = NONE;
                A::Idle
            }
            Event::Callback => {
                self.ended = 1;
                self.handle = NONE;
                A::Idle
            }
            Event::Volume(value) => {
                let old = self.volume;
                self.volume = value.min(127);
                result = self.handle != NONE;
                match (result, self.volume) {
                    (true, 0) => {
                        self.suppress = 1;
                        A::Stop
                    }
                    (true, level) => A::Set(level),
                    (false, 1..) if old == 0 => A::Start,
                    _ => A::Idle,
                }
            }
            Event::Mode { mode, force } => self.mode(mode, force),
            Event::ModeDone => {
                self.old = self.mode;
                A::Idle
            }
            Event::Select => self.choose(),
            Event::Night { list: 5, available } => A::Play(if available { 5 } else { 3 }),
            Event::Night { list: 6, available } => A::Play(if available { 6 } else { 4 }),
            Event::Night { .. } => A::Idle,
            Event::Played { list, surface } => {
                // Die Zähler beziehen sich auf den Startversuch, auch bei einem Fehler.
                if list == 7 {
                    self.victory = self.victory.wrapping_add(1);
                    if surface {
                        self.creature = 0;
                    }
                } else if list == 8 {
                    self.death = self.death.wrapping_add(1);
                }
                A::Idle
            }
            Event::BeginFade if self.handle == NONE => A::Idle,
            Event::BeginFade if self.fade_in != 0 => A::ReadIn,
            Event::BeginFade if self.fade_out != 0 => A::ReadOut,
            Event::BeginFade => A::Idle,
            Event::Fade {
                current,
                inward: true,
            } => A::Set(fade_in(current, self.speed, self.volume as u8)),
            Event::Fade {
                current,
                inward: false,
            } => match fade_out(current, self.speed) {
                0 => A::SetAndStop,
                level => A::Set(level),
            },
            Event::FadeDone { value, inward } => {
                if inward && value == self.volume {
                    self.fade_in = 0;
                    self.speed = 1;
                } else if !inward && value == 0 {
                    self.fade_out = 0;
                    self.speed = 1;
                }
                A::Idle
            }
            Event::End { .. } if self.ended == 0 => A::Idle,
            Event::End { game_screen: true } if self.death == 1 => A::Unload,
            Event::End { .. } | Event::AfterUnload if self.victory == 1 => A::Quiet,
            Event::End { .. } if self.death != 1 && self.suppress == 0 => A::Start,
            Event::End { .. } | Event::AfterUnload => A::Clear,
            Event::EndDone => {
                self.ended = 0;
                self.suppress = 0;
                A::Idle
            }
            Event::Speed(speed) => {
                self.speed = speed;
                A::Idle
            }
            Event::Creature(value) if value != self.creature => {
                self.creature = value;
                A::Force(self.mode)
            }
            Event::Creature(_) => A::Idle,
        };
        Step {
            state: self,
            result,
            action,
        }
    }
}

fn fade_in(current: u32, speed: i8, target: u8) -> u32 {
    let level = (current as i32).wrapping_add(i32::from(speed));
    level.min(i32::from(target)) as u32
}

fn fade_out(current: u32, speed: i8) -> u32 {
    let current = current as i32;
    if current <= 0 {
        0
    } else {
        current.wrapping_sub(i32::from(speed)).max(0) as u32
    }
}

#[cfg(test)]
mod fade_tests {
    use super::*;

    const MODULUS: i64 = 1_i64 << 32;
    const HALF: i64 = MODULUS / 2;

    fn signed(value: i64) -> i64 {
        (value + HALF).rem_euclid(MODULUS) - HALF
    }

    fn model_fade_in(current: u32, speed: i8, target: u8) -> u32 {
        let candidate = signed(signed(i64::from(current)) + i64::from(speed));
        let bound = i64::from(target);
        let result = if candidate < bound { candidate } else { bound };
        result.rem_euclid(MODULUS) as u32
    }

    fn model_fade_out(current: u32, speed: i8) -> u32 {
        let start = signed(i64::from(current));
        let candidate = signed(start - i64::from(speed));
        if start > 0 && candidate > 0 {
            candidate as u32
        } else {
            0
        }
    }

    fn compare(current: u32) {
        for speed in i8::MIN..=i8::MAX {
            assert_eq!(
                fade_out(current, speed),
                model_fade_out(current, speed),
                "current={current:#010x}, speed={speed}"
            );
            for target in 0..=127 {
                assert_eq!(
                    fade_in(current, speed, target),
                    model_fade_in(current, speed, target),
                    "current={current:#010x}, speed={speed}, target={target}"
                );
            }
        }
    }

    #[test]
    fn valid_levels_and_error() {
        for current in (0..=127).chain([u32::MAX]) {
            compare(current);
        }
    }

    #[test]
    fn other_values() {
        for current in [
            128,
            0x7fff_fffe,
            0x7fff_ffff,
            0x8000_0000,
            0x8000_0001,
            u32::MAX - 1,
        ] {
            compare(current);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn initial() -> State {
        State {
            handle: NONE,
            volume: 50,
            playing: 0,
            fade_in: 0,
            fade_out: 0,
            ended: 0,
            mode: 0,
            old: 0,
            previous: 0,
            victory: 0,
            death: 0,
            creature: 0,
            speed: 1,
            suppress: 0,
        }
    }

    #[test]
    fn nested_request_publishes_the_current_mode_before_the_outer_start_finishes() {
        let pending = initial().advance(Event::Mode {
            mode: LAPTOP,
            force: false,
        });
        assert_eq!(pending.action, Action::Start);
        let nested = pending.state.advance(Event::Mode {
            mode: 0,
            force: false,
        });
        assert_eq!(nested.action, Action::Idle);
        assert_eq!(
            (nested.state.mode, nested.state.old, nested.state.previous),
            (LAPTOP, LAPTOP, 0)
        );
        assert_eq!(nested.state.advance(Event::ModeDone).state, nested.state);
    }

    #[test]
    fn restoration_substitutes_quiet_and_preserves_old_mode_until_start_returns() {
        for old in 0..=u8::MAX {
            let before = State {
                old,
                mode: old,
                victory: 1,
                death: 1,
                ..initial()
            };
            let first = before.advance(Event::Mode {
                mode: LAPTOP,
                force: true,
            });
            assert_eq!(
                (first.action, first.state.old, first.state.previous),
                (Action::Start, old, old)
            );
            let started = first.state.advance(Event::ModeDone).state;
            let restored = started.advance(Event::Mode {
                mode: RESTORE,
                force: false,
            });
            let expected = if matches!(old, VICTORY | DEATH) {
                QUIET
            } else {
                old
            };
            assert_eq!(
                (restored.state.mode, restored.state.previous),
                (expected, expected)
            );
        }
    }

    #[test]
    fn ending_rechecks_the_current_state_after_unloading() {
        let pending = State {
            ended: 1,
            victory: 1,
            death: 1,
            ..initial()
        };
        let next = pending.advance(Event::End { game_screen: true });
        assert_eq!(next.action, Action::Unload);
        assert_eq!(next.state.advance(Event::AfterUnload).action, Action::Quiet);
        let changed = next.state.advance(Event::Mode {
            mode: MENU,
            force: true,
        });
        assert_eq!(
            changed.state.advance(Event::AfterUnload).action,
            Action::Clear
        );
        assert_eq!(changed.state.advance(Event::EndDone).state.ended, 0);
    }

    #[test]
    fn selecting_at_night_skips_the_probe_for_creature_tracks() {
        for (mode, day, night, creature) in [(ALERT, 3, 5, 9), (ACTION, 4, 6, 10)] {
            let state = State { mode, ..initial() };
            assert_eq!(
                state.advance(Event::Select).action,
                Action::CheckNight(night)
            );
            for available in [true, false] {
                assert_eq!(
                    state
                        .advance(Event::Night {
                            list: night,
                            available
                        })
                        .action,
                    Action::Play(if available { night } else { day })
                );
            }
            assert_eq!(
                State {
                    creature: 1,
                    ..state
                }
                .advance(Event::Select)
                .action,
                Action::Play(creature)
            );
        }
    }

    #[test]
    fn pending_fades_observe_the_setter_and_stop_order() {
        let state = State {
            handle: 11,
            fade_in: 1,
            fade_out: 1,
            speed: 7,
            ..initial()
        };
        assert_eq!(state.advance(Event::BeginFade).action, Action::ReadIn);
        let write = state.advance(Event::Fade {
            current: 46,
            inward: true,
        });
        assert_eq!((write.action, write.state), (Action::Set(50), state));
        let end = state
            .advance(Event::FadeDone {
                value: 50,
                inward: true,
            })
            .state;
        assert_eq!(
            (end.fade_in, end.speed, end.advance(Event::BeginFade).action),
            (0, 1, Action::ReadOut)
        );
        assert_eq!(
            end.advance(Event::Fade {
                current: 1,
                inward: false
            })
            .action,
            Action::SetAndStop
        );
        let stopped = end.advance(Event::Stopped).state;
        assert_eq!(
            stopped
                .advance(Event::FadeDone {
                    value: 0,
                    inward: false
                })
                .state
                .fade_out,
            0
        );
    }

    #[test]
    fn failed_song_still_counts_and_wraps() {
        let before = State {
            victory: 127,
            death: 127,
            creature: 1,
            ..initial()
        };
        let failed = before.advance(Event::Opened(NONE));
        assert!(!failed.result);
        for surface in [true, false] {
            let next = failed.state.advance(Event::Played { list: 7, surface });
            assert_eq!(
                (next.state.victory, next.state.creature),
                (-128, u8::from(!surface))
            );
            assert_eq!(
                next.state
                    .advance(Event::Played { list: 8, surface })
                    .state
                    .death,
                -128
            );
        }
    }
}
