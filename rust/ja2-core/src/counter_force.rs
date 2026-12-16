const MAX_SIMULATION_STEPS: u32 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CounterForceInput {
    pub accuracy: u32,
    pub counter_force_max: f32,
    pub muzzle_offset: f32,
    pub recoil: f32,
    pub previous_counter_force: f32,
    pub intended_bullets: u32,
    pub burst_count: i8,
    pub attacking_second_hand: bool,
    pub valid_second_hand_burst: bool,
    pub max_increment: f32,
    pub min_error_factor: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterForceMessage {
    Stable,
    StationaryTowardTarget,
    AtTargetReversing,
    MovingAwayReversing,
    OvershootDecreasing,
    AdvancingIncreasing,
    AdvancingSteady,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CounterForcePlan {
    pub delta: f32,
    pub min_error: f32,
    pub random_bound: u32,
    pub message: CounterForceMessage,
}

pub fn adjust_counter_force_accuracy_for_sight(
    accuracy: u32,
    range: u32,
    sight_range: i32,
    visibility_penalty: u8,
) -> u32 {
    let base_sight_range = if sight_range > 0 {
        f64::from(sight_range)
    } else {
        f64::from(range.max(1))
    };
    let penalty = f64::from(visibility_penalty.max(1));
    let adjusted = f64::from(accuracy) * f64::from(range) / (base_sight_range * penalty);
    p710_max(0.0, p710_min(adjusted, 100.0)) as u32
}

pub fn prepare_counter_force(input: CounterForceInput) -> Option<CounterForcePlan> {
    if !valid_input(input) {
        return None;
    }

    let mut ideal_counter_force = input.muzzle_offset;
    ideal_counter_force += input.recoil;
    ideal_counter_force *= -1.0;

    let direction_target = -direction(input.muzzle_offset);
    let mut ideal_delta = ideal_counter_force - input.previous_counter_force;
    let message;

    if input.previous_counter_force == -input.recoil {
        if input.muzzle_offset == 0.0 {
            ideal_delta = 0.0;
            message = CounterForceMessage::Stable;
        } else {
            message = CounterForceMessage::StationaryTowardTarget;
        }
    } else if input.muzzle_offset == 0.0 {
        ideal_delta = input.recoil + input.previous_counter_force;
        ideal_delta *= -1.0;
        message = CounterForceMessage::AtTargetReversing;
    } else {
        let mut velocity = input.recoil + input.previous_counter_force;
        if direction(velocity) != direction_target {
            ideal_delta = -velocity;
            message = CounterForceMessage::MovingAwayReversing;
        } else {
            let quotient =
                ((input.previous_counter_force + input.recoil) / input.max_increment).abs();
            if quotient >= 2_147_483_648.0_f32 {
                return None;
            }
            let mut steps_to_stop = (quotient as i32) as u32;
            velocity = velocity.abs();
            let steps_while_decelerating = simulate_steps(
                velocity,
                input.muzzle_offset.abs(),
                input.max_increment,
                false,
            )?;
            let rounds_remaining = rounds_remaining(input);
            let enough_bullets = rounds_remaining >= steps_while_decelerating;

            if steps_while_decelerating <= steps_to_stop && enough_bullets {
                let limited_delta = p710_min(input.max_increment, ideal_delta.abs());
                ideal_delta = f32::from(-direction_target) * limited_delta;
                message = CounterForceMessage::OvershootDecreasing;
            } else {
                steps_to_stop = steps_to_stop.wrapping_add(2);
                let steps_to_target = simulate_steps(
                    input.recoil + input.previous_counter_force,
                    input.muzzle_offset.abs(),
                    input.max_increment,
                    true,
                )?;
                let enough_bullets = rounds_remaining >= steps_to_target;

                if steps_to_target > steps_to_stop || enough_bullets {
                    ideal_delta = f32::from(direction_target) * input.max_increment;
                    message = CounterForceMessage::AdvancingIncreasing;
                } else {
                    ideal_delta = 0.0;
                    message = CounterForceMessage::AdvancingSteady;
                }
            }
        }
    }

    let delta = p710_max(
        -input.max_increment,
        p710_min(ideal_delta, input.max_increment),
    );
    let total_forces = input.recoil.abs() + input.previous_counter_force.abs() + delta.abs();
    let ratio = total_forces / input.counter_force_max;
    let min_error = p710_max(0.1, input.min_error_factor * input.max_increment);
    let mut max_error = ratio * delta.abs();
    max_error *= 100u32.wrapping_sub(input.accuracy) as f32;
    max_error /= 100.0;
    max_error = p710_max(min_error, max_error);

    let scaled_bound = max_error * 1000.0;
    if !delta.is_finite()
        || !min_error.is_finite()
        || !scaled_bound.is_finite()
        || scaled_bound < 0.0
        || scaled_bound >= 4_294_967_296.0_f32
    {
        return None;
    }

    Some(CounterForcePlan {
        delta,
        min_error,
        random_bound: scaled_bound as u32,
        message,
    })
}

pub fn finish_counter_force(
    plan: CounterForcePlan,
    random_error: u32,
    positive_error: bool,
) -> f32 {
    let delta_sign = direction(plan.delta);
    let error = random_error as f32 / 1000.0;
    let error_sign = if positive_error { 1.0 } else { -1.0 };
    let mut delta = plan.delta + (plan.min_error + error) * error_sign;
    if delta_sign == 1 {
        delta = p710_max(0.0, delta);
    } else {
        delta = p710_min(0.0, delta);
    }
    delta
}

fn valid_input(input: CounterForceInput) -> bool {
    [
        input.counter_force_max,
        input.muzzle_offset,
        input.recoil,
        input.previous_counter_force,
        input.max_increment,
        input.min_error_factor,
    ]
    .into_iter()
    .all(f32::is_finite)
        && input.counter_force_max > 0.0
        && input.max_increment > 0.0
        && input.burst_count >= 0
}

fn direction(value: f32) -> i8 {
    i8::from(value > 0.0) - i8::from(value < 0.0)
}

fn rounds_remaining(input: CounterForceInput) -> u32 {
    let burst = u32::from(input.burst_count as u8);
    let consumed = if input.attacking_second_hand && input.valid_second_hand_burst {
        burst / 2
    } else if input.valid_second_hand_burst {
        burst / 2 + burst % 2
    } else {
        burst
    };
    // P710 performs this subtraction as UINT32, including authored underflow.
    input.intended_bullets.wrapping_sub(consumed)
}

fn simulate_steps(
    initial_velocity: f32,
    target_distance: f32,
    max_increment: f32,
    accelerate_first: bool,
) -> Option<u32> {
    let mut velocity = initial_velocity.abs();
    if accelerate_first {
        velocity += max_increment;
    }
    let mut distance = 0.0_f32;
    let mut steps = 0_u32;
    while distance < target_distance {
        if steps == MAX_SIMULATION_STEPS {
            return None;
        }
        steps += 1;
        velocity = p710_max(velocity - max_increment, max_increment);
        let next_distance = distance + velocity;
        if !next_distance.is_finite() || next_distance == distance {
            return None;
        }
        distance = next_distance;
    }
    Some(steps)
}

fn p710_min<T: Copy + PartialOrd>(left: T, right: T) -> T {
    if left < right {
        left
    } else {
        right
    }
}

fn p710_max<T: Copy + PartialOrd>(left: T, right: T) -> T {
    if left > right {
        left
    } else {
        right
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> CounterForceInput {
        CounterForceInput {
            accuracy: 100,
            counter_force_max: 10.0,
            muzzle_offset: 2.0,
            recoil: 1.0,
            previous_counter_force: -2.0,
            intended_bullets: 1,
            burst_count: 1,
            attacking_second_hand: false,
            valid_second_hand_burst: false,
            max_increment: 1.0,
            min_error_factor: 0.1,
        }
    }

    fn plan(input: CounterForceInput) -> CounterForcePlan {
        prepare_counter_force(input).expect("valid counter-force state")
    }

    fn result(input: CounterForceInput, positive_error: bool) -> f32 {
        finish_counter_force(plan(input), 0, positive_error)
    }

    fn near(actual: f32, expected: f32) {
        assert!(
            actual.is_finite() && (actual - expected).abs() < 0.00001,
            "actual={actual}, expected={expected}"
        );
    }

    #[test]
    fn sight_scaling_preserves_p710_fallbacks_and_clamp() {
        assert_eq!(adjust_counter_force_accuracy_for_sight(80, 100, 100, 1), 80);
        assert_eq!(adjust_counter_force_accuracy_for_sight(80, 100, 100, 2), 40);
        assert_eq!(adjust_counter_force_accuracy_for_sight(80, 100, 100, 4), 20);
        assert_eq!(adjust_counter_force_accuracy_for_sight(80, 100, 0, 4), 20);
        assert_eq!(adjust_counter_force_accuracy_for_sight(80, 0, 0, 4), 0);
        assert_eq!(
            adjust_counter_force_accuracy_for_sight(u32::MAX, u32::MAX, 1, 1),
            100
        );
        assert_eq!(adjust_counter_force_accuracy_for_sight(80, 100, -1, 0), 80);
    }

    #[test]
    fn matches_existing_counter_force_cases() {
        let cases = [
            (2.0, 1.0, -2.0, 1, -0.1, false),
            (0.0, 1.0, -1.0, 3, -0.1, false),
            (-0.0, -1.0, 1.0, 3, -0.1, false),
            (0.0, 1.0, 0.0, 3, -1.1, false),
            (0.0, -1.0, 0.0, 3, 0.9, false),
            (1.0, -1.0, 1.0, 3, -1.1, false),
            (-1.0, 1.0, -1.0, 3, 0.9, false),
            (2.0, 1.0, -1.0, 3, -1.1, false),
            (-2.0, -1.0, 1.0, 3, 0.9, false),
            (2.0, 1.0, 0.0, 3, -1.1, false),
            (-2.0, -1.0, 0.0, 3, 0.9, false),
            (0.0, 0.0, 0.0, 3, -0.1, false),
            (-0.05, -1.0, 1.0, 3, 0.0, false),
            (0.05, 1.0, -1.0, 3, -0.15, false),
            (0.0, 1.0, -1.0, 3, 0.0, true),
            (0.05, 1.0, -1.0, 3, 0.0, true),
            (-0.05, -1.0, 1.0, 3, 0.15, true),
        ];
        for (offset, recoil, previous, bullets, expected, positive) in cases {
            near(
                result(
                    CounterForceInput {
                        muzzle_offset: offset,
                        recoil,
                        previous_counter_force: previous,
                        intended_bullets: bullets,
                        ..input()
                    },
                    positive,
                ),
                expected,
            );
        }

        near(
            result(
                CounterForceInput {
                    muzzle_offset: 30.0,
                    recoil: 1.0,
                    previous_counter_force: -2.0,
                    intended_bullets: 2,
                    max_increment: 20.0,
                    min_error_factor: 0.2,
                    ..input()
                },
                false,
            ),
            -4.0,
        );
    }

    #[test]
    fn reports_each_decision_branch() {
        let cases = [
            (
                CounterForceInput {
                    muzzle_offset: 0.0,
                    recoil: 1.0,
                    previous_counter_force: -1.0,
                    ..input()
                },
                CounterForceMessage::Stable,
            ),
            (
                CounterForceInput {
                    muzzle_offset: 2.0,
                    recoil: 1.0,
                    previous_counter_force: -1.0,
                    ..input()
                },
                CounterForceMessage::StationaryTowardTarget,
            ),
            (
                CounterForceInput {
                    muzzle_offset: 0.0,
                    recoil: 1.0,
                    previous_counter_force: 0.0,
                    ..input()
                },
                CounterForceMessage::AtTargetReversing,
            ),
            (
                CounterForceInput {
                    muzzle_offset: 2.0,
                    recoil: 1.0,
                    previous_counter_force: 0.0,
                    ..input()
                },
                CounterForceMessage::MovingAwayReversing,
            ),
            (
                CounterForceInput {
                    muzzle_offset: 2.0,
                    recoil: -3.0,
                    previous_counter_force: 0.0,
                    intended_bullets: 2,
                    ..input()
                },
                CounterForceMessage::OvershootDecreasing,
            ),
            (
                CounterForceInput {
                    muzzle_offset: 10.0,
                    recoil: -1.0,
                    previous_counter_force: 0.0,
                    intended_bullets: 20,
                    ..input()
                },
                CounterForceMessage::AdvancingIncreasing,
            ),
            (
                CounterForceInput {
                    muzzle_offset: 2.0,
                    recoil: -3.0,
                    previous_counter_force: 0.0,
                    intended_bullets: 1,
                    ..input()
                },
                CounterForceMessage::AdvancingSteady,
            ),
        ];

        for (state, expected) in cases {
            assert_eq!(plan(state).message, expected);
        }
    }

    #[test]
    fn preserves_hand_and_dual_wield_round_accounting() {
        let state = CounterForceInput {
            muzzle_offset: 2.0,
            recoil: -3.0,
            previous_counter_force: 0.0,
            intended_bullets: 2,
            burst_count: 3,
            valid_second_hand_burst: true,
            ..input()
        };
        assert_eq!(
            plan(CounterForceInput {
                attacking_second_hand: true,
                ..state
            })
            .message,
            CounterForceMessage::OvershootDecreasing
        );
        assert_eq!(plan(state).message, CounterForceMessage::AdvancingSteady);
        assert_eq!(
            plan(CounterForceInput {
                valid_second_hand_burst: false,
                ..state
            })
            .message,
            CounterForceMessage::OvershootDecreasing
        );
    }

    #[test]
    fn finalization_keeps_random_draws_external() {
        let plan = CounterForcePlan {
            delta: 1.0,
            min_error: 0.1,
            random_bound: 500,
            message: CounterForceMessage::AdvancingIncreasing,
        };
        near(finish_counter_force(plan, 250, true), 1.35);
        near(finish_counter_force(plan, 250, false), 0.65);

        let negative = CounterForcePlan {
            delta: -0.05,
            ..plan
        };
        assert_eq!(
            finish_counter_force(negative, 0, true).to_bits(),
            0.0_f32.to_bits()
        );
        near(finish_counter_force(negative, 0, false), -0.15);
    }

    #[test]
    fn signed_zero_follows_cpp_comparisons() {
        let positive = plan(CounterForceInput {
            muzzle_offset: 0.0,
            recoil: -0.0,
            previous_counter_force: 0.0,
            ..input()
        });
        let negative = plan(CounterForceInput {
            muzzle_offset: -0.0,
            recoil: 0.0,
            previous_counter_force: -0.0,
            ..input()
        });
        assert_eq!(positive.message, CounterForceMessage::Stable);
        assert_eq!(negative.message, CounterForceMessage::Stable);
        assert_eq!(positive.delta.to_bits(), 0.0_f32.to_bits());
        assert_eq!(negative.delta.to_bits(), 0.0_f32.to_bits());
    }

    #[test]
    fn legacy_min_max_choose_the_right_operand_on_equal_values() {
        assert_eq!(p710_min(0.0_f32, -0.0).to_bits(), (-0.0_f32).to_bits());
        assert_eq!(p710_min(-0.0_f32, 0.0).to_bits(), 0.0_f32.to_bits());
        assert_eq!(p710_max(0.0_f32, -0.0).to_bits(), (-0.0_f32).to_bits());
        assert_eq!(p710_max(-0.0_f32, 0.0).to_bits(), 0.0_f32.to_bits());
    }

    #[test]
    fn invalid_or_pathological_inputs_use_cpp_fallback() {
        for invalid in [
            CounterForceInput {
                counter_force_max: 0.0,
                ..input()
            },
            CounterForceInput {
                max_increment: 0.0,
                ..input()
            },
            CounterForceInput {
                muzzle_offset: f32::NAN,
                ..input()
            },
            CounterForceInput {
                min_error_factor: f32::INFINITY,
                ..input()
            },
            CounterForceInput {
                burst_count: -1,
                ..input()
            },
            CounterForceInput {
                muzzle_offset: 2_000_000.0,
                recoil: -1.0,
                previous_counter_force: 0.0,
                ..input()
            },
        ] {
            assert!(prepare_counter_force(invalid).is_none());
        }
    }
}
