//! Button transitions between callbacks. Raw toggle bytes survive untouched until assigned.

pub mod canvas;
pub mod caption;
pub mod control;
pub mod decor;
pub mod flow;
pub mod parts;
pub mod pictures;
pub mod style;
pub mod sweep;

pub(super) const ENABLED: u32 = 1;
pub(super) const CLICKED_ON: u32 = 2;
const NO_TOGGLE: u32 = 4;
const CLICK_CALLBACK: u32 = 8;
const ALLOW_DISABLED_CALLBACK: u32 = 512;
const DIRTY: u32 = 1024;
pub(super) const CHECKBOX: u32 = 4096;
const NEWTOGGLE: u32 = 8192;
const IGNORE_CLICKS: u32 = 32768;

const LBUTTON_DWN: u32 = 4;
const LBUTTON_UP: u32 = 8;
const LOST: u32 = 64;
const GAIN: u32 = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub flags: u32,
    pub old: u8,
    pub active: u8,
    pub pressed: bool,
    pub prepress: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press {
    pub state: State,
    /// Record the anchor and the clicked state from before this transition.
    pub anchor: bool,
    pub sound_before: bool,
    pub stop: bool,
    pub callback: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sound {
    None = 0,
    ClickedOn = 1,
    ClickedOff = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anchor {
    pub flags: u32,
    pub sound: Sound,
}

fn is_on(flags: u32) -> bool {
    flags & CLICKED_ON != 0
}

fn set_on(flags: u32, on: bool) -> u32 {
    let clicked = if on { CLICKED_ON } else { 0 };
    (flags & !CLICKED_ON) | clicked | DIRTY
}

pub fn press(
    state: State,
    reason: u32,
    standard: bool,
    previous: bool,
    has_callback: bool,
) -> Press {
    let before = is_on(state.flags);
    let mut result = Press {
        state,
        anchor: false,
        sound_before: before,
        stop: false,
        callback: false,
    };
    let state = &mut result.state;

    if state.flags & ENABLED == 0 {
        result.stop = true;
        return result;
    }

    let down = reason & LBUTTON_DWN != 0;
    let up = reason & LBUTTON_UP != 0;
    if down && !state.pressed {
        state.prepress = before;
        state.pressed = true;
    }

    if state.flags & NEWTOGGLE != 0 {
        if down && state.active == 0 {
            state.old = u8::from(before);
            state.flags = set_on(state.flags, !before);
            state.active = 1;
        } else if up {
            state.active = 0;
        }
    }

    if standard {
        if down {
            result.anchor = true;
            state.flags = set_on(state.flags, true);
        } else if up && state.flags & NO_TOGGLE != 0 {
            state.flags = set_on(state.flags, false);
        }
    } else if state.flags & CHECKBOX != 0 {
        if down {
            result.anchor = true;
            result.sound_before = !is_on(state.flags);
        } else if up {
            if !previous {
                result.stop = true;
                return result;
            }
            state.flags = set_on(state.flags, !before);
        }
    }

    if has_callback && state.flags & CLICK_CALLBACK != 0 {
        result.callback = !up || !standard || previous;
    } else if down && state.flags & IGNORE_CLICKS == 0 {
        state.flags ^= CLICKED_ON;
    }

    result
}

/// Evaluate sound using the flags refreshed after the callback.
pub fn sound(flags: u32, reason: u32, sound_before: bool) -> Sound {
    if flags & ENABLED == 0 {
        return Sound::None;
    }

    let up = reason & LBUTTON_UP != 0;
    let after = if flags & CHECKBOX != 0 {
        is_on(flags)
    } else {
        !up
    };

    if up && sound_before && !after {
        Sound::ClickedOff
    } else if reason & LBUTTON_DWN != 0 && !sound_before && after {
        Sound::ClickedOn
    } else {
        Sound::None
    }
}

pub fn cancel(mut state: State) -> State {
    if state.pressed {
        state.flags = set_on(state.flags, state.prepress);
    } else if state.active != 0 {
        state.flags = set_on(state.flags, state.old != 0);
    }
    state.flags |= DIRTY;
    state.pressed = false;
    state.active = 0;
    state
}

pub fn leave(mut state: State, reason: u32) -> State {
    if state.flags & NEWTOGGLE != 0 && reason & LOST != 0 && state.active != 0 {
        state.active = 0;
        state.flags = set_on(state.flags, state.old != 0);
    }
    state
}

/// Apply movement for the matching anchor; `anchored` is its saved clicked state.
pub fn anchor(flags: u32, reason: u32, anchored: bool) -> Anchor {
    let sound = if reason & LOST != 0 {
        if anchored {
            Sound::None
        } else {
            Sound::ClickedOff
        }
    } else if reason & GAIN != 0 {
        Sound::ClickedOn
    } else {
        Sound::None
    };

    let flags = match sound {
        Sound::None => flags,
        Sound::ClickedOn => set_on(flags, true),
        Sound::ClickedOff => set_on(flags, false),
    };
    Anchor { flags, sound }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNKNOWN: u32 = 1 << 31;

    fn state(flags: u32) -> State {
        State {
            flags,
            old: 173,
            active: 219,
            pressed: false,
            prepress: true,
        }
    }

    #[test]
    fn disabled_press_is_inert() {
        let input = state(UNKNOWN | CLICKED_ON | NEWTOGGLE | CLICK_CALLBACK);
        assert_eq!(
            press(input, LBUTTON_DWN | LBUTTON_UP, true, true, true),
            Press {
                state: input,
                anchor: false,
                sound_before: true,
                stop: true,
                callback: false,
            }
        );
    }

    #[test]
    fn skipped_standard_callback_does_not_fall_back_to_toggle() {
        let flags = UNKNOWN | ENABLED | CHECKBOX | CLICK_CALLBACK;
        let result = press(state(flags), LBUTTON_DWN | LBUTTON_UP, true, false, true);
        assert!(result.anchor);
        assert!(!result.stop);
        assert!(!result.callback);
        assert_eq!(result.state.flags, flags | CLICKED_ON | DIRTY);
        assert!(result.state.pressed);
        assert!(!result.state.prepress);
        assert_eq!(result.state.old, 173);
        assert_eq!(result.state.active, 219);
    }

    #[test]
    fn standard_release_clears_momentary_button_but_keeps_pressed_slot() {
        let flags = UNKNOWN | ENABLED | NO_TOGGLE | CLICK_CALLBACK;
        let input = State {
            pressed: true,
            ..state(flags | CLICKED_ON)
        };
        let result = press(input, LBUTTON_UP, true, true, true);
        assert!(result.callback);
        assert!(result.sound_before);
        assert!(!result.anchor);
        assert!(!result.stop);
        assert_eq!(
            result.state,
            State {
                flags: flags | DIRTY,
                ..input
            }
        );
    }

    #[test]
    fn checkbox_release_checks_anchor_after_newtoggle_release() {
        let flags = UNKNOWN | ENABLED | CHECKBOX | NEWTOGGLE | CLICK_CALLBACK;
        let input = State {
            pressed: true,
            ..state(flags | CLICKED_ON)
        };
        let invalid = press(input, LBUTTON_UP, false, false, true);
        assert!(invalid.stop);
        assert!(!invalid.callback);
        assert_eq!(invalid.state, State { active: 0, ..input });

        let valid = press(input, LBUTTON_UP, false, true, true);
        assert!(!valid.stop);
        assert!(valid.callback);
        assert!(valid.sound_before);
        assert_eq!(
            valid.state,
            State {
                flags: flags | DIRTY,
                active: 0,
                ..input
            }
        );
    }

    #[test]
    fn checkbox_down_samples_sound_after_newtoggle_but_before_fallback() {
        let flags = UNKNOWN | ENABLED | NEWTOGGLE | CHECKBOX | CLICK_CALLBACK;
        let input = State {
            active: 0,
            ..state(flags | CLICKED_ON)
        };
        let result = press(input, LBUTTON_DWN, false, false, false);
        assert!(result.anchor);
        assert!(result.sound_before);
        assert!(!result.callback);
        assert_eq!(
            result.state,
            State {
                flags: flags | CLICKED_ON | DIRTY,
                old: 1,
                active: 1,
                pressed: true,
                prepress: true,
            }
        );
    }

    #[test]
    fn fallback_requires_both_callback_inputs_and_respects_ignore() {
        let flags = UNKNOWN | ENABLED;
        let toggled = press(state(flags), LBUTTON_DWN, false, false, true);
        assert_eq!(toggled.state.flags, flags | CLICKED_ON);
        assert!(!toggled.callback);

        let repeated = press(toggled.state, LBUTTON_DWN, false, false, false);
        assert_eq!(repeated.state.flags, flags);
        assert!(repeated.state.pressed);
        assert!(!repeated.state.prepress);

        let ignored = flags | IGNORE_CLICKS;
        assert_eq!(
            press(state(ignored), LBUTTON_DWN, false, false, false)
                .state
                .flags,
            ignored
        );
    }

    #[test]
    fn post_callback_sound_uses_refreshed_flags() {
        let both = LBUTTON_DWN | LBUTTON_UP;
        assert_eq!(sound(CHECKBOX | CLICKED_ON, both, false), Sound::None);
        assert_eq!(
            sound(ENABLED | CHECKBOX | CLICKED_ON, both, false),
            Sound::ClickedOn
        );
        assert_eq!(sound(ENABLED | CLICKED_ON, both, true), Sound::ClickedOff);
        assert_eq!(
            sound(ENABLED | CHECKBOX | CLICKED_ON, both, true),
            Sound::None
        );
        assert_eq!(sound(ENABLED, LBUTTON_DWN, false), Sound::ClickedOn);
    }

    #[test]
    fn cancel_prefers_pressed_slot_then_raw_old_and_always_marks_dirty() {
        let input = State {
            pressed: true,
            prepress: false,
            ..state(UNKNOWN | CLICKED_ON)
        };
        let restored = cancel(input);
        assert_eq!(
            restored,
            State {
                flags: UNKNOWN | DIRTY,
                active: 0,
                pressed: false,
                ..input
            }
        );
        let unpressed = State {
            pressed: false,
            flags: UNKNOWN,
            ..input
        };
        assert_eq!(
            cancel(unpressed),
            State {
                flags: UNKNOWN | CLICKED_ON | DIRTY,
                active: 0,
                ..unpressed
            }
        );
        let inactive = State {
            active: 0,
            ..unpressed
        };
        assert_eq!(
            cancel(inactive),
            State {
                flags: UNKNOWN | DIRTY,
                ..inactive
            }
        );
    }

    #[test]
    fn leave_only_resets_active_newtoggle_on_loss_even_when_disabled() {
        let input = state(UNKNOWN | NEWTOGGLE);
        assert_eq!(leave(input, GAIN), input);
        assert_eq!(leave(state(UNKNOWN), LOST), state(UNKNOWN));
        let inactive = State { active: 0, ..input };
        assert_eq!(leave(inactive, LOST), inactive);
        assert_eq!(
            leave(input, LOST | GAIN),
            State {
                flags: input.flags | CLICKED_ON | DIRTY,
                active: 0,
                ..input
            }
        );
    }

    #[test]
    fn anchor_loss_takes_precedence_and_set_on_always_marks_dirty() {
        let flags = UNKNOWN | CLICKED_ON;
        assert_eq!(
            anchor(flags, LOST | GAIN, true),
            Anchor {
                flags,
                sound: Sound::None,
            }
        );
        assert_eq!(
            anchor(UNKNOWN, LOST | GAIN, false),
            Anchor {
                flags: UNKNOWN | DIRTY,
                sound: Sound::ClickedOff,
            }
        );
        assert_eq!(
            anchor(flags, GAIN, false),
            Anchor {
                flags: flags | DIRTY,
                sound: Sound::ClickedOn,
            }
        );
    }
}
