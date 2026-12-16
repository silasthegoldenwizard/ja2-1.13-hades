//! Start, Formatwahl und Lebenszyklus des Intro-Videoplayers.

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlayerService {
    Begin = 0,
    Stop = 1,
    Smk = 2,
    Bink = 3,
    End = 4,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlayerState {
    Idle = 0,
    Smk = 1,
    Bink = 2,
    Invalid = 3,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlayerOpen {
    Begin = 0,
    Poll = 1,
    Stop = 2,
    Empty = 3,
    Suffix = 4,
    CheckSmk = 5,
    CheckBink = 6,
    NoSuffix = 7,
    Smk = 8,
    Bink = 9,
    FirstBink = 10,
    NextSmk = 11,
    Unknown = 12,
    Success = 13,
    Reject = 14,
}

const SMK_BIT: u32 = 1;
const BINK_BIT: u32 = 2;

#[must_use]
pub fn service(previous: u8, types: u32, shutdown: u8) -> PlayerService {
    use PlayerService::{Bink, End, Smk, Stop};

    let smk_enabled = types & SMK_BIT != 0;
    let bink_enabled = types & BINK_BIT != 0;

    // Beim Herunterfahren erst das aktuelle Medium anhalten.
    match previous {
        0 if shutdown != 0 => Stop,
        0 | 1 if smk_enabled => Smk,
        0..=2 if bink_enabled => Bink,
        _ => End,
    }
}

#[must_use]
pub fn state(current: u32, smk: u8, bink: u8) -> PlayerState {
    use PlayerState::{Bink, Idle, Invalid, Smk};

    match (current, smk != 0, bink != 0) {
        (0, false, false) => Idle,
        (1, true, false) => Smk,
        (2, false, true) => Bink,
        _ => Invalid,
    }
}

#[must_use]
pub fn open(previous: u8, value: u8) -> PlayerOpen {
    use PlayerOpen::{
        Bink, CheckBink, CheckSmk, Empty, FirstBink, NextSmk, NoSuffix, Poll, Reject, Smk, Stop,
        Success, Suffix, Unknown,
    };

    // Die Antwort gilt nur für die zuvor ausgegebene Aktion.
    match (previous, value != 0) {
        (0, _) => Poll,
        (1, false) => Stop,
        (2, _) => Empty,
        (3, false) => Suffix,
        (4, _) => CheckSmk,
        (5, true) => Smk,
        (5, false) => CheckBink,
        (6, true) => Bink,
        (6, false) => NoSuffix,
        (7, true) => FirstBink,
        (7, false) => Unknown,
        (8..=11, true) => Success,
        (10, false) => NextSmk,
        _ => Reject,
    }
}

#[cfg(test)]
mod tests {
    use super::{open, service, state, PlayerOpen, PlayerService, PlayerState};

    #[test]
    fn service_runs_enabled_types_in_order() {
        use PlayerService::{Begin, Bink, End, Smk, Stop};

        for (types, expected) in [
            (0, End),
            (1, Smk),
            (2, Bink),
            (3, Smk),
            (!3u32, End),
            (u32::MAX, Smk),
        ] {
            assert_eq!(service(Begin as u8, types, 0), expected);
            let stopped = service(Begin as u8, types, u8::MAX);
            assert_eq!(stopped, Stop);
            assert_eq!(service(stopped as u8, types, u8::MAX), expected);
        }

        for shutdown in [0, u8::MAX] {
            let mut step = Begin;
            if shutdown != 0 {
                step = service(step as u8, 3, shutdown);
                assert_eq!(step, Stop);
            }
            for expected in [Smk, Bink, End] {
                step = service(step as u8, 3, shutdown);
                assert_eq!(step, expected);
            }
        }

        assert_eq!(service(Smk as u8, 1, 0), End);
        assert_eq!(service(End as u8, u32::MAX, 1), End);
        assert_eq!(service(u8::MAX, u32::MAX, u8::MAX), End);
    }

    #[test]
    fn state_requires_exact_type_and_presence() {
        use PlayerState::{Bink, Idle, Invalid, Smk};

        for (current, expected) in [
            (0, [Idle, Invalid, Invalid, Invalid]),
            (1, [Invalid, Smk, Invalid, Invalid]),
            (2, [Invalid, Invalid, Bink, Invalid]),
            (3, [Invalid; 4]),
            (u32::MAX, [Invalid; 4]),
        ] {
            let presence = [(0, 0), (u8::MAX, 0), (0, 2), (2, u8::MAX)];
            for ((smk, bink), result) in presence.into_iter().zip(expected) {
                assert_eq!(state(current, smk, bink), result);
            }
        }
    }

    fn check_open_path(path: &[(u8, PlayerOpen)]) {
        let mut step = PlayerOpen::Begin;
        for &(value, expected) in path {
            let next = open(step as u8, value);
            assert_eq!(next, expected, "previous={step:?}, value={value}");
            step = next;
        }
    }

    fn check_after_suffix(tail: &[(u8, PlayerOpen)]) {
        use PlayerOpen::{CheckSmk, Empty, Poll, Stop, Suffix};

        let mut step = PlayerOpen::Begin;
        for (value, expected) in [
            (255, Poll),
            (0, Stop),
            (255, Empty),
            (0, Suffix),
            (255, CheckSmk),
        ]
        .into_iter()
        .chain(tail.iter().copied())
        {
            let next = open(step as u8, value);
            assert_eq!(next, expected, "previous={step:?}, value={value}");
            step = next;
        }
    }

    #[test]
    fn open_rejects_before_checking_suffix() {
        use PlayerOpen::{Empty, Poll, Reject, Stop};

        check_open_path(&[(0, Poll), (255, Reject)]);
        check_open_path(&[(0, Poll), (0, Stop), (0, Empty), (2, Reject)]);
    }

    #[test]
    fn open_explicit_formats_never_fall_back() {
        use PlayerOpen::{Bink, CheckBink, Reject, Smk, Success};

        for (reply, result) in [(0, Reject), (255, Success)] {
            check_after_suffix(&[(2, Smk), (reply, result)]);
            check_after_suffix(&[(0, CheckBink), (2, Bink), (reply, result)]);
        }
    }

    #[test]
    fn open_only_tries_appended_formats_without_suffix() {
        use PlayerOpen::{CheckBink, FirstBink, NextSmk, NoSuffix, Reject, Success, Unknown};

        check_after_suffix(&[(0, CheckBink), (0, NoSuffix), (0, Unknown), (255, Reject)]);
        check_after_suffix(&[
            (0, CheckBink),
            (0, NoSuffix),
            (255, FirstBink),
            (255, Success),
        ]);
        for (reply, result) in [(0, Reject), (255, Success)] {
            check_after_suffix(&[
                (0, CheckBink),
                (0, NoSuffix),
                (255, FirstBink),
                (0, NextSmk),
                (reply, result),
            ]);
        }
    }

    #[test]
    fn open_terminal_and_out_of_range_inputs_reject() {
        use PlayerOpen::{Reject, Success, Unknown};

        for previous in [Unknown as u8, Success as u8, Reject as u8, 15, u8::MAX] {
            for value in [0, u8::MAX] {
                assert_eq!(open(previous, value), Reject);
            }
        }
    }
}
