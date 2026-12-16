use super::Ja2InputClip;
use ja2_core::input::coords as logic;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2InputWindow {
    pub id: u32,
    pub bound: u32,
    pub width: i32,
    pub height: i32,
    pub window_width: i32,
    pub window_height: i32,
}

#[repr(C)]
#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub struct Ja2InputWindowPlan {
    pub x: f64,
    pub y: f64,
    pub center_x: i16,
    pub center_y: i16,
    pub status: u32,
}

/// After native info succeeds: 0 initialize, 1 move, 2 read clip, 3 simulate.
/// Status: 0 rejected, 1 proceed, 2 already attached. Pre-call guards stay in C++.
#[no_mangle]
pub extern "C" fn ja2_input_window(
    kind: u8,
    info: Ja2InputWindow,
    active: u8,
    terminal: u8,
    x: u32,
    y: u32,
) -> Ja2InputWindowPlan {
    let op = match kind {
        0 => logic::WindowOp::Initialize {
            active: active != 0,
            terminal: terminal != 0,
        },
        1 => logic::WindowOp::Move,
        2 => logic::WindowOp::ReadClip,
        3 => logic::WindowOp::Simulate { x, y },
        _ => return Ja2InputWindowPlan::default(),
    };
    let info = logic::Window {
        id: info.id,
        bound: info.bound,
        width: info.width,
        height: info.height,
        window_width: info.window_width,
        window_height: info.window_height,
    };
    match logic::window(op, info) {
        Some(logic::WindowPlan::Attach { center_x, center_y }) => Ja2InputWindowPlan {
            center_x,
            center_y,
            status: 1,
            ..Default::default()
        },
        Some(logic::WindowPlan::AlreadyAttached) => Ja2InputWindowPlan {
            status: 2,
            ..Default::default()
        },
        Some(logic::WindowPlan::Ready) => Ja2InputWindowPlan {
            status: 1,
            ..Default::default()
        },
        Some(logic::WindowPlan::Warp { x, y }) => Ja2InputWindowPlan {
            x,
            y,
            status: 1,
            ..Default::default()
        },
        None => Ja2InputWindowPlan::default(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[repr(C)]
#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub struct Ja2WindowProjection {
    pub x: f64,
    pub y: f64,
    pub right: f64,
    pub bottom: f64,
    pub ok: u32,
    pub reserved: u32,
}

/// Before viewport conversion: 0 raw point, 1 clamped point, 2 exclusive clip corners.
#[no_mangle]
pub extern "C" fn ja2_input_project(
    kind: u8,
    rect: Ja2WindowRect,
    x: f64,
    y: f64,
) -> Ja2WindowProjection {
    let op = match kind {
        0 => logic::ProjectOp::Raw,
        1 => logic::ProjectOp::Clamp,
        2 => logic::ProjectOp::ClipCorners,
        _ => return Ja2WindowProjection::default(),
    };
    let rect = logic::Rect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    };
    match logic::project(op, rect, x, y) {
        Some(p) => Ja2WindowProjection {
            x: p.x,
            y: p.y,
            right: p.right,
            bottom: p.bottom,
            ok: 1,
            reserved: 0,
        },
        None => Ja2WindowProjection::default(),
    }
}

#[repr(C)]
pub struct Ja2LogicalCoords {
    pub clip: Ja2InputClip,
    pub ok: u32,
}

/// After viewport conversion: 0 point, 1 clip corners.
#[no_mangle]
pub extern "C" fn ja2_input_logical(
    kind: u8,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
) -> Ja2LogicalCoords {
    let op = match kind {
        0 => Some(logic::LogicalOp::Point),
        1 => Some(logic::LogicalOp::Clip),
        _ => None,
    };
    match op.and_then(|op| logic::logical(op, left, top, right, bottom)) {
        Some(p) => Ja2LogicalCoords {
            clip: Ja2InputClip {
                left: p.left,
                top: p.top,
                right: p.right,
                bottom: p.bottom,
            },
            ok: 1,
        },
        None => Ja2LogicalCoords {
            clip: Ja2InputClip {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            ok: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(
            (size_of::<Ja2InputWindow>(), align_of::<Ja2InputWindow>()),
            (24, 4)
        );
        assert_eq!(offset_of!(Ja2InputWindow, window_width), 16);
        assert_eq!(
            (
                size_of::<Ja2InputWindowPlan>(),
                align_of::<Ja2InputWindowPlan>()
            ),
            (24, 8)
        );
        assert_eq!(offset_of!(Ja2InputWindowPlan, center_x), 16);
        assert_eq!(offset_of!(Ja2InputWindowPlan, center_y), 18);
        assert_eq!(offset_of!(Ja2InputWindowPlan, status), 20);
        assert_eq!(
            (size_of::<Ja2WindowRect>(), align_of::<Ja2WindowRect>()),
            (16, 4)
        );
        assert_eq!(
            (
                size_of::<Ja2WindowProjection>(),
                align_of::<Ja2WindowProjection>()
            ),
            (40, 8)
        );
        assert_eq!(offset_of!(Ja2WindowProjection, right), 16);
        assert_eq!(offset_of!(Ja2WindowProjection, bottom), 24);
        assert_eq!(offset_of!(Ja2WindowProjection, ok), 32);
        assert_eq!(offset_of!(Ja2WindowProjection, reserved), 36);
        assert_eq!(
            (
                size_of::<Ja2LogicalCoords>(),
                align_of::<Ja2LogicalCoords>()
            ),
            (20, 4)
        );
        assert_eq!(offset_of!(Ja2LogicalCoords, ok), 16);
    }

    #[test]
    fn window_calls() {
        let info = Ja2InputWindow {
            id: 4,
            bound: 4,
            width: 32768,
            height: 3,
            window_width: 1,
            window_height: 1,
        };
        assert_eq!(
            ja2_input_window(0, Ja2InputWindow { bound: 0, ..info }, 0, 9, 0, 0),
            Ja2InputWindowPlan {
                center_x: 16384,
                center_y: 1,
                status: 1,
                ..Default::default()
            }
        );
        assert_eq!(
            ja2_input_window(0, info, 7, 0, 0, 0),
            Ja2InputWindowPlan {
                status: 2,
                ..Default::default()
            }
        );
        for kind in [1, 2] {
            assert_eq!(
                ja2_input_window(kind, info, 0, 9, 0, 0),
                Ja2InputWindowPlan {
                    status: 1,
                    ..Default::default()
                }
            );
        }
        let warp = Ja2InputWindow {
            width: -1,
            window_height: 0,
            ..info
        };
        assert_eq!(
            ja2_input_window(3, warp, 0, 9, u32::MAX - 1, 2),
            Ja2InputWindowPlan {
                x: 4_294_967_294.5,
                y: 2.5,
                status: 1,
                ..Default::default()
            }
        );
        for rejected in [
            ja2_input_window(0, info, 7, 9, 0, 0),
            ja2_input_window(3, warp, 0, 0, u32::MAX, 2),
            ja2_input_window(255, info, 0, 0, 0, 0),
        ] {
            assert_eq!(rejected, Ja2InputWindowPlan::default());
            assert_eq!((rejected.x.to_bits(), rejected.y.to_bits()), (0, 0));
        }
    }

    #[test]
    fn projection_calls() {
        let rect = Ja2WindowRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        for kind in [0, 1] {
            let p = ja2_input_project(kind, rect, -0.0, 0.0);
            assert_eq!((p.x.to_bits(), p.y.to_bits()), (1_u64 << 63, 0));
            assert_eq!(
                (p.right.to_bits(), p.bottom.to_bits(), p.ok, p.reserved),
                (0, 0, 1, 0)
            );
        }
        let reverse = Ja2WindowRect {
            x: -3,
            y: 5,
            width: 0,
            height: -2,
        };
        assert_eq!(
            ja2_input_project(2, reverse, f64::INFINITY, f64::NAN),
            Ja2WindowProjection {
                x: -3.0,
                y: 5.0,
                right: -3.0,
                bottom: 3.0,
                ok: 1,
                reserved: 0
            }
        );
        for p in [
            ja2_input_project(0, rect, f64::NAN, 0.0),
            ja2_input_project(
                1,
                Ja2WindowRect {
                    x: i32::MAX,
                    ..rect
                },
                0.0,
                0.0,
            ),
            ja2_input_project(3, rect, 0.0, 0.0),
        ] {
            assert_eq!(
                (
                    p.x.to_bits(),
                    p.y.to_bits(),
                    p.right.to_bits(),
                    p.bottom.to_bits(),
                    p.ok,
                    p.reserved
                ),
                (0, 0, 0, 0, 0, 0)
            );
        }
    }

    #[test]
    fn logical_calls() {
        let fields =
            |p: Ja2LogicalCoords| (p.clip.left, p.clip.top, p.clip.right, p.clip.bottom, p.ok);
        assert_eq!(
            fields(ja2_input_logical(
                0,
                -0.25,
                f64::MAX,
                f64::NAN,
                f64::INFINITY
            )),
            (-1, 32767, 0, 0, 1)
        );
        let max = f64::from(i32::MAX);
        let min = f64::from(i32::MIN);
        assert_eq!(
            fields(ja2_input_logical(1, max + 0.5, -0.5, min - 0.5, -1.5)),
            (i32::MAX, -1, i32::MIN, -1, 1)
        );
        for p in [
            ja2_input_logical(0, f64::NEG_INFINITY, 0.0, 0.0, 0.0),
            ja2_input_logical(1, 0.0, 0.0, max + 0.5, 0.0),
            ja2_input_logical(2, 0.0, 0.0, 0.0, 0.0),
        ] {
            assert_eq!(fields(p), (0, 0, 0, 0, 0));
        }
    }
}
