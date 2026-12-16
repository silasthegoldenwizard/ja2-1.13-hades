use ja2_core::audio::position::{Action, Event, Slots, Source, CAPACITY};

#[repr(C)]
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Ja2AudioSlots {
    pub count: u32,
    pub index: i32,
    pub enabled: u32,
}

/// 0 reserviert einen Platz, 1 zählt nach, 2/3 setzen den Betriebszustand.
#[no_mangle]
pub extern "C" fn ja2_audio_slots(operation: u32, count: u32, occupied: u32) -> Ja2AudioSlots {
    let mut slots = Slots { count, occupied };
    let mut answer = Ja2AudioSlots {
        count,
        index: -1,
        enabled: 0,
    };
    if count > CAPACITY {
        return answer;
    }
    match operation {
        0 => answer.index = slots.reserve().map_or(-1, |i| i as i32),
        1 => slots.recount(),
        2 => answer.enabled = 1,
        _ => (),
    }
    answer.count = slots.count;
    answer
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2AudioEmitter {
    pub id: u32,
    pub track: u32,
    pub flags: u32,
    pub allocated: u8,
    pub inactive: u8,
    pub enabled: u8,
    pub hidden: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2AudioEmitterStep {
    pub action: u32,
    pub value: i32,
}

#[no_mangle]
pub extern "C" fn ja2_audio_emitter(
    operation: u32,
    state: Ja2AudioEmitter,
    value: i32,
) -> Ja2AudioEmitterStep {
    let source = Source {
        allocated: state.allocated != 0,
        inactive: state.inactive != 0,
        playing: state.id != u32::MAX,
        track: state.track,
        actor: state.flags & 1 != 0,
        stationary: state.flags & 2 != 0,
    };
    let event = match operation {
        0 => Event::Create {
            enabled: state.enabled != 0,
        },
        1 => Event::Pause,
        2 => Event::Move(value),
        3 => Event::Start,
        4 => Event::Refresh,
        5 => Event::Mix {
            hidden: state.hidden != 0,
            volume: value as i8,
        },
        _ => {
            return Ja2AudioEmitterStep {
                action: 0,
                value: 0,
            }
        }
    };
    let (action, value) = match source.advance(event) {
        Action::Idle => (0, 0),
        Action::Create { inactive } => (1, i32::from(inactive)),
        Action::Pause => (2, 0),
        Action::Stop => (3, state.id as i32),
        Action::Move(grid) => (4, grid),
        Action::StartFan => (5, 0),
        Action::Start(index) => (6, index as i32),
        Action::Measure => (7, 0),
        Action::Mix(level) => (8, i32::from(level)),
    };
    Ja2AudioEmitterStep { action, value }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_widths_and_flags() {
        assert_eq!(std::mem::size_of::<Ja2AudioSlots>(), 12);
        assert_eq!(std::mem::size_of::<Ja2AudioEmitter>(), 16);
        assert_eq!(std::mem::size_of::<Ja2AudioEmitterStep>(), 8);
        let s = Ja2AudioEmitter {
            allocated: 2,
            flags: 3,
            hidden: 255,
            id: 0x80000000,
            ..Default::default()
        };
        assert_eq!(ja2_audio_emitter(1, s, 0).value, i32::MIN);
        assert_eq!(ja2_audio_emitter(5, s, 255).value, 5);
        assert_eq!(ja2_audio_emitter(5, s, 124).value, 10);
        assert_eq!(ja2_audio_slots(0, u32::MAX, 0).index, -1);
        assert_eq!(ja2_audio_slots(1, 10, 0).count, 10);
    }
}
