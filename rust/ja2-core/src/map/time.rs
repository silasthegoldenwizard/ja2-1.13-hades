const LEFT_PRESS: i32 = 4;
const LEFT_RELEASE: i32 = 8;
const RIGHT_PRESS: i32 = 16;
const RIGHT_RELEASE: i32 = 32;
const BUTTON_ARMED: u32 = 2;
const DIRTY_ON_PRESS: u32 = 512;
const NO_DESTINATION: i16 = -1;
const STOPPED_MODE: i32 = 0;
const MAX_MODE: i32 = 4;
const FLASH_MS: u32 = 500;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Control {
    Label,
    Faster,
    Slower,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Ignore = 0,
    CheckOnly = 1,
    CheckThenToggle = 2,
    CheckThenPress = 3,
    Faster = 4,
    UntilNextHour = 5,
    Slower = 6,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Click {
    pub action: Action,
    pub dirty: bool,
}

pub fn click(control: Control, reason: i32, flags: u32) -> Click {
    use Action::{CheckOnly, CheckThenPress, CheckThenToggle, Ignore, UntilNextHour};

    let armed = flags & BUTTON_ARMED != 0;
    let action = match control {
        Control::Label if reason & (LEFT_RELEASE | RIGHT_RELEASE) != 0 => CheckThenToggle,
        Control::Faster | Control::Slower => {
            let faster = control == Control::Faster;
            if reason & LEFT_PRESS != 0 {
                CheckThenPress
            } else if reason & LEFT_RELEASE != 0 {
                match (armed, faster) {
                    (true, true) => Action::Faster,
                    (true, false) => Action::Slower,
                    _ => Ignore,
                }
            } else if reason & RIGHT_PRESS != 0 {
                if faster {
                    CheckThenPress
                } else {
                    CheckOnly
                }
            } else if reason & RIGHT_RELEASE != 0 && faster && armed {
                UntilNextHour
            } else {
                Ignore
            }
        }
        _ => Ignore,
    };
    let dirty = match action {
        CheckThenPress => flags & DIRTY_ON_PRESS != 0,
        Action::Faster | UntilNextHour | Action::Slower => true,
        _ => false,
    };
    Click { action, dirty }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Guard {
    Proceed = 0,
    CloseHelp = 1,
    AbortPlotting = 2,
}

pub fn guard(help: bool, destination: i16, air: bool, militia: bool) -> Guard {
    if help {
        Guard::CloseHelp
    } else if destination != NO_DESTINATION || air || militia {
        Guard::AbortPlotting
    } else {
        Guard::Proceed
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mask {
    Keep = 0,
    Create = 1,
    Remove = 2,
}

pub fn mask(allowed: bool, in_map: bool, created: bool) -> Mask {
    match (!allowed && in_map, created) {
        (true, false) => Mask::Create,
        (false, true) => Mask::Remove,
        _ => Mask::Keep,
    }
}

pub fn enabled(more: bool, active: bool, mode: i32) -> bool {
    if more {
        !(active && mode == MAX_MODE)
    } else {
        active && mode != STOPPED_MODE
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Flash {
    pub green: bool,
    pub update: bool,
}

pub fn flash(mode: i32, paused: bool, green: bool, now: u32, since: u32) -> Flash {
    let update = now.wrapping_sub(since) >= FLASH_MS;
    let green = (green ^ update) || (mode != STOPPED_MODE && !paused);
    Flash { green, update }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_precedence_and_flags() {
        use Action::*;
        use Control::{Faster as More, Label, Slower as Less, Unknown};

        for (control, reason, flags, action, dirty) in [
            (Label, 4 | 8 | 16, 512, CheckThenToggle, false),
            (Label, 4 | 32, 0, CheckThenToggle, false),
            (Label, 4 | 16, 512, Ignore, false),
            (More, 4 | 8 | 16 | 32, 514, CheckThenPress, true),
            (Less, 4 | 32, 0, CheckThenPress, false),
            (More, 8 | 16 | 32, 0, Ignore, false),
            (More, 8 | 16 | 32, 2, Faster, true),
            (Less, 8 | 16, 2, Slower, true),
            (More, 16 | 32, 2, CheckThenPress, false),
            (Less, 16 | 32, 514, CheckOnly, false),
            (More, 32, 2, UntilNextHour, true),
            (More, 32, 512, Ignore, false),
            (Less, 32, 514, Ignore, false),
            (More, 64, 514, Ignore, false),
            (Unknown, -1, 514, Ignore, false),
        ] {
            assert_eq!(click(control, reason, flags), Click { action, dirty });
        }
    }

    #[test]
    fn guard_priority_and_destination_sentinel() {
        assert_eq!(guard(true, 0, true, true), Guard::CloseHelp);
        assert_eq!(guard(false, -1, false, false), Guard::Proceed);
        assert_eq!(guard(false, -2, false, false), Guard::AbortPlotting);
        assert_eq!(guard(false, -1, true, false), Guard::AbortPlotting);
        assert_eq!(guard(false, -1, false, true), Guard::AbortPlotting);
    }

    #[test]
    fn mask_transitions() {
        assert_eq!(mask(false, true, false), Mask::Create);
        assert_eq!(mask(false, true, true), Mask::Keep);
        assert_eq!(mask(true, true, true), Mask::Remove);
        assert_eq!(mask(false, false, true), Mask::Remove);
        assert_eq!(mask(false, false, false), Mask::Keep);
    }

    #[test]
    fn enabled_has_no_extra_mode_bounds() {
        for (mode, more, less) in [
            (-1, true, true),
            (0, true, false),
            (4, false, true),
            (5, true, true),
        ] {
            assert_eq!(enabled(true, true, mode), more);
            assert_eq!(enabled(false, true, mode), less);
            assert!(enabled(true, false, mode));
            assert!(!enabled(false, false, mode));
        }
    }

    #[test]
    fn flash_threshold_rollover_and_override() {
        for (mode, paused, green, now, since, expected_green, update) in [
            (0, false, false, 499, 0, false, false),
            (0, false, false, 500, 0, true, true),
            (4, true, true, 498, u32::MAX, true, false),
            (4, true, true, 499, u32::MAX, false, true),
            (4, false, true, 499, u32::MAX, true, true),
            (-1, false, false, 0, 0, true, false),
        ] {
            assert_eq!(
                flash(mode, paused, green, now, since),
                Flash {
                    green: expected_green,
                    update
                }
            );
        }
    }
}
