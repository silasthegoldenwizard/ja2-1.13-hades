//! Reine Entscheidungslogik für das Hauptmenü. Der Adapter führt jeden
//! Befehl aus und ruft die Logik danach mit frischen Eingaben erneut auf.

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuFrame {
    Done = 0,
    Wait = 1,
    Tick = 2,
    Shade = 3,
    Black = 4,
    Music = 5,
    Splash = 6,
    Cursor = 7,
    Enter = 8,
    Draw = 9,
    Buttons = 10,
    Keys = 11,
    Choose = 12,
    Leave = 13,
    Rearm = 14,
    Return = 15,
}

pub fn frame(previous: u8, now: u32, started: u32, fade: u32, flags: u8) -> MenuFrame {
    use MenuFrame::*;

    let entry = flags & 1 != 0;
    let initial = flags & 2 != 0;
    let exit = flags & 4 != 0;
    let other_screen = flags & 8 != 0;

    match previous {
        0 if started.wrapping_add(4000) > now => Wait,
        0 if fade != 0 => Tick,
        0 => Cursor,
        2 if fade > 2 => Shade,
        2 if fade > 1 => Black,
        2 => Music,
        3..=5 => Splash,
        7 if entry => Enter,
        7 | 8 if initial => Draw,
        7..=9 => Buttons,
        10 => Keys,
        11 => Choose,
        12 if exit => Leave,
        12 | 13 if other_screen => Rearm,
        12..=14 => Return,
        _ => Done,
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuKey {
    New = 0,
    Multi = 1,
    Load = 2,
    Options = 3,
    Credits = 4,
    Quit = 5,
    Intro = 6,
    Ignore = 7,
}

pub fn key(event: u16, param: u32) -> MenuKey {
    use MenuKey::*;

    match (event, param) {
        (2, 110) => New,     // n
        (2, 109) => Multi,   // m
        (2, 99) => Load,     // c
        (2, 111) => Options, // o
        (2, 115) => Credits, // s
        (2, 113) => Quit,    // q
        (2, 105) => Intro,   // i
        _ => Ignore,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Button {
    pub choice: i8,
    pub release: bool,
    pub press: bool,
    pub redraws: u8,
}

pub fn button(id: u32, flags: u32, reason: i32) -> Button {
    let enabled = flags & 1 != 0;
    Button {
        choice: id as u8 as i8,
        release: enabled && reason & 8 != 0,
        press: enabled && reason & 4 != 0,
        redraws: u8::from(reason & 64 != 0) + u8::from(reason & 128 != 0),
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuChoice {
    Stop = 0,
    Deferred = 1,
    NewSlots = 2,
    LoadSlots = 3,
    Join = 4,
    ResetNew = 5,
    ResetLoad = 6,
    StartNew = 7,
    StartJoin = 8,
    AltLoad = 9,
    Settings = 10,
    Saved = 11,
    Options = 12,
    Credits = 13,
    Quit = 14,
}

pub fn choice(previous: u8, choice: i8, network: bool, alt: bool) -> MenuChoice {
    use MenuChoice::*;

    match previous {
        0 => match choice {
            0 => NewSlots,
            1 => Join,
            2 => LoadSlots,
            _ => Stop,
        },
        1 => match choice {
            2 => Saved,
            3 => Options,
            4 => Credits,
            5 => Quit,
            _ => Stop,
        },
        2 if network => ResetNew,
        2 | 5 => StartNew,
        3 if network => ResetLoad,
        3 | 6 if alt => AltLoad,
        3 | 6 | 7..=9 => Settings,
        4 => StartJoin,
        _ => Stop,
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuService {
    Done = 0,
    Strategy = 1,
    Movement = 2,
    Faces = 3,
    Settings = 4,
    FreeExternal = 5,
    Points = 6,
    External = 7,
    Features = 8,
    Traits = 9,
    Accuracy = 10,
    Taunts = 11,
    Helicopter = 12,
    Morale = 13,
    Reputation = 14,
    Creatures = 15,
    Rebel = 16,
    Expansion = 17,
    Sight = 18,
    Restart = 19,
}

pub fn style(previous: u8, expansion: bool) -> MenuService {
    use MenuService::*;

    match previous {
        0 => Strategy,
        1 => Movement,
        2 => Faces,
        3 => Settings,
        4 => FreeExternal,
        5 => Points,
        6 => External,
        7 => Features,
        8 => Traits,
        9 => Accuracy,
        10 => Taunts,
        11 => Helicopter,
        12 => Morale,
        13 => Reputation,
        14 => Creatures,
        15 => Rebel,
        16 if expansion => Expansion,
        16 | 17 => Sight,
        18 => Restart,
        _ => Done,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_checks_time_only_at_start() {
        use MenuFrame::*;
        assert_eq!(frame(0, 0, u32::MAX - 3998, 9, 0), Wait);
        assert_eq!(frame(0, 1, u32::MAX - 3998, 9, 0), Tick);
        assert_eq!(frame(0, 4000, 0, 0, 0), Cursor);
        for (fade, expected) in [(3, Shade), (2, Black), (1, Music), (0, Music)] {
            assert_eq!(frame(Tick as u8, 0, 0, fade, 0), expected);
            assert_eq!(frame(expected as u8, 0, 0, 7, 0), Splash);
        }
    }

    #[test]
    fn frame_reads_fresh_flags() {
        use MenuFrame::*;
        let mut previous = Cursor;
        for (flags, expected) in [
            (0xf3, Enter),
            (0xf0, Buttons),
            (0xf0, Keys),
            (0xf0, Choose),
            (0xf4, Leave),
            (0xf8, Rearm),
            (0xff, Return),
            (0xff, Done),
        ] {
            previous = frame(previous as u8, 0, 0, 9, flags);
            assert_eq!(previous, expected);
        }
        assert_eq!(frame(Enter as u8, 0, 0, 0, 2), Draw);
        assert_eq!(frame(Choose as u8, 0, 0, 0, 8), Rearm);
        for terminal in [Wait, Splash] {
            assert_eq!(frame(terminal as u8, 0, 0, 0, 0), Done);
        }
        assert_eq!(frame(255, 0, 0, 0, 0), Done);
    }

    #[test]
    fn keys_require_exact_event_and_param() {
        use MenuKey::*;
        for (byte, expected) in [
            (b'n', New),
            (b'm', Multi),
            (b'c', Load),
            (b'o', Options),
            (b's', Credits),
            (b'q', Quit),
            (b'i', Intro),
        ] {
            let param = u32::from(byte);
            assert_eq!(key(2, param), expected);
            assert_eq!(key(2, param | 256), Ignore);
            assert_eq!(key(258, param), Ignore);
        }
        assert_eq!(key(2, u32::from(b'N')), Ignore);
    }

    #[test]
    fn button_signals_are_independent() {
        let all = button(0x1234_5680, 1, -1);
        assert_eq!(
            all,
            Button {
                choice: -128,
                release: true,
                press: true,
                redraws: 2
            }
        );
        assert_eq!(
            button(0x80, 2, -1),
            Button {
                release: false,
                press: false,
                ..all
            }
        );
        assert_eq!(
            button(0x80, 1, 68),
            Button {
                release: false,
                redraws: 1,
                ..all
            }
        );
        assert_eq!(
            button(0x80, 1, 136),
            Button {
                press: false,
                redraws: 1,
                ..all
            }
        );
    }

    #[test]
    fn choice_zero_starts_new_game_immediately() {
        use MenuChoice::*;
        assert_eq!(choice(Stop as u8, 0, true, false), NewSlots);
        assert_eq!(choice(NewSlots as u8, -1, true, false), ResetNew);
        assert_eq!(choice(ResetNew as u8, 5, true, true), StartNew);
        assert_eq!(choice(StartNew as u8, 0, false, false), Settings);
    }

    #[test]
    fn choice_zero_is_ignored_when_deferred() {
        use MenuChoice::*;
        assert_eq!(choice(Deferred as u8, 0, false, false), Stop);
        assert_eq!(choice(Deferred as u8, 2, false, false), Saved);
        assert_eq!(choice(255, 2, true, true), Stop);
    }

    #[test]
    fn load_checks_alt_after_reset() {
        use MenuChoice::*;
        assert_eq!(choice(0, 2, true, false), LoadSlots);
        assert_eq!(choice(LoadSlots as u8, -1, true, true), ResetLoad);
        assert_eq!(choice(ResetLoad as u8, -1, true, false), Settings);
        assert_eq!(choice(ResetLoad as u8, -1, false, true), AltLoad);
        assert_eq!(choice(AltLoad as u8, -1, false, true), Settings);
    }

    #[test]
    fn style_skips_only_optional_step() {
        use MenuService::*;
        for previous in 0..16 {
            assert_eq!(style(previous, false) as u8, previous + 1);
        }
        assert_eq!(style(Rebel as u8, false), Sight);
        assert_eq!(style(Rebel as u8, true), Expansion);
        assert_eq!(style(Expansion as u8, false), Sight);
        assert_eq!(style(Sight as u8, true), Restart);
        assert_eq!(style(Restart as u8, true), Done);
        assert_eq!(style(255, true), Done);
    }
}
