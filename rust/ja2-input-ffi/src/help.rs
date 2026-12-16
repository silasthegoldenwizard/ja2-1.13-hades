use ja2_core::input::help;

#[repr(C)]
pub struct Ja2InputHelp {
    pub mask: u32,
    pub rect: i32,
    pub delay: i16,
    pub show: u8,
    pub effect: u8,
}

#[repr(C)]
pub struct Ja2InputHelpFrame {
    pub mask: u32,
    pub rect: i32,
    pub timer: i16,
    pub write_timer: u8,
    pub draw: u8,
}

#[no_mangle]
pub extern "C" fn ja2_input_help(op: u8, delay: i16, show: u8, requested: i16) -> Ja2InputHelp {
    use help::{Effect, Operation};

    let op = match op {
        0 => Operation::ClearFlags,
        1 => Operation::Reset,
        2 => Operation::SetDelay(requested),
        3 => Operation::Enable,
        4 => Operation::Disable,
        5 => Operation::Init,
        _ => Operation::Noop,
    };
    let update = help::apply_operation(
        op,
        help::HelpState {
            delay,
            show: show != 0,
        },
    );
    Ja2InputHelp {
        mask: help::CLEAR_FLAGS_MASK,
        rect: -1,
        delay: update.state.delay,
        show: u8::from(update.state.show),
        effect: match update.effect {
            Effect::None => 0,
            Effect::ClearFlags => 1,
            Effect::Reset => 2,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_help_frame(
    now: u64,
    previous: u64,
    flags: u32,
    timer: i16,
    buttons: u16,
    show: u8,
    highlights: u8,
    text: u8,
) -> Ja2InputHelpFrame {
    let action = help::evaluate_frame(help::FrameInput {
        now,
        previous,
        flags,
        timer,
        buttons,
        show: show != 0,
        highlights: highlights != 0,
        text: text != 0,
    });
    let (timer, write_timer, draw) = match action {
        help::FrameAction::None => (timer, 0, 0),
        help::FrameAction::WriteTimer(value) => (value, 1, 0),
        help::FrameAction::Draw => (timer, 0, 1),
    };
    Ja2InputHelpFrame {
        mask: help::CLEAR_FLAGS_MASK,
        rect: -1,
        timer,
        write_timer,
        draw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(
            (size_of::<Ja2InputHelp>(), align_of::<Ja2InputHelp>()),
            (12, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2InputHelp, mask),
                offset_of!(Ja2InputHelp, rect),
                offset_of!(Ja2InputHelp, delay),
                offset_of!(Ja2InputHelp, show),
                offset_of!(Ja2InputHelp, effect),
            ],
            [0, 4, 8, 10, 11]
        );
        assert_eq!(
            (
                size_of::<Ja2InputHelpFrame>(),
                align_of::<Ja2InputHelpFrame>()
            ),
            (12, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2InputHelpFrame, mask),
                offset_of!(Ja2InputHelpFrame, rect),
                offset_of!(Ja2InputHelpFrame, timer),
                offset_of!(Ja2InputHelpFrame, write_timer),
                offset_of!(Ja2InputHelpFrame, draw),
            ],
            [0, 4, 8, 10, 11]
        );
    }

    #[test]
    fn invalid_op_preserves_state_and_canonicalizes_show() {
        let result = ja2_input_help(255, -9, 128, 123);
        assert_eq!((result.delay, result.show, result.effect), (-9, 1, 0));
        assert_eq!((result.mask, result.rect), (!0x780_u32, -1));
    }

    #[test]
    fn noncanonical_true_bytes_are_accepted() {
        let enabled = ja2_input_help(3, -9, 2, 0);
        assert_eq!((enabled.show, enabled.effect), (1, 0));
        let tick = ja2_input_help_frame(12, 10, 0x41, 2, 0, 2, 128, 255);
        assert_eq!((tick.timer, tick.write_timer, tick.draw), (0, 1, 0));
        assert_eq!((tick.mask, tick.rect), (!0x780_u32, -1));
        let draw = ja2_input_help_frame(13, 12, 0x41, -1, 0, 2, 128, 255);
        assert_eq!((draw.timer, draw.write_timer, draw.draw), (-1, 0, 1));
    }
}
