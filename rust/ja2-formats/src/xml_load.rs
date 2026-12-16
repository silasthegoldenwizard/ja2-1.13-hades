const MAX_SIZE: u32 = 0x7fff_ffff;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Schema {
    LocalizedFallback,
    ZeroFallback,
}

impl TryFrom<u8> for Schema {
    type Error = ();

    fn try_from(tag: u8) -> Result<Self, Self::Error> {
        match tag {
            0..=4 | 7 | 9 | 11 => Ok(Self::LocalizedFallback),
            5 | 6 | 8 | 10 | 12 => Ok(Self::ZeroFallback),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpenStatus {
    Missing,
    NoParser,
    Ready,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Start,
    Opened(OpenStatus),
    Sized,
    Allocated(bool),
    Read(bool),
    Terminated,
    ClosedFailed,
    ClosedReady,
    Setup,
    Parsed(bool),
    Reported,
    Released,
    Finished(bool),
}

impl TryFrom<(u8, u8)> for Phase {
    type Error = ();

    fn try_from(input: (u8, u8)) -> Result<Self, Self::Error> {
        match input {
            (0, 0) => Ok(Self::Start),
            (1, 0) => Ok(Self::Opened(OpenStatus::Missing)),
            (1, 1) => Ok(Self::Opened(OpenStatus::NoParser)),
            (1, 2) => Ok(Self::Opened(OpenStatus::Ready)),
            (2, 0) => Ok(Self::Sized),
            (3, status @ 0..=1) => Ok(Self::Allocated(status == 1)),
            (4, status @ 0..=1) => Ok(Self::Read(status == 1)),
            (5, 0) => Ok(Self::Terminated),
            (6, 0) => Ok(Self::ClosedFailed),
            (7, 0) => Ok(Self::ClosedReady),
            (8, 0) => Ok(Self::Setup),
            (9, status @ 0..=1) => Ok(Self::Parsed(status == 1)),
            (10, 0) => Ok(Self::Reported),
            (11, 0) => Ok(Self::Released),
            (12, status @ 0..=1) => Ok(Self::Finished(status == 1)),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Open,
    Size,
    Allocate(u32),
    Read(u32),
    Terminate(u32),
    CloseFailed,
    CloseReady,
    Setup,
    Parse(u32),
    Report,
    Release,
    Finish,
    Return(u8),
}

pub fn transition(schema: Schema, localized: u8, phase: Phase, size: u32) -> Action {
    if size > MAX_SIZE
        && matches!(
            phase,
            Phase::Allocated(_)
                | Phase::Read(_)
                | Phase::Terminated
                | Phase::ClosedReady
                | Phase::Setup
        )
    {
        return Action::Return(0);
    }

    match phase {
        Phase::Start => Action::Open,
        Phase::Opened(OpenStatus::Missing) => Action::Return(match schema {
            Schema::LocalizedFallback => localized,
            Schema::ZeroFallback => 0,
        }),
        Phase::Opened(OpenStatus::NoParser) => Action::CloseFailed,
        Phase::Opened(OpenStatus::Ready) => Action::Size,
        Phase::Sized if size > MAX_SIZE => Action::CloseFailed,
        Phase::Sized => Action::Allocate(size + 1),
        Phase::Allocated(false) | Phase::Read(false) => Action::CloseFailed,
        Phase::Allocated(true) => Action::Read(size),
        Phase::Read(true) => Action::Terminate(size),
        Phase::Terminated => Action::CloseReady,
        Phase::ClosedFailed | Phase::Reported => Action::Return(0),
        Phase::ClosedReady => Action::Setup,
        Phase::Setup => Action::Parse(size),
        Phase::Parsed(false) => Action::Report,
        Phase::Parsed(true) => Action::Release,
        Phase::Released => Action::Finish,
        Phase::Finished(ok) => Action::Return(u8::from(ok)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(phase: u8, status: u8, size: u32) -> Action {
        let phase = Phase::try_from((phase, status)).unwrap();
        transition(Schema::LocalizedFallback, 0xff, phase, size)
    }

    #[test]
    fn complete_parse_sequences() {
        use Action::*;

        for size in [0, 1, MAX_SIZE] {
            for (phase, status, input_size, expected) in [
                (0, 0, u32::MAX, Open),
                (1, 2, u32::MAX, Size),
                (2, 0, size, Allocate(size + 1)),
                (3, 1, size, Read(size)),
                (4, 1, size, Terminate(size)),
                (5, 0, size, CloseReady),
                (7, 0, size, Setup),
                (8, 0, size, Parse(size)),
            ] {
                assert_eq!(step(phase, status, input_size), expected);
            }

            for (phase, status, expected) in [
                (9, 1, Release),
                (11, 0, Finish),
                (12, 1, Return(1)),
                (12, 0, Return(0)),
                (9, 0, Report),
                (10, 0, Return(0)),
            ] {
                assert_eq!(step(phase, status, u32::MAX), expected);
            }
        }
    }

    #[test]
    fn failures_that_require_closing() {
        use Action::*;

        for (phase, status, size) in [
            (1, 1, u32::MAX),
            (2, 0, MAX_SIZE + 1),
            (2, 0, u32::MAX),
            (3, 0, 0),
            (3, 0, MAX_SIZE),
            (4, 0, 0),
            (4, 0, MAX_SIZE),
        ] {
            assert_eq!(step(phase, status, size), CloseFailed);
            assert_eq!(step(6, 0, u32::MAX), Return(0));
        }
    }

    #[test]
    fn missing_file_preserves_raw_locale_for_the_selected_schemas() {
        let keeps_locale = [
            true, true, true, true, true, false, false, true, false, true, false, true, false,
        ];

        for tag in 0..=u8::MAX {
            let Some(&keep) = keeps_locale.get(usize::from(tag)) else {
                assert_eq!(Schema::try_from(tag), Err(()));
                continue;
            };
            let schema = Schema::try_from(tag).unwrap();
            let missing = Phase::try_from((1, 0)).unwrap();

            for localized in 0..=u8::MAX {
                let expected = if keep { localized } else { 0 };
                assert_eq!(
                    transition(schema, localized, missing, u32::MAX),
                    Action::Return(expected)
                );
            }
        }
    }

    #[test]
    fn rejects_all_invalid_phase_and_status_tags() {
        let status_counts = [1, 3, 1, 2, 2, 1, 1, 1, 1, 2, 1, 1, 2];

        for phase in 0..=u8::MAX {
            let count = status_counts.get(usize::from(phase)).copied().unwrap_or(0);
            for status in 0..=u8::MAX {
                assert_eq!(
                    Phase::try_from((phase, status)).is_ok(),
                    status < count,
                    "phase={phase}, status={status}"
                );
            }
        }
    }

    #[test]
    fn rejects_oversized_later_contexts_even_on_failure() {
        for size in [MAX_SIZE + 1, u32::MAX] {
            for (phase, status) in [(3, 0), (3, 1), (4, 0), (4, 1), (5, 0), (7, 0), (8, 0)] {
                assert_eq!(step(phase, status, size), Action::Return(0));
            }
        }
    }
}
