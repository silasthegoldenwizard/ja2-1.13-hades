//! Pure bounds and damage planning for the 16-bit video manager.
//! The caller owns both queues and keeps the append prefix on overflow.

use crate::scroll::Ja2ScrollRect;

/// The queue entries to append, followed by a full-screen flag.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Ja2VideoPlan {
    pub rects: [Ja2ScrollRect; 2],
    pub count: u32,
    pub full: u32,
}

fn valid_extent(value: u32) -> bool {
    (1..=65_535).contains(&value)
}

fn dimensions(w: u32, h: u32, depth: u32, scale: u32) -> bool {
    if !valid_extent(w) || !valid_extent(h) || depth != 16 || scale == 0 {
        return false;
    }
    let max = i32::MAX as u32;
    if scale > max / w || scale > max / h {
        return false;
    }
    let (w, h, scale) = (w as usize, h as usize, scale as usize);
    let pitch = ((w * 2 + 7) & !7) + 8;
    let limit = isize::MAX as usize;
    // Divide the capacity first so even the scaled image never overflows usize.
    h <= limit / 3 / pitch && w * scale <= limit / 4 / (h * scale)
}

fn regions(
    width: u32,
    height: u32,
    rect: Ja2ScrollRect,
    split: i32,
    remaining: u32,
) -> Ja2VideoPlan {
    let mut plan = Ja2VideoPlan::default();
    if !valid_extent(width) || !valid_extent(height) || !(-1..=height as i32).contains(&split) {
        return plan;
    }
    let rect = Ja2ScrollRect {
        left: rect.left.max(0),
        top: rect.top.max(0),
        right: rect.right.min(width as i32),
        bottom: rect.bottom.min(height as i32),
    };
    if rect.left >= rect.right || rect.top >= rect.bottom {
        return plan;
    }
    // Clipping before the split discards the empty half at either boundary.
    let pieces = if rect.top < split && split < rect.bottom {
        [
            Some(Ja2ScrollRect {
                bottom: split,
                ..rect
            }),
            Some(Ja2ScrollRect { top: split, ..rect }),
        ]
    } else {
        [Some(rect), None]
    };
    for piece in pieces.into_iter().flatten() {
        if plan.count == remaining {
            plan.full = 1;
            break;
        }
        plan.rects[plan.count as usize] = piece;
        plan.count += 1;
    }
    plan
}

/// Returns 1 if the video dimensions and allocation sizes are valid.
#[no_mangle]
pub extern "C" fn ja2_blt_video_dimensions(w: u32, h: u32, depth: u32, scale: u32) -> u32 {
    u32::from(dimensions(w, h, depth, scale))
}

/// Plans a clipped append. A split of -1 selects ordinary invalidation.
#[no_mangle]
pub extern "C" fn ja2_blt_video_regions(
    width: u32,
    height: u32,
    rect: Ja2ScrollRect,
    split: i32,
    remaining: u32,
) -> Ja2VideoPlan {
    regions(width, height, rect, split, remaining)
}

pub(crate) struct VideoTransfer {
    destination: crate::scroll::Layout,
    source: crate::scroll::Layout,
    whole_frame: bool,
    ordinary: usize,
    count: usize,
    skip_bottom: i32,
}

impl VideoTransfer {
    pub(crate) fn new(
        kind: u32,
        destination: crate::scroll::Layout,
        source: crate::scroll::Layout,
        ordinary: u32,
        extended: u32,
        scrolling: u32,
        viewport_bottom: i32,
    ) -> Option<Self> {
        if !valid_extent(destination.width)
            || !valid_extent(destination.height)
            || destination.width != source.width
            || destination.height != source.height
            || destination.bytes > isize::MAX as usize
            || source.bytes > isize::MAX as usize
        {
            return None;
        }
        destination.extent()?;
        source.extent()?;

        let (whole_frame, skip_bottom) = match kind {
            0 if ordinary <= 128
                && extended <= 128
                && scrolling <= 1
                && (0..=destination.height as i32).contains(&viewport_bottom) =>
            {
                (false, if scrolling == 1 { viewport_bottom } else { 0 })
            }
            1 | 3 if ordinary == 0 && extended == 0 && scrolling == 0 && viewport_bottom == 0 => {
                (true, 0)
            }
            2 if ordinary == 1 && extended == 0 && scrolling == 0 && viewport_bottom == 0 => {
                (false, 0)
            }
            _ => return None,
        };

        Some(Self {
            destination,
            source,
            whole_frame,
            ordinary: ordinary as usize,
            count: (ordinary + extended) as usize,
            skip_bottom,
        })
    }

    pub(crate) fn rect_count(&self) -> usize {
        self.count
    }

    pub(crate) fn plans(
        self,
        rects: &[Ja2ScrollRect],
    ) -> Option<impl Iterator<Item = crate::scroll::CopyPlan> + '_> {
        let Self {
            destination,
            source,
            whole_frame,
            ordinary,
            count,
            skip_bottom,
        } = self;
        let frame = Ja2ScrollRect {
            left: 0,
            top: 0,
            right: destination.width as i32,
            bottom: destination.height as i32,
        };
        if rects.len() != count
            || rects.iter().any(|rect| {
                rect.left < 0
                    || rect.top < 0
                    || rect.left >= rect.right
                    || rect.top >= rect.bottom
                    || rect.right > frame.right
                    || rect.bottom > frame.bottom
            })
        {
            return None;
        }

        let dirty = rects
            .iter()
            .copied()
            .enumerate()
            .filter_map(move |(index, rect)| {
                (index < ordinary || rect.bottom > skip_bottom).then_some(rect)
            });
        Some(
            whole_frame
                .then_some(frame)
                .into_iter()
                .chain(dirty)
                .map(move |rect| {
                    // The validated extents bound all offsets and row ends.
                    let x = rect.left as usize * 2;
                    let y = rect.top as usize;
                    crate::scroll::CopyPlan {
                        source: y * source.pitch as usize + x,
                        destination: y * destination.pitch as usize + x,
                        row_bytes: (rect.right - rect.left) as usize * 2,
                        rows: (rect.bottom - rect.top) as usize,
                    }
                }),
        )
    }
}

#[cfg(test)]
mod transfer_tests {
    use super::*;
    use crate::scroll::{CopyPlan, Layout};

    const DESTINATION: Layout = Layout {
        width: 3,
        height: 3,
        pitch: 8,
        bytes: 22,
    };
    const SOURCE: Layout = Layout {
        pitch: 10,
        bytes: 26,
        ..DESTINATION
    };

    #[test]
    fn dirty_plans_preserve_order_and_skip_only_extended_rectangles() {
        let rects = [
            Ja2ScrollRect {
                left: 1,
                top: 0,
                right: 3,
                bottom: 1,
            },
            Ja2ScrollRect {
                left: 0,
                top: 1,
                right: 1,
                bottom: 2,
            },
            Ja2ScrollRect {
                left: 2,
                top: 1,
                right: 3,
                bottom: 3,
            },
        ];
        let transfer = VideoTransfer::new(0, DESTINATION, SOURCE, 1, 2, 1, 2).unwrap();
        let mut plans = transfer.plans(&rects).unwrap();

        assert_eq!(
            plans.next(),
            Some(CopyPlan {
                source: 2,
                destination: 2,
                row_bytes: 4,
                rows: 1,
            })
        );
        assert_eq!(
            plans.next(),
            Some(CopyPlan {
                source: 14,
                destination: 12,
                row_bytes: 2,
                rows: 2,
            })
        );
        assert_eq!(plans.next(), None);
    }

    #[test]
    fn validates_counts_and_mode_arguments() {
        assert!(VideoTransfer::new(0, DESTINATION, SOURCE, 128, 128, 0, 3).is_some());
        for (kind, ordinary, extended, scrolling, bottom) in [
            (0, 129, 0, 0, 0),
            (0, 0, 129, 0, 0),
            (0, u32::MAX, 1, 0, 0),
            (0, 0, 0, 2, 0),
            (0, 0, 0, 0, -1),
            (0, 0, 0, 1, 4),
            (1, 1, 0, 0, 0),
            (2, 0, 0, 0, 0),
            (2, 1, 1, 0, 0),
            (3, 0, 0, 1, 0),
            (3, 0, 0, 0, 1),
            (4, 0, 0, 0, 0),
        ] {
            assert!(VideoTransfer::new(
                kind,
                DESTINATION,
                SOURCE,
                ordinary,
                extended,
                scrolling,
                bottom
            )
            .is_none());
        }

        let transfer = VideoTransfer::new(2, DESTINATION, SOURCE, 1, 0, 0, 0).unwrap();
        assert!(transfer.plans(&[]).is_none());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Ja2ScrollRect {
        Ja2ScrollRect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn dimension_bounds() {
        for (w, h, depth, scale, expected) in [
            (0, 1, 16, 1, 0),
            (1, 0, 16, 1, 0),
            (65_536, 1, 16, 1, 0),
            (1, 65_536, 16, 1, 0),
            (1, 1, 32, 1, 0),
            (1, 1, 16, 0, 0),
            (65_535, 65_535, 16, 1, u32::from(usize::BITS == 64)),
            (65_535, 1, 16, 32_768, 1),
            (65_535, 1, 16, 32_769, 0),
        ] {
            assert_eq!(ja2_blt_video_dimensions(w, h, depth, scale), expected);
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn signed_64_bit_allocation_limit() {
        assert_eq!(ja2_blt_video_dimensions(1, 1, 16, 1_518_500_249), 1);
        assert_eq!(ja2_blt_video_dimensions(1, 1, 16, 1_518_500_250), 0);
    }

    #[test]
    fn clips_extreme_edges_and_ignores_boundary_splits() {
        let input = rect(i32::MIN, i32::MIN, i32::MAX, i32::MAX);
        for split in [-1, 0, 65_535] {
            assert_eq!(
                ja2_blt_video_regions(65_535, 65_535, input, split, 1),
                Ja2VideoPlan {
                    rects: [rect(0, 0, 65_535, 65_535), Ja2ScrollRect::default()],
                    count: 1,
                    full: 0,
                }
            );
        }
    }

    #[test]
    fn empty_or_invalid_input_never_sets_full() {
        for input in [
            rect(3, 0, 2, 9),
            rect(0, 4, 8, 4),
            rect(i32::MAX, 0, i32::MAX, 8),
        ] {
            assert_eq!(regions(8, 8, input, 4, 0), Ja2VideoPlan::default());
        }
        let input = rect(0, 0, 8, 8);
        for (w, h, split) in [(0, 8, -1), (8, 65_536, -1), (8, 8, -2), (8, 8, 9)] {
            assert_eq!(regions(w, h, input, split, 0), Ja2VideoPlan::default());
        }
    }

    #[test]
    fn split_order_and_overflow_prefix() {
        let input = rect(-4, -5, 10, 20);
        let top = rect(0, 0, 8, 3);
        let bottom = rect(0, 3, 8, 9);
        let empty = Ja2ScrollRect::default();
        for (remaining, rects, count, full) in [
            (0, [empty, empty], 0, 1),
            (1, [top, empty], 1, 1),
            (2, [top, bottom], 2, 0),
        ] {
            assert_eq!(
                regions(8, 9, input, 3, remaining),
                Ja2VideoPlan { rects, count, full }
            );
        }
        assert_eq!(regions(8, 9, rect(0, 3, 8, 9), 3, 1).rects, [bottom, empty]);
    }
}

/// An action in the C++ video refresh protocol.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)] // The generated C names need this prefix.
pub enum Ja2RefreshAction {
    Ja2RefreshStart = 0,
    Ja2RefreshInvalidate = 1,
    Ja2RefreshAcquire = 2,
    Ja2RefreshPlan = 3,
    Ja2RefreshBegin = 4,
    Ja2RefreshReopen = 5,
    Ja2RefreshUpdates = 6,
    Ja2RefreshApply = 7,
    Ja2RefreshFirst = 8,
    Ja2RefreshSecond = 9,
    Ja2RefreshFinish = 10,
    Ja2RefreshPrimary = 11,
    Ja2RefreshPresent = 12,
    Ja2RefreshCommit = 13,
    Ja2RefreshReject = 14,
    Ja2RefreshCancel = 15,
    Ja2RefreshRollback = 16,
}

/// Returns the next driver action after `phase`, or the initial action at Start.
/// Keep `flags` fixed for the refresh. Supply the strip count only after
/// successful planning, including in the report of Plan itself.
#[no_mangle]
pub extern "C" fn ja2_blt_video_refresh(
    phase: u32,
    flags: u32,
    success: u32,
    strips: u32,
) -> Ja2RefreshAction {
    use Ja2RefreshAction::*;

    const SCROLL_INTENT: u32 = 0b001;
    const FORCE_FULL: u32 = 0b010;
    const OVERLAY_HOOKS: u32 = 0b100;

    if flags > (SCROLL_INTENT | FORCE_FULL | OVERLAY_HOOKS) || success > 1 || strips > 2 {
        return Ja2RefreshReject;
    }

    let forced = flags & FORCE_FULL != 0;
    let scrolling = flags & SCROLL_INTENT != 0 && !forced;
    if (scrolling && flags & OVERLAY_HOOKS == 0) || (!scrolling && strips != 0) {
        return Ja2RefreshReject;
    }

    let succeeded = success == 1;
    let late_failure = if scrolling {
        Ja2RefreshRollback
    } else {
        Ja2RefreshReject
    };

    // Check phase reachability before choosing its failure action.
    let (next, failure) = match (phase, scrolling) {
        // Start and Invalidate are control phases and cannot report failure.
        (0, _) if succeeded && strips == 0 => {
            let next = if forced {
                Ja2RefreshInvalidate
            } else {
                Ja2RefreshAcquire
            };
            (next, Ja2RefreshReject)
        }
        (1, _) if forced && succeeded => (Ja2RefreshAcquire, Ja2RefreshReject),
        // Acquire
        (2, false) => (Ja2RefreshUpdates, Ja2RefreshReject),
        (2, true) if strips == 0 => (Ja2RefreshPlan, Ja2RefreshReject),
        // Plan, Begin, Reopen
        (3, true) if succeeded || strips == 0 => (Ja2RefreshBegin, Ja2RefreshReject),
        (4, true) => (Ja2RefreshReopen, Ja2RefreshReject),
        (5, true) => (Ja2RefreshUpdates, Ja2RefreshCancel),
        // Updates
        (6, false) => (Ja2RefreshPrimary, Ja2RefreshReject),
        (6, true) => (Ja2RefreshApply, Ja2RefreshRollback),
        // Apply, First, Second, Finish
        (7, true) => {
            let next = if strips == 0 {
                Ja2RefreshFinish
            } else {
                Ja2RefreshFirst
            };
            (next, Ja2RefreshRollback)
        }
        (8, true) if strips == 1 => (Ja2RefreshFinish, Ja2RefreshRollback),
        (8, true) if strips == 2 => (Ja2RefreshSecond, Ja2RefreshRollback),
        (9, true) if strips == 2 => (Ja2RefreshFinish, Ja2RefreshRollback),
        (10, true) => (Ja2RefreshPrimary, Ja2RefreshRollback),
        // Primary, Present
        (11, _) => (Ja2RefreshPresent, late_failure),
        (12, _) => (Ja2RefreshCommit, late_failure),
        _ => return Ja2RefreshReject,
    };

    if succeeded {
        next
    } else {
        failure
    }
}

#[cfg(test)]
mod refresh_tests {
    use super::{ja2_blt_video_refresh, Ja2RefreshAction};
    use Ja2RefreshAction::*;

    // Indexed by reported phase, success, and strip count. Unlisted reports reject.
    type Expectations = [[[Ja2RefreshAction; 3]; 2]; 17];
    type Step = (Ja2RefreshAction, Ja2RefreshAction);

    fn record_path(
        expected: &mut Expectations,
        strips: usize,
        steps: &[Step],
        after: Ja2RefreshAction,
    ) {
        for (index, &(phase, failure)) in steps.iter().enumerate() {
            let next = steps.get(index + 1).map_or(after, |&(action, _)| action);
            expected[phase as usize][1][strips] = next;
            expected[phase as usize][0][strips] = failure;
        }
    }

    fn plain_scenario(expected: &mut Expectations) {
        record_path(
            expected,
            0,
            &[
                (Ja2RefreshAcquire, Ja2RefreshReject),
                (Ja2RefreshUpdates, Ja2RefreshReject),
                (Ja2RefreshPrimary, Ja2RefreshReject),
                (Ja2RefreshPresent, Ja2RefreshReject),
            ],
            Ja2RefreshCommit,
        );
    }

    fn scroll_scenarios(expected: &mut Expectations) {
        record_path(
            expected,
            0,
            &[
                (Ja2RefreshStart, Ja2RefreshReject),
                (Ja2RefreshAcquire, Ja2RefreshReject),
            ],
            Ja2RefreshPlan,
        );

        let strip_paths: [&[Step]; 3] = [
            &[],
            &[(Ja2RefreshFirst, Ja2RefreshRollback)],
            &[
                (Ja2RefreshFirst, Ja2RefreshRollback),
                (Ja2RefreshSecond, Ja2RefreshRollback),
            ],
        ];

        for (strips, strip_path) in strip_paths.into_iter().enumerate() {
            // A failed Plan leaves no strip count; its result is Reject.
            expected[Ja2RefreshPlan as usize][1][strips] = Ja2RefreshBegin;
            record_path(
                expected,
                strips,
                &[
                    (Ja2RefreshBegin, Ja2RefreshReject),
                    (Ja2RefreshReopen, Ja2RefreshCancel),
                    (Ja2RefreshUpdates, Ja2RefreshRollback),
                    (Ja2RefreshApply, Ja2RefreshRollback),
                ],
                strip_path
                    .first()
                    .map_or(Ja2RefreshFinish, |&(action, _)| action),
            );
            record_path(expected, strips, strip_path, Ja2RefreshFinish);
            record_path(
                expected,
                strips,
                &[
                    (Ja2RefreshFinish, Ja2RefreshRollback),
                    (Ja2RefreshPrimary, Ja2RefreshRollback),
                    (Ja2RefreshPresent, Ja2RefreshRollback),
                ],
                Ja2RefreshCommit,
            );
        }
    }

    #[test]
    fn scenario_traces_and_rejected_reports() {
        for flags in (0..=8).chain([u32::MAX]) {
            let mut expected = [[[Ja2RefreshReject; 3]; 2]; 17];

            match flags {
                0 | 4 => {
                    expected[Ja2RefreshStart as usize][1][0] = Ja2RefreshAcquire;
                    plain_scenario(&mut expected);
                }
                2 | 3 | 6 | 7 => {
                    expected[Ja2RefreshStart as usize][1][0] = Ja2RefreshInvalidate;
                    expected[Ja2RefreshInvalidate as usize][1][0] = Ja2RefreshAcquire;
                    plain_scenario(&mut expected);
                }
                5 => scroll_scenarios(&mut expected),
                // Scroll without hooks, or malformed flags.
                _ => {}
            }

            // Cover every report in the protocol domain, all terminal phases,
            // and out-of-range representatives for each raw input.
            for phase in (0..=17).chain([u32::MAX]) {
                for success in (0..=2).chain([u32::MAX]) {
                    for strips in (0..=3).chain([u32::MAX]) {
                        let want = expected
                            .get(phase as usize)
                            .and_then(|by_success| by_success.get(success as usize))
                            .and_then(|by_strips| by_strips.get(strips as usize))
                            .copied()
                            .unwrap_or(Ja2RefreshReject);
                        assert_eq!(
                            ja2_blt_video_refresh(phase, flags, success, strips),
                            want,
                            "phase={phase}, flags={flags}, success={success}, strips={strips}",
                        );
                    }
                }
            }
        }
    }
}
