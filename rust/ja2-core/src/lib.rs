#![forbid(unsafe_code)]

pub mod audio;
pub mod base_light;
mod capable_enemy;
mod counter_force;
mod daylight;
pub mod decode;
pub mod events;
pub mod fileman;
mod game_timer;
pub mod input;
pub mod laptop;
pub mod light_color;
pub mod light_creation;
pub mod light_face;
pub mod light_layers;
pub mod light_pass;
pub mod light_path;
pub mod light_ray;
pub mod light_sprite;
pub mod light_structure;
pub mod light_template;
pub mod light_tile;
pub mod light_transfer;
pub mod map;
pub mod media;
pub mod message_display;
pub mod message_route;
pub mod message_scroll;
pub mod movie;
pub mod object_palette;
mod palette;
pub mod platform;
pub mod rgb_distribution;
pub mod save;
pub mod shade_bank;
pub mod shade_cache;
pub mod shade_surfaces;
pub mod tile_light;
pub mod wall_pass;

pub use capable_enemy::{is_capable_enemy, CapableEnemyState};
pub use counter_force::{
    adjust_counter_force_accuracy_for_sight, finish_counter_force, prepare_counter_force,
    CounterForceInput, CounterForceMessage, CounterForcePlan,
};
pub use game_timer::{
    accepted_game_timer_tick, advance_game_timer_clocks, decide_game_timer_tick,
    next_game_timer_wait, update_game_timer_countdown, GameTimerClocks, GameTimerCountdown,
    GameTimerDecision, GameTimerError, GameTimerTick, GameTimerWait, GAME_TIMER_BASE_SLICE,
};
pub use palette::{rgb565_lighting_block, rgb565_palette_color, shaded_rgb565_palette_color};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KitEntryAction {
    Finish,
    KeepEmpty,
    Remove,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KitEntryConsumption {
    pub points_remaining: u16,
    pub status: i16,
    pub action: KitEntryAction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KitEntryError {
    ZeroDrainPercent,
}

pub fn consume_kit_entry(
    status: i16,
    points: u16,
    drain_percent: u16,
    keep_empty: bool,
) -> Result<KitEntryConsumption, KitEntryError> {
    if drain_percent == 0 {
        return Err(KitEntryError::ZeroDrainPercent);
    }

    let status_drain = (u32::from(points) * u32::from(drain_percent)) / 100;
    if status > 0 && status_drain < u32::from(status as u16) {
        return Ok(KitEntryConsumption {
            points_remaining: 0,
            status: status - status_drain as i16,
            action: KitEntryAction::Finish,
        });
    }

    let empty_status = i32::from(keep_empty);
    let available_status = (i32::from(status) - empty_status).max(0) as u16;
    // P710 narrows this quotient to UINT16 before subtracting available points.
    let available_points = ((u32::from(available_status) * 100) / u32::from(drain_percent)) as u16;
    let points_remaining = points - points.min(available_points);
    if keep_empty {
        Ok(KitEntryConsumption {
            points_remaining,
            status: 1,
            action: KitEntryAction::KeepEmpty,
        })
    } else {
        Ok(KitEntryConsumption {
            points_remaining,
            status: 0,
            action: KitEntryAction::Remove,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_exact_and_exhausted_entries() {
        assert_eq!(
            consume_kit_entry(50, 25, 80, false),
            Ok(KitEntryConsumption {
                points_remaining: 0,
                status: 30,
                action: KitEntryAction::Finish,
            })
        );
        assert_eq!(
            consume_kit_entry(20, 25, 80, false),
            Ok(KitEntryConsumption {
                points_remaining: 0,
                status: 0,
                action: KitEntryAction::Remove,
            })
        );
        assert_eq!(
            consume_kit_entry(20, 100, 80, false),
            Ok(KitEntryConsumption {
                points_remaining: 75,
                status: 0,
                action: KitEntryAction::Remove,
            })
        );
    }

    #[test]
    fn refillable_entry_keeps_status_one() {
        assert_eq!(
            consume_kit_entry(21, 100, 100, true),
            Ok(KitEntryConsumption {
                points_remaining: 80,
                status: 1,
                action: KitEntryAction::KeepEmpty,
            })
        );
        assert_eq!(
            consume_kit_entry(1, 100, 100, true),
            Ok(KitEntryConsumption {
                points_remaining: 100,
                status: 1,
                action: KitEntryAction::KeepEmpty,
            })
        );
        assert_eq!(
            consume_kit_entry(i16::MIN, 100, 100, true),
            Ok(KitEntryConsumption {
                points_remaining: 100,
                status: 1,
                action: KitEntryAction::KeepEmpty,
            })
        );
    }

    #[test]
    fn zero_drain_is_owned_by_the_cpp_special_case() {
        assert_eq!(
            consume_kit_entry(50, 10, 0, false),
            Err(KitEntryError::ZeroDrainPercent)
        );
    }

    #[test]
    fn preserves_p710_integer_edges() {
        assert_eq!(
            consume_kit_entry(50, u16::MAX, 32_868, false),
            Ok(KitEntryConsumption {
                points_remaining: u16::MAX,
                status: 0,
                action: KitEntryAction::Remove,
            })
        );
        assert_eq!(
            consume_kit_entry(i16::MAX, u16::MAX, 50, false),
            Ok(KitEntryConsumption {
                points_remaining: 1,
                status: 0,
                action: KitEntryAction::Remove,
            })
        );
        assert_eq!(
            consume_kit_entry(-1, 25, 80, false),
            Ok(KitEntryConsumption {
                points_remaining: 25,
                status: 0,
                action: KitEntryAction::Remove,
            })
        );
    }

    #[test]
    fn zero_point_request_finishes_without_drain() {
        assert_eq!(
            consume_kit_entry(50, 0, 80, false),
            Ok(KitEntryConsumption {
                points_remaining: 0,
                status: 50,
                action: KitEntryAction::Finish,
            })
        );
    }
}
