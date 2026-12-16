#[derive(Clone, Copy)]
pub struct Window {
    pub id: u32,
    pub bound: u32,
    pub width: i32,
    pub height: i32,
    pub window_width: i32,
    pub window_height: i32,
}

pub enum WindowOp {
    Initialize { active: bool, terminal: bool },
    Move,
    ReadClip,
    Simulate { x: u32, y: u32 },
}

#[derive(Debug, PartialEq)]
pub enum WindowPlan {
    Attach { center_x: i16, center_y: i16 },
    AlreadyAttached,
    Ready,
    Warp { x: f64, y: f64 },
}

pub fn window(op: WindowOp, info: Window) -> Option<WindowPlan> {
    let bound = info.id == info.bound;
    match op {
        WindowOp::Initialize { active, terminal } => {
            if !(1..=32768).contains(&info.width) || !(1..=32768).contains(&info.height) {
                return None;
            }
            if active {
                (bound && !terminal).then_some(WindowPlan::AlreadyAttached)
            } else {
                Some(WindowPlan::Attach {
                    center_x: (info.width / 2) as i16,
                    center_y: (info.height / 2) as i16,
                })
            }
        }
        WindowOp::Move | WindowOp::ReadClip => {
            (bound && info.window_width > 0 && info.window_height > 0).then_some(WindowPlan::Ready)
        }
        WindowOp::Simulate { x, y } => {
            // Match C++ conversion to uint32_t, including negative dimensions.
            if !bound || x >= info.width as u32 || y >= info.height as u32 {
                return None;
            }
            Some(WindowPlan::Warp {
                x: f64::from(x) + 0.5,
                y: f64::from(y) + 0.5,
            })
        }
    }
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub enum ProjectOp {
    Raw,
    Clamp,
    ClipCorners,
}

#[derive(Debug, PartialEq)]
pub struct Projection {
    pub x: f64,
    pub y: f64,
    pub right: f64,
    pub bottom: f64,
}

pub fn project(op: ProjectOp, rect: Rect, x: f64, y: f64) -> Option<Projection> {
    let point = |x, y| Projection {
        x,
        y,
        right: 0.0,
        bottom: 0.0,
    };
    match op {
        ProjectOp::Raw => (x.is_finite() && y.is_finite()).then_some(point(x, y)),
        ProjectOp::Clamp => {
            if !x.is_finite() || !y.is_finite() || rect.width <= 0 || rect.height <= 0 {
                return None;
            }
            let right = rect.x.checked_add(rect.width)?;
            let bottom = rect.y.checked_add(rect.height)?;
            // Positive extents make the subtraction safe and order the bounds.
            // clamp returns the input on equality, including negative zero.
            Some(point(
                x.clamp(f64::from(rect.x), f64::from(right - 1)),
                y.clamp(f64::from(rect.y), f64::from(bottom - 1)),
            ))
        }
        ProjectOp::ClipCorners => Some(Projection {
            x: f64::from(rect.x),
            y: f64::from(rect.y),
            right: f64::from(rect.x.checked_add(rect.width)?),
            bottom: f64::from(rect.y.checked_add(rect.height)?),
        }),
    }
}

pub enum LogicalOp {
    Point,
    Clip,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LogicalCoords {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub fn logical(
    op: LogicalOp,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
) -> Option<LogicalCoords> {
    fn point_axis(value: f64) -> i32 {
        value
            .floor()
            .clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i32
    }

    fn rounded_i32(value: f64) -> Option<i32> {
        // The range check also rejects NaN and infinities.
        if (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) {
            Some(value as i32)
        } else {
            None
        }
    }

    match op {
        LogicalOp::Point => {
            if !left.is_finite() || !top.is_finite() {
                return None;
            }
            Some(LogicalCoords {
                left: point_axis(left),
                top: point_axis(top),
                right: 0,
                bottom: 0,
            })
        }
        LogicalOp::Clip => Some(LogicalCoords {
            left: rounded_i32(left.floor())?,
            top: rounded_i32(top.floor())?,
            right: rounded_i32(right.ceil())?,
            bottom: rounded_i32(bottom.ceil())?,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialization_validates_dimensions_even_when_attached() {
        let info = Window {
            id: 9,
            bound: 9,
            width: 32768,
            height: 1,
            window_width: 0,
            window_height: -1,
        };
        let init = |active, terminal, info| window(WindowOp::Initialize { active, terminal }, info);
        assert_eq!(init(true, false, info), Some(WindowPlan::AlreadyAttached));
        assert_eq!(init(true, true, info), None);
        let other = Window { bound: 8, ..info };
        assert_eq!(init(true, false, other), None);
        assert_eq!(
            init(false, true, other),
            Some(WindowPlan::Attach {
                center_x: 16384,
                center_y: 0
            })
        );
        for invalid in [i32::MIN, 0, 32769, i32::MAX] {
            assert_eq!(
                init(
                    true,
                    false,
                    Window {
                        width: invalid,
                        ..info
                    }
                ),
                None
            );
            assert_eq!(
                init(
                    false,
                    false,
                    Window {
                        height: invalid,
                        ..info
                    }
                ),
                None
            );
        }
    }

    #[test]
    fn window_checks_depend_on_the_operation() {
        let info = Window {
            id: 1,
            bound: 1,
            width: -1,
            height: i32::MIN,
            window_width: 1,
            window_height: 1,
        };
        for op in [WindowOp::Move, WindowOp::ReadClip] {
            assert_eq!(window(op, info), Some(WindowPlan::Ready));
        }
        assert_eq!(
            window(
                WindowOp::Move,
                Window {
                    window_width: 0,
                    ..info
                }
            ),
            None
        );
        assert_eq!(
            window(
                WindowOp::ReadClip,
                Window {
                    window_height: -1,
                    ..info
                }
            ),
            None
        );
        assert_eq!(window(WindowOp::Move, Window { id: 2, ..info }), None);

        let warp = |x, y, info| window(WindowOp::Simulate { x, y }, info);
        assert_eq!(
            warp(
                u32::MAX - 1,
                2_147_483_647,
                Window {
                    window_width: -1,
                    window_height: 0,
                    ..info
                }
            ),
            Some(WindowPlan::Warp {
                x: 4_294_967_294.5,
                y: 2_147_483_647.5
            })
        );
        assert_eq!(warp(u32::MAX, 0, info), None);
        assert_eq!(warp(0, 2_147_483_648, info), None);
        assert_eq!(warp(0, 0, Window { width: 0, ..info }), None);
        assert_eq!(warp(0, 0, Window { id: 2, ..info }), None);
    }

    #[test]
    fn projection_preserves_zero_at_equal_bounds() {
        let rect = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let bits = |p: Projection| (p.x.to_bits(), p.y.to_bits());
        for op in [ProjectOp::Raw, ProjectOp::Clamp] {
            assert_eq!(
                project(op, rect, -0.0, 0.0).map(bits),
                Some((1_u64 << 63, 0))
            );
        }
        assert_eq!(
            project(ProjectOp::Clamp, rect, -f64::from_bits(1), 1.0).map(bits),
            Some((0, 0))
        );
        let invalid = Rect {
            x: i32::MAX,
            width: 2,
            ..rect
        };
        assert_eq!(
            project(ProjectOp::Raw, invalid, -0.25, 1.5).map(bits),
            Some(((-0.25_f64).to_bits(), 1.5_f64.to_bits()))
        );
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(project(ProjectOp::Raw, rect, value, 0.0), None);
            assert_eq!(project(ProjectOp::Clamp, rect, 0.0, value), None);
        }
    }

    #[test]
    fn projection_checks_exclusive_sums_before_clamping() {
        let rect = Rect {
            x: i32::MAX,
            y: i32::MIN,
            width: 1,
            height: 1,
        };
        assert_eq!(project(ProjectOp::Clamp, rect, 0.0, 0.0), None);
        assert_eq!(project(ProjectOp::ClipCorners, rect, 0.0, 0.0), None);
        let edge = Rect {
            x: i32::MAX - 1,
            ..rect
        };
        assert_eq!(
            project(ProjectOp::Clamp, edge, f64::MAX, -f64::MAX),
            Some(Projection {
                x: f64::from(i32::MAX - 1),
                y: f64::from(i32::MIN),
                right: 0.0,
                bottom: 0.0,
            })
        );
        let reverse = Rect {
            x: 3,
            y: -4,
            width: -2,
            height: 0,
        };
        assert_eq!(
            project(ProjectOp::ClipCorners, reverse, f64::NAN, f64::INFINITY),
            Some(Projection {
                x: 3.0,
                y: -4.0,
                right: 1.0,
                bottom: -4.0
            })
        );
        assert_eq!(project(ProjectOp::Clamp, reverse, 0.0, 0.0), None);
        let underflow = Rect {
            x: 0,
            y: i32::MIN,
            width: 0,
            height: -1,
        };
        assert_eq!(project(ProjectOp::ClipCorners, underflow, 0.0, 0.0), None);
    }

    #[test]
    fn logical_rounds_before_range_handling() {
        assert_eq!(
            logical(
                LogicalOp::Point,
                -0.25,
                -f64::from_bits(1),
                f64::NAN,
                f64::INFINITY
            ),
            Some(LogicalCoords {
                left: -1,
                top: -1,
                right: 0,
                bottom: 0
            })
        );
        assert_eq!(
            logical(LogicalOp::Point, -f64::MAX, f64::MAX, 0.0, 0.0),
            Some(LogicalCoords {
                left: -32768,
                top: 32767,
                right: 0,
                bottom: 0
            })
        );
        let min = f64::from(i32::MIN);
        let max = f64::from(i32::MAX);
        assert_eq!(
            logical(LogicalOp::Clip, max + 0.75, -0.25, min - 0.75, 0.25),
            Some(LogicalCoords {
                left: i32::MAX,
                top: -1,
                right: i32::MIN,
                bottom: 1
            })
        );
        assert_eq!(logical(LogicalOp::Clip, min - 0.25, 0.0, 0.0, 0.0), None);
        assert_eq!(logical(LogicalOp::Clip, 0.0, 0.0, 0.0, max + 0.25), None);
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(logical(LogicalOp::Point, 0.0, value, 0.0, 0.0), None);
            assert_eq!(logical(LogicalOp::Clip, 0.0, 0.0, value, 0.0), None);
        }
    }
}
