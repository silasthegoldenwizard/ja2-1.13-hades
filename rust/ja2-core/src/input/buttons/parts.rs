#![forbid(unsafe_code)]

use super::{pictures::GENERIC, DIRTY};

const SLOT_COUNT: i32 = 40;
const SLOT_MASK: u64 = (1_u64 << SLOT_COUNT) - 1;
const REQUIRED_NAMES: u8 = (1 << 1) | (1 << 3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceOp {
    LoadSkin,
    LoadIcon,
    UnloadSkin,
    UnloadIcon,
}

impl ResourceOp {
    pub fn from_raw(kind: u8) -> Option<Self> {
        match kind {
            0 => Some(Self::LoadSkin),
            1 => Some(Self::LoadIcon),
            2 => Some(Self::UnloadSkin),
            3 => Some(Self::UnloadIcon),
            _ => None,
        }
    }

    pub fn failure(self) -> i32 {
        match self {
            Self::LoadSkin | Self::LoadIcon => -1,
            Self::UnloadSkin | Self::UnloadIcon => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ResourceInput {
    pub occupied: u64,
    pub index: i16,
    pub names: u8,
    pub initialized: bool,
    pub closing: bool,
    pub valid: bool,
    pub referenced: bool,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Gray = 0,
    Off = 1,
    Hover = 2,
    On = 3,
    OnHover = 4,
    Background = 5,
    Fill = 6,
    LoadIcon = 7,
    UnloadSkin = 8,
    UnloadIcon = 9,
}

const SKIN_PIECES: [Action; 6] = [
    Action::Gray,
    Action::Off,
    Action::Hover,
    Action::On,
    Action::OnHover,
    Action::Background,
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Reply {
    pub step_x: i32,
    pub step_y: i32,
    pub ok: bool,
}

/// Runs synchronous requests. The host owns validation, publication, and rollback.
pub fn resource(
    op: ResourceOp,
    input: ResourceInput,
    mut visit: impl FnMut(Action, u16) -> Reply,
) -> i32 {
    match op {
        ResourceOp::LoadSkin | ResourceOp::LoadIcon => {
            let Some(slot) = free_slot(input) else {
                return op.failure();
            };
            let ok = match op {
                ResourceOp::LoadSkin => load_skin(input, &mut visit),
                _ => visit(Action::LoadIcon, 0).ok,
            };
            if ok {
                slot
            } else {
                op.failure()
            }
        }
        ResourceOp::UnloadSkin => unload(input, Action::UnloadSkin, &mut visit),
        ResourceOp::UnloadIcon => unload(input, Action::UnloadIcon, &mut visit),
    }
}

fn free_slot(input: ResourceInput) -> Option<i32> {
    let free = !input.occupied & SLOT_MASK;
    (input.initialized && !input.closing && free != 0).then(|| free.trailing_zeros() as i32)
}

fn load_skin(input: ResourceInput, visit: &mut impl FnMut(Action, u16) -> Reply) -> bool {
    let Ok(index) = u16::try_from(input.index) else {
        return false;
    };
    if input.names & REQUIRED_NAMES != REQUIRED_NAMES {
        return false;
    }
    for action in SKIN_PIECES {
        if input.names & (1_u8 << action as u8) == 0 {
            continue;
        }
        let background = action == Action::Background;
        let reply = visit(action, if background { index } else { 0 });
        if !reply.ok || (background && (reply.step_x <= 0 || reply.step_y <= 0)) {
            return false;
        }
    }
    visit(Action::Fill, 8).ok
}

fn is_slot(index: i32) -> bool {
    (0..SLOT_COUNT).contains(&index)
}

fn unload(
    input: ResourceInput,
    action: Action,
    visit: &mut impl FnMut(Action, u16) -> Reply,
) -> i32 {
    if !is_slot(i32::from(input.index)) || !input.valid || input.referenced {
        return 0;
    }
    i32::from(visit(action, input.index as u16).ok)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindOp {
    Create,
    Specify,
}

impl BindOp {
    pub fn from_raw(kind: u8) -> Option<Self> {
        match kind {
            0 => Some(Self::Create),
            1 => Some(Self::Specify),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconSource {
    #[default]
    None = 0,
    Detach = 1,
    Generic = 2,
    External = 3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IconPlan {
    pub flags: u32,
    pub icon: i32,
    pub frame: i16,
    pub x: i8,
    pub y: i8,
    pub source: IconSource,
    pub attach: bool,
    pub shift: bool,
}

/// Plans a binding without validating handles or changing host state.
pub fn bind_icon(op: Option<BindOp>, flags: u32, icon: i32, frame: i32, x: i8, y: i8) -> IconPlan {
    let reject = IconPlan {
        flags,
        ..IconPlan::default()
    };
    match op {
        Some(BindOp::Create) => match i16::try_from(frame) {
            Ok(frame) if frame >= 0 && is_slot(icon) => IconPlan {
                icon,
                frame,
                source: IconSource::Generic,
                attach: true,
                ..reject
            },
            _ => reject,
        },
        Some(BindOp::Specify) => specify_icon(reject, icon, frame, x, y),
        None => reject,
    }
}

fn specify_icon(reject: IconPlan, icon: i32, frame: i32, x: i8, y: i8) -> IconPlan {
    if icon == -1 {
        return IconPlan {
            flags: reject.flags | DIRTY,
            icon: -1,
            frame: -1,
            source: IconSource::Detach,
            ..reject
        };
    }

    let generic = reject.flags & GENERIC != 0;
    if icon < 0 || (generic && !is_slot(icon)) {
        return reject;
    }
    let Ok(frame) = u16::try_from(frame) else {
        return reject;
    };
    let lookup = IconPlan {
        icon,
        source: if generic {
            IconSource::Generic
        } else {
            IconSource::External
        },
        ..reject
    };
    // Even an oversized unsigned frame requires the host lookup before failure.
    let Ok(frame) = i16::try_from(frame) else {
        return lookup;
    };
    IconPlan {
        flags: lookup.flags | DIRTY,
        frame,
        x,
        y,
        attach: true,
        shift: true,
        ..lookup
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: Reply = Reply {
        step_x: 1,
        step_y: 1,
        ok: true,
    };

    fn ready() -> ResourceInput {
        ResourceInput {
            initialized: true,
            ..ResourceInput::default()
        }
    }

    #[test]
    fn skin_stops_at_each_failed_callback() {
        let expected = [
            (Action::Gray, 0),
            (Action::Off, 0),
            (Action::Hover, 0),
            (Action::On, 0),
            (Action::OnHover, 0),
            (Action::Background, i16::MAX as u16),
            (Action::Fill, 8),
        ];
        let input = ResourceInput {
            occupied: !(1 << 39),
            index: i16::MAX,
            names: u8::MAX,
            ..ready()
        };
        for fail_at in 0..=expected.len() {
            let mut calls = 0;
            let result = resource(ResourceOp::LoadSkin, input, |action, frame| {
                assert_eq!((action, frame), expected[calls]);
                let ok = calls != fail_at;
                calls += 1;
                Reply { ok, ..OK }
            });
            assert_eq!(calls, (fail_at + 1).min(expected.len()));
            assert_eq!(result, if fail_at == expected.len() { 39 } else { -1 });
        }
    }

    #[test]
    fn skin_masks_and_signed_limits() {
        let input = ResourceInput {
            occupied: !SLOT_MASK | 0b1011,
            names: 0b1100_1010,
            ..ready()
        };
        let expected = [(Action::Off, 0), (Action::On, 0), (Action::Fill, 8)];
        let mut calls = 0;
        assert_eq!(
            resource(ResourceOp::LoadSkin, input, |action, frame| {
                assert_eq!((action, frame), expected[calls]);
                calls += 1;
                Reply {
                    step_x: i32::MIN,
                    step_y: 0,
                    ..OK
                }
            }),
            2
        );
        assert_eq!(calls, expected.len());

        for rejected in [
            ResourceInput { index: -1, ..input },
            ResourceInput {
                index: i16::MIN,
                ..input
            },
            ResourceInput {
                names: 0b1100_0010,
                ..input
            },
            ResourceInput {
                names: 0b1100_1000,
                ..input
            },
        ] {
            assert_eq!(
                resource(ResourceOp::LoadSkin, rejected, |_, _| unreachable!()),
                -1
            );
        }

        for (step_x, step_y, ok) in [
            (i32::MIN, 1, false),
            (1, i32::MIN, false),
            (0, 1, false),
            (1, 0, false),
            (i32::MAX, i32::MAX, true),
        ] {
            let mut calls = 0;
            let result = resource(
                ResourceOp::LoadSkin,
                ResourceInput {
                    names: input.names | (1 << 5),
                    ..input
                },
                |action, frame| {
                    calls += 1;
                    match calls {
                        1 => assert_eq!((action, frame), (Action::Off, 0)),
                        2 => assert_eq!((action, frame), (Action::On, 0)),
                        3 => assert_eq!((action, frame), (Action::Background, 0)),
                        4 => assert_eq!((action, frame), (Action::Fill, 8)),
                        _ => unreachable!(),
                    }
                    Reply {
                        step_x,
                        step_y,
                        ..OK
                    }
                },
            );
            assert_eq!(calls, if ok { 4 } else { 3 });
            assert_eq!(result, if ok { 2 } else { -1 });
        }
    }

    #[test]
    fn load_preconditions_and_icon_reply() {
        let input = ResourceInput {
            occupied: !SLOT_MASK,
            index: i16::MIN,
            names: u8::MAX,
            ..ready()
        };
        for op in [ResourceOp::LoadSkin, ResourceOp::LoadIcon] {
            for rejected in [
                ResourceInput {
                    occupied: SLOT_MASK,
                    ..input
                },
                ResourceInput {
                    closing: true,
                    ..input
                },
                ResourceInput {
                    initialized: false,
                    ..input
                },
            ] {
                let rejected = ResourceInput {
                    index: 0,
                    ..rejected
                };
                assert_eq!(resource(op, rejected, |_, _| unreachable!()), -1);
            }
        }
        for ok in [false, true] {
            let mut calls = 0;
            assert_eq!(
                resource(ResourceOp::LoadIcon, input, |action, frame| {
                    assert_eq!((action, frame), (Action::LoadIcon, 0));
                    calls += 1;
                    Reply {
                        ok,
                        ..Reply::default()
                    }
                }),
                if ok { 0 } else { -1 }
            );
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn unload_validates_slot_and_normalizes_reply() {
        let input = ResourceInput {
            index: 39,
            valid: true,
            closing: true,
            occupied: u64::MAX,
            names: u8::MAX,
            ..ResourceInput::default()
        };
        for (op, expected) in [
            (ResourceOp::UnloadSkin, Action::UnloadSkin),
            (ResourceOp::UnloadIcon, Action::UnloadIcon),
        ] {
            for ok in [false, true] {
                for index in [0, 39] {
                    let mut calls = 0;
                    assert_eq!(
                        resource(op, ResourceInput { index, ..input }, |action, slot| {
                            assert_eq!((action, slot), (expected, index as u16));
                            calls += 1;
                            Reply { ok, ..OK }
                        }),
                        i32::from(ok)
                    );
                    assert_eq!(calls, 1);
                }
            }
            for index in [i16::MIN, -1, 40, i16::MAX] {
                assert_eq!(
                    resource(op, ResourceInput { index, ..input }, |_, _| unreachable!()),
                    0
                );
            }
            for rejected in [
                ResourceInput {
                    valid: false,
                    ..input
                },
                ResourceInput {
                    referenced: true,
                    ..input
                },
            ] {
                assert_eq!(resource(op, rejected, |_, _| unreachable!()), 0);
            }
        }
    }
}
