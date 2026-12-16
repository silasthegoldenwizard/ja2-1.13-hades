#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapableEnemyState {
    pub active: bool,
    pub in_sector: bool,
    pub dead: bool,
    pub life: i8,
    pub prisoner_of_war: bool,
    pub neutral: bool,
    pub side: u8,
}

pub fn is_capable_enemy(state: CapableEnemyState, ok_life: i8) -> bool {
    // P710's life threshold admits zero; the independent exclusions still apply.
    state.active
        && state.in_sector
        && !state.dead
        && (state.life == 0 || state.life >= ok_life)
        && !state.prisoner_of_war
        && !state.neutral
        && state.side != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK_LIFE: i8 = 15;

    fn capable() -> CapableEnemyState {
        CapableEnemyState {
            active: true,
            in_sector: true,
            dead: false,
            life: OK_LIFE,
            prisoner_of_war: false,
            neutral: false,
            side: 1,
        }
    }

    #[test]
    fn requires_active_hostile_sector_soldier() {
        assert!(is_capable_enemy(capable(), OK_LIFE));

        let mut cases = [capable(); 6];
        cases[0].active = false;
        cases[1].in_sector = false;
        cases[2].dead = true;
        cases[3].prisoner_of_war = true;
        cases[4].neutral = true;
        cases[5].side = 0;

        for state in cases {
            assert!(!is_capable_enemy(state, OK_LIFE));
        }
    }

    #[test]
    fn preserves_p710_life_boundaries() {
        for (life, expected) in [
            (i8::MIN, false),
            (-1, false),
            (0, true),
            (1, false),
            (OK_LIFE - 1, false),
            (OK_LIFE, true),
            (i8::MAX, true),
        ] {
            assert_eq!(
                is_capable_enemy(CapableEnemyState { life, ..capable() }, OK_LIFE),
                expected,
                "life={life}"
            );
        }
    }

    #[test]
    fn zero_life_still_obeys_dead_and_other_exclusions() {
        let zero_life = CapableEnemyState {
            life: 0,
            ..capable()
        };
        assert!(is_capable_enemy(zero_life, OK_LIFE));

        let mut cases = [zero_life; 6];
        cases[0].active = false;
        cases[1].in_sector = false;
        cases[2].dead = true;
        cases[3].prisoner_of_war = true;
        cases[4].neutral = true;
        cases[5].side = 0;

        for state in cases {
            assert!(!is_capable_enemy(state, OK_LIFE));
        }
    }

    #[test]
    fn side_and_threshold_keep_their_full_scalar_ranges() {
        assert!(is_capable_enemy(
            CapableEnemyState {
                side: u8::MAX,
                ..capable()
            },
            OK_LIFE
        ));
        assert!(is_capable_enemy(
            CapableEnemyState {
                life: 7,
                ..capable()
            },
            7
        ));
        assert!(!is_capable_enemy(
            CapableEnemyState {
                life: 6,
                ..capable()
            },
            7
        ));
    }
}
