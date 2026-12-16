#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub anchor: u32,
    pub processed: u32,
    pub slices: u32,
    pub previous: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Wait = 0,
    Advance = 1,
    Warp = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub state: State,
    pub action: Action,
    pub amount: u32,
}

impl Plan {
    fn wait(state: State) -> Self {
        Self {
            state,
            action: Action::Wait,
            amount: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finish {
    pub processed: u32,
    pub slices: u32,
    pub rollover: bool,
}

pub fn plan(now: u32, mut state: State, resolution: u8, rate: u32) -> Plan {
    if resolution == 0 || state.previous == 0 || rate == 0 {
        return Plan::wait(state);
    }

    state.anchor = now.wrapping_sub(1_000).max(state.anchor);
    let elapsed = now.wrapping_sub(state.anchor);

    if resolution == 1 {
        if elapsed < 1_000 {
            return Plan::wait(state);
        }

        state.anchor = now;
        state.slices = 0;
        state.processed = 0;
        return Plan {
            state,
            action: Action::Advance,
            amount: 0,
        };
    }

    let divisor = u32::from(resolution);
    if resolution != state.previous {
        let previous = u32::from(state.previous);
        state.slices = state.slices.wrapping_mul(divisor) / previous;
        state.processed = state.processed.wrapping_mul(divisor) / previous;
        state.previous = resolution;
    }

    let period = 1_000_000 / divisor;
    let threshold = period.wrapping_mul(state.slices.wrapping_add(1)) / 1_000;
    if elapsed < threshold {
        return Plan::wait(state);
    }

    state.slices = elapsed.wrapping_mul(1_000) / period;
    let total = (rate.wrapping_mul(state.slices) / divisor).max(state.processed);
    Plan {
        amount: total.wrapping_sub(state.processed),
        state,
        action: Action::Warp,
    }
}

pub fn finish(total: u32, slices: u32, rate: u32, resolution: u8) -> Finish {
    if rate == 0 || total < rate {
        return Finish {
            processed: total,
            slices,
            rollover: false,
        };
    }

    Finish {
        processed: total % rate,
        slices: if resolution == 0 {
            0
        } else {
            slices % u32::from(resolution)
        },
        rollover: true,
    }
}

#[cfg(test)]
mod tests {
    use super::{finish, plan, Finish, Plan, State};

    type Outcome = (u32, u32, u32, u8, u32, u32);
    fn state(anchor: u32, processed: u32, slices: u32, previous: u8) -> State {
        State {
            anchor,
            processed,
            slices,
            previous,
        }
    }

    fn outcome(plan: Plan) -> Outcome {
        let s = plan.state;
        (
            s.anchor,
            s.processed,
            s.slices,
            s.previous,
            plan.action as u32,
            plan.amount,
        )
    }

    fn finished(result: Finish) -> (u32, u32, bool) {
        (result.processed, result.slices, result.rollover)
    }

    #[test]
    fn inactive_preserves_state() {
        for (previous, resolution, rate) in [(2, 0, 3), (0, 2, 3), (2, 2, 0)] {
            assert_eq!(
                outcome(plan(500, state(10, 20, 30, previous), resolution, rate)),
                (10, 20, 30, previous, 0, 0),
            );
        }
    }

    #[test]
    fn first_second_wraps_without_changing_previous() {
        assert_eq!(
            outcome(plan(500, state(u32::MAX, 9, 3, 7), 1, 5)),
            (u32::MAX, 9, 3, 7, 0, 0),
        );
        assert_eq!(
            outcome(plan(500, state(0, 9, 3, 7), 1, 5)),
            (500, 0, 0, 7, 1, 0),
        )
    }

    #[test]
    fn resolution_change_scales_state_before_warp() {
        assert_eq!(
            outcome(plan(1_856, state(1_000, 5, 3, 4), 7, 21)),
            (1_000, 8, 5, 7, 0, 0),
        );
        assert_eq!(
            outcome(plan(1_900, state(1_000, 5, 3, 4), 7, 21)),
            (1_000, 8, 6, 7, 2, 10),
        )
    }

    #[test]
    fn zero_delta_still_warps() {
        assert_eq!(
            outcome(plan(1_250, state(1_000, 9, 0, 4), 4, 24)),
            (1_000, 9, 1, 4, 2, 0),
        )
    }

    #[test]
    fn threshold_can_be_reached_before_a_full_slice() {
        assert_eq!(
            outcome(plan(1_332, state(1_000, 0, 0, 3), 3, 12)),
            (1_000, 0, 0, 3, 0, 0),
        );
        assert_eq!(
            outcome(plan(1_333, state(1_000, 0, 0, 3), 3, 12)),
            (1_000, 0, 0, 3, 2, 0),
        )
    }

    #[test]
    fn finish_uses_callback_resolution_and_slices() {
        assert_eq!(finished(finish(11, 7, 10, 0)), (1, 0, true));
        assert_eq!(finished(finish(10, 7, 10, 3)), (0, 1, true));
        assert_eq!(finished(finish(9, 7, 10, 0)), (9, 7, false));
        assert_eq!(finished(finish(11, 7, 0, 0)), (11, 7, false))
    }

    #[test]
    fn arithmetic_wraps_before_division() {
        assert_eq!(
            outcome(plan(2_000, state(2_001, 0, u32::MAX, 2), 2, u32::MAX)),
            (2_001, 0, 8_589, 2, 2, 2_147_479_353),
        );
        assert_eq!(
            outcome(plan(
                1_282,
                state(1_000, u32::MAX, (1 << 30) + 8_590, 2),
                4,
                1,
            )),
            (1_000, 2_147_483_646, 1, 4, 2, 0),
        )
    }
}
