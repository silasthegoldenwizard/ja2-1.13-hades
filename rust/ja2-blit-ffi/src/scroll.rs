//! Byte extents and geometry for 16-bit background, framebuffer and Z views.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2ScrollRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2ScrollPlan {
    pub viewport: Ja2ScrollRect,
    pub source: Ja2ScrollRect,
    pub destination: Ja2ScrollRect,
    pub strips: [Ja2ScrollRect; 2],
    pub strip_count: u32,
    pub shift_x: i32,
    pub shift_y: i32,
    pub ok: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub bytes: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CopyPlan {
    pub source: usize,
    pub destination: usize,
    pub row_bytes: usize,
    pub rows: usize,
}

impl Layout {
    /// Last visible byte plus one. The final row need not have trailing padding.
    pub fn extent(self) -> Option<usize> {
        let row = u64::from(self.width) * 2;
        if row == 0 || self.height == 0 || self.pitch & 1 != 0 || row > u64::from(self.pitch) {
            return None;
        }
        let end = u64::from(self.height - 1) * u64::from(self.pitch) + row;
        (end <= isize::MAX as u64 && end <= self.bytes as u64).then_some(end as usize)
    }

    pub fn allocation(width: u32, height: u32) -> Option<usize> {
        let pitch = width.checked_mul(2)?;
        Self {
            width,
            height,
            pitch,
            bytes: usize::MAX,
        }
        .extent()
    }
}

/// Clip both ends in a common coordinate system. Empty transfers are successful.
pub fn transfer(
    d: Layout,
    s: Layout,
    dest: [i32; 2],
    src: [i32; 2],
    size: [u32; 2],
) -> Option<CopyPlan> {
    d.extent()?;
    s.extent()?;
    let [dx, dy] = dest.map(i64::from);
    let [sx, sy] = src.map(i64::from);
    let [w, h] = size.map(i64::from);
    let l = 0.max(-dx).max(-sx);
    let t = 0.max(-dy).max(-sy);
    let r = w.min(i64::from(d.width) - dx).min(i64::from(s.width) - sx);
    let b = h
        .min(i64::from(d.height) - dy)
        .min(i64::from(s.height) - sy);
    if l >= r || t >= b {
        return Some(CopyPlan::default());
    }
    // Nonempty clipped coordinates fit inside the two proven visible extents.
    Some(CopyPlan {
        source: (sy + t) as usize * s.pitch as usize + (sx + l) as usize * 2,
        destination: (dy + t) as usize * d.pitch as usize + (dx + l) as usize * 2,
        row_bytes: (r - l) as usize * 2,
        rows: (b - t) as usize,
    })
}

pub fn plan(
    back: Layout,
    z: Layout,
    viewport: Ja2ScrollRect,
    direction: u32,
    step: [i32; 2],
) -> Option<Ja2ScrollPlan> {
    back.extent()?;
    z.extent()?;
    let [ix, iy] = step;
    if back.width != z.width || back.height != z.height || ix < 0 || iy < 0 {
        return None;
    }
    let v = Ja2ScrollRect {
        left: viewport.left.max(0),
        top: viewport.top.max(0),
        right: viewport.right.min(i32::try_from(back.width).ok()?),
        bottom: viewport.bottom.min(i32::try_from(back.height).ok()?),
    };
    if v.left >= v.right || v.top >= v.bottom {
        return None;
    }
    let (x, y) = match direction {
        0x08 => (1, 0),
        0x04 => (-1, 0),
        0x01 => (0, 1),
        0x02 => (0, -1),
        0x20 => (1, 1),
        0x40 => (-1, 1),
        0x80 => (1, -1),
        0x200 => (-1, -1),
        _ => return None,
    };
    if (x != 0 && !(1..v.right - v.left).contains(&ix))
        || (y != 0 && !(1..v.bottom - v.top).contains(&iy))
    {
        return None;
    }
    let (dx, dy) = (x * ix, y * iy);
    let source = Ja2ScrollRect {
        left: v.left + (-dx).max(0),
        top: v.top + (-dy).max(0),
        right: v.right - dx.max(0),
        bottom: v.bottom - dy.max(0),
    };
    let destination = Ja2ScrollRect {
        left: source.left + dx,
        top: source.top + dy,
        right: source.right + dx,
        bottom: source.bottom + dy,
    };
    let mut result = Ja2ScrollPlan {
        viewport: v,
        source,
        destination,
        shift_x: dx,
        shift_y: dy,
        ok: 1,
        ..Default::default()
    };
    if x != 0 {
        let mut strip = v;
        if x > 0 {
            strip.right = destination.left;
        } else {
            strip.left = destination.right;
        }
        result.strips[0] = strip;
        result.strip_count = 1;
    }
    if y != 0 {
        // The vertical strip already owns the corner on diagonal steps.
        let mut strip = Ja2ScrollRect {
            left: destination.left,
            right: destination.right,
            ..v
        };
        if y > 0 {
            strip.bottom = destination.top;
        } else {
            strip.top = destination.bottom;
        }
        result.strips[result.strip_count as usize] = strip;
        result.strip_count += 1;
    }
    Some(result)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ScrollPoint {
    pub(crate) x: i16,
    pub(crate) y: i16,
}

pub(crate) fn scroll_to_screen(cell: ScrollPoint) -> ScrollPoint {
    let x = i32::from(cell.x);
    let y = i32::from(cell.y);
    ScrollPoint {
        x: (2 * x - 2 * y) as i16,
        y: (x + y) as i16,
    }
}

pub(crate) fn scroll_to_cell(screen: ScrollPoint) -> ScrollPoint {
    let x = i32::from(screen.x);
    let y = i32::from(screen.y);
    ScrollPoint {
        x: ((x + 2 * y + 2) / 4) as i16,
        y: ((2 * y - x + 2) / 4) as i16,
    }
}

impl ScrollPoint {
    fn wrapping_add(self, other: Self) -> Self {
        Self {
            x: self.x.wrapping_add(other.x),
            y: self.y.wrapping_add(other.y),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub(crate) enum ScrollDirection {
    Left = 8,
    Right = 4,
    Up = 1,
    Down = 2,
    UpLeft = 0x20,
    UpRight = 0x40,
    DownLeft = 0x80,
    DownRight = 0x200,
}

impl ScrollDirection {
    const ORDER: [Self; 8] = [
        Self::Left,
        Self::Right,
        Self::Up,
        Self::Down,
        Self::UpLeft,
        Self::UpRight,
        Self::DownLeft,
        Self::DownRight,
    ];

    fn probes(self) -> Option<(Self, Self)> {
        match self {
            Self::UpLeft => Some((Self::Up, Self::Left)),
            Self::UpRight => Some((Self::Up, Self::Right)),
            Self::DownLeft => Some((Self::Down, Self::Left)),
            Self::DownRight => Some((Self::Right, Self::Down)),
            Self::Left | Self::Right | Self::Up | Self::Down => None,
        }
    }

    fn target(self, center: ScrollPoint, step: ScrollPoint) -> ScrollPoint {
        let x = match self {
            Self::Left | Self::UpLeft | Self::DownLeft => step.x.wrapping_neg(),
            Self::Right | Self::UpRight | Self::DownRight => step.x,
            Self::Up | Self::Down => 0,
        };
        let y = match self {
            Self::Up | Self::UpLeft | Self::UpRight => step.y.wrapping_neg(),
            Self::Down | Self::DownLeft | Self::DownRight => step.y,
            Self::Left | Self::Right => 0,
        };
        center.wrapping_add(scroll_to_cell(ScrollPoint { x, y }))
    }
}

pub(crate) fn normalize_scroll_flags(flags: u32) -> u32 {
    for direction in ScrollDirection::ORDER {
        let Some((first, second)) = direction.probes() else {
            continue;
        };
        let mask = first as u32 | second as u32;
        if flags & mask == mask {
            // The replacement has no cardinal bits, so no later rule can match.
            return direction as u32;
        }
    }
    flags
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ScrollQueue {
    pub(crate) direction: u32,
    pub(crate) shift: ScrollPoint,
}

pub(crate) fn queue_scroll(
    active: Option<ScrollQueue>,
    direction: u32,
    step: ScrollPoint,
) -> (ScrollQueue, bool) {
    match active {
        Some(old) => (
            ScrollQueue {
                direction: old.direction | direction,
                shift: old.shift.wrapping_add(step),
            },
            false,
        ),
        None => (
            ScrollQueue {
                direction,
                shift: step,
            },
            true,
        ),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScrollAction {
    Apply(ScrollPoint),
    Queue(ScrollDirection, ScrollPoint),
}

pub(crate) struct ScrollVisit {
    pub(crate) center: ScrollPoint,
    pub(crate) accepted: bool,
}

pub(crate) fn handle_scroll_directions(
    flags: u32,
    step: ScrollPoint,
    mut center: ScrollPoint,
    check_only: bool,
    mut visit: impl FnMut(ScrollAction) -> Option<ScrollVisit>,
) -> Option<(ScrollPoint, bool)> {
    let mut target = ScrollPoint::default();
    let mut good_move = false;

    for direction in ScrollDirection::ORDER {
        if flags & direction as u32 == 0 {
            continue;
        }

        let mut probe = |axis: ScrollDirection| {
            target = axis.target(center, step);
            let reply = visit(ScrollAction::Apply(target))?;
            center = reply.center;
            Some(reply.accepted)
        };

        let queued = if let Some((first, second)) = direction.probes() {
            let first_ok = probe(first)?;
            let second_ok = probe(second)?;
            let chosen = match (first_ok, second_ok) {
                (true, true) => Some(direction),
                (true, false) => Some(first),
                (false, true) => Some(second),
                (false, false) => None,
            };
            if let Some(chosen) = chosen {
                // Recompute from the center after both probes; do not apply again.
                target = chosen.target(center, step);
                good_move = true;
            }
            chosen
        } else {
            good_move |= probe(direction)?;
            Some(direction)
        };

        if let (false, Some(queued)) = (check_only, queued) {
            center = visit(ScrollAction::Queue(queued, step))?.center;
        }
    }

    Some((target, good_move))
}

#[cfg(test)]
mod direction_tests {
    use super::*;
    use ScrollAction::{Apply, Queue};
    use ScrollDirection::{Down, DownRight, Left, Right};

    const fn point(x: i16, y: i16) -> ScrollPoint {
        ScrollPoint { x, y }
    }

    #[test]
    fn signed_rounding() {
        for (x, a, b) in [
            (-6, -1, 2),
            (-5, 0, 1),
            (-2, 0, 1),
            (-1, 0, 0),
            (1, 0, 0),
            (2, 1, 0),
            (5, 1, 0),
            (6, 2, -1),
        ] {
            assert_eq!(scroll_to_cell(point(x, 0)), point(a, b));
        }
        assert_eq!(scroll_to_cell(point(0, -3)), point(-1, -1));
        assert_eq!(scroll_to_cell(point(0, -2)), point(0, 0));
    }

    #[test]
    fn narrowing_and_wrapping() {
        let extremes = point(i16::MAX, i16::MIN);
        assert_eq!(scroll_to_screen(extremes), point(-2, -1));
        assert_eq!(
            scroll_to_cell(point(i16::MIN, i16::MAX)),
            point(8192, 24576)
        );
        assert_eq!(
            Left.target(point(i16::MIN, i16::MAX), point(i16::MIN, 0)),
            point(24577, -24577)
        );

        let (active, start) = queue_scroll(None, 0x8000_0000, extremes);
        assert!(start);
        assert_eq!(active.shift, extremes);
        let (next, start) = queue_scroll(Some(active), 8, point(1, -1));
        assert!(!start);
        assert_eq!(next.direction, 0x8000_0008);
        assert_eq!(next.shift, point(i16::MIN, i16::MAX));
    }

    #[test]
    fn normalization_priority() {
        assert_eq!(normalize_scroll_flags(0x8000_000f), 0x20);
        assert_eq!(normalize_scroll_flags(0x8000_0007), 0x40);
        assert_eq!(normalize_scroll_flags(0x8000_000e), 0x80);
        assert_eq!(normalize_scroll_flags(0x8000_0006), 0x200);
        assert_eq!(normalize_scroll_flags(0x8000_000c), 0x8000_000c);
    }

    #[test]
    fn raw_flags_use_legacy_probe_order() {
        let mut expected = [
            point(-1, 2),
            point(2, -1),
            point(-5, -5),
            point(6, 6),
            point(-5, -5),
            point(-1, 2),
            point(-5, -5),
            point(2, -1),
            point(6, 6),
            point(-1, 2),
            point(2, -1),
            point(6, 6),
        ]
        .into_iter();

        let result =
            handle_scroll_directions(0x8000_02ef, point(8, 12), point(0, 0), true, |action| {
                assert_eq!(Some(action), expected.next().map(Apply));
                Some(ScrollVisit {
                    center: point(0, 0),
                    accepted: false,
                })
            });
        assert_eq!(expected.next(), None);
        assert_eq!(result, Some((point(6, 6), false)));
    }

    #[test]
    fn rejected_cardinals_queue_and_queue_can_move_center() {
        let step = point(8, 12);
        let mut script = [
            (Apply(point(9, 22)), point(30, 40), false),
            (Queue(Left, step), point(50, 60), true),
            (Apply(point(52, 59)), point(70, 80), false),
            (Queue(Right, step), point(90, 100), true),
        ]
        .into_iter();

        let result = handle_scroll_directions(12, step, point(10, 20), false, |action| {
            let (expected, center, accepted) = script.next().unwrap();
            assert_eq!(action, expected);
            Some(ScrollVisit { center, accepted })
        });
        assert_eq!(script.next(), None);
        assert_eq!(result, Some((point(52, 59), false)));
    }

    #[test]
    fn diagonal_recomputes_only_when_an_axis_succeeds() {
        let step = point(8, 12);
        for (right, down, queued, target) in [
            (true, true, Some(DownRight), point(58, 64)),
            (true, false, Some(Right), point(52, 59)),
            (false, true, Some(Down), point(56, 66)),
            (false, false, None, point(36, 46)),
        ] {
            let mut calls = 0;
            let result = handle_scroll_directions(0x200, step, point(10, 20), false, |action| {
                calls += 1;
                let (expected, center, accepted) = match calls {
                    1 => (Apply(point(12, 19)), point(30, 40), right),
                    2 => (Apply(point(36, 46)), point(50, 60), down),
                    3 => (Queue(queued.unwrap(), step), point(70, 80), false),
                    _ => panic!("unexpected callback"),
                };
                assert_eq!(action, expected);
                Some(ScrollVisit { center, accepted })
            });
            assert_eq!(calls, if queued.is_some() { 3 } else { 2 });
            assert_eq!(result, Some((target, right || down)));
        }
    }

    #[test]
    fn callback_failure_stops_at_any_action() {
        for fail_at in 1..=5 {
            let mut calls = 0;
            let result =
                handle_scroll_directions(0x208, point(8, 12), point(10, 20), false, |_| {
                    calls += 1;
                    (calls != fail_at).then_some(ScrollVisit {
                        center: point(30, 40),
                        accepted: true,
                    })
                });
            assert_eq!(calls, fail_at);
            assert_eq!(result, None);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum MotionPhase {
    Start,
    Locate,
    Follow,
    Drop,
    RestoreSpeed,
    StartReady,
    ResetStart,
    Probe,
    NextReady,
    ResetNext,
    Move,
    Cancel,
    Stop,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum MotionCommand {
    End,
    Locate,
    Follow,
    Drop,
    RestoreSpeed,
    StartReady,
    ResetStart,
    Probe { speed: u8, index: u8 },
    NextReady,
    ResetNext,
    Begin,
    Move { inertia: u8, restore: bool },
    Redraw,
    Cancel,
    Stop,
    Finish,
    Invalid,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct MotionWork {
    pub(crate) flags: u32,
    pub(crate) manual: bool,
    pub(crate) active: bool,
}

// Preserve byte-valued input. Only certain values of pending and ignore match.
#[derive(Clone, Copy, Default)]
pub(crate) struct MotionFrame {
    pub(crate) work: MotionWork,
    pub(crate) mouse_x: i16,
    pub(crate) mouse_y: i16,
    pub(crate) width: u16,
    pub(crate) height: u16,
    pub(crate) success: u8,
    pub(crate) first: u8,
    pub(crate) adjust: u8,
    pub(crate) ignore: u8,
    pub(crate) locked: u8,
    pub(crate) ctrl: u8,
    pub(crate) alt: u8,
    pub(crate) up: u8,
    pub(crate) down: u8,
    pub(crate) left: u8,
    pub(crate) right: u8,
    pub(crate) shift: u8,
    pub(crate) mouse_disabled: u8,
    pub(crate) inertia: u8,
    pub(crate) pending: u8,
    pub(crate) subtile: u8,
    pub(crate) speed: u8,
    pub(crate) speed_end: u8,
    pub(crate) threshold: u8,
    pub(crate) full: u8,
}

type MotionStep = (MotionWork, MotionCommand);

impl MotionFrame {
    pub(crate) fn advance(mut self, phase: MotionPhase) -> MotionStep {
        use MotionCommand as C;
        use MotionPhase as P;

        match phase {
            P::Start => {
                self.work = MotionWork::default();
                if self.adjust != 0 || self.ignore == 1 || self.ctrl != 0 || self.alt != 0 {
                    return self.emit(C::End);
                }
                self.work.manual = self.ignore != 2 && self.locked == 0;
                if self.ignore == 3 {
                    self.manual_input()
                } else {
                    self.emit(C::Locate)
                }
            }
            P::Locate if self.success != 0 => self.emit(C::Follow),
            P::Locate if self.first == 0 => self.emit(C::RestoreSpeed),
            P::Locate | P::Drop | P::RestoreSpeed => self.manual_input(),
            P::Follow if self.success != 0 => {
                self.work.manual = false;
                self.work.active = true;
                self.proceed()
            }
            P::Follow => self.emit(C::Drop),
            P::StartReady if self.success != 0 => self.emit(C::ResetStart),
            P::StartReady => self.proceed(),
            P::ResetStart => self.edges(),
            P::Probe if self.success != 0 => self.emit(C::NextReady),
            P::Probe if self.pending == 1 => self.emit(C::Cancel),
            P::Probe | P::Cancel => self.check_stop(),
            P::NextReady if self.success != 0 => self.emit(C::ResetNext),
            P::NextReady => self.emit(C::End),
            P::ResetNext if self.at_rest() => self.emit(C::Begin),
            P::ResetNext => {
                let inertia = self.inertia.wrapping_add(1);
                self.emit(C::Move {
                    inertia,
                    restore: inertia == 1,
                })
            }
            P::Move if self.full != 0 => self.emit(C::Redraw),
            P::Move => self.emit(C::End),
            P::Stop => self.emit(C::Finish),
        }
    }

    fn emit(&self, command: MotionCommand) -> MotionStep {
        (self.work, command)
    }

    fn at_rest(&self) -> bool {
        self.inertia == 0 && self.pending == 0
    }

    fn add_direction(&mut self, when: bool, direction: ScrollDirection) {
        if when {
            self.work.flags |= direction as u32;
            self.work.active = true;
        }
    }

    fn manual_input(mut self) -> MotionStep {
        if !self.work.manual {
            return self.proceed();
        }
        self.add_direction(self.up != 0, ScrollDirection::Up);
        self.add_direction(self.down != 0, ScrollDirection::Down);
        self.add_direction(self.right != 0, ScrollDirection::Right);
        self.add_direction(self.left != 0, ScrollDirection::Left);
        if self.mouse_disabled != 0 {
            self.proceed()
        } else if self.at_rest() {
            self.emit(MotionCommand::StartReady)
        } else {
            self.edges()
        }
    }

    fn edges(mut self) -> MotionStep {
        self.add_direction(self.mouse_y == 0, ScrollDirection::Up);
        self.add_direction(
            i32::from(self.mouse_y) >= i32::from(self.height) - 1,
            ScrollDirection::Down,
        );
        self.add_direction(
            i32::from(self.mouse_x) >= i32::from(self.width) - 1,
            ScrollDirection::Right,
        );
        self.add_direction(self.mouse_x == 0, ScrollDirection::Left);
        self.proceed()
    }

    fn proceed(&self) -> MotionStep {
        use MotionCommand as C;

        if !self.work.active {
            return if self.pending == 1 {
                self.emit(C::Cancel)
            } else {
                self.check_stop()
            };
        }
        const LEVELS: u8 = 5;
        let mut speed = self.speed;
        if self.subtile != 0 {
            if speed >= LEVELS {
                return (MotionWork::default(), C::Invalid);
            }
            if self.inertia > self.threshold {
                speed = (speed + 1).min(self.speed_end);
            }
        }
        let index = if self.shift != 0 { 3 } else { speed };
        if index >= LEVELS {
            (MotionWork::default(), C::Invalid)
        } else {
            self.emit(C::Probe { speed, index })
        }
    }

    fn check_stop(&self) -> MotionStep {
        self.emit(if self.inertia != 0 {
            MotionCommand::Stop
        } else {
            MotionCommand::Finish
        })
    }
}

#[cfg(test)]
mod motion_tests {
    use super::{MotionCommand as C, MotionFrame, MotionPhase as P, MotionWork};

    #[test]
    fn slide_reaches_begin_then_move_and_redraw() {
        let mut f = MotionFrame {
            success: 0x80,
            ..MotionFrame::default()
        };
        (f.work, _) = f.advance(P::Start);
        assert!(f.work.manual);
        assert_eq!(f.advance(P::Start).1, C::Locate);
        assert_eq!(f.advance(P::Locate).1, C::Follow);
        f.work.flags = 0x40;
        let (work, cmd) = f.advance(P::Follow);
        assert_eq!((work.flags, work.manual, work.active), (0x40, false, true));
        assert_eq!(cmd, C::Probe { speed: 0, index: 0 });
        f.work = work;
        assert_eq!(f.advance(P::Probe).1, C::NextReady);
        assert_eq!(f.advance(P::NextReady).1, C::ResetNext);
        assert_eq!(f.advance(P::ResetNext).1, C::Begin);
        f.pending = 0x80;
        assert_eq!(
            f.advance(P::ResetNext).1,
            C::Move {
                inertia: 1,
                restore: true
            }
        );
        f.inertia = 255;
        assert_eq!(
            f.advance(P::ResetNext).1,
            C::Move {
                inertia: 0,
                restore: false
            }
        );
        f.full = 0x80;
        assert_eq!(f.advance(P::Move).1, C::Redraw);
        f.success = 0;
        assert_eq!(f.advance(P::NextReady).1, C::End);
    }

    #[test]
    fn timer_and_mouse_disable_preserve_arrows_without_edges() {
        let mut f = MotionFrame {
            ignore: 3,
            left: 0x80,
            ..MotionFrame::default()
        };
        let (work, cmd) = f.advance(P::Start);
        assert_eq!(cmd, C::StartReady);
        f.work = work;
        assert_eq!(f.advance(P::StartReady).0.flags, 8);
        assert_eq!(f.advance(P::StartReady).1, C::Probe { speed: 0, index: 0 });
        f.mouse_disabled = 0x80;
        assert_eq!(f.advance(P::Start).0.flags, 8);
        f.success = 0x80;
        assert_eq!(f.advance(P::StartReady).1, C::ResetStart);
    }

    #[test]
    fn edges_use_signed_coordinates_and_promoted_dimensions() {
        let f = MotionFrame {
            mouse_x: -1,
            mouse_y: 254,
            width: 0,
            height: 255,
            ..MotionFrame::default()
        };
        let (work, cmd) = f.advance(P::ResetStart);
        assert_eq!(work.flags, 4 | 2);
        assert_eq!(cmd, C::Probe { speed: 0, index: 0 });
        let f = MotionFrame {
            width: u16::MAX,
            ..f
        };
        assert_eq!(f.advance(P::ResetStart).0.flags, 2);
    }

    #[test]
    fn cancellation_order_and_early_suppression() {
        let mut f = MotionFrame {
            pending: 1,
            inertia: 3,
            ..MotionFrame::default()
        };
        assert_eq!(f.advance(P::Probe).1, C::Cancel);
        f.pending = 0;
        assert_eq!(f.advance(P::Cancel).1, C::Stop);
        assert_eq!(f.advance(P::Stop).1, C::Finish);
        f.pending = 0x80;
        assert_eq!(f.advance(P::Probe).1, C::Stop);
        f.inertia = 0;
        assert_eq!(f.advance(P::Probe).1, C::Finish);
        f.ctrl = 0x80;
        f.work = MotionWork {
            flags: 8,
            manual: true,
            active: true,
        };
        let (work, cmd) = f.advance(P::Start);
        assert_eq!(cmd, C::End);
        assert_eq!((work.flags, work.manual, work.active), (0, false, false));
    }

    #[test]
    fn failed_follow_preserves_residual_flags_without_activating_motion() {
        let mut f = MotionFrame {
            work: MotionWork {
                flags: 0x40,
                manual: true,
                active: false,
            },
            mouse_disabled: 0x80,
            ..MotionFrame::default()
        };
        assert_eq!(f.advance(P::Locate).1, C::RestoreSpeed);
        assert_eq!(f.advance(P::Follow).1, C::Drop);
        let (work, cmd) = f.advance(P::Drop);
        assert_eq!((work.flags, work.active, cmd), (0x40, false, C::Finish));
        f.right = 0x80;
        let (work, cmd) = f.advance(P::Drop);
        assert_eq!(
            (work.flags, work.active, cmd),
            (0x44, true, C::Probe { speed: 0, index: 0 })
        );
    }

    #[test]
    fn speed_clamps_only_on_increment_and_shift_selects_steps() {
        let mut f = MotionFrame {
            subtile: 0x80,
            speed: 4,
            speed_end: 2,
            threshold: 254,
            inertia: 254,
            ..MotionFrame::default()
        };
        assert_eq!(f.proceed().1, C::Stop);
        f.work.active = true;
        assert_eq!(f.proceed().1, C::Probe { speed: 4, index: 4 });
        f.inertia = 255;
        assert_eq!(f.proceed().1, C::Probe { speed: 2, index: 2 });
        f.speed_end = 5;
        assert_eq!(f.proceed().1, C::Invalid);
        f.shift = 0x80;
        assert_eq!(f.proceed().1, C::Probe { speed: 5, index: 3 });
        f.speed = 5;
        assert_eq!(f.proceed().1, C::Invalid);
        f.subtile = 0;
        assert_eq!(f.proceed().1, C::Probe { speed: 5, index: 3 });
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CameraFrame {
    pub(crate) center: ScrollPoint,
    pub(crate) screen: ScrollPoint,
    pub(crate) half: ScrollPoint,
    pub(crate) tl: ScrollPoint,
    pub(crate) br: ScrollPoint,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CameraAngles {
    pub(crate) tl: f64,
    pub(crate) tr: f64,
    pub(crate) bl: f64,
    pub(crate) br: f64,
    pub(crate) quarter: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CameraChoice {
    pub(crate) corrections: [ScrollPoint; 4],
    pub(crate) count: u8,
    pub(crate) exits: u8,
    pub(crate) good: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CameraCommit {
    pub(crate) center: ScrollPoint,
    pub(crate) tl: ScrollPoint,
    pub(crate) br: ScrollPoint,
}

pub(crate) struct CameraViewport {
    pub(crate) start: ScrollPoint,
    pub(crate) end: ScrollPoint,
}

pub(crate) struct CameraLimits {
    pub(crate) origin: ScrollPoint,
    pub(crate) opposite: ScrollPoint,
    pub(crate) cursor: ScrollPoint,
    pub(crate) width: u16,
    pub(crate) height: u16,
}

const CAMERA_Y_OFFSET: i16 = 10;

fn camera_delta(a: ScrollPoint, b: ScrollPoint) -> ScrollPoint {
    ScrollPoint {
        x: a.x.wrapping_sub(b.x),
        y: a.y.wrapping_sub(b.y),
    }
}

fn camera_snap(point: ScrollPoint) -> ScrollPoint {
    fn axis(value: i16) -> i16 {
        ((i32::from(value) / 10) * 10 + 5) as i16
    }
    ScrollPoint {
        x: axis(point.x),
        y: axis(point.y),
    }
}

impl CameraViewport {
    fn half(&self) -> ScrollPoint {
        fn axis(start: i16, end: i16) -> i16 {
            ((i32::from(end) - i32::from(start)) / 2) as i16
        }
        ScrollPoint {
            x: axis(self.start.x, self.end.x),
            y: axis(self.start.y, self.end.y),
        }
    }
}

pub(crate) fn camera_geometry(
    requested: ScrollPoint,
    world: ScrollPoint,
    offset: ScrollPoint,
    viewport: CameraViewport,
) -> CameraFrame {
    let center = camera_snap(requested);
    let mut screen = scroll_to_screen(camera_delta(center, world)).wrapping_add(offset);
    screen.y = screen.y.wrapping_sub(CAMERA_Y_OFFSET);
    let half = viewport.half();
    CameraFrame {
        center,
        screen,
        half,
        tl: camera_delta(screen, half),
        br: screen.wrapping_add(half),
    }
}

pub(crate) fn camera_dialog_reject(
    dialog: u8,
    tl: ScrollPoint,
    br: ScrollPoint,
    size: ScrollPoint,
) -> bool {
    dialog == 1
        && (i32::from(br.x) - i32::from(tl.x) > i32::from(size.x)
            || i32::from(br.y) - i32::from(tl.y) > i32::from(size.y))
}

pub(crate) fn camera_limits(
    frame: CameraFrame,
    angles: CameraAngles,
    limits: CameraLimits,
    force: bool,
    editor: bool,
) -> CameraChoice {
    let mut outside = 0;
    for (angle, negative, above_quarter) in [
        (angles.tl, ScrollDirection::Left, ScrollDirection::Up),
        (angles.tr, ScrollDirection::Right, ScrollDirection::Up),
        (angles.bl, ScrollDirection::Left, ScrollDirection::Down),
        (angles.br, ScrollDirection::Right, ScrollDirection::Down),
    ] {
        if angle < 0.0 {
            outside |= negative as u8;
        } else if angle > angles.quarter {
            outside |= above_quarter as u8;
        }
    }

    if outside == 0 || editor {
        return CameraChoice {
            good: true,
            ..CameraChoice::default()
        };
    }

    let mut choice = CameraChoice::default();
    let CameraLimits {
        origin,
        opposite,
        cursor,
        width,
        height,
    } = limits;
    if force {
        choice.good = true;
        let CameraFrame { screen, half, .. } = frame;
        let corrections = [
            (
                ScrollDirection::Right,
                ScrollPoint {
                    x: opposite.x.wrapping_sub(half.x),
                    y: screen.y,
                },
            ),
            (
                ScrollDirection::Up,
                ScrollPoint {
                    x: screen.x,
                    y: origin.y.wrapping_add(half.y),
                },
            ),
            (
                ScrollDirection::Down,
                ScrollPoint {
                    x: screen.x,
                    y: opposite.y.wrapping_sub(half.y).wrapping_sub(50),
                },
            ),
            (
                ScrollDirection::Left,
                ScrollPoint {
                    x: origin.x.wrapping_add(half.x),
                    y: screen.y,
                },
            ),
        ];
        let active = corrections
            .into_iter()
            .filter(|(edge, _)| outside & (*edge as u8) != 0);
        for (slot, (_, correction)) in choice.corrections.iter_mut().zip(active) {
            *slot = correction;
            choice.count += 1;
        }
    } else {
        for (edge, at_boundary) in [
            (
                ScrollDirection::Right,
                i32::from(cursor.x) >= i32::from(width) - 1,
            ),
            (ScrollDirection::Up, cursor.y == 0),
            (
                ScrollDirection::Down,
                i32::from(cursor.y) >= i32::from(height) - 1,
            ),
            (ScrollDirection::Left, cursor.x == 0),
        ] {
            if at_boundary {
                choice.exits |= outside & (edge as u8);
            }
        }
    }
    choice
}

pub(crate) fn camera_correct(
    render: ScrollPoint,
    viewport: CameraViewport,
    step_x: u8,
    step_y: u8,
) -> ScrollPoint {
    fn axis(value: i16, half: i16, step: u8) -> i16 {
        let relative = i32::from(value.wrapping_sub(half));
        let step = i32::from(step);
        ((relative / step) * step + i32::from(half)) as i16
    }

    if step_x == 0 || step_y == 0 {
        return ScrollPoint::default();
    }
    let half = viewport.half();
    ScrollPoint {
        x: axis(render.x, half.x, step_x),
        y: axis(render.y.wrapping_add(CAMERA_Y_OFFSET), half.y, step_y),
    }
}

pub(crate) fn camera_commit(
    frame: CameraFrame,
    candidate: ScrollPoint,
    origin: ScrollPoint,
) -> CameraCommit {
    // Publish the original corners, even when corrections changed the candidate.
    CameraCommit {
        center: camera_snap(candidate),
        tl: camera_delta(frame.tl, origin),
        br: camera_delta(frame.br, origin),
    }
}

#[cfg(test)]
mod camera_tests {
    fn p(x: i16, y: i16) -> super::ScrollPoint {
        super::ScrollPoint { x, y }
    }

    fn viewport(start: super::ScrollPoint, end: super::ScrollPoint) -> super::CameraViewport {
        super::CameraViewport { start, end }
    }

    #[test]
    fn geometry_wraps_and_commit_snaps_again_without_moving_corners() {
        let frame = super::camera_geometry(
            p(-19, -9),
            p(i16::MAX, i16::MIN),
            p(i16::MIN, i16::MIN),
            viewport(p(i16::MIN, i16::MAX), p(i16::MAX, i16::MIN)),
        );
        assert_eq!(frame.center, p(-5, 5));
        assert_eq!(frame.screen, p(32750, 32759));
        assert_eq!(frame.half, p(32767, -32767));
        assert_eq!((frame.tl, frame.br), (p(-17, -10), p(-19, -8)));

        let origin = p(i16::MAX, i16::MIN);
        let commit = super::camera_commit(frame, frame.center, origin);
        assert_eq!(commit.center, p(5, 5));
        assert_eq!((commit.tl, commit.br), (p(32752, 32758), p(32750, 32760)));
        let corrected = super::camera_commit(frame, p(123, -24), origin);
        assert_eq!(corrected.center, p(125, -15));
        assert_eq!((corrected.tl, corrected.br), (commit.tl, commit.br));
    }

    #[test]
    fn dialog_requires_exact_one_and_a_strict_extent_overrun() {
        let tl = p(i16::MIN, -20);
        let br = p(i16::MAX, 0);
        let size = p(100, 20);
        assert!(super::camera_dialog_reject(1, tl, br, size));
        assert!(!super::camera_dialog_reject(0x80, tl, br, size));
        assert!(!super::camera_dialog_reject(
            1,
            tl,
            p(i16::MIN + 100, 0),
            size
        ));
        assert!(super::camera_dialog_reject(
            1,
            tl,
            p(i16::MIN + 100, 1),
            size
        ));
    }

    #[test]
    fn forced_edges_use_original_frame_in_legacy_order() {
        let frame = super::CameraFrame {
            screen: p(100, 200),
            half: p(20, 30),
            ..super::CameraFrame::default()
        };
        let quarter = 31_415_926_f64 / 20_000_000.0;
        let angles = super::CameraAngles {
            tl: -0.5,
            tr: quarter + 1e-8,
            bl: quarter + 1e-8,
            br: -0.5,
            quarter,
        };
        let limits = || super::CameraLimits {
            origin: p(i16::MAX, -300),
            opposite: p(i16::MIN, i16::MIN),
            cursor: p(0, 0),
            width: 1,
            height: 1,
        };
        let forced = super::camera_limits(frame, angles, limits(), true, false);
        assert!(forced.good);
        assert_eq!((forced.count, forced.exits), (4, 0));
        assert_eq!(
            forced.corrections,
            [p(32748, 200), p(100, -270), p(100, 32688), p(-32749, 200),]
        );
        let exits = super::camera_limits(frame, angles, limits(), false, false);
        assert_eq!((exits.good, exits.count, exits.exits), (false, 0, 15));
        let editor = super::camera_limits(frame, angles, limits(), true, true);
        assert_eq!((editor.good, editor.count, editor.exits), (true, 0, 0));
        assert_eq!(editor.corrections, [p(0, 0); 4]);

        let fallback = super::CameraAngles {
            tl: -0.0,
            br: quarter,
            ..angles
        };
        let choice = super::camera_limits(frame, fallback, limits(), true, false);
        assert_eq!(choice.count, 2);
        assert_eq!(
            choice.corrections,
            [p(100, -270), p(100, 32688), p(0, 0), p(0, 0)]
        );
        let boundary = super::CameraAngles {
            tr: quarter,
            bl: 0.0,
            ..fallback
        };
        assert!(super::camera_limits(frame, boundary, limits(), false, false).good);
    }

    #[test]
    fn dimensions_promote_before_subtracting_one() {
        let angles = super::CameraAngles {
            br: -1.0,
            bl: 2.0,
            quarter: 1.5,
            ..Default::default()
        };
        let exits = |width, height, cursor| {
            super::camera_limits(
                super::CameraFrame::default(),
                angles,
                super::CameraLimits {
                    origin: p(0, 0),
                    opposite: p(0, 0),
                    cursor,
                    width,
                    height,
                },
                false,
                false,
            )
            .exits
        };
        assert_eq!(exits(u16::MAX, u16::MAX, p(i16::MAX, i16::MAX)), 0);
        assert_eq!(exits(32768, 32768, p(i16::MAX, i16::MAX)), 6);
        assert_eq!(exits(0, 0, p(-1, -1)), 6);
        assert_eq!(exits(0, 0, p(-2, -2)), 0);
    }

    #[test]
    fn correction_truncates_signed_steps_after_narrowing() {
        let view = || viewport(p(1, 2), p(8, 13));
        assert_eq!(super::camera_correct(p(-9, -24), view(), 5, 6), p(-7, -13));
        assert_eq!(super::camera_correct(p(-9, -24), view(), 0, 6), p(0, 0));
        assert_eq!(super::camera_correct(p(-9, -24), view(), 5, 0), p(0, 0));
        assert_eq!(
            super::camera_correct(p(i16::MAX, i16::MAX), viewport(p(2, 0), p(0, 2)), 3, 7),
            p(-32767, -32759),
        );
    }
}

pub(crate) struct IsoView {
    pub(crate) viewport: CameraViewport,
    pub(crate) center: ScrollPoint,
    pub(crate) rows: i32,
    pub(crate) cols: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IsoMode {
    Plain,
    MouseInside,
    MouseOutside,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct IsoAliases {
    pub(crate) cells_share: bool,
    pub(crate) rest_x_shares_cell_y: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct IsoSample {
    pub(crate) world: ScrollPoint,
    pub(crate) cell: ScrollPoint,
    pub(crate) rest: ScrollPoint,
    pub(crate) center: ScrollPoint,
    pub(crate) grid: i32,
    pub(crate) valid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IsoCache {
    pub(crate) frame: u32,
    pub(crate) position: i32,
    pub(crate) valid: bool,
    pub(crate) hit: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum IsoOverlap {
    None,
    FirstY,
    SecondY,
}

const ISO_CELL_SIZE: i32 = 10;

pub(crate) fn iso_sample(
    view: IsoView,
    screen: ScrollPoint,
    mode: IsoMode,
    aliases: IsoAliases,
) -> IsoSample {
    if mode == IsoMode::MouseOutside {
        return IsoSample::default();
    }
    let mouse = mode == IsoMode::MouseInside;
    let mut delta = camera_delta(screen, view.viewport.half());
    if mouse {
        delta.y = delta.y.wrapping_add(10);
    }
    let world = view.center.wrapping_add(scroll_to_cell(delta));
    if mouse
        && (world.x < 0
            || world.y < 0
            || i64::from(world.x) >= i64::from(view.rows) * i64::from(ISO_CELL_SIZE)
            || i64::from(world.y) >= i64::from(view.cols) * i64::from(ISO_CELL_SIZE))
    {
        return IsoSample::default();
    }
    let x = i32::from(world.x) / ISO_CELL_SIZE;
    let y = i32::from(world.y) / ISO_CELL_SIZE;
    let rest_x_cell = if aliases.cells_share { y } else { x };
    let rest_x = (i32::from(world.x) - rest_x_cell * ISO_CELL_SIZE) as i16;
    let rest_y_cell = if aliases.rest_x_shares_cell_y {
        i32::from(rest_x)
    } else {
        y
    };
    let grid = if y < 0 || y >= view.rows || x < 0 || x >= view.cols {
        -1
    } else {
        y.wrapping_mul(view.cols).wrapping_add(x)
    };
    IsoSample {
        world,
        cell: ScrollPoint {
            x: x as i16,
            y: y as i16,
        },
        rest: ScrollPoint {
            x: rest_x,
            y: (i32::from(world.y) - rest_y_cell * ISO_CELL_SIZE) as i16,
        },
        center: ScrollPoint {
            x: (x * ISO_CELL_SIZE + ISO_CELL_SIZE / 2) as i16,
            y: (y * ISO_CELL_SIZE + ISO_CELL_SIZE / 2) as i16,
        },
        grid,
        valid: true,
    }
}

pub(crate) fn iso_map(
    view: IsoView,
    screen: ScrollPoint,
    inside: bool,
    frame: u32,
    old: u32,
    cached: i32,
    refresh: u32,
) -> IsoCache {
    if old == frame && refresh == 0 {
        return IsoCache {
            frame,
            position: cached,
            valid: cached != 0,
            hit: true,
        };
    }
    let mode = if inside {
        IsoMode::MouseInside
    } else {
        IsoMode::MouseOutside
    };
    let sample = iso_sample(view, screen, mode, IsoAliases::default());
    IsoCache {
        frame,
        position: sample.grid,
        valid: sample.valid,
        hit: false,
    }
}

pub(crate) fn iso_relative(
    cell: ScrollPoint,
    start: ScrollPoint,
    end: ScrollPoint,
    center: ScrollPoint,
    overlap: IsoOverlap,
) -> ScrollPoint {
    let projected = scroll_to_screen(camera_delta(cell, center));
    let mut viewport = CameraViewport { start, end };
    let x = projected.x.wrapping_add(viewport.half().x);
    match overlap {
        IsoOverlap::FirstY => viewport.start.y = x,
        IsoOverlap::SecondY => viewport.end.y = x,
        IsoOverlap::None => {}
    }
    ScrollPoint {
        x,
        y: projected.y.wrapping_add(viewport.half().y),
    }
}

pub(crate) fn iso_absolute(
    x: i32,
    y: i32,
    world: ScrollPoint,
    mut offset: ScrollPoint,
    mut origin: ScrollPoint,
    overlap: IsoOverlap,
) -> ScrollPoint {
    let distance = |cell: i32, center: i16| {
        (i64::from(cell) * i64::from(ISO_CELL_SIZE) - i64::from(center)) as i16
    };
    let projected = scroll_to_screen(ScrollPoint {
        x: distance(x, world.x),
        y: distance(y, world.y),
    });
    let x = projected.x.wrapping_add(offset.x).wrapping_sub(origin.x);
    match overlap {
        IsoOverlap::FirstY => offset.y = x,
        IsoOverlap::SecondY => origin.y = x,
        IsoOverlap::None => {}
    }
    ScrollPoint {
        x,
        y: projected.y.wrapping_add(offset.y).wrapping_sub(origin.y),
    }
}

pub(crate) fn iso_inverse(
    screen: ScrollPoint,
    world: ScrollPoint,
    offset: ScrollPoint,
    origin: ScrollPoint,
) -> (i32, i32) {
    let distance = camera_delta(screen, offset).wrapping_add(origin);
    let x = i32::from(distance.x);
    let twice_y = 2 * i32::from(distance.y);
    (
        (x + twice_y) / 4 + i32::from(world.x),
        (twice_y - x) / 4 + i32::from(world.y),
    )
}

#[cfg(test)]
mod iso_tests {
    use super::*;

    fn p(x: i16, y: i16) -> ScrollPoint {
        ScrollPoint { x, y }
    }

    fn view(center: ScrollPoint, rows: i32, cols: i32) -> IsoView {
        IsoView {
            viewport: CameraViewport {
                start: p(0, 0),
                end: p(0, 0),
            },
            center,
            rows,
            cols,
        }
    }

    #[test]
    fn repeated_frame_zero_and_cached_minus_one() {
        let map = |inside, old, cached, refresh| {
            iso_map(
                view(p(0, 0), 1, 1),
                p(0, 0),
                inside,
                0,
                old,
                cached,
                refresh,
            )
        };
        let fresh = map(true, 99999, 0, 0);
        let repeated = map(true, fresh.frame, fresh.position, 0);
        assert_eq!(
            fresh,
            IsoCache {
                frame: 0,
                position: 0,
                valid: true,
                hit: false
            }
        );
        assert_eq!(
            repeated,
            IsoCache {
                valid: false,
                hit: true,
                ..fresh
            }
        );
        assert_eq!(
            map(false, 0, -1, 0),
            IsoCache {
                position: -1,
                hit: true,
                ..fresh
            }
        );
        assert_eq!(map(true, 0, -1, 1), fresh);
        assert_eq!(
            map(false, 0, -1, 1),
            IsoCache {
                valid: false,
                ..fresh
            }
        );
    }

    #[test]
    fn mouse_bounds_are_swapped_but_grid_bounds_are_not() {
        let sample = |rows, cols, mode| {
            iso_sample(
                view(p(27, 3), rows, cols),
                p(0, -10),
                mode,
                IsoAliases::default(),
            )
        };
        let inside = sample(3, 1, IsoMode::MouseInside);
        assert!(inside.valid);
        assert_eq!(
            (inside.world, inside.cell, inside.center, inside.grid),
            (p(27, 3), p(2, 0), p(25, 5), -1)
        );
        assert_eq!(sample(1, 3, IsoMode::MouseInside), IsoSample::default());
        assert_eq!(sample(3, 1, IsoMode::MouseOutside), IsoSample::default());
        assert_eq!(sample(0, 0, IsoMode::Plain).world, p(23, -1));
        assert!(sample(0, 0, IsoMode::Plain).valid);
    }

    #[test]
    fn remainder_aliases_observe_store_order_and_narrowing() {
        let sample = |world, cells_share, rest_x_shares_cell_y| {
            iso_sample(
                view(world, 0, 0),
                p(0, 0),
                IsoMode::Plain,
                IsoAliases {
                    cells_share,
                    rest_x_shares_cell_y,
                },
            )
        };
        for (a, b, rest) in [
            (false, false, p(7, 3)),
            (true, false, p(-13, 3)),
            (false, true, p(7, -27)),
            (true, true, p(-13, 173)),
        ] {
            let result = sample(p(27, 43), a, b);
            assert_eq!((result.cell, result.rest), (p(2, 4), rest));
        }
        assert_eq!(
            sample(p(i16::MAX, i16::MIN), true, true).rest,
            p(-9, -32678)
        );
    }

    #[test]
    fn sample_wraps_offsets_center_and_grid() {
        let mut input = view(p(i16::MAX, 0), i32::MIN, i32::MAX);
        input.viewport = CameraViewport {
            start: p(i16::MIN, i16::MAX),
            end: p(i16::MAX, i16::MIN),
        };
        let sample = iso_sample(
            input,
            p(i16::MIN, -32766),
            IsoMode::Plain,
            IsoAliases::default(),
        );
        assert_eq!(sample.world, p(i16::MIN, 0));
        let large = view(p(i16::MAX, 32750), i32::MAX, i32::MAX);
        let sample = iso_sample(
            large,
            p(0, -10),
            IsoMode::MouseInside,
            IsoAliases::default(),
        );
        assert!(sample.valid);
        assert_eq!(sample.grid, i32::MIN + 1);
    }

    #[test]
    fn projections_observe_wrapped_x_store() {
        use IsoOverlap::{FirstY, None, SecondY};
        let relative = |overlap| {
            iso_relative(
                p(i16::MIN, 2),
                p(i16::MIN, -9),
                p(i16::MAX, 8),
                p(i16::MAX, 0),
                overlap,
            )
        };
        let absolute = |overlap| {
            iso_absolute(
                i32::MAX,
                i32::MIN,
                p(1, -2),
                p(i16::MAX, i16::MIN),
                p(-1, 1),
                overlap,
            )
        };
        assert_eq!(
            [relative(None), relative(FirstY), relative(SecondY)],
            [p(32765, 11), p(32765, -16375), p(32765, 16390)]
        );
        assert_eq!(
            [absolute(None), absolute(FirstY), absolute(SecondY)],
            [p(32742, 32758), p(32742, 32732), p(32742, 17)]
        );
    }

    #[test]
    fn inverse_has_no_bias_and_keeps_wide_results() {
        assert_eq!(iso_inverse(p(2, 0), p(0, 0), p(0, 0), p(0, 0)), (0, 0));
        assert_eq!(
            iso_inverse(
                p(i16::MIN, i16::MAX),
                p(i16::MIN, i16::MIN),
                p(1, -1),
                p(0, 0)
            ),
            (-40960, -57343),
        );
    }
}
