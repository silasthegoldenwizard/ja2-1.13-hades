#![deny(unsafe_code)]

use ja2_core::{
    adjust_counter_force_accuracy_for_sight, finish_counter_force, is_capable_enemy,
    prepare_counter_force, CapableEnemyState, CounterForceInput, CounterForceMessage,
    CounterForcePlan as CoreCounterForcePlan,
};
use std::panic::catch_unwind;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ja2CounterForcePlan {
    pub accepted: u32,
    pub random_bound: u32,
    pub delta: f32,
    pub min_error: f32,
    pub message: u32,
}

fn counter_force_message(message: CounterForceMessage) -> u32 {
    match message {
        CounterForceMessage::Stable => 1,
        CounterForceMessage::StationaryTowardTarget => 2,
        CounterForceMessage::AtTargetReversing => 3,
        CounterForceMessage::MovingAwayReversing => 4,
        CounterForceMessage::OvershootDecreasing => 5,
        CounterForceMessage::AdvancingIncreasing => 6,
        CounterForceMessage::AdvancingSteady => 7,
    }
}

fn ffi_counter_force_plan(plan: CoreCounterForcePlan) -> Ja2CounterForcePlan {
    Ja2CounterForcePlan {
        accepted: 1,
        random_bound: plan.random_bound,
        delta: plan.delta,
        min_error: plan.min_error,
        message: counter_force_message(plan.message),
    }
}

// The internal C ABI requires a stable symbol name that the installed cbindgen recognizes.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_tactical_is_capable_enemy(
    active: u8,
    in_sector: u8,
    dead: u8,
    life: i8,
    prisoner_of_war: u8,
    neutral: u8,
    side: u8,
    ok_life: i8,
) -> u8 {
    catch_unwind(|| {
        u8::from(is_capable_enemy(
            CapableEnemyState {
                active: active != 0,
                in_sector: in_sector != 0,
                dead: dead != 0,
                life,
                prisoner_of_war: prisoner_of_war != 0,
                neutral: neutral != 0,
                side,
            },
            ok_life,
        ))
    })
    .unwrap_or(0)
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_tactical_counter_force_plan(
    accuracy: u32,
    counter_force_max: f32,
    muzzle_offset: f32,
    recoil: f32,
    previous_counter_force: f32,
    intended_bullets: u32,
    burst_count: i8,
    attacking_second_hand: u8,
    valid_second_hand_burst: u8,
    max_increment: f32,
    min_error_factor: f32,
) -> Ja2CounterForcePlan {
    catch_unwind(|| {
        prepare_counter_force(CounterForceInput {
            accuracy,
            counter_force_max,
            muzzle_offset,
            recoil,
            previous_counter_force,
            intended_bullets,
            burst_count,
            attacking_second_hand: attacking_second_hand != 0,
            valid_second_hand_burst: valid_second_hand_burst != 0,
            max_increment,
            min_error_factor,
        })
        .map_or_else(Ja2CounterForcePlan::default, ffi_counter_force_plan)
    })
    .unwrap_or_default()
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_tactical_counter_force_finish(
    delta: f32,
    min_error: f32,
    random_error: u32,
    positive_error: u8,
) -> f32 {
    catch_unwind(|| {
        finish_counter_force(
            CoreCounterForcePlan {
                delta,
                min_error,
                random_bound: 0,
                message: CounterForceMessage::Stable,
            },
            random_error,
            positive_error != 0,
        )
    })
    .unwrap_or(0.0)
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_tactical_adjust_counter_force_accuracy(
    accuracy: u32,
    range: u32,
    sight_range: i32,
    visibility_penalty: u8,
) -> u32 {
    catch_unwind(|| {
        adjust_counter_force_accuracy_for_sight(accuracy, range, sight_range, visibility_penalty)
    })
    .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    const OK_LIFE: i8 = 15;

    fn capable() -> u8 {
        ja2_tactical_is_capable_enemy(1, 1, 0, OK_LIFE, 0, 0, 1, OK_LIFE)
    }

    #[test]
    fn maps_the_core_decision_to_canonical_u8() {
        assert_eq!(capable(), 1);
        assert_eq!(
            ja2_tactical_is_capable_enemy(1, 1, 0, OK_LIFE - 1, 0, 0, 1, OK_LIFE),
            0
        );
        assert_eq!(
            ja2_tactical_is_capable_enemy(1, 1, 0, 0, 0, 0, 1, OK_LIFE),
            1
        );
    }

    #[test]
    fn accepts_noncanonical_c_truth_values() {
        assert_eq!(
            ja2_tactical_is_capable_enemy(255, 2, 0, OK_LIFE, 0, 0, 255, OK_LIFE),
            1
        );
        assert_eq!(
            ja2_tactical_is_capable_enemy(255, 2, 3, OK_LIFE, 0, 0, 255, OK_LIFE),
            0
        );
        assert_eq!(
            ja2_tactical_is_capable_enemy(255, 2, 0, OK_LIFE, 4, 0, 255, OK_LIFE),
            0
        );
        assert_eq!(
            ja2_tactical_is_capable_enemy(255, 2, 0, OK_LIFE, 0, 5, 255, OK_LIFE),
            0
        );
    }

    #[test]
    fn always_returns_a_canonical_boolean() {
        for active in [0, 1, 255] {
            for in_sector in [0, 1, 255] {
                for dead in [0, 1, 255] {
                    for prisoner_of_war in [0, 1, 255] {
                        for neutral in [0, 1, 255] {
                            for life in [i8::MIN, -1, 0, 14, 15, i8::MAX] {
                                for side in [0, 1, 255] {
                                    assert!(
                                        ja2_tactical_is_capable_enemy(
                                            active,
                                            in_sector,
                                            dead,
                                            life,
                                            prisoner_of_war,
                                            neutral,
                                            side,
                                            OK_LIFE,
                                        ) <= 1
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn counter_force_plan_layout_is_stable_for_c() {
        assert_eq!(size_of::<Ja2CounterForcePlan>(), 20);
        assert_eq!(align_of::<Ja2CounterForcePlan>(), 4);
        assert_eq!(offset_of!(Ja2CounterForcePlan, accepted), 0);
        assert_eq!(offset_of!(Ja2CounterForcePlan, random_bound), 4);
        assert_eq!(offset_of!(Ja2CounterForcePlan, delta), 8);
        assert_eq!(offset_of!(Ja2CounterForcePlan, min_error), 12);
        assert_eq!(offset_of!(Ja2CounterForcePlan, message), 16);
    }

    #[test]
    fn counter_force_plan_maps_core_result_and_rejection() {
        assert_eq!(
            ja2_tactical_counter_force_plan(100, 10.0, 2.0, 1.0, -2.0, 1, 1, 0, 0, 1.0, 0.1,),
            Ja2CounterForcePlan {
                accepted: 1,
                random_bound: 100,
                delta: 0.0,
                min_error: 0.1,
                message: 7,
            }
        );
        assert_eq!(
            ja2_tactical_counter_force_plan(100, 10.0, 2.0, 1.0, -2.0, 1, 1, 0, 0, 0.0, 0.1,),
            Ja2CounterForcePlan::default()
        );
    }

    #[test]
    fn counter_force_plan_accepts_noncanonical_c_truth_values() {
        assert_eq!(
            ja2_tactical_counter_force_plan(100, 10.0, 2.0, -3.0, 0.0, 2, 3, 2, 255, 1.0, 0.1,),
            ja2_tactical_counter_force_plan(100, 10.0, 2.0, -3.0, 0.0, 2, 3, 1, 1, 1.0, 0.1,)
        );
    }

    #[test]
    fn counter_force_messages_keep_stable_abi_codes() {
        assert_eq!(counter_force_message(CounterForceMessage::Stable), 1);
        assert_eq!(
            counter_force_message(CounterForceMessage::StationaryTowardTarget),
            2
        );
        assert_eq!(
            counter_force_message(CounterForceMessage::AtTargetReversing),
            3
        );
        assert_eq!(
            counter_force_message(CounterForceMessage::MovingAwayReversing),
            4
        );
        assert_eq!(
            counter_force_message(CounterForceMessage::OvershootDecreasing),
            5
        );
        assert_eq!(
            counter_force_message(CounterForceMessage::AdvancingIncreasing),
            6
        );
        assert_eq!(
            counter_force_message(CounterForceMessage::AdvancingSteady),
            7
        );
    }

    #[test]
    fn counter_force_finish_and_sight_scaling_map_scalar_results() {
        assert!((ja2_tactical_counter_force_finish(1.0, 0.1, 250, 7) - 1.35).abs() < 0.00001);
        assert!((ja2_tactical_counter_force_finish(1.0, 0.1, 250, 0) - 0.65).abs() < 0.00001);
        assert_eq!(
            ja2_tactical_adjust_counter_force_accuracy(80, 100, 100, 2),
            40
        );
        assert_eq!(
            ja2_tactical_adjust_counter_force_accuracy(u32::MAX, u32::MAX, 1, 1),
            100
        );
    }
}
