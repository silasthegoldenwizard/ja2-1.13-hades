use super::{set_on, State, CLICKED_ON, DIRTY, ENABLED};

const DELETION_PENDING: u32 = 0x100;
const FORCE_UNDIRTY: u32 = 0x4000;
const MOVE_CALLBACK: u32 = 0x10;
const CLICK_CALLBACK: u32 = 0x8;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ControlOp {
    Enable,
    Disable,
    Hide,
    Show,
    Remove,
    NoChange,
}

pub enum RegionAction {
    None,
    Enable,
    Disable,
    Remove,
}

pub struct ControlResult {
    pub state: State,
    pub hidden: bool,
    pub was_enabled: bool,
    pub clear_anchor: bool,
    pub clear_previous: bool,
    pub region: RegionAction,
}

pub fn control(
    mut state: State,
    mut hidden: bool,
    anchored: bool,
    previous: bool,
    anchor_on: bool,
    op: ControlOp,
) -> ControlResult {
    let was_enabled = state.flags & ENABLED != 0;
    let clear = matches!(op, ControlOp::Disable | ControlOp::Hide | ControlOp::Remove);
    let region = match op {
        ControlOp::Enable => {
            state.flags |= ENABLED | DIRTY;
            RegionAction::None
        }
        ControlOp::Disable | ControlOp::Hide => {
            if anchored {
                state.flags = set_on(state.flags, anchor_on);
            }
            if state.pressed {
                state.flags = set_on(state.flags, state.prepress);
            }
            state.pressed = false;
            if op == ControlOp::Disable {
                if state.active != 0 {
                    state.flags = set_on(state.flags, state.old != 0);
                }
                state.flags = (state.flags & !ENABLED) | DIRTY;
            }
            state.active = 0;
            if op == ControlOp::Hide {
                hidden = true;
                RegionAction::Disable
            } else {
                RegionAction::None
            }
        }
        ControlOp::Show => {
            hidden = false;
            state.flags |= DIRTY;
            RegionAction::Enable
        }
        ControlOp::Remove => {
            state.flags |= DELETION_PENDING;
            RegionAction::Remove
        }
        ControlOp::NoChange => RegionAction::None,
    };
    ControlResult {
        state,
        hidden,
        was_enabled,
        clear_anchor: clear && anchored,
        clear_previous: clear && previous,
        region,
    }
}

pub enum PaintOp {
    MarkDirty,
    ClearDirty,
    ForceUndirty,
    Prepare,
    DrawSucceeded,
    NoChange,
}

pub struct PaintResult {
    pub flags: u32,
    pub previous: u32,
    pub draw: bool,
}

pub fn paint(mut flags: u32, mut previous: u32, op: PaintOp) -> PaintResult {
    let mut draw = false;
    match op {
        PaintOp::MarkDirty => flags |= DIRTY,
        PaintOp::ClearDirty => flags &= !DIRTY,
        PaintOp::ForceUndirty => flags |= FORCE_UNDIRTY,
        PaintOp::Prepare => {
            if flags & FORCE_UNDIRTY != 0 {
                flags &= !(FORCE_UNDIRTY | DIRTY);
            } else {
                draw = (flags ^ previous) & (ENABLED | CLICKED_ON) != 0 || flags & DIRTY != 0;
            }
        }
        PaintOp::DrawSucceeded => {
            previous = flags;
            flags &= !DIRTY;
        }
        PaintOp::NoChange => {}
    }
    PaintResult {
        flags,
        previous,
        draw,
    }
}

pub struct Placement {
    pub flags: u32,
    pub right: u16,
    pub bottom: u16,
}

pub fn place(
    (x, y): (i16, i16),
    (width, height): (u32, u32),
    priority: i16,
    kind: u32,
    movement: bool,
    click: bool,
) -> Option<Placement> {
    if x < 0 || y < 0 || !(-1..=127).contains(&priority) {
        return None;
    }
    let (x, y) = (x as u32, y as u32);
    let max = i16::MAX as u32;
    if width > max - x || height > max - y {
        return None;
    }
    let mut flags = kind | ENABLED | DIRTY;
    if movement {
        flags |= MOVE_CALLBACK;
    }
    if click {
        flags |= CLICK_CALLBACK;
    }
    Some(Placement {
        flags,
        right: (x + width) as u16,
        bottom: (y + height) as u16,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_order_and_repeat() {
        let state = State {
            flags: ENABLED | 0x8000_0000,
            old: 0x80,
            active: 0xfe,
            pressed: true,
            prepress: false,
        };
        let hidden = control(state, false, true, true, true, ControlOp::Hide);
        assert_eq!(hidden.state.flags, state.flags | DIRTY);
        assert_eq!((hidden.state.old, hidden.state.active), (0x80, 0));
        assert!(!hidden.state.pressed);
        assert!(hidden.clear_anchor && hidden.clear_previous);

        let mut clean = hidden.state;
        clean.flags &= !DIRTY;
        let repeated = control(clean, true, false, false, true, ControlOp::Hide);
        assert_eq!(repeated.state, clean);
        assert!(!repeated.clear_anchor && !repeated.clear_previous);

        let disabled = control(state, false, true, true, true, ControlOp::Disable);
        assert_eq!(disabled.state.flags, 0x8000_0000 | CLICKED_ON | DIRTY);
        assert_eq!((disabled.state.old, disabled.state.active), (0x80, 0));
        assert!(disabled.was_enabled);
    }

    #[test]
    fn forced_prepare_and_successful_draw() {
        let flags = FORCE_UNDIRTY | DIRTY | ENABLED;
        let forced = paint(flags, 0, PaintOp::Prepare);
        assert_eq!(
            (forced.flags, forced.previous, forced.draw),
            (ENABLED, 0, false)
        );
        assert!(paint(forced.flags, forced.previous, PaintOp::Prepare).draw);
        let drawn = paint(flags, 0, PaintOp::DrawSucceeded);
        assert_eq!(
            (drawn.flags, drawn.previous, drawn.draw),
            (flags & !DIRTY, flags, false)
        );
    }
}
