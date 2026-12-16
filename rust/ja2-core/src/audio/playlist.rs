//! Order of the original track searches and the numbered mod extensions.

const ORIGINAL: [(u8, u8); 16] = [
    (0, 1),
    (1, 0),
    (2, 2),
    (2, 3),
    (2, 4),
    (2, 5),
    (3, 6),
    (3, 7),
    (3, 8),
    (4, 11),
    (4, 12),
    (4, 12),
    (7, 9),
    (8, 10),
    (9, 13),
    (10, 14),
];

const PREFIXES: [&[u8]; 11] = [
    br"MUSIC\Mainmenu_",
    br"MUSIC\Laptop_",
    br"MUSIC\Tactical_",
    br"MUSIC\Enemy_",
    br"MUSIC\Battle_",
    br"MUSIC\EnemyNight_",
    br"MUSIC\BattleNight_",
    br"MUSIC\Victory_",
    br"MUSIC\Death_",
    br"MUSIC\Creepy_",
    br"MUSIC\CreepyBattle_",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Search {
    Probe(u8),
    Original { list: u8, track: u8 },
    Numbered { list: u8, name: [u8; 32] },
}

/// A probe of the second battle track precedes a separate lookup. Even a
/// positive probe must not replace the lookup that supplies the file name.
pub fn search(position: u32, probe_hit: bool) -> Option<Search> {
    let index = position as usize;
    if let Some(&(list, track)) = ORIGINAL.get(index) {
        return Some(match index {
            10 => Search::Probe(track),
            11 if !probe_hit => Search::Original { list, track: 7 },
            _ => Search::Original { list, track },
        });
    }
    let slot = index - ORIGINAL.len();
    let list = slot / 100;
    let prefix = *PREFIXES.get(list)?;
    let number = (slot % 100) as u8;
    let mut name = [0; 32];
    let len = prefix.len();
    name[..len].copy_from_slice(prefix);
    name[len] = b'0' + number / 10;
    name[len + 1] = b'0' + number % 10;
    Some(Search::Numbered {
        list: list as u8,
        name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_second_lookup_depends_on_the_probe() {
        for position in 0..=1116 {
            let miss = search(position, false);
            let hit = search(position, true);
            match position {
                10 => assert_eq!(
                    (miss, hit),
                    (Some(Search::Probe(12)), Some(Search::Probe(12)))
                ),
                11 => {
                    assert_eq!(miss, Some(Search::Original { list: 4, track: 7 }));
                    assert_eq!(hit, Some(Search::Original { list: 4, track: 12 }));
                }
                _ => assert_eq!(miss, hit),
            }
        }
    }

    #[test]
    fn original_order_is_independent_of_directory_order() {
        let mut tracks = [0u32; 11];
        for i in 0..16 {
            if let Some(Search::Original { list, track }) = search(i, true) {
                let seq = &mut tracks[usize::from(list)];
                *seq = *seq * 16 + u32::from(track) + 1;
            }
        }
        assert_eq!(tracks, [2, 1, 0x3456, 0x789, 0xcd, 0, 0, 10, 11, 14, 15]);
    }

    #[test]
    fn all_numbered_names_are_distinct_with_two_digits_and_terminators() {
        let mut names = std::collections::BTreeSet::new();
        for position in 16..1116 {
            let Some(Search::Numbered { list, name }) = search(position, false) else {
                panic!("missing track {position}");
            };
            let end = name.iter().position(|&b| b == 0).unwrap();
            assert!(name[end..].iter().all(|&b| b == 0));
            let stem = std::str::from_utf8(&name[..end]).unwrap();
            assert_eq!(u32::from(list), (position - 16) / 100);
            assert!(stem.ends_with(&format!("_{:02}", (position - 16) % 100)));
            assert!(names.insert(name));
        }
        assert_eq!(names.len(), 1100);
        for pos in [1116, 1117, u32::MAX] {
            assert_eq!(search(pos, true), None);
        }
    }
}
