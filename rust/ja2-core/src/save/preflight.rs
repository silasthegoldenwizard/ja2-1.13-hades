#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rejection {
    Inventory,
    Attachment,
    Squad,
    Version,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailureMessage {
    Generic,
    InventoryResolution,
    InventoryProfile,
    SquadResolution,
}

pub const TACTICAL_TEAM_COUNT: usize = 5;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TacticalTeamPlan {
    pub rejection: Option<usize>,
    pub last: [u16; TACTICAL_TEAM_COUNT],
}

const INVENTORY_NEW: u8 = 1;
const ATTACHMENT_NEW: u8 = 1;
const RESOLUTION_640X480: i32 = 0;
const RESOLUTION_800X600: i32 = 2;
const RESOLUTION_1280X720: i32 = 4;

fn inventory_resolution_rejected(inventory: u8, resolution: i32) -> bool {
    inventory == INVENTORY_NEW && (RESOLUTION_640X480..RESOLUTION_800X600).contains(&resolution)
}

fn squad_resolution_rejected(squad: u8, resolution: i32) -> bool {
    (squad == 8 && resolution < RESOLUTION_800X600)
        || (squad == 10 && resolution < RESOLUTION_1280X720)
}

pub fn validate(
    inventory: u8,
    attachment: u8,
    squad: u8,
    version: u32,
    resolution: i32,
    profile_available: bool,
    cheat_enabled: bool,
) -> Result<(), Rejection> {
    if inventory == INVENTORY_NEW {
        if !profile_available || inventory_resolution_rejected(inventory, resolution) {
            return Err(Rejection::Inventory);
        }
    } else if attachment == ATTACHMENT_NEW {
        return Err(Rejection::Attachment);
    }

    if squad_resolution_rejected(squad, resolution) {
        return Err(Rejection::Squad);
    }
    if version < 65 && !cheat_enabled {
        return Err(Rejection::Version);
    }
    Ok(())
}

pub fn failure_message(
    inventory: u8,
    squad: u8,
    resolution: i32,
    profile_available: bool,
) -> FailureMessage {
    if inventory_resolution_rejected(inventory, resolution) {
        FailureMessage::InventoryResolution
    } else if inventory == INVENTORY_NEW && !profile_available {
        FailureMessage::InventoryProfile
    } else if squad_resolution_rejected(squad, resolution) {
        FailureMessage::SquadResolution
    } else {
        FailureMessage::Generic
    }
}

fn legacy_soldier_id(value: u16, total_soldiers: u16) -> u16 {
    value.min(total_soldiers)
}

fn legacy_team_count(first: u16, last: u16, total_soldiers: u16) -> i32 {
    let difference = legacy_soldier_id(last.wrapping_sub(first), total_soldiers);
    i32::from(legacy_soldier_id(
        difference.wrapping_add(1),
        total_soldiers,
    ))
}

fn legacy_last(first: u16, maximum: u32, total_soldiers: u16) -> u16 {
    let sum = legacy_soldier_id(first.wrapping_add(maximum as u16), total_soldiers);
    legacy_soldier_id(sum.wrapping_sub(1), total_soldiers)
}

pub fn tactical_teams(
    first: [u16; TACTICAL_TEAM_COUNT],
    last: [u16; TACTICAL_TEAM_COUNT],
    maximum: [u32; TACTICAL_TEAM_COUNT],
    total_soldiers: u16,
    networked: bool,
) -> TacticalTeamPlan {
    if networked {
        return TacticalTeamPlan {
            rejection: None,
            last,
        };
    }

    let mut grow = false;
    for team in 0..TACTICAL_TEAM_COUNT {
        let count = legacy_team_count(first[team], last[team], total_soldiers);
        let configured = maximum[team] as i32;
        if team != 0 && count < configured {
            grow = true;
        } else if count > configured {
            return TacticalTeamPlan {
                rejection: Some(team),
                last,
            };
        }
    }

    TacticalTeamPlan {
        rejection: None,
        last: if grow {
            std::array::from_fn(|team| legacy_last(first[team], maximum[team], total_soldiers))
        } else {
            last
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(
        inventory: u8,
        attachment: u8,
        squad: u8,
        version: u32,
        resolution: i32,
        profile: bool,
        cheat: bool,
    ) -> Result<(), Rejection> {
        if inventory == 1 {
            if !profile || (0..2).contains(&resolution) {
                return Err(Rejection::Inventory);
            }
        } else if attachment == 1 {
            return Err(Rejection::Attachment);
        }
        if (squad == 8 && resolution < 2) || (squad == 10 && resolution < 4) {
            return Err(Rejection::Squad);
        }
        if version < 65 && !cheat {
            return Err(Rejection::Version);
        }
        Ok(())
    }

    #[test]
    fn validation_matches_original_matrix() {
        for inventory in [0, 1, 2, u8::MAX] {
            for attachment in [0, 1, 2, u8::MAX] {
                for squad in [0, 7, 8, 9, 10, 11, u8::MAX] {
                    for version in [0, 64, 65, 119, 120, u32::MAX] {
                        for resolution in [i32::MIN, -1, 0, 1, 2, 3, 4, 5, i32::MAX] {
                            for profile in [false, true] {
                                for cheat in [false, true] {
                                    assert_eq!(
                                        validate(
                                            inventory, attachment, squad, version, resolution,
                                            profile, cheat,
                                        ),
                                        reference(
                                            inventory, attachment, squad, version, resolution,
                                            profile, cheat,
                                        )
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
    fn message_priority_is_independent_of_rejection_priority() {
        assert_eq!(
            validate(0, 1, 8, 120, 0, true, true),
            Err(Rejection::Attachment)
        );
        assert_eq!(
            failure_message(0, 8, 0, true),
            FailureMessage::SquadResolution
        );

        assert_eq!(
            validate(1, 0, 10, 120, 0, false, true),
            Err(Rejection::Inventory)
        );
        assert_eq!(
            failure_message(1, 10, 0, false),
            FailureMessage::InventoryResolution
        );
        assert_eq!(
            failure_message(1, 10, 4, false),
            FailureMessage::InventoryProfile
        );
    }

    #[test]
    fn exact_boundaries_and_flags() {
        assert_eq!(validate(1, 0, 6, 65, -1, true, false), Ok(()));
        assert_eq!(
            validate(1, 0, 6, 65, 0, true, false),
            Err(Rejection::Inventory)
        );
        assert_eq!(
            validate(1, 0, 6, 65, 1, true, false),
            Err(Rejection::Inventory)
        );
        assert_eq!(validate(1, 0, 6, 65, 2, true, false), Ok(()));
        assert_eq!(validate(0, 0, 8, 65, 1, true, false), Err(Rejection::Squad));
        assert_eq!(validate(0, 0, 8, 65, 2, true, false), Ok(()));
        assert_eq!(
            validate(0, 0, 10, 65, 3, true, false),
            Err(Rejection::Squad)
        );
        assert_eq!(validate(0, 0, 10, 65, 4, true, false), Ok(()));
        assert_eq!(
            validate(0, 0, 6, 64, 4, true, false),
            Err(Rejection::Version)
        );
        assert_eq!(validate(0, 0, 6, 64, 4, true, true), Ok(()));
    }

    #[test]
    fn tactical_team_rules_keep_original_order_and_player_exception() {
        let first = [0, 20, 40, 60, 80];
        let last = [4, 24, 44, 64, 84];

        assert_eq!(
            tactical_teams(first, last, [8, 5, 5, 5, 5], 1284, false),
            TacticalTeamPlan {
                rejection: None,
                last,
            }
        );
        assert_eq!(
            tactical_teams(first, last, [8, 6, 5, 5, 5], 1284, false),
            TacticalTeamPlan {
                rejection: None,
                last: [7, 25, 44, 64, 84],
            }
        );
        assert_eq!(
            tactical_teams(first, last, [4, 4, 4, 4, 4], 1284, false),
            TacticalTeamPlan {
                rejection: Some(0),
                last,
            }
        );
        assert_eq!(
            tactical_teams(first, last, [5, 6, 4, 4, 4], 1284, false),
            TacticalTeamPlan {
                rejection: Some(2),
                last,
            }
        );
    }

    #[test]
    fn tactical_network_and_legacy_integer_edges_match_the_wire_rules() {
        let first = [0, 20, 40, 60, u16::MAX];
        let last = [4, 24, 44, 64, 0];
        let maximum = [0, u32::MAX, 0x1_0001, 5, 5];
        assert_eq!(
            tactical_teams(first, last, maximum, 1284, true),
            TacticalTeamPlan {
                rejection: None,
                last,
            }
        );
        assert_eq!(
            tactical_teams(first, last, maximum, 1284, false).rejection,
            Some(0)
        );

        assert_eq!(legacy_team_count(10, 9, 1284), 1284);
        assert_eq!(legacy_team_count(0, u16::MAX, 1284), 1284);
        assert_eq!(legacy_last(20, 6, 1284), 25);
        assert_eq!(legacy_last(1280, 20, 1284), 1283);
        assert_eq!(legacy_last(0, 0, 1284), 1284);
        assert_eq!(legacy_last(u16::MAX, 2, 1284), 0);
    }
}
