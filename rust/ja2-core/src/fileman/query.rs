#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Query {
    Line { has_dest: bool },
    Seek { distance: u32, how: u8 },
    Position,
    Size,
    Eof,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    Line,
    Position,
    Size,
    Eof,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Plan<E> {
    Return(i64),
    Seek(E, super::Seek),
    Measure(E, Measure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultStep {
    Return(i64),
    Line,
}

pub fn begin<E>(entry: Option<E>, write: impl FnOnce(&E) -> bool, query: Query) -> Plan<E> {
    let Some(entry) = entry else {
        return Plan::Return(if query == Query::Position { -1 } else { 0 });
    };

    match query {
        Query::Line { has_dest } => {
            if has_dest && !write(&entry) {
                Plan::Measure(entry, Measure::Line)
            } else {
                Plan::Return(0)
            }
        }
        Query::Seek { distance, how } => Plan::Seek(entry, super::seek(distance, how)),
        Query::Position => Plan::Measure(entry, Measure::Position),
        Query::Size => Plan::Measure(entry, Measure::Size),
        Query::Eof => Plan::Measure(entry, Measure::Eof),
    }
}

pub fn finish(measure: Measure, position: u64, size: u64) -> ResultStep {
    match measure {
        Measure::Line if !super::eof(position, size) => ResultStep::Line,
        Measure::Line => ResultStep::Return(0),
        Measure::Position => ResultStep::Return(i64::from(super::position(position))),
        Measure::Size => ResultStep::Return(i64::from(super::size(size))),
        Measure::Eof => ResultStep::Return(i64::from(super::eof(position, size))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fileman::{Origin, Seek};

    #[test]
    fn missing_entry() {
        let write = |_: &()| panic!("kein Eintrag");
        assert_eq!(begin(None, write, Query::Position), Plan::Return(-1));
        for query in [
            Query::Size,
            Query::Eof,
            Query::Line { has_dest: true },
            Query::Seek {
                distance: 0,
                how: 1,
            },
        ] {
            assert_eq!(begin(None, write, query), Plan::Return(0));
        }
    }

    #[test]
    fn return_limits() {
        use ResultStep::Return;

        let pos_max = i32::MAX as u64;
        let size_max = u64::from(u32::MAX);
        assert_eq!(
            finish(Measure::Position, pos_max, 0),
            Return(i64::from(i32::MAX))
        );
        assert_eq!(finish(Measure::Position, pos_max + 1, 0), Return(-1));
        assert_eq!(
            finish(Measure::Size, 0, size_max),
            Return(i64::from(u32::MAX))
        );
        assert_eq!(finish(Measure::Size, 0, size_max + 1), Return(0));
        assert_eq!(finish(Measure::Eof, u64::MAX - 1, u64::MAX), Return(0));
        assert_eq!(finish(Measure::Eof, u64::MAX, u64::MAX), Return(1));
    }

    #[test]
    fn seek_codes_and_signed_boundary() {
        for (how, distance, offset, origin) in [
            (1, u32::MAX, -1, Origin::Begin),
            (2, 7, -7, Origin::End),
            (2, 0x8000_0000, i64::from(i32::MIN), Origin::End),
            (255, 7, 7, Origin::Current),
        ] {
            assert_eq!(
                begin(
                    Some(()),
                    |_| panic!("kein Line"),
                    Query::Seek { distance, how }
                ),
                Plan::Seek((), Seek { offset, origin }),
            );
        }
    }

    #[test]
    fn line_requires_destination_read_access_and_remaining_data() {
        let line = Query::Line { has_dest: true };
        assert_eq!(
            begin(
                Some(false),
                |_| panic!("kein Ziel"),
                Query::Line { has_dest: false }
            ),
            Plan::Return(0),
        );
        assert_eq!(begin(Some(true), |write| *write, line), Plan::Return(0));
        assert_eq!(
            begin(Some(false), |write| *write, line),
            Plan::Measure(false, Measure::Line),
        );
        assert_eq!(
            finish(Measure::Line, u64::MAX - 1, u64::MAX),
            ResultStep::Line
        );
        assert_eq!(finish(Measure::Line, 4, 4), ResultStep::Return(0));
        assert_eq!(finish(Measure::Line, 5, 4), ResultStep::Return(0));
    }
}
