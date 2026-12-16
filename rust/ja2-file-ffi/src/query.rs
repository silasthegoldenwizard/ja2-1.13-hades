use crate::registry::{lookup, Ja2FileEntry, EMPTY};
use crate::{JA2_FILE_ORIGIN_BEGIN, JA2_FILE_ORIGIN_CURRENT, JA2_FILE_ORIGIN_END};
use ja2_core::fileman::query::{self, Measure, Plan, Query, ResultStep};
use ja2_core::fileman::Origin;

pub const JA2_FILE_QUERY_RETURN: u32 = 0;
pub const JA2_FILE_QUERY_SEEK: u32 = 1;
pub const JA2_FILE_QUERY_POSITION: u32 = 2;
pub const JA2_FILE_QUERY_SIZE: u32 = 3;
pub const JA2_FILE_QUERY_EOF: u32 = 4;
pub const JA2_FILE_QUERY_LINE: u32 = 5;

#[repr(C)]
pub struct Ja2FileQueryPlan {
    pub entry: Ja2FileEntry,
    pub value: i64,
    pub action: u32,
    pub origin: u32,
}

#[repr(C)]
pub struct Ja2FileQueryResult {
    pub value: i64,
    pub read_line: u32,
}

impl Ja2FileQueryPlan {
    fn returning(value: i64) -> Self {
        Self {
            entry: EMPTY,
            value,
            action: JA2_FILE_QUERY_RETURN,
            origin: 0,
        }
    }
}

fn query_with_lookup(
    id: u32,
    op: u32,
    has_dest: u8,
    distance: u32,
    how: u8,
    lookup_entry: impl FnOnce(u32) -> Option<Ja2FileEntry>,
) -> Ja2FileQueryPlan {
    let request = match op {
        JA2_FILE_QUERY_SEEK => Query::Seek { distance, how },
        JA2_FILE_QUERY_POSITION => Query::Position,
        JA2_FILE_QUERY_SIZE => Query::Size,
        JA2_FILE_QUERY_EOF => Query::Eof,
        JA2_FILE_QUERY_LINE => Query::Line {
            has_dest: has_dest != 0,
        },
        _ => return Ja2FileQueryPlan::returning(0),
    };

    match query::begin(lookup_entry(id), |entry| entry.write != 0, request) {
        Plan::Return(value) => Ja2FileQueryPlan::returning(value),
        // Bei erfolgreichem Seek meldet C++ direkt Erfolg.
        Plan::Seek(entry, seek) => Ja2FileQueryPlan {
            entry,
            value: seek.offset,
            action: JA2_FILE_QUERY_SEEK,
            origin: match seek.origin {
                Origin::Begin => JA2_FILE_ORIGIN_BEGIN,
                Origin::Current => JA2_FILE_ORIGIN_CURRENT,
                Origin::End => JA2_FILE_ORIGIN_END,
            },
        },
        Plan::Measure(entry, measure) => Ja2FileQueryPlan {
            entry,
            value: 0,
            action: match measure {
                Measure::Position => JA2_FILE_QUERY_POSITION,
                Measure::Size => JA2_FILE_QUERY_SIZE,
                Measure::Eof => JA2_FILE_QUERY_EOF,
                // C++ ruft für Line erst tell, dann size auf.
                Measure::Line => JA2_FILE_QUERY_LINE,
            },
            origin: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_file_query(
    id: u32,
    op: u32,
    has_dest: u8,
    distance: u32,
    how: u8,
) -> Ja2FileQueryPlan {
    query_with_lookup(id, op, has_dest, distance, how, lookup)
}

#[no_mangle]
pub extern "C" fn ja2_file_query_result(
    action: u32,
    position: u64,
    size: u64,
) -> Ja2FileQueryResult {
    let step = match action {
        JA2_FILE_QUERY_POSITION => query::finish(Measure::Position, position, size),
        JA2_FILE_QUERY_SIZE => query::finish(Measure::Size, position, size),
        JA2_FILE_QUERY_EOF => query::finish(Measure::Eof, position, size),
        JA2_FILE_QUERY_LINE => query::finish(Measure::Line, position, size),
        _ => ResultStep::Return(0),
    };

    match step {
        ResultStep::Return(value) => Ja2FileQueryResult {
            value,
            read_line: 0,
        },
        ResultStep::Line => Ja2FileQueryResult {
            value: 0,
            read_line: 1,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_tags_and_missing_id() {
        for op in [JA2_FILE_QUERY_RETURN, u32::MAX] {
            let plan = query_with_lookup(7, op, 1, 0, 0, |_| panic!("kein Lookup"));
            assert_eq!(
                (plan.action, plan.value, plan.origin),
                (JA2_FILE_QUERY_RETURN, 0, 0)
            );
        }

        let plan = query_with_lookup(u32::MAX, JA2_FILE_QUERY_POSITION, 0, 0, 0, |id| {
            assert_eq!(id, u32::MAX);
            None
        });
        assert_eq!((plan.action, plan.value), (JA2_FILE_QUERY_RETURN, -1));

        for action in [JA2_FILE_QUERY_RETURN, JA2_FILE_QUERY_SEEK, u32::MAX] {
            let result = ja2_file_query_result(action, 0, u64::MAX);
            assert_eq!((result.value, result.read_line), (0, 0));
        }
    }

    #[test]
    fn seek_origin_mapping() {
        for (how, offset, origin) in [
            (1, 7, JA2_FILE_ORIGIN_BEGIN),
            (255, 7, JA2_FILE_ORIGIN_CURRENT),
            (2, -7, JA2_FILE_ORIGIN_END),
        ] {
            let plan = query_with_lookup(7, JA2_FILE_QUERY_SEEK, 0, 7, how, |_| Some(EMPTY));
            assert_eq!(
                (plan.action, plan.value, plan.origin),
                (JA2_FILE_QUERY_SEEK, offset, origin)
            );
        }
    }

    #[test]
    fn line_plan_and_result() {
        for (write, has_dest, expected) in [
            (0, 0, JA2_FILE_QUERY_RETURN),
            (1, 1, JA2_FILE_QUERY_RETURN),
            (0, 2, JA2_FILE_QUERY_LINE),
        ] {
            let plan = query_with_lookup(7, JA2_FILE_QUERY_LINE, has_dest, 0, 0, |_| {
                let mut entry = EMPTY;
                entry.write = write;
                Some(entry)
            });
            assert_eq!((plan.action, plan.value, plan.origin), (expected, 0, 0));
        }

        let result = ja2_file_query_result(JA2_FILE_QUERY_LINE, u64::MAX - 1, u64::MAX);
        assert_eq!((result.value, result.read_line), (0, 1));
        let result = ja2_file_query_result(JA2_FILE_QUERY_LINE, u64::MAX, u64::MAX);
        assert_eq!((result.value, result.read_line), (0, 0));
    }
}
