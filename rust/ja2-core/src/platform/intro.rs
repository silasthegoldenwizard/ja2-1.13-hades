//! Reine Übergangslogik für Startphasen und Intro.
//! Der Adapter führt die Dienste aus und verwaltet ihre Lebensdauern.

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BootAction {
    Idle = 0,
    Intro = 1,
    Header = 2,
    Initialize = 3,
    Menu = 4,
    Pause = 5,
    New = 6,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BootPlan {
    pub action: BootAction,
    pub next: u8,
}

/// Bei `Menu` veröffentlicht der Adapter `next` erst nach dem Menüaufruf.
pub fn boot_plan(phase: u8, english: bool, finished: bool) -> BootPlan {
    use BootAction::*;

    let (action, next) = match phase {
        255 if english && !finished => (Intro, 255),
        0 | 255 => (Header, 1),
        1 => (Initialize, 2),
        2 => (Menu, 3),
        3 => (Pause, 4),
        4 => (New, 4),
        _ => (Idle, phase),
    };
    BootPlan { action, next }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntroFrame {
    Done = 0,
    Enter = 1,
    Input = 2,
    Update = 3,
    Queue = 4,
    End = 5,
    Leave = 6,
    Return = 7,
}

/// Der Adapter liest die Flags nach jedem Dienst neu. Nach `Enter` setzt er
/// beide Flags auf null und invalidiert die Region, auch wenn `Enter` Exit setzte.
pub fn intro_frame(previous: u8, entry: bool, exit: bool) -> IntroFrame {
    use IntroFrame::*;

    match previous {
        0 if entry => Enter,
        0 | 1 => Input,
        2 => Update,
        3 => Queue,
        4 => End,
        5 if exit => Leave,
        5 | 6 => Return,
        _ => Done,
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntroMedia {
    Enter = 0,
    Update = 1,
    Start = 2,
    Initialize = 3,
    First = 4,
    PlayFirst = 5,
    Prepare = 6,
    Poll = 7,
    Next = 8,
    PlayNext = 9,
    Finish = 10,
    Invalidate = 11,
    Open = 12,
    Validate = 13,
    Done = 14,
}

/// `value` gehört zur Eingangsphase oder ist das Ergebnis des letzten Dienstes.
/// Nach dem `PlayFirst`-Aufruf setzt der Adapter das Intro-Ziel.
pub fn intro_media(previous: u8, value: i32, mode: i8) -> IntroMedia {
    use IntroMedia::*;

    match previous {
        0 if value == 0 && mode != 1 => Prepare,
        0 => Initialize,
        1 if value == 0 => Poll,
        2 if value != -1 => Open,
        3 => First,
        4 if value == -1 => Prepare,
        4 => PlayFirst,
        7 if value != 0 => Invalidate,
        7 => Next,
        8 if value == -1 => Finish,
        8 => PlayNext,
        9 | 10 => Invalidate,
        12 if value != 0 => Validate,
        13 if value == 0 => Prepare,
        _ => Done,
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntroEvent {
    Ignore = 0,
    Mouse = 1,
    Exit = 2,
    Stop = 3,
    Redraw = 4,
}

pub fn intro_event(event: u16, param: u32, testing: bool) -> IntroEvent {
    use IntroEvent::*;

    const KEY_UP: u16 = 2;

    match (event, param) {
        (8 | 16 | 64 | 128 | 256 | 512, _) => Mouse,
        (KEY_UP, 27) => Exit,
        (KEY_UP, 32) => Stop,
        (KEY_UP, 105) if testing => Redraw,
        _ => Ignore,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_phases_and_intro_gate() {
        use BootAction::*;

        for (phase, english, finished, action, next) in [
            (255, true, false, Intro, 255),
            (255, true, true, Header, 1),
            (255, false, false, Header, 1),
            (0, true, false, Header, 1),
            (1, false, false, Initialize, 2),
            (2, false, false, Menu, 3),
            (3, false, false, Pause, 4),
            (4, false, false, New, 4),
            (5, true, false, Idle, 5),
            (254, false, true, Idle, 254),
        ] {
            assert_eq!(
                boot_plan(phase, english, finished),
                BootPlan { action, next }
            );
        }
    }

    #[test]
    fn frame_uses_current_flags_without_latching_exit() {
        use IntroFrame::*;

        assert_eq!(intro_frame(Done as u8, false, true), Input);
        let enter = intro_frame(Done as u8, true, false);
        assert_eq!(enter, Enter);

        // Selbst ein von Enter gesetztes Exit überspringt Input nicht.
        let input = intro_frame(enter as u8, true, true);
        assert_eq!(input, Input);
        let update = intro_frame(input as u8, false, false);
        assert_eq!(update, Update);
        let queue = intro_frame(update as u8, false, true);
        assert_eq!(queue, Queue);
        let end = intro_frame(queue as u8, false, true);
        assert_eq!(end, End);
        assert_eq!(intro_frame(end as u8, false, false), Return);

        let leave = intro_frame(end as u8, true, true);
        assert_eq!(leave, Leave);
        assert_eq!(intro_frame(leave as u8, true, true), Return);
        for previous in (Return as u8)..=u8::MAX {
            assert_eq!(intro_frame(previous, true, true), Done);
        }
    }

    #[test]
    fn first_media_gates_initialization_and_does_not_invalidate() {
        use IntroMedia::*;

        assert_eq!(intro_media(Enter as u8, 0, i8::MIN), Prepare);
        assert_eq!(intro_media(Enter as u8, 0, i8::MAX), Prepare);
        assert_eq!(intro_media(Enter as u8, -1, 0), Initialize);
        let initialize = intro_media(Enter as u8, 0, 1);
        assert_eq!(initialize, Initialize);
        let first = intro_media(initialize as u8, i32::MAX, 0);
        assert_eq!(first, First);
        assert_eq!(intro_media(first as u8, -1, 1), Prepare);

        for id in [i32::MIN, -2, 0, i32::MAX] {
            let play = intro_media(first as u8, id, 0);
            assert_eq!(play, PlayFirst);
            assert_eq!(intro_media(play as u8, 0, 0), Done);
        }
    }

    #[test]
    fn update_polls_only_without_exit_and_invalidates_after_effects() {
        use IntroMedia::*;

        assert_eq!(intro_media(Update as u8, i32::MIN, 0), Done);
        let poll = intro_media(Update as u8, 0, 0);
        assert_eq!(poll, Poll);
        assert_eq!(intro_media(poll as u8, -1, 0), Invalidate);
        let next = intro_media(poll as u8, 0, 0);
        assert_eq!(next, Next);

        for (id, expected) in [(-1, Finish), (-2, PlayNext), (0, PlayNext)] {
            let effect = intro_media(next as u8, id, 0);
            assert_eq!(effect, expected);
            let invalidate = intro_media(effect as u8, i32::MIN, 0);
            assert_eq!(invalidate, Invalidate);
            assert_eq!(intro_media(invalidate as u8, 0, 0), Done);
        }
    }

    #[test]
    fn start_checks_only_the_missing_id_and_validates_only_after_open() {
        use IntroMedia::*;

        assert_eq!(intro_media(Start as u8, -1, 0), Done);
        for id in [i32::MIN, -2, 0, i32::MAX] {
            let open = intro_media(Start as u8, id, 0);
            assert_eq!(open, Open);
            assert_eq!(intro_media(open as u8, 0, 0), Done);
            let validate = intro_media(open as u8, -1, 0);
            assert_eq!(validate, Validate);
            let prepare = intro_media(validate as u8, 0, 0);
            assert_eq!(prepare, Prepare);
            assert_eq!(intro_media(prepare as u8, 0, 1), Done);
            assert_eq!(intro_media(validate as u8, i32::MIN, 0), Done);
        }
        for previous in (Done as u8)..=u8::MAX {
            assert_eq!(intro_media(previous, 0, 1), Done);
        }
    }

    #[test]
    fn events_match_exact_codes_and_full_width_parameters() {
        use IntroEvent::*;

        for event in [8, 16, 64, 128, 256, 512] {
            assert_eq!(intro_event(event, u32::MAX, false), Mouse);
        }
        for event in [0, 1, 3, 10, 24, 32, 1024, u16::MAX] {
            assert_eq!(intro_event(event, 27, true), Ignore);
        }
        assert_eq!(intro_event(2, 27, false), Exit);
        assert_eq!(intro_event(2, 32, false), Stop);
        assert_eq!(intro_event(2, 105, true), Redraw);
        assert_eq!(intro_event(2, 105, false), Ignore);
        assert_eq!(intro_event(2, 73, true), Ignore);
        assert_eq!(intro_event(2, 0x0001_001b, true), Ignore);
    }
}
