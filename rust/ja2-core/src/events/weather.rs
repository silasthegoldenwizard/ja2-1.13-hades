#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Cell {
    pub wet: u8,
    pub handled: u8,
    pub chance: u8,
}

const TARGET_COUNT: usize = 255;

pub(super) fn sector_id(x: i16, y: i16) -> u8 {
    // SECTOR rechnet mit int und kürzt erst das Ergebnis auf ein Byte.
    ((i32::from(y) - 1) * 16 + i32::from(x) - 1) as u8
}

fn neighbors(sector: u8) -> impl Iterator<Item = usize> {
    let x = i16::from(sector % 16) + 1;
    let y = i16::from(sector / 16) + 1;

    // Links und oben gelten auch bei Koordinate 1.
    [
        sector_id(x - 1, y),
        if x < 15 { sector_id(x + 1, y) } else { 0 },
        sector_id(x, y - 1),
        if y < 15 { sector_id(x, y + 1) } else { 0 },
    ]
    .into_iter()
    .filter(|&index| index != 0)
    .map(usize::from)
}

fn chance(draw: &mut impl FnMut(u32) -> u32, threshold: u8) -> bool {
    draw(100) < u32::from(threshold)
}

/// Verteilt eine Wetterart in der Reihenfolge der ursprünglichen Sektorabfragen.
/// Die externe Quelle liefert pro Aufruf einen Wert unterhalb der exklusiven Grenze.
/// Sektor 255 kann Quelle sein, bekommt selbst aber kein neues Wetter.
pub fn distribute(cells: &mut [Cell; 256], mut draw: impl FnMut(u32) -> u32) {
    let total: u32 = cells[..TARGET_COUNT]
        .iter()
        .map(|cell| u32::from(cell.chance))
        .sum();
    if total == 0 {
        return;
    }

    let ticket = draw(total);
    let mut cumulative = 0;
    let seed = cells[..TARGET_COUNT]
        .iter()
        .position(|cell| {
            cumulative += u32::from(cell.chance);
            ticket < cumulative
        })
        .unwrap_or(0);
    cells[seed].wet = 1;
    cells[seed].handled = 1;

    loop {
        let mut spread = false;
        for sector in 0_u8..255 {
            let index = usize::from(sector);
            let cell = cells[index];
            if cell.handled != 0 {
                continue;
            }
            if cell.chance == 0 {
                cells[index].handled = 1;
                continue;
            }

            // Jeder passende Nachbar würfelt, auch nach einem Treffer.
            for adjacent in neighbors(sector) {
                let source = cells[adjacent];
                if source.handled != 0 && source.wet != 0 {
                    let wet = chance(&mut draw, cell.chance);
                    cells[index].wet = u8::from(wet);
                    cells[index].handled = 1;
                    spread |= wet;
                }
            }
        }
        if !spread {
            break;
        }
    }

    // Spätere Sektoren sehen gefüllte Lücken sofort. Das Bearbeitungsflag bleibt erhalten.
    for sector in 0_u8..255 {
        let index = usize::from(sector);
        if cells[index].wet != 0 || cells[index].chance == 0 {
            continue;
        }
        let wet_neighbors = neighbors(sector)
            .filter(|&adjacent| cells[adjacent].wet != 0)
            .count();
        if wet_neighbors >= 4 || (wet_neighbors == 3 && chance(&mut draw, 66)) {
            cells[index].wet = 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANCHOR: usize = 170;

    fn run(cells: &mut [Cell; 256], script: &[(u32, u32)]) {
        let mut draws = script.iter();
        distribute(cells, |bound| {
            let &(expected, value) = draws.next().expect("zusätzlicher Abruf");
            assert_eq!(bound, expected);
            value
        });
        assert!(draws.next().is_none(), "fehlender Abruf");
    }

    fn mark(cells: &mut [Cell; 256], index: usize) {
        cells[index].wet = 1;
        cells[index].handled = 1;
    }

    fn seeded(mut cells: [Cell; 256], seed: usize) -> [Cell; 256] {
        for cell in &mut cells[..TARGET_COUNT] {
            if cell.chance == 0 && cell.handled == 0 {
                cell.handled = 1;
            }
        }
        mark(&mut cells, seed);
        cells
    }

    #[test]
    fn zero_sum_leaves_all_bytes_unchanged() {
        let mut cells = [Cell::default(); 256];
        cells[0].wet = 42;
        cells[1].handled = 17;
        cells[255].chance = 255;
        let expected = cells;
        run(&mut cells, &[]);
        assert_eq!(cells, expected);
    }

    #[test]
    fn edges_wrap_before_excluding_zero() {
        for (target, source, reaches) in [
            (16, 15, true),
            (1, 241, true),
            (0, 255, true),
            (15, 255, true),
            (1, 0, false),
            (77, 78, true),
            (78, 79, false),
            (212, 228, true),
            (228, 244, false),
        ] {
            let mut cells = [Cell::default(); 256];
            cells[ANCHOR].chance = 1;
            cells[target].chance = 50;
            cells[255].chance = 255;
            cells[source].wet = 9;
            cells[source].handled = 7;
            let mut expected = seeded(cells, ANCHOR);
            let ticket = if target < ANCHOR { 50 } else { 0 };
            if reaches {
                mark(&mut expected, target);
                run(&mut cells, &[(51, ticket), (100, 49)]);
            } else {
                run(&mut cells, &[(51, ticket)]);
            }
            assert_eq!(cells, expected, "Ziel {target}, Quelle {source}");
        }
    }

    #[test]
    fn every_matching_neighbor_overwrites_the_previous_roll() {
        for (first, last, wet) in [(49, 50, 0), (50, 49, 1)] {
            let mut cells = [Cell::default(); 256];
            cells[ANCHOR].chance = 1;
            cells[68].chance = 50;
            mark(&mut cells, 67);
            mark(&mut cells, 69);
            let mut expected = seeded(cells, ANCHOR);
            expected[68].handled = 1;
            expected[68].wet = wet;
            run(&mut cells, &[(51, 50), (100, first), (100, last)]);
            assert_eq!(cells, expected);
        }
    }

    #[test]
    fn spread_revisits_earlier_sectors_and_preserves_unassigned_flags() {
        let mut cells = [Cell::default(); 256];
        cells[33].chance = 40;
        cells[34].chance = 80;
        cells[35].chance = 1;
        cells[36].wet = 19;
        cells[37] = Cell {
            wet: 23,
            handled: 27,
            chance: 99,
        };
        let mut expected = seeded(cells, 35);
        mark(&mut expected, 34);
        mark(&mut expected, 33);
        run(&mut cells, &[(220, 120), (100, 79), (100, 39)]);
        assert_eq!(cells, expected);
    }

    #[test]
    fn four_wet_neighbors_fill_a_hole_without_a_roll() {
        let mut cells = [Cell::default(); 256];
        cells[ANCHOR].chance = 1;
        cells[68].chance = 50;
        for adjacent in [67, 69, 52, 84] {
            mark(&mut cells, adjacent);
        }
        let mut expected = seeded(cells, ANCHOR);
        mark(&mut expected, 68);
        run(
            &mut cells,
            &[(51, 50), (100, 99), (100, 99), (100, 99), (100, 99)],
        );
        assert_eq!(cells, expected);
    }

    #[test]
    fn hole_fill_uses_wet_alone_and_updates_in_place() {
        for roll in [65, 66] {
            let mut cells = [Cell::default(); 256];
            cells[ANCHOR].chance = 1;
            cells[68].chance = 1;
            cells[69].chance = 1;
            for adjacent in [67, 52, 84, 70, 53, 85] {
                cells[adjacent].wet = 9;
                cells[adjacent].chance = 1;
            }
            let mut expected = seeded(cells, ANCHOR);
            if roll == 65 {
                expected[68].wet = 1;
                expected[69].wet = 1;
                run(&mut cells, &[(9, 8), (100, roll)]);
            } else {
                run(&mut cells, &[(9, 8), (100, roll), (100, roll)]);
            }
            assert_eq!(cells, expected);
        }
    }

    #[test]
    fn max_sum_and_out_of_range_seed_draws_stay_in_bounds() {
        for (roll, seed) in [
            (65_024, 254),
            (65_025, 0),
            (i32::MAX as u32, 0),
            (0x8000_0000, 0),
            (u32::MAX, 0),
        ] {
            let mut cells = [Cell {
                wet: 0,
                handled: 13,
                chance: 255,
            }; 256];
            let mut expected = cells;
            mark(&mut expected, seed);
            run(&mut cells, &[(65_025, roll)]);
            assert_eq!(cells, expected);
        }
    }

    #[test]
    fn chance_compares_raw_draw_without_clamping() {
        for (roll, wet) in [(100, 1), (254, 1), (255, 0), (u32::MAX, 0)] {
            let mut cells = [Cell::default(); 256];
            cells[ANCHOR].chance = 1;
            cells[68].chance = 255;
            mark(&mut cells, 67);
            let mut expected = seeded(cells, ANCHOR);
            expected[68].wet = wet;
            expected[68].handled = 1;
            run(&mut cells, &[(256, 255), (100, roll)]);
            assert_eq!(cells, expected);
        }
    }
}
