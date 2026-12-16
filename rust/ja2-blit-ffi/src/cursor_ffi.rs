use crate::cursor::{self, Ja2CursorPlan, Ja2CursorSpec};
use std::mem::MaybeUninit;
use std::ops::Range;
use std::slice;

#[no_mangle]
pub extern "C" fn ja2_blt_cursor_plan(spec: Ja2CursorSpec) -> Ja2CursorPlan {
    cursor::plan(spec).unwrap_or_default()
}

fn span(data: *const u8, capacity: usize, required: Option<usize>) -> Option<Range<usize>> {
    let len = required?;
    if data.is_null() || len > capacity || len > isize::MAX as usize {
        return None;
    }
    let start = data.addr();
    Some(start..start.checked_add(len)?)
}

/// Rasterize the verified cursor into a separate ARGB8888 surface.
///
/// # Safety
/// For inputs passing the size, layout, and address checks, each used
/// extent through its last pixel must lie within one live allocation.
/// Each visible RGB565 source row must be initialized and readable without
/// concurrent mutation. Grant exclusive write access to the target extent
/// for the call. Neither source nor target padding needs initialization.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_cursor_draw(
    spec: Ja2CursorSpec,
    expected: Ja2CursorPlan,
    source: *const u8,
    source_bytes: usize,
    source_pitch: usize,
    target: *mut u8,
    target_bytes: usize,
    target_pitch: usize,
) -> u32 {
    if cursor::plan(spec) != Some(expected) {
        return 0;
    }
    let width = usize::from(spec.width);
    let height = usize::from(spec.height);
    let Some(src) = span(
        source,
        source_bytes,
        cursor::extent(width, height, source_pitch, 2),
    ) else {
        return 0;
    };
    let Some(dst) = span(
        target,
        target_bytes,
        cursor::extent(
            expected.width as usize,
            expected.height as usize,
            target_pitch,
            4,
        ),
    ) else {
        return 0;
    };
    if src.start < dst.end && dst.start < src.end {
        return 0;
    }

    let mut rows: [&[u8]; cursor::MAX_SOURCE as usize] = [&[]; cursor::MAX_SOURCE as usize];
    let rows = &mut rows[..height];
    for (y, row) in rows.iter_mut().enumerate() {
        // SAFETY: the checked span covers the row; only its pixels are borrowed.
        *row = unsafe { slice::from_raw_parts(source.add(y * source_pitch), width * 2) };
    }
    // SAFETY: the target extent is bounded, exclusive and disjoint from all
    // input rows. The caller need not initialize it before drawing.
    let output = unsafe { slice::from_raw_parts_mut(target.cast::<MaybeUninit<u8>>(), dst.len()) };
    u32::from(cursor::draw(spec, expected, rows, output, target_pitch))
}
