//! Steuert die Anzeige der Startbilder und den Rückgriff auf das Ersatzlogo.

#[repr(u16)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SplashAction {
    Begin = 0,
    Clear = 1,
    Notice = 2,
    Wait = 3,
    Image = 4,
    Present = 5,
    Done = 6,
}

impl From<u16> for SplashAction {
    fn from(value: u16) -> Self {
        match value {
            0 => Self::Begin,
            1 => Self::Clear,
            2 => Self::Notice,
            3 => Self::Wait,
            4 => Self::Image,
            5 => Self::Present,
            _ => Self::Done,
        }
    }
}

pub fn splash(
    previous: SplashAction,
    english: bool,
    testing: bool,
    loaded: bool,
) -> (SplashAction, u16) {
    use SplashAction::*;

    let action = match previous {
        Begin if english => Clear,
        Begin if testing => Notice,
        Begin | Wait => Image,
        Clear => Present,
        Notice if loaded => Wait,
        Image if loaded => Present,
        Notice | Image | Present | Done => Done,
    };
    // Gezählt werden Refreshes, keine Zeiteinheiten.
    (action, if action == Wait { 60 * 15 } else { 0 })
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogoAction {
    Begin = 0,
    Primary = 1,
    Fallback = 2,
    Draw = 3,
    Failure = 4,
    Done = 5,
}

impl From<u32> for LogoAction {
    fn from(value: u32) -> Self {
        match value {
            0 => Self::Begin,
            1 => Self::Primary,
            2 => Self::Fallback,
            3 => Self::Draw,
            4 => Self::Failure,
            _ => Self::Done,
        }
    }
}

pub fn logo(previous: LogoAction, loaded: bool, size: (u16, u16)) -> (LogoAction, i32, i32) {
    use LogoAction::*;

    match previous {
        Begin => (Primary, 0, 0),
        Primary | Fallback if loaded => {
            let (width, height) = size;
            (
                Draw,
                (i32::from(width) - 640) / 2,
                (i32::from(height) - 480) / 2,
            )
        }
        Primary => (Fallback, 0, 0),
        Fallback => (Failure, 0, 0),
        Draw | Failure | Done => (Done, 0, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_transitions() {
        use SplashAction::*;

        for (previous, english, testing, loaded, expected) in [
            (Begin, true, true, false, (Clear, 0)),
            (Clear, false, false, false, (Present, 0)),
            (Present, true, true, true, (Done, 0)),
            (Begin, false, true, false, (Notice, 0)),
            (Notice, false, false, true, (Wait, 900)),
            (Wait, false, false, false, (Image, 0)),
            (Image, false, false, true, (Present, 0)),
            (Begin, false, false, true, (Image, 0)),
            (Notice, false, false, false, (Done, 0)),
            (Image, false, false, false, (Done, 0)),
            (Done, true, true, true, (Done, 0)),
            (u16::MAX.into(), true, true, true, (Done, 0)),
        ] {
            assert_eq!(splash(previous, english, testing, loaded), expected);
        }
    }

    #[test]
    fn logo_transitions_and_bounds() {
        use LogoAction::*;

        for (previous, loaded, expected) in [
            (Begin, true, (Primary, 0, 0)),
            (Primary, false, (Fallback, 0, 0)),
            (Fallback, false, (Failure, 0, 0)),
            (Failure, true, (Done, 0, 0)),
            (Primary, true, (Draw, -320, -240)),
            (Fallback, true, (Draw, -320, -240)),
            (Draw, true, (Done, 0, 0)),
            (u32::MAX.into(), true, (Done, 0, 0)),
        ] {
            assert_eq!(logo(previous, loaded, (0, 0)), expected);
        }

        assert_eq!(logo(Primary, true, (639, 479)), (Draw, 0, 0));
        assert_eq!(
            logo(Fallback, true, (u16::MAX, u16::MAX)),
            (Draw, 32_447, 32_527),
        );
    }
}
