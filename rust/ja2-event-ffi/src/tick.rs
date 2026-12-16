use ja2_core::events::tick::{self, State};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2EventTick {
    pub anchor: u32,
    pub processed: u32,
    pub slices: u32,
    pub previous: u32,
    pub action: u32,
    pub amount: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2EventFinish {
    pub processed: u32,
    pub slices: u32,
    pub rollover: u32,
}

#[no_mangle]
pub extern "C" fn ja2_event_tick(
    now: u32,
    anchor: u32,
    processed: u32,
    slices: u32,
    previous: u8,
    resolution: u8,
    rate: u32,
) -> Ja2EventTick {
    let plan = tick::plan(
        now,
        State {
            anchor,
            processed,
            slices,
            previous,
        },
        resolution,
        rate,
    );

    Ja2EventTick {
        anchor: plan.state.anchor,
        processed: plan.state.processed,
        slices: plan.state.slices,
        previous: u32::from(plan.state.previous),
        action: plan.action as u32,
        amount: plan.amount,
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_finish(
    total: u32,
    slices: u32,
    rate: u32,
    resolution: u8,
) -> Ja2EventFinish {
    let result = tick::finish(total, slices, rate, resolution);
    Ja2EventFinish {
        processed: result.processed,
        slices: result.slices,
        rollover: u32::from(result.rollover),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warp_is_completed_with_updated_inputs() {
        let planned = ja2_event_tick(2_000, 1_000, 2, 0, 4, 4, 24);
        assert_eq!(
            planned,
            Ja2EventTick {
                anchor: 1_000,
                processed: 2,
                slices: 4,
                previous: 4,
                action: 2,
                amount: 22,
            }
        );
        let finished = ja2_event_finish(planned.processed + planned.amount, 5, 24, 3);
        assert_eq!(
            finished,
            Ja2EventFinish {
                processed: 0,
                slices: 2,
                rollover: 1
            }
        );
    }
}
