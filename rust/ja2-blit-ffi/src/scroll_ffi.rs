//! Borrow only the rows selected by the validated geometry. A view can
//! include uninitialized padding and two views can share one allocation.
use crate::scroll::{self, CopyPlan, Ja2ScrollPlan, Ja2ScrollRect, Layout};
use std::mem::MaybeUninit;
use std::ptr;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Ja2BackgroundView {
    pub data: *mut u8,
    pub bytes: usize,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
}

impl Ja2BackgroundView {
    fn layout(self) -> Layout {
        Layout {
            bytes: self.bytes,
            width: self.width,
            height: self.height,
            pitch: self.pitch,
        }
    }

    fn valid(self) -> bool {
        !self.data.is_null()
            && self
                .layout()
                .extent()
                .is_some_and(|size| self.data.addr().checked_add(size).is_some())
    }

    fn overlaps(self, other: Self) -> bool {
        let a = self.data.addr();
        let b = other.data.addr();
        if a <= b {
            b - a < self.bytes
        } else {
            a - b < other.bytes
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_background_size(width: u32, height: u32) -> usize {
    Layout::allocation(width, height).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn ja2_blt_background_valid(view: Ja2BackgroundView) -> u32 {
    u32::from(view.valid())
}

// SAFETY: the caller holds the two views and supplies a plan computed for
// these same layouts. Every accessed row is inside its validated extent.
unsafe fn copy_rows(d: Ja2BackgroundView, s: Ja2BackgroundView, plan: CopyPlan) -> bool {
    if plan.rows == 0 {
        return true;
    }
    let mut snapshot = Vec::<MaybeUninit<u8>>::new();
    if d.overlaps(s) {
        let Some(count) = plan.rows.checked_mul(plan.row_bytes) else {
            return false;
        };
        if snapshot.try_reserve_exact(count).is_err() {
            return false;
        }
        // SAFETY: capacity is sufficient for count MaybeUninit elements. Their
        // contents are never interpreted as initialized Rust values.
        unsafe {
            snapshot.set_len(count);
        }
        for y in 0..plan.rows {
            // SAFETY: the fresh allocation is separate and receives one full row.
            unsafe {
                ptr::copy_nonoverlapping(
                    s.data
                        .add(plan.source + y * s.pitch as usize)
                        .cast::<MaybeUninit<u8>>(),
                    snapshot.as_mut_ptr().add(y * plan.row_bytes),
                    plan.row_bytes,
                );
            }
        }
    }
    for y in 0..plan.rows {
        // SAFETY: either the original spans are disjoint or the whole source
        // has been preserved. No references overlap either raw view.
        unsafe {
            let from = if snapshot.is_empty() {
                s.data
                    .add(plan.source + y * s.pitch as usize)
                    .cast::<MaybeUninit<u8>>()
                    .cast_const()
            } else {
                snapshot.as_ptr().add(y * plan.row_bytes)
            };
            ptr::copy_nonoverlapping(
                from,
                d.data.add(plan.destination + y * d.pitch as usize).cast(),
                plan.row_bytes,
            );
        }
    }
    true
}

/// Clip and copy with source snapshot semantics, including partial aliasing.
///
/// # Safety
/// For a nonempty accepted transfer, each selected row must lie inside
/// the live allocation of its view, readable at source and exclusively
/// writable at destination. No concurrent access to written bytes. Views
/// may alias one another. Each pointer retains its allocation's provenance.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_background_copy(
    destination: Ja2BackgroundView,
    source: Ja2BackgroundView,
    dx: i32,
    dy: i32,
    sx: i32,
    sy: i32,
    width: u32,
    height: u32,
) -> u32 {
    if !destination.valid() || !source.valid() {
        return 0;
    }
    let Some(plan) = scroll::transfer(
        destination.layout(),
        source.layout(),
        [dx, dy],
        [sx, sy],
        [width, height],
    ) else {
        return 0;
    };
    // SAFETY: plan and views are paired above, storage supplied by the caller.
    u32::from(unsafe { copy_rows(destination, source, plan) })
}

/// Plan (apply=0) or apply (apply=1) an RGB565 viewport shift. A rejected
/// operation returns a zero plan without writing to either view.
///
/// # Safety
/// Planning never accesses pixels. When applying, each accepted view
/// must denote one live allocation through its last visible byte. Provide
/// exclusive access to both non-overlapping views until return. No pointers
/// are retained. The final row may omit trailing padding.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_scroll(
    back: Ja2BackgroundView,
    depth: Ja2BackgroundView,
    viewport: Ja2ScrollRect,
    direction: u32,
    increment_x: i32,
    increment_y: i32,
    apply: u32,
) -> Ja2ScrollPlan {
    let invalid = Ja2ScrollPlan::default();
    if apply > 1 || !back.valid() || !depth.valid() || back.overlaps(depth) {
        return invalid;
    }
    let Some(plan) = scroll::plan(
        back.layout(),
        depth.layout(),
        viewport,
        direction,
        [increment_x, increment_y],
    ) else {
        return invalid;
    };
    if apply == 0 {
        return plan;
    }
    let source = plan.source;
    let Some(copy) = scroll::transfer(
        back.layout(),
        back.layout(),
        [plan.destination.left, plan.destination.top],
        [source.left, source.top],
        [
            (source.right - source.left) as u32,
            (source.bottom - source.top) as u32,
        ],
    ) else {
        return invalid;
    };
    // SAFETY: the two views coincide and copy_rows snapshots before writing.
    if !unsafe { copy_rows(back, back, copy) } {
        return invalid;
    }
    // No failure remains after copying. The strips are disjoint and lie
    // inside the clipped viewport, which has identical bounds in both views.
    for rect in plan.strips.iter().take(plan.strip_count as usize) {
        for y in rect.top..rect.bottom {
            let offset = y as usize * depth.pitch as usize + rect.left as usize * 2;
            let bytes = (rect.right - rect.left) as usize * 2;
            // SAFETY: each strip row fits inside the validated Z extent.
            unsafe {
                ptr::write_bytes(depth.data.add(offset), 0, bytes);
            }
        }
    }
    plan
}

fn video_span<T>(data: *const T, bytes: usize) -> Option<std::ops::Range<usize>> {
    if data.is_null() || !data.is_aligned() {
        return None;
    }
    let start = data.addr();
    start.checked_add(bytes).map(|end| start..end)
}

fn video_spans_overlap(a: &std::ops::Range<usize>, b: &std::ops::Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

/// Copy visible RGB565 pixels without copying row padding.
///
/// Returns zero for rejection, or one plus the number of rectangles copied.
///
/// # Safety
/// The caller must keep both views locked for the call. For any transfer that
/// copies pixels, each declared span must be backed by one live allocation,
/// and each pointer must retain that allocation's provenance. Copied source
/// bytes must be readable and not concurrently modified; copied destination
/// bytes must be exclusively writable. Pixel bytes may be uninitialized.
///
/// If a nonempty metadata span passes the layout, address, alignment, and
/// overlap checks, `rects` must point to that many initialized `Ja2ScrollRect`
/// values in one live allocation, with valid provenance. They must remain
/// readable and unmodified for the call, even if their geometry is rejected.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_video_transfer(
    kind: u32,
    destination: Ja2BackgroundView,
    source: Ja2BackgroundView,
    rects: *const Ja2ScrollRect,
    ordinary: u32,
    extended: u32,
    scrolling: u32,
    viewport_bottom: i32,
) -> u32 {
    let Some(transfer) = crate::video::VideoTransfer::new(
        kind,
        destination.layout(),
        source.layout(),
        ordinary,
        extended,
        scrolling,
        viewport_bottom,
    ) else {
        return 0;
    };
    let Some(d_span) = video_span(destination.data.cast_const(), destination.bytes) else {
        return 0;
    };
    let Some(s_span) = video_span(source.data.cast_const(), source.bytes) else {
        return 0;
    };
    if video_spans_overlap(&d_span, &s_span) {
        return 0;
    }

    let count = transfer.rect_count();
    let rects = if count == 0 {
        &[]
    } else {
        // The validated count is at most 256, so the byte length fits in isize.
        let Some(span) = video_span(rects, count * std::mem::size_of::<Ja2ScrollRect>()) else {
            return 0;
        };
        if video_spans_overlap(&span, &d_span) || video_spans_overlap(&span, &s_span) {
            return 0;
        }
        // SAFETY: the span is nonwrapping, aligned and disjoint from both views.
        // The caller supplies live, initialized metadata for the entire span.
        unsafe { std::slice::from_raw_parts(rects, count) }
    };
    let Some(plans) = transfer.plans(rects) else {
        return 0;
    };

    let mut result = 1;
    for plan in plans {
        // SAFETY: the plan is in bounds for these views and the caller supplies
        // the storage. Disjoint declared spans make the snapshot branch
        // unreachable, so copy_rows cannot allocate or fail.
        unsafe { copy_rows(destination, source, plan) };
        result += 1;
    }
    result
}

#[cfg(test)]
mod transfer_tests {
    use super::*;

    #[test]
    fn whole_frames_use_independent_pitches_and_exact_last_row_capacity() {
        let mut src = [0, 1, 2, 3, 4, 90, 91, 92, 93, 5, 6, 7, 8];
        let source = Ja2BackgroundView {
            data: src.as_mut_ptr().wrapping_add(1),
            bytes: 12,
            width: 2,
            height: 2,
            pitch: 8,
        };

        for kind in [1, 3] {
            let mut dst = [77; 11];
            let destination = Ja2BackgroundView {
                data: dst.as_mut_ptr().wrapping_add(1),
                bytes: 10,
                pitch: 6,
                ..source
            };
            let short_destination = Ja2BackgroundView {
                bytes: 9,
                ..destination
            };
            let short_source = Ja2BackgroundView {
                bytes: 11,
                ..source
            };

            // SAFETY: both pointers come from live, separate arrays. Each
            // declared span is backed by its array; no metadata is requested.
            unsafe {
                assert_eq!(
                    ja2_blt_video_transfer(
                        kind,
                        short_destination,
                        source,
                        ptr::null(),
                        0,
                        0,
                        0,
                        0,
                    ),
                    0
                );
                assert_eq!(
                    ja2_blt_video_transfer(
                        kind,
                        destination,
                        short_source,
                        ptr::null(),
                        0,
                        0,
                        0,
                        0,
                    ),
                    0
                );
                assert_eq!(dst, [77; 11]);
                assert_eq!(
                    ja2_blt_video_transfer(kind, destination, source, ptr::null(), 0, 0, 0, 0),
                    2
                );
            }
            assert_eq!(dst, [77, 1, 2, 3, 4, 77, 77, 5, 6, 7, 8]);
        }
    }

    #[test]
    fn malformed_later_rectangle_rejects_even_when_it_would_be_skipped() {
        let mut dst = [0; 8];
        let mut src = [1; 8];
        let destination = Ja2BackgroundView {
            data: dst.as_mut_ptr(),
            bytes: dst.len(),
            width: 2,
            height: 2,
            pitch: 4,
        };
        let source = Ja2BackgroundView {
            data: src.as_mut_ptr(),
            ..destination
        };
        let rects = [
            Ja2ScrollRect {
                left: 1,
                top: 0,
                right: 2,
                bottom: 1,
            },
            Ja2ScrollRect {
                left: 0,
                top: 1,
                right: 1,
                bottom: 1,
            },
        ];

        // SAFETY: the two views and the initialized metadata are live and disjoint.
        unsafe {
            assert_eq!(
                ja2_blt_video_transfer(0, destination, source, rects.as_ptr(), 1, 1, 1, 1),
                0
            );
            assert_eq!(dst, [0; 8]);
            assert_eq!(
                ja2_blt_video_transfer(2, destination, source, rects.as_ptr(), 1, 0, 0, 0),
                2
            );
        }
        assert_eq!(dst, [0, 0, 1, 1, 0, 0, 0, 0]);
    }

    #[test]
    fn rejects_aliasing_in_declared_spans_and_misaligned_metadata() {
        let mut pixels = [9_u8; 12];
        let destination = Ja2BackgroundView {
            data: pixels.as_mut_ptr(),
            bytes: pixels.len(),
            width: 1,
            height: 1,
            pitch: 2,
        };
        let aliased_source = Ja2BackgroundView {
            data: destination.data.wrapping_add(8),
            bytes: 2,
            ..destination
        };

        let mut rects = [Ja2ScrollRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        }; 2];
        let metadata = rects.as_mut_ptr();
        let metadata_view = Ja2BackgroundView {
            data: metadata.cast(),
            bytes: 2,
            ..destination
        };
        let misaligned = metadata
            .cast::<u8>()
            .wrapping_add(1)
            .cast::<Ja2ScrollRect>();

        // SAFETY: all pointers are derived from live arrays. View overlap,
        // metadata overlap, and metadata misalignment are rejected before access.
        unsafe {
            assert_eq!(
                ja2_blt_video_transfer(1, destination, aliased_source, ptr::null(), 0, 0, 0, 0),
                0
            );
            for (d, s) in [(destination, metadata_view), (metadata_view, destination)] {
                assert_eq!(ja2_blt_video_transfer(2, d, s, metadata, 1, 0, 0, 0), 0);
            }
            assert_eq!(
                ja2_blt_video_transfer(2, destination, metadata_view, misaligned, 1, 0, 0, 0),
                0
            );
        }
        assert_eq!(pixels, [9; 12]);
        assert_eq!(rects[0].left, 0);
    }

    #[test]
    fn rejects_wrapping_addresses_without_accessing_memory() {
        let view = ptr::without_provenance::<u8>(usize::MAX - 1);
        assert_eq!(video_span(view, 1), Some(usize::MAX - 1..usize::MAX));
        assert!(video_span(view, 2).is_none());

        let alignment = std::mem::align_of::<Ja2ScrollRect>();
        let metadata = ptr::without_provenance::<Ja2ScrollRect>(usize::MAX & !(alignment - 1));
        assert!(video_span(metadata, std::mem::size_of::<Ja2ScrollRect>()).is_none());
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Ja2ScrollPoint {
    pub x: i16,
    pub y: i16,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Ja2ScrollReply {
    pub x: i16,
    pub y: i16,
    pub accepted: u8,
    pub ok: u8,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Ja2ScrollPending {
    pub direction: u32,
    pub x: i16,
    pub y: i16,
    pub start: u8,
    pub render: u8,
    pub reserved: u16,
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_to_screen(x: i16, y: i16) -> Ja2ScrollPoint {
    let scroll::ScrollPoint { x, y } = scroll::scroll_to_screen(scroll::ScrollPoint { x, y });
    Ja2ScrollPoint { x, y }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_to_cell(x: i16, y: i16) -> Ja2ScrollPoint {
    let scroll::ScrollPoint { x, y } = scroll::scroll_to_cell(scroll::ScrollPoint { x, y });
    Ja2ScrollPoint { x, y }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_flags(flags: u32) -> u32 {
    scroll::normalize_scroll_flags(flags)
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_queue(
    pending: Ja2ScrollPending,
    direction: u32,
    step_x: i16,
    step_y: i16,
) -> Ja2ScrollPending {
    let active = (pending.render != 0).then_some(scroll::ScrollQueue {
        direction: pending.direction,
        shift: scroll::ScrollPoint {
            x: pending.x,
            y: pending.y,
        },
    });
    let (queued, start) = scroll::queue_scroll(
        active,
        direction,
        scroll::ScrollPoint {
            x: step_x,
            y: step_y,
        },
    );
    Ja2ScrollPending {
        direction: queued.direction,
        x: queued.shift.x,
        y: queued.shift.y,
        start: u8::from(start),
        render: 1,
        reserved: 0,
    }
}

pub type Ja2ScrollVisitor =
    Option<unsafe extern "C" fn(*mut std::ffi::c_void, u32, i16, i16, u8) -> Ja2ScrollReply>;

/// # Safety
/// If both arguments are non-null, `visit` must be callable with `context`
/// for every synchronous action. It must not unwind across the ABI; catch
/// exceptions in the callback and report them with `ok != 1`.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_scroll_directions(
    flags: u32,
    step_x: i16,
    step_y: i16,
    center: Ja2ScrollPoint,
    check: u8,
    context: *mut std::ffi::c_void,
    visit: Ja2ScrollVisitor,
) -> Ja2ScrollReply {
    let (false, Some(visit)) = (context.is_null(), visit) else {
        return Ja2ScrollReply::default();
    };

    let result = scroll::handle_scroll_directions(
        flags,
        scroll::ScrollPoint {
            x: step_x,
            y: step_y,
        },
        scroll::ScrollPoint {
            x: center.x,
            y: center.y,
        },
        check != 0,
        |action| {
            let (code, point) = match action {
                scroll::ScrollAction::Apply(target) => (0, target),
                scroll::ScrollAction::Queue(direction, step) => (direction as u32, step),
            };
            // SAFETY: The caller guarantees the callback contract.
            let reply = unsafe { visit(context, code, point.x, point.y, check) };
            (reply.ok == 1).then_some(scroll::ScrollVisit {
                center: scroll::ScrollPoint {
                    x: reply.x,
                    y: reply.y,
                },
                accepted: reply.accepted != 0,
            })
        },
    );

    match result {
        Some((target, accepted)) => Ja2ScrollReply {
            x: target.x,
            y: target.y,
            accepted: u8::from(accepted),
            ok: 1,
        },
        None => Ja2ScrollReply::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const V: Ja2ScrollRect = Ja2ScrollRect {
        left: -1,
        top: 1,
        right: 9,
        bottom: 9,
    };
    fn view(data: &mut [u8]) -> Ja2BackgroundView {
        Ja2BackgroundView {
            data: data.as_mut_ptr(),
            bytes: data.len(),
            width: 5,
            height: 4,
            pitch: 14,
        }
    }

    #[test]
    fn exact_last_row_and_large_dimensions() {
        let mut bytes = [0; 52];
        let v = view(&mut bytes);
        assert!(v.valid());
        for bad in [
            Ja2BackgroundView { bytes: 51, ..v },
            Ja2BackgroundView { pitch: 11, ..v },
            Ja2BackgroundView { pitch: 8, ..v },
            Ja2BackgroundView { height: 0, ..v },
            Ja2BackgroundView {
                data: ptr::null_mut(),
                ..v
            },
        ] {
            assert!(!bad.valid());
        }
        assert_eq!(ja2_blt_background_size(7, 9), 126);
        assert_eq!(ja2_blt_background_size(u32::MAX, 1), 0);
        assert_eq!(ja2_blt_background_size(i32::MAX as u32, u32::MAX), 0);
        assert_eq!(ja2_blt_background_size(0, 2), 0);
        let huge = Layout {
            height: u32::MAX,
            width: 1,
            pitch: 2,
            bytes: usize::MAX,
        };
        assert_eq!(scroll::plan(huge, huge, V, 8, [1, 1]), None);
        let clipped = scroll::transfer(huge, huge, [i32::MIN, 0], [0, 0], [u32::MAX; 2]).unwrap();
        assert_eq!(clipped, CopyPlan::default());
    }

    #[test]
    fn overlapping_copy_snapshots_misaligned_views_with_different_pitches() {
        let mut bytes = std::array::from_fn::<_, 84, _>(|i| i as u8);
        let before = bytes;
        let s = view(&mut bytes);
        // SAFETY: both views occupy the array; offsets 1 through 58 fit.
        let d = Ja2BackgroundView {
            data: unsafe { s.data.add(1) },
            pitch: 16,
            bytes: 83,
            ..s
        };
        // SAFETY: both views are exclusively held, overlapping rows are supported.
        assert_eq!(
            unsafe { ja2_blt_background_copy(d, s, 0, 0, 0, 0, 5, 4) },
            1
        );
        let mut expected = before;
        for row in 0..4 {
            expected[1 + row * 16..11 + row * 16].copy_from_slice(&before[row * 14..10 + row * 14]);
        }
        assert_eq!(bytes, expected);
    }

    #[test]
    fn scroll_planning_rejects_before_writing() {
        let mut back = [5; 52];
        let mut z = [7; 52];
        let b = view(&mut back);
        let d = view(&mut z);
        for (depth, dir, x, y, apply) in [
            (d, 0, 1, 1, 1),
            (d, 32, 1, 0, 1),
            (d, 512, 5, 1, 1),
            (d, 8, 1, -1, 1),
            (d, 8, 1, 0, 2),
            (b, 8, 1, 0, 1),
            (Ja2BackgroundView { bytes: 51, ..d }, 1, 1, 1, 1),
            (Ja2BackgroundView { width: 3, ..d }, 1, 1, 1, 1),
        ] {
            // SAFETY: the live arrays include all visible bytes.
            assert_eq!(
                unsafe { ja2_blt_scroll(b, depth, V, dir, x, y, apply) },
                Ja2ScrollPlan::default()
            );
        }
        // SAFETY: no pixels are accessed while planning.
        let p = unsafe { ja2_blt_scroll(b, d, V, 32, 2, 1, 0) };
        assert_eq!(p.strip_count, 2);
        assert_eq!(p.strips[1].left, 2);
        assert_eq!(back, [5; 52]);
        assert_eq!(z, [7; 52]);
    }

    #[test]
    fn scroll_all_directions_and_padding() {
        for (dir, dx, dy) in [
            (8, 2, 0),
            (4, -2, 0),
            (1, 0, 1),
            (2, 0, -1),
            (32, 2, 1),
            (64, -2, 1),
            (128, 2, -1),
            (512, -2, -1),
        ] {
            let mut back = std::array::from_fn::<_, 52, _>(|i| i as u8);
            let mut z = [255; 52];
            let mut colors = back;
            let mut depth = z;
            for y in 1..4i32 {
                for x in 0..5i32 {
                    let i = (14 * y + x * 2) as usize;
                    if (1..4).contains(&(y - dy)) && (0..5).contains(&(x - dx)) {
                        let j = (14 * (y - dy) + (x - dx) * 2) as usize;
                        colors[i..i + 2].copy_from_slice(&back[j..j + 2]);
                    } else {
                        depth[i..i + 2].fill(0);
                    }
                }
            }
            // SAFETY: both live arrays are exclusive and exactly sized.
            let p = unsafe { ja2_blt_scroll(view(&mut back), view(&mut z), V, dir, 2, 1, 1) };
            assert_eq!((p.ok, p.shift_x, p.shift_y), (1, dx, dy));
            assert_eq!(back, colors);
            assert_eq!(z, depth);
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    clippy::enum_variant_names,
    reason = "cbindgen emits unscoped C enumerators"
)]
pub enum Ja2MotionAction {
    Ja2MotionStart = 0,
    Ja2MotionEnd = 1,
    Ja2MotionLocate = 2,
    Ja2MotionFollow = 3,
    Ja2MotionDrop = 4,
    Ja2MotionRestoreSpeed = 5,
    Ja2MotionStartReady = 6,
    Ja2MotionResetStart = 7,
    Ja2MotionProbe = 8,
    Ja2MotionNextReady = 9,
    Ja2MotionResetNext = 10,
    Ja2MotionBegin = 11,
    Ja2MotionMove = 12,
    Ja2MotionRedraw = 13,
    Ja2MotionCancel = 14,
    Ja2MotionStop = 15,
    Ja2MotionFinish = 16,
    Ja2MotionInvalid = 17,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2MotionInput {
    pub flags: u32,
    pub mouse_x: i16,
    pub mouse_y: i16,
    pub width: u16,
    pub height: u16,
    pub manual: u8,
    pub active: u8,
    pub success: u8,
    pub first: u8,
    pub adjust: u8,
    pub ignore: u8,
    pub locked: u8,
    pub ctrl: u8,
    pub alt: u8,
    pub up: u8,
    pub down: u8,
    pub left: u8,
    pub right: u8,
    pub shift: u8,
    pub mouse_disabled: u8,
    pub inertia: u8,
    pub pending: u8,
    pub subtile: u8,
    pub speed: u8,
    pub speed_end: u8,
    pub threshold: u8,
    pub full: u8,
    pub reserved0: u8,
    pub reserved1: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2MotionPlan {
    pub action: Ja2MotionAction,
    pub flags: u32,
    pub manual: u8,
    pub active: u8,
    pub speed: u8,
    pub index: u8,
    pub inertia: u8,
    pub restore: u8,
    pub reserved: u16,
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_flow(phase: u32, input: Ja2MotionInput) -> Ja2MotionPlan {
    type A = Ja2MotionAction;
    type P = scroll::MotionPhase;
    type C = scroll::MotionCommand;

    let mut plan = Ja2MotionPlan {
        action: A::Ja2MotionInvalid,
        flags: 0,
        manual: 0,
        active: 0,
        speed: 0,
        index: 0,
        inertia: 0,
        restore: 0,
        reserved: 0,
    };
    let phase = match phase {
        n if n == A::Ja2MotionStart as u32 => P::Start,
        n if n == A::Ja2MotionLocate as u32 => P::Locate,
        n if n == A::Ja2MotionFollow as u32 => P::Follow,
        n if n == A::Ja2MotionDrop as u32 => P::Drop,
        n if n == A::Ja2MotionRestoreSpeed as u32 => P::RestoreSpeed,
        n if n == A::Ja2MotionStartReady as u32 => P::StartReady,
        n if n == A::Ja2MotionResetStart as u32 => P::ResetStart,
        n if n == A::Ja2MotionProbe as u32 => P::Probe,
        n if n == A::Ja2MotionNextReady as u32 => P::NextReady,
        n if n == A::Ja2MotionResetNext as u32 => P::ResetNext,
        n if n == A::Ja2MotionMove as u32 => P::Move,
        n if n == A::Ja2MotionCancel as u32 => P::Cancel,
        n if n == A::Ja2MotionStop as u32 => P::Stop,
        _ => return plan,
    };

    let (work, command) = scroll::MotionFrame {
        work: scroll::MotionWork {
            flags: input.flags,
            manual: input.manual != 0,
            active: input.active != 0,
        },
        mouse_x: input.mouse_x,
        mouse_y: input.mouse_y,
        width: input.width,
        height: input.height,
        success: input.success,
        first: input.first,
        adjust: input.adjust,
        ignore: input.ignore,
        locked: input.locked,
        ctrl: input.ctrl,
        alt: input.alt,
        up: input.up,
        down: input.down,
        left: input.left,
        right: input.right,
        shift: input.shift,
        mouse_disabled: input.mouse_disabled,
        inertia: input.inertia,
        pending: input.pending,
        subtile: input.subtile,
        speed: input.speed,
        speed_end: input.speed_end,
        threshold: input.threshold,
        full: input.full,
    }
    .advance(phase);

    plan.flags = work.flags;
    plan.manual = u8::from(work.manual);
    plan.active = u8::from(work.active);
    plan.action = match command {
        C::End => A::Ja2MotionEnd,
        C::Locate => A::Ja2MotionLocate,
        C::Follow => A::Ja2MotionFollow,
        C::Drop => A::Ja2MotionDrop,
        C::RestoreSpeed => A::Ja2MotionRestoreSpeed,
        C::StartReady => A::Ja2MotionStartReady,
        C::ResetStart => A::Ja2MotionResetStart,
        C::Probe { speed, index } => {
            plan.speed = speed;
            plan.index = index;
            A::Ja2MotionProbe
        }
        C::NextReady => A::Ja2MotionNextReady,
        C::ResetNext => A::Ja2MotionResetNext,
        C::Begin => A::Ja2MotionBegin,
        C::Move { inertia, restore } => {
            plan.inertia = inertia;
            plan.restore = u8::from(restore);
            A::Ja2MotionMove
        }
        C::Redraw => A::Ja2MotionRedraw,
        C::Cancel => A::Ja2MotionCancel,
        C::Stop => A::Ja2MotionStop,
        C::Finish => A::Ja2MotionFinish,
        C::Invalid => A::Ja2MotionInvalid,
    };
    plan
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct Ja2CameraFrame {
    pub center: Ja2ScrollPoint,
    pub screen: Ja2ScrollPoint,
    pub half: Ja2ScrollPoint,
    pub tl: Ja2ScrollPoint,
    pub br: Ja2ScrollPoint,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct Ja2CameraAngles {
    pub tl: f64,
    pub tr: f64,
    pub bl: f64,
    pub br: f64,
    pub quarter: f64,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct Ja2CameraChoice {
    pub corrections: [Ja2ScrollPoint; 4],
    pub count: u8,
    pub exits: u8,
    pub good: u8,
    pub reserved: u8,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct Ja2CameraCommit {
    pub center: Ja2ScrollPoint,
    pub tl: Ja2ScrollPoint,
    pub br: Ja2ScrollPoint,
}

impl From<Ja2ScrollPoint> for scroll::ScrollPoint {
    fn from(point: Ja2ScrollPoint) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }
}

impl From<scroll::ScrollPoint> for Ja2ScrollPoint {
    fn from(point: scroll::ScrollPoint) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }
}

impl From<Ja2CameraFrame> for scroll::CameraFrame {
    fn from(frame: Ja2CameraFrame) -> Self {
        Self {
            center: frame.center.into(),
            screen: frame.screen.into(),
            half: frame.half.into(),
            tl: frame.tl.into(),
            br: frame.br.into(),
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_geometry(
    requested: Ja2ScrollPoint,
    world: Ja2ScrollPoint,
    offset: Ja2ScrollPoint,
    start: Ja2ScrollPoint,
    end: Ja2ScrollPoint,
) -> Ja2CameraFrame {
    let frame = scroll::camera_geometry(
        requested.into(),
        world.into(),
        offset.into(),
        scroll::CameraViewport {
            start: start.into(),
            end: end.into(),
        },
    );
    Ja2CameraFrame {
        center: frame.center.into(),
        screen: frame.screen.into(),
        half: frame.half.into(),
        tl: frame.tl.into(),
        br: frame.br.into(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_dialog(
    dialog: u8,
    tl: Ja2ScrollPoint,
    br: Ja2ScrollPoint,
    size: Ja2ScrollPoint,
) -> u8 {
    u8::from(scroll::camera_dialog_reject(
        dialog,
        tl.into(),
        br.into(),
        size.into(),
    ))
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn ja2_blt_scroll_limits(
    frame: Ja2CameraFrame,
    angles: Ja2CameraAngles,
    origin: Ja2ScrollPoint,
    opposite: Ja2ScrollPoint,
    cursor: Ja2ScrollPoint,
    width: u16,
    height: u16,
    force: u8,
    editor: u8,
) -> Ja2CameraChoice {
    let Ja2CameraAngles {
        tl,
        tr,
        bl,
        br,
        quarter,
    } = angles;
    let choice = scroll::camera_limits(
        frame.into(),
        scroll::CameraAngles {
            tl,
            tr,
            bl,
            br,
            quarter,
        },
        scroll::CameraLimits {
            origin: origin.into(),
            opposite: opposite.into(),
            cursor: cursor.into(),
            width,
            height,
        },
        force != 0,
        editor != 0,
    );
    Ja2CameraChoice {
        corrections: choice.corrections.map(Into::into),
        count: choice.count,
        exits: choice.exits,
        good: u8::from(choice.good),
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_correct(
    render: Ja2ScrollPoint,
    start: Ja2ScrollPoint,
    end: Ja2ScrollPoint,
    step_x: u8,
    step_y: u8,
) -> Ja2ScrollPoint {
    scroll::camera_correct(
        render.into(),
        scroll::CameraViewport {
            start: start.into(),
            end: end.into(),
        },
        step_x,
        step_y,
    )
    .into()
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_commit(
    frame: Ja2CameraFrame,
    candidate: Ja2ScrollPoint,
    origin: Ja2ScrollPoint,
) -> Ja2CameraCommit {
    let commit = scroll::camera_commit(frame.into(), candidate.into(), origin.into());
    Ja2CameraCommit {
        center: commit.center.into(),
        tl: commit.tl.into(),
        br: commit.br.into(),
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct Ja2IsoView {
    pub start: Ja2ScrollPoint,
    pub end: Ja2ScrollPoint,
    pub center: Ja2ScrollPoint,
    pub rows: i32,
    pub cols: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct Ja2IsoSample {
    pub world: Ja2ScrollPoint,
    pub cell: Ja2ScrollPoint,
    pub rest: Ja2ScrollPoint,
    pub center: Ja2ScrollPoint,
    pub grid: i32,
    pub valid: u8,
    pub reserved0: u8,
    pub reserved1: u16,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct Ja2IsoCache {
    pub frame: u32,
    pub position: i32,
    pub valid: u8,
    pub hit: u8,
    pub reserved: u16,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct Ja2IsoWide {
    pub x: i32,
    pub y: i32,
}

impl From<Ja2IsoView> for scroll::IsoView {
    fn from(view: Ja2IsoView) -> Self {
        Self {
            viewport: scroll::CameraViewport {
                start: view.start.into(),
                end: view.end.into(),
            },
            center: view.center.into(),
            rows: view.rows,
            cols: view.cols,
        }
    }
}

fn iso_overlap(value: u8) -> scroll::IsoOverlap {
    match value {
        1 => scroll::IsoOverlap::FirstY,
        2 => scroll::IsoOverlap::SecondY,
        _ => scroll::IsoOverlap::None,
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_sample(
    view: Ja2IsoView,
    screen: Ja2ScrollPoint,
    mode: u8,
    aliases: u8,
) -> Ja2IsoSample {
    let mode = match mode {
        0 => scroll::IsoMode::Plain,
        1 => scroll::IsoMode::MouseInside,
        _ => scroll::IsoMode::MouseOutside,
    };
    let sample = scroll::iso_sample(
        view.into(),
        screen.into(),
        mode,
        scroll::IsoAliases {
            cells_share: aliases & 1 != 0,
            rest_x_shares_cell_y: aliases & 2 != 0,
        },
    );
    Ja2IsoSample {
        world: sample.world.into(),
        cell: sample.cell.into(),
        rest: sample.rest.into(),
        center: sample.center.into(),
        grid: sample.grid,
        valid: u8::from(sample.valid),
        reserved0: 0,
        reserved1: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_map(
    view: Ja2IsoView,
    screen: Ja2ScrollPoint,
    inside: u8,
    frame: u32,
    old: u32,
    cached: i32,
    refresh: u32,
) -> Ja2IsoCache {
    let cache = scroll::iso_map(
        view.into(),
        screen.into(),
        inside != 0,
        frame,
        old,
        cached,
        refresh,
    );
    Ja2IsoCache {
        frame: cache.frame,
        position: cache.position,
        valid: u8::from(cache.valid),
        hit: u8::from(cache.hit),
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_relative(
    cell: Ja2ScrollPoint,
    start: Ja2ScrollPoint,
    end: Ja2ScrollPoint,
    center: Ja2ScrollPoint,
    overlap: u8,
) -> Ja2ScrollPoint {
    scroll::iso_relative(
        cell.into(),
        start.into(),
        end.into(),
        center.into(),
        iso_overlap(overlap),
    )
    .into()
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_absolute(
    x: i32,
    y: i32,
    world: Ja2ScrollPoint,
    offset: Ja2ScrollPoint,
    origin: Ja2ScrollPoint,
    overlap: u8,
) -> Ja2ScrollPoint {
    scroll::iso_absolute(
        x,
        y,
        world.into(),
        offset.into(),
        origin.into(),
        iso_overlap(overlap),
    )
    .into()
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_inverse(
    screen: Ja2ScrollPoint,
    world: Ja2ScrollPoint,
    offset: Ja2ScrollPoint,
    origin: Ja2ScrollPoint,
) -> Ja2IsoWide {
    let (x, y) = scroll::iso_inverse(screen.into(), world.into(), offset.into(), origin.into());
    Ja2IsoWide { x, y }
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_bounds(old: i32, proposed: i32, cols: i32, rows: i32) -> i32 {
    i32::from(crate::grid::out_of_bounds(old, proposed, cols, rows))
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_step(old: i32, increment: i16, cols: i32, rows: i32) -> i32 {
    crate::grid::step(old, increment, cols, rows)
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_index(direction: u8) -> u8 {
    crate::grid::direction_index(direction)
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_grid(
    position: i32,
    cols: i32,
    kind: u8,
    shared: u8,
) -> Ja2ScrollPoint {
    let kind = match kind {
        0 => crate::grid::GridKind::Tile,
        1 => crate::grid::GridKind::Cell,
        2 => crate::grid::GridKind::Center,
        _ => return scroll::ScrollPoint::default().into(),
    };
    crate::grid::grid(position, cols, kind, shared != 0).into()
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_distance(
    origin: i32,
    dest: i32,
    cols: i32,
    rows: i32,
    kind: u8,
) -> i32 {
    let kind = match kind {
        0 => crate::grid::DistanceKind::CellRange,
        1 => crate::grid::DistanceKind::Pyth,
        2 => crate::grid::DistanceKind::PythSquared,
        3 => crate::grid::DistanceKind::Spaces,
        4 => crate::grid::DistanceKind::Cardinal,
        _ => return 0,
    };
    crate::grid::distance(origin, dest, cols, rows, kind)
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_turn(origin: i16, dest: i16, extended: u8) -> i16 {
    crate::grid::turn(origin, dest, extended != 0)
}

#[no_mangle]
pub extern "C" fn ja2_blt_scroll_turns(origin: i8, dest: i8) -> i8 {
    crate::grid::turns(origin, dest)
}
