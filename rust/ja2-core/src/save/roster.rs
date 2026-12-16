const SLOT_MASK: u16 = (1 << 10) - 1;
const ROW_MASK: u64 = (1 << 40) - 1;

pub const IN_TRANSIT: i8 = 44;
pub const POW: i8 = 59;
pub const MINIEVENT: i8 = 83;
pub const REBELCOMMAND: i8 = 84;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slots {
    pub count: u8,
    pub full: bool,
    pub first: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
    pub first: Option<u8>,
    pub empty: Option<u8>,
    pub last: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub x: i16,
    pub y: i16,
    pub z: i8,
    pub moving: u8,
}

pub fn slots(mask: u16, limit: u8) -> Slots {
    let mask = mask & SLOT_MASK;
    let count = mask.count_ones() as u8;
    Slots {
        count,
        full: count >= limit,
        first: first_bit(u64::from(mask)),
    }
}

fn first_bit(mask: u64) -> Option<u8> {
    (mask != 0).then(|| mask.trailing_zeros() as u8)
}

pub fn rows(mask: u64) -> Rows {
    let mask = mask & ROW_MASK;
    Rows {
        first: first_bit(mask),
        empty: first_bit(ROW_MASK ^ mask),
        last: (mask != 0).then(|| (u64::BITS - 1 - mask.leading_zeros()) as u8),
    }
}

pub fn sector(member: Position, assignment: i8, leader: Option<Position>) -> bool {
    member.moving != 1
        && !matches!(assignment, IN_TRANSIT | POW | MINIEVENT | REBELCOMMAND)
        && leader.is_none_or(|leader| {
            leader.moving != 1 && (member.x, member.y, member.z) == (leader.x, leader.y, leader.z)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_slot_masks_and_limits() {
        for mask in 0..=u16::MAX {
            let enabled = (0..10).filter(|&i| mask & (1 << i) != 0);
            let first = enabled.clone().next();
            let count = enabled.count() as u8;
            for limit in [0, 1, 6, 8, 10, 11, 255] {
                assert_eq!(
                    slots(mask, limit),
                    Slots {
                        count,
                        full: count >= limit,
                        first
                    }
                );
            }
        }
    }

    #[test]
    fn row_edges_and_high_bits() {
        let all = (1_u64 << 40) - 1;
        for high in [0, 1 << 40, 1 << 63, !all] {
            assert_eq!(
                rows(high),
                Rows {
                    first: None,
                    empty: Some(0),
                    last: None
                }
            );
            assert_eq!(
                rows(high | all),
                Rows {
                    first: Some(0),
                    empty: None,
                    last: Some(39)
                }
            );
            for i in 0..40 {
                let bit = 1 << i;
                assert_eq!(
                    rows(high | bit),
                    Rows {
                        first: Some(i),
                        empty: Some(u8::from(i == 0)),
                        last: Some(i)
                    }
                );
                assert_eq!(
                    rows(high | (all ^ bit)),
                    Rows {
                        first: Some(u8::from(i == 0)),
                        empty: Some(i),
                        last: Some(39 - u8::from(i == 39)),
                    }
                );
            }
        }
    }

    #[test]
    fn assignments_coordinates_and_movement() {
        for assignment in i8::MIN..=i8::MAX {
            for moving in 0..=2 {
                let member = Position {
                    x: -7,
                    y: 13,
                    z: -2,
                    moving,
                };
                let allowed = moving != 1 && ![44, 59, 83, 84].contains(&assignment);
                assert_eq!(sector(member, assignment, None), allowed);
                for leader_moving in 0..=2 {
                    for dx in -1..=1 {
                        for dy in -1..=1 {
                            for dz in -1..=1 {
                                let leader = Position {
                                    x: member.x + dx,
                                    y: member.y + dy,
                                    z: member.z + dz,
                                    moving: leader_moving,
                                };
                                assert_eq!(
                                    sector(member, assignment, Some(leader)),
                                    allowed && leader_moving != 1 && (dx, dy, dz) == (0, 0, 0)
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
