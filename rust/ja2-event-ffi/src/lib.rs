#![deny(unsafe_op_in_unsafe_fn)]

mod advance;
mod atmosphere;
mod compression;
mod control;
mod environment;
mod forecast;
mod lightning;
mod notice;
mod overlay;
mod record;
mod route;
mod standing;
mod tick;
mod weather;
mod wire;
mod world;

use ja2_core::events::{self, Kind, Mode, Plan};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2EventPlan {
    pub ok: u32,
    pub kind: u32,
    pub time: u32,
    pub offset: u32,
}

fn abi_plan(plan: Option<Plan>) -> Ja2EventPlan {
    plan.map_or_else(Ja2EventPlan::default, |plan| Ja2EventPlan {
        ok: 1,
        kind: plan.kind as u32,
        time: plan.time,
        offset: plan.offset,
    })
}

#[no_mangle]
pub extern "C" fn ja2_event_schedule(
    mode: u8,
    day: u32,
    stamp: u32,
    length: u32,
    days: u32,
) -> Ja2EventPlan {
    abi_plan(Mode::from_legacy(mode).map(|mode| events::plan(mode, day, stamp, length, days)))
}

#[no_mangle]
pub extern "C" fn ja2_event_follow(kind: u8, time: u32, offset: u32) -> Ja2EventPlan {
    abi_plan(Kind::from_legacy(kind).and_then(|kind| events::follow(kind, time, offset)))
}

#[no_mangle]
pub extern "C" fn ja2_event_due(time: u32, clock: u32, adjustment: u32) -> u32 {
    u32::from(events::due(time, clock, adjustment))
}

#[no_mangle]
pub extern "C" fn ja2_event_allowed(processing: u8, running: u32, time: u32) -> u32 {
    u32::from(events::allowed(processing != 0, running, time))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(size_of::<Ja2EventPlan>(), 16);
        assert_eq!(align_of::<Ja2EventPlan>(), align_of::<u32>());
        assert_eq!(offset_of!(Ja2EventPlan, ok), 0);
        assert_eq!(offset_of!(Ja2EventPlan, kind), 4);
        assert_eq!(offset_of!(Ja2EventPlan, time), 8);
        assert_eq!(offset_of!(Ja2EventPlan, offset), 12);
    }

    #[test]
    fn abi_values() {
        let invalid = Ja2EventPlan {
            ok: 0,
            kind: 0,
            time: 0,
            offset: 0,
        };
        for code in [18, u8::MAX] {
            assert_eq!(ja2_event_schedule(code, 1, 2, 3, 4), invalid);
        }
        for code in [0, 2, 5, u8::MAX] {
            assert_eq!(ja2_event_follow(code, 1, 2), invalid);
        }

        for (mode, kind) in [(1, 0), (7, 1), (13, 3), (15, 4)] {
            assert_eq!(
                ja2_event_schedule(mode, 0, 0, 0, 0),
                Ja2EventPlan {
                    ok: 1,
                    kind,
                    time: 0,
                    offset: 0,
                }
            );
        }
        assert_eq!(
            ja2_event_follow(1, u32::MAX, 1),
            Ja2EventPlan {
                ok: 1,
                kind: 2,
                time: 0,
                offset: 0,
            }
        );
        assert_eq!(ja2_event_due(0, u32::MAX, 1), 1);
        assert_eq!(ja2_event_due(1, u32::MAX, 1), 0);
        assert_eq!(ja2_event_allowed(0, 9, 9), 1);
        assert_eq!(ja2_event_allowed(u8::MAX, 9, 9), 0);
        assert_eq!(ja2_event_allowed(2, 9, 10), 1);
    }
}
