use super::Filters;

const BASIC_BUTTONS: u16 = 0x01f;
const OVERLAY_BUTTONS: u16 = 0x1e0;
const AIR_FIELDS: u8 = 0b10011;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Overlay {
    Air = 1,
    Disease = 3,
    Weather = 4,
    Intel = 5,
}

impl Overlay {
    fn button(self) -> u16 {
        1 << match self {
            Self::Air => 5,
            Self::Disease => 6,
            Self::Weather => 7,
            Self::Intel => 8,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Active(Overlay),
    ColoredAir,
    Other,
}

impl From<u8> for Mode {
    fn from(value: u8) -> Self {
        match value {
            1 => Self::Active(Overlay::Air),
            2 => Self::ColoredAir,
            3 => Self::Active(Overlay::Disease),
            4 => Self::Active(Overlay::Weather),
            5 => Self::Active(Overlay::Intel),
            _ => Self::Other,
        }
    }
}

impl Mode {
    fn overlay(self) -> Option<Overlay> {
        match self {
            Self::Active(overlay) => Some(overlay),
            Self::ColoredAir => Some(Overlay::Air),
            Self::Other => None,
        }
    }
}

enum Command {
    Toggle(Overlay),
    Enable(Overlay),
    Initialize,
}

impl TryFrom<u8> for Command {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use Overlay::{Air, Disease, Intel, Weather};

        Ok(match value {
            0 => Self::Toggle(Air),
            1 => Self::Toggle(Disease),
            2 => Self::Toggle(Weather),
            3 => Self::Toggle(Intel),
            4 => Self::Enable(Air),
            5 => Self::Enable(Disease),
            6 => Self::Enable(Weather),
            7 => Self::Enable(Intel),
            8 => Self::Initialize,
            _ => return Err(()),
        })
    }
}

#[derive(Default)]
pub struct DisplayUpdate {
    pub mode: u8,
    pub clear: u8,
    pub write: u16,
    pub on: u16,
    pub follow: u8,
    pub dirty: u8,
}

fn flag_mask(filters: Filters, is_on: impl Fn(u8) -> bool) -> u8 {
    filters
        .into_bytes()
        .into_iter()
        .enumerate()
        .fold(0, |mask, (index, value)| {
            mask | (u8::from(is_on(value)) << index)
        })
}

pub fn update(command: u8, mode: u8, before: Filters) -> DisplayUpdate {
    let unchanged = DisplayUpdate {
        mode,
        ..DisplayUpdate::default()
    };
    let Ok(command) = Command::try_from(command) else {
        return unchanged;
    };
    let current = Mode::from(mode);
    let (overlay, toggle) = match command {
        Command::Toggle(overlay) => (overlay, true),
        Command::Enable(overlay) => (overlay, false),
        Command::Initialize => {
            let overlay_on = current.overlay().map_or(0, Overlay::button);
            return DisplayUpdate {
                write: BASIC_BUTTONS | if overlay_on != 0 { OVERLAY_BUTTONS } else { 0 },
                on: u16::from(flag_mask(before, |value| value != 0)) | overlay_on,
                ..unchanged
            };
        }
    };

    let air = overlay == Overlay::Air;
    let already_on = current.overlay() == Some(overlay);
    let turns_off = if air {
        current == Mode::ColoredAir
    } else {
        already_on
    };
    let dirty = if air { 2 } else { 1 };

    if toggle && turns_off {
        return DisplayUpdate {
            mode: 0,
            write: overlay.button(),
            follow: u8::from(air),
            dirty,
            ..unchanged
        };
    }
    if !air && already_on {
        return unchanged;
    }

    let clear = match overlay {
        Overlay::Air => flag_mask(before, |value| value != 0) & AIR_FIELDS,
        Overlay::Disease | Overlay::Weather => flag_mask(before, |value| value == 1),
        Overlay::Intel => flag_mask(before, |value| value != 0),
    };

    DisplayUpdate {
        mode: if air && already_on { 2 } else { overlay as u8 },
        clear,
        write: OVERLAY_BUTTONS | u16::from(clear),
        on: overlay.button(),
        follow: if air { 2 } else { overlay as u8 },
        dirty,
    }
}

#[repr(u8)]
pub enum AirAction {
    None = 0,
    CancelPlotting = 1,
    CancelSelection = 2,
}

pub fn air_action(entering: u8, selected: i32, helicopter: u8, arrival: u8) -> AirAction {
    match (entering != 0, helicopter != 0, arrival != 0) {
        (true, _, _) if selected != -1 => AirAction::CancelPlotting,
        (false, true, _) => AirAction::CancelPlotting,
        (false, false, true) => AirAction::CancelSelection,
        _ => AirAction::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(command: u8, mode: u8, flags: [u8; 5]) -> (u8, u8, u16, u16, u8, u8) {
        let result = update(command, mode, Filters::from_bytes(flags));
        (
            result.mode,
            result.clear,
            result.write,
            result.on,
            result.follow,
            result.dirty,
        )
    }

    #[test]
    fn transitions_across_all_command_and_mode_bytes() {
        for mode in 0..=u8::MAX {
            let noop = (mode, 0, 0, 0, 0, 0);
            let air = (
                if matches!(mode, 1 | 2) { 2 } else { 1 },
                19,
                0x1f3,
                0x20,
                2,
                2,
            );
            let disease = (3, 21, 0x1f5, 0x40, 3, 1);
            let weather = (4, 21, 0x1f5, 0x80, 4, 1);
            let intel = (5, 31, 0x1ff, 0x100, 5, 1);
            let (init_write, init_on) = match mode {
                1 | 2 => (0x1ff, 0x03f),
                3 => (0x1ff, 0x05f),
                4 => (0x1ff, 0x09f),
                5 => (0x1ff, 0x11f),
                _ => (0x01f, 0x01f),
            };
            let expected = [
                if mode == 2 {
                    (0, 0, 0x20, 0, 1, 2)
                } else {
                    air
                },
                if mode == 3 {
                    (0, 0, 0x40, 0, 0, 1)
                } else {
                    disease
                },
                if mode == 4 {
                    (0, 0, 0x80, 0, 0, 1)
                } else {
                    weather
                },
                if mode == 5 {
                    (0, 0, 0x100, 0, 0, 1)
                } else {
                    intel
                },
                air,
                if mode == 3 { noop } else { disease },
                if mode == 4 { noop } else { weather },
                if mode == 5 { noop } else { intel },
                (mode, 0, init_write, init_on, 0, 0),
            ];
            for command in 0..=u8::MAX {
                assert_eq!(
                    run(command, mode, [1, 2, 1, 255, 1]),
                    expected.get(usize::from(command)).copied().unwrap_or(noop),
                    "command={command}, mode={mode}"
                );
            }
        }
    }

    #[test]
    fn each_flag_preserves_its_byte_semantics() {
        for field in 0..5 {
            let bit = 1u8 << field;
            for value in 0..=u8::MAX {
                let mut flags = [0; 5];
                flags[field] = value;
                let nonzero = if value != 0 { bit } else { 0 };
                let exact = if value == 1 { bit } else { 0 };
                let air = if matches!(field, 0 | 1 | 4) {
                    nonzero
                } else {
                    0
                };

                assert_eq!(
                    run(4, 0, flags),
                    (1, air, 0x1e0 | u16::from(air), 0x20, 2, 2)
                );
                assert_eq!(
                    run(5, 0, flags),
                    (3, exact, 0x1e0 | u16::from(exact), 0x40, 3, 1)
                );
                assert_eq!(
                    run(6, 0, flags),
                    (4, exact, 0x1e0 | u16::from(exact), 0x80, 4, 1)
                );
                assert_eq!(
                    run(7, 0, flags),
                    (5, nonzero, 0x1e0 | u16::from(nonzero), 0x100, 5, 1)
                );
                assert_eq!(
                    run(8, 255, flags),
                    (255, 0, 0x01f, u16::from(nonzero), 0, 0)
                );
            }
        }
    }

    #[test]
    fn air_action_truth_table() {
        for entering in 0..=u8::MAX {
            for selected in [-1, i32::MIN, -2, 0, i32::MAX] {
                let expected = if entering == 0 {
                    [0, 2, 1, 1]
                } else {
                    [u8::from(selected != -1); 4]
                };
                for (index, (helicopter, arrival)) in
                    [(0, 0), (0, 255), (2, 0), (255, 2)].into_iter().enumerate()
                {
                    assert_eq!(
                        air_action(entering, selected, helicopter, arrival) as u8,
                        expected[index]
                    );
                }
            }
        }
    }
}
