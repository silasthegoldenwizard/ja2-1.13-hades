pub const CLEAR_FLAGS_MASK: u32 = !0x780;
const ACTIVE_FLAG: u32 = 0x001;
const HELP_FLAGS: u32 = 0x840;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    ClearFlags,
    Reset,
    SetDelay(i16),
    Enable,
    Disable,
    Init,
    Noop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    ClearFlags,
    Reset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HelpState {
    pub delay: i16,
    pub show: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HelpUpdate {
    pub state: HelpState,
    pub effect: Effect,
}

pub fn apply_operation(op: Operation, mut state: HelpState) -> HelpUpdate {
    let effect = match op {
        Operation::ClearFlags => Effect::ClearFlags,
        Operation::Reset => Effect::Reset,
        Operation::SetDelay(requested) => {
            state.delay = requested.max(0);
            Effect::None
        }
        Operation::Enable => {
            let was_shown = state.show;
            state.show = true;
            if was_shown {
                Effect::None
            } else {
                Effect::Reset
            }
        }
        Operation::Disable => {
            state.show = false;
            Effect::Reset
        }
        Operation::Init => {
            state.show = true;
            Effect::None
        }
        Operation::Noop => Effect::None,
    };
    HelpUpdate { state, effect }
}

pub struct FrameInput {
    pub now: u64,
    pub previous: u64,
    pub flags: u32,
    pub timer: i16,
    pub buttons: u16,
    pub show: bool,
    pub highlights: bool,
    pub text: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameAction {
    None,
    WriteTimer(i16),
    Draw,
}

pub fn evaluate_frame(frame: FrameInput) -> FrameAction {
    if !frame.show
        || !frame.highlights
        || !frame.text
        || frame.buttons != 0
        || frame.flags & ACTIVE_FLAG == 0
        || frame.flags & HELP_FLAGS == 0
    {
        return FrameAction::None;
    }
    if frame.timer <= 0 {
        return FrameAction::Draw;
    }
    let elapsed = frame.now.saturating_sub(frame.previous);
    let remaining = (frame.timer as u64).saturating_sub(elapsed);
    FrameAction::WriteTimer(remaining as i16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabling_resets_only_on_transition_but_disabling_always_resets() {
        let initial = HelpState {
            delay: -7,
            show: false,
        };
        let enabled = apply_operation(Operation::Enable, initial);
        assert_eq!(
            enabled.state,
            HelpState {
                delay: -7,
                show: true
            }
        );
        assert_eq!(enabled.effect, Effect::Reset);
        assert_eq!(
            apply_operation(Operation::Enable, enabled.state).effect,
            Effect::None
        );
        let disabled = apply_operation(Operation::Disable, enabled.state);
        assert_eq!(disabled.state, initial);
        assert_eq!(disabled.effect, Effect::Reset);
        assert_eq!(
            apply_operation(Operation::Disable, disabled.state),
            disabled
        );
        let updated = apply_operation(Operation::SetDelay(-1), disabled.state);
        assert_eq!(
            updated.state,
            HelpState {
                delay: 0,
                show: false
            }
        );
        assert_eq!(updated.effect, Effect::None);
    }

    #[test]
    fn clock_regression_then_large_jump_then_draw() {
        let mut frame = FrameInput {
            now: 90,
            previous: 100,
            flags: 0x801,
            timer: 12,
            buttons: 0,
            show: true,
            highlights: true,
            text: true,
        };
        assert_eq!(
            evaluate_frame(FrameInput { ..frame }),
            FrameAction::WriteTimer(12)
        );
        frame.previous = frame.now;
        frame.now = u64::MAX - 1;
        let FrameAction::WriteTimer(timer) = evaluate_frame(FrameInput { ..frame }) else {
            panic!("expected a timer write");
        };
        assert_eq!(timer, 0);
        frame.timer = timer;
        frame.previous = frame.now;
        frame.now = u64::MAX;
        assert_eq!(evaluate_frame(FrameInput { ..frame }), FrameAction::Draw);
        frame.buttons = 1;
        assert_eq!(evaluate_frame(frame), FrameAction::None);
    }
}
