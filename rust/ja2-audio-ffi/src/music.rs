use ja2_core::audio::music::{Action, Event, State};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2AudioMusicState {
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

#[repr(C)]
pub struct Ja2AudioMusicStep {
    pub state: Ja2AudioMusicState,
    pub action: u32,
    pub argument: u32,
    pub result: u32,
}

impl From<Ja2AudioMusicState> for State {
    fn from(value: Ja2AudioMusicState) -> Self {
        Self {
            handle: value.handle,
            volume: value.volume,
            playing: value.playing,
            fade_in: value.fade_in,
            fade_out: value.fade_out,
            ended: value.ended,
            mode: value.mode,
            old: value.old,
            previous: value.previous,
            victory: value.victory,
            death: value.death,
            creature: value.creature,
            speed: value.speed,
            suppress: value.suppress,
        }
    }
}

impl From<State> for Ja2AudioMusicState {
    fn from(value: State) -> Self {
        Self {
            handle: value.handle,
            volume: value.volume,
            playing: value.playing,
            fade_in: value.fade_in,
            fade_out: value.fade_out,
            ended: value.ended,
            mode: value.mode,
            old: value.old,
            previous: value.previous,
            victory: value.victory,
            death: value.death,
            creature: value.creature,
            speed: value.speed,
            suppress: value.suppress,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_music(
    state: Ja2AudioMusicState,
    event: u32,
    value: u32,
    context: u32,
) -> Ja2AudioMusicStep {
    if state.volume > 127 {
        return Ja2AudioMusicStep {
            state,
            action: 0,
            argument: 0,
            result: 0,
        };
    }
    let event = match event {
        0 => Event::BeforePlay,
        1 => Event::Opened(value),
        2 => Event::Stopped,
        3 => Event::Callback,
        4 => Event::Volume(value),
        5 => Event::Mode {
            mode: value as u8,
            force: context != 0,
        },
        6 => Event::ModeDone,
        7 => Event::Select,
        8 => Event::Night {
            list: value as u8,
            available: context != 0,
        },
        9 => Event::Played {
            list: value as u8,
            surface: context != 0,
        },
        10 => Event::BeginFade,
        11 => Event::Fade {
            current: value,
            inward: context != 0,
        },
        12 => Event::FadeDone {
            value,
            inward: context != 0,
        },
        13 => Event::End {
            game_screen: context != 0,
        },
        14 => Event::AfterUnload,
        15 => Event::EndDone,
        16 => Event::Speed(value as i8),
        17 => Event::Creature(value as u8),
        _ => {
            return Ja2AudioMusicStep {
                state,
                action: 0,
                argument: 0,
                result: 0,
            }
        }
    };
    let step = State::from(state).advance(event);
    let (action, argument) = match step.action {
        Action::Idle => (0, 0),
        Action::Stop => (1, 0),
        Action::Set(level) => (2, level),
        Action::Start => (3, 0),
        Action::Play(list) => (4, list.into()),
        Action::CheckNight(list) => (5, list.into()),
        Action::ReadIn => (6, 0),
        Action::ReadOut => (7, 0),
        Action::SetAndStop => (8, 0),
        Action::Unload => (9, 0),
        Action::Quiet => (10, 0),
        Action::Clear => (11, 0),
        Action::Force(mode) => (12, mode.into()),
    };
    Ja2AudioMusicStep {
        state: step.state.into(),
        action,
        argument,
        result: step.result.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    fn sample() -> Ja2AudioMusicState {
        Ja2AudioMusicState {
            handle: 54,
            volume: 82,
            playing: 1,
            fade_in: 1,
            fade_out: 1,
            ended: 0,
            mode: 4,
            old: 3,
            previous: 128,
            victory: -128,
            death: 127,
            creature: 0,
            speed: -2,
            suppress: 1,
        }
    }

    #[test]
    fn exact_layout_and_round_trip() {
        assert_eq!(
            (
                size_of::<Ja2AudioMusicState>(),
                align_of::<Ja2AudioMusicState>()
            ),
            (20, 4)
        );
        assert_eq!(size_of::<Ja2AudioMusicStep>(), 32);
        assert_eq!(offset_of!(Ja2AudioMusicState, victory), 15);
        assert_eq!(offset_of!(Ja2AudioMusicState, speed), 18);
        assert_eq!(offset_of!(Ja2AudioMusicStep, action), 20);
        assert_eq!(offset_of!(Ja2AudioMusicStep, result), 28);
        let state = sample();
        let other = Ja2AudioMusicState::from(State::from(state));
        assert_eq!(other, state);
        let unchanged = ja2_audio_music(state, u32::MAX, 17, 1);
        assert_eq!(
            (
                unchanged.state,
                unchanged.action,
                unchanged.argument,
                unchanged.result
            ),
            (state, 0, 0, 0)
        );
    }

    #[test]
    fn signed_steps_and_byte_conversions() {
        for b in 0..=u8::MAX {
            let state = ja2_audio_music(sample(), 16, b as u32 + 256, 0).state;
            assert_eq!(state.speed, b as i8);
            assert_eq!(ja2_audio_music(state, 17, b as u32, 0).state.creature, b);
            let mode = ja2_audio_music(state, 5, b as u32, 1).state;
            assert_eq!(mode.mode, if b == 1 { 128 } else { b });
        }
    }

    #[test]
    fn volume_and_open_callbacks_are_independent() {
        let mute = ja2_audio_music(sample(), 4, 0, 0);
        assert_eq!((mute.action, mute.result, mute.state.suppress), (1, 1, 1));
        let end = ja2_audio_music(mute.state, 3, 0, 0);
        assert_eq!(
            (end.state.handle, end.state.playing, end.state.ended),
            (u32::MAX, 1, 1)
        );
        let stopped = ja2_audio_music(end.state, 2, 0, 0);
        let restart = ja2_audio_music(stopped.state, 4, 777, 0);
        assert_eq!(
            (restart.state.volume, restart.action, restart.result),
            (127, 3, 0)
        );
        let opened = ja2_audio_music(restart.state, 1, 89, 0);
        assert_eq!(
            (
                opened.state.handle,
                opened.state.fade_in,
                opened.state.ended,
                opened.result
            ),
            (89, 1, 0, 1)
        );
    }
}
