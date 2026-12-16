//! C bindings for window focus and the input reset counter.

use ja2_core::input::focus::{generation, plan, Op, State};

#[repr(C)]
pub struct Ja2InputFocus {
    pub active: u8,
    pub focused: u8,
    pub terminal: u8,
    pub bound: u8,
}

#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Ja2InputFocusPlan {
    pub valid: u8,
    pub focus: u8,
    pub terminal: u8,
    pub release: u8,
    pub unbind: u8,
    pub forward: u8,
    pub binding: u8,
}

/// The caller releases input before applying focus and binding changes.
/// On initialization, focused is the window flag before the visibility check.
#[no_mangle]
pub extern "C" fn ja2_input_focus(state: Ja2InputFocus, op: u8) -> Ja2InputFocusPlan {
    let Ja2InputFocus {
        active,
        focused,
        terminal,
        bound,
    } = state;
    if (active | focused | terminal | bound) > 1 {
        return Ja2InputFocusPlan::default();
    }
    let op = match op {
        0 => Op::Normal,
        1 => Op::Detach,
        2 => Op::Close,
        3 => Op::Lost,
        4 => Op::Gained,
        5 => Op::InitVisible,
        6 => Op::InitHidden,
        7 => Op::Shutdown,
        _ => return Ja2InputFocusPlan::default(),
    };
    let p = plan(
        State {
            active: active != 0,
            focused: focused != 0,
            terminal: terminal != 0,
            bound: bound != 0,
        },
        op,
    );
    Ja2InputFocusPlan {
        valid: 1,
        focus: u8::from(p.next.focused),
        terminal: u8::from(p.next.terminal),
        release: p.release as u8,
        unbind: u8::from(p.unbind),
        forward: u8::from(p.forward),
        binding: u8::from(p.binding()),
    }
}

/// Called once per release, including consecutive close events.
#[no_mangle]
pub extern "C" fn ja2_input_generation(previous: u64) -> u64 {
    generation(previous)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_abi_values_return_all_zeroes() {
        for bad in 2..=u8::MAX {
            for index in 0..4 {
                let mut fields = [1; 4];
                fields[index] = bad;
                let [active, focused, terminal, bound] = fields;
                for op in 0..=7 {
                    assert_eq!(
                        ja2_input_focus(
                            Ja2InputFocus {
                                active,
                                focused,
                                terminal,
                                bound
                            },
                            op
                        ),
                        Ja2InputFocusPlan::default(),
                    );
                }
            }
        }
        for op in 8..=u8::MAX {
            assert_eq!(
                ja2_input_focus(
                    Ja2InputFocus {
                        active: 1,
                        focused: 1,
                        terminal: 0,
                        bound: 1
                    },
                    op
                ),
                Ja2InputFocusPlan::default(),
            );
        }
    }

    #[test]
    fn abi_forward_without_binding_and_saturating_generation() {
        assert_eq!(
            ja2_input_focus(
                Ja2InputFocus {
                    active: 1,
                    focused: 1,
                    terminal: 0,
                    bound: 0
                },
                0
            ),
            Ja2InputFocusPlan {
                valid: 1,
                focus: 1,
                forward: 1,
                ..Ja2InputFocusPlan::default()
            },
        );
        assert_eq!(ja2_input_generation(u64::MAX), u64::MAX);
    }
}
