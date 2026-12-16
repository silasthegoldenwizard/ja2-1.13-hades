#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SquadRow(pub [Option<u16>; 10]);

impl SquadRow {
    pub fn encode(&self) -> [i16; 10] {
        self.0
            .map(|id| id.map_or(-1, |id| i16::from_ne_bytes(id.to_ne_bytes())))
    }

    pub fn decode(saved: [i16; 10]) -> Option<Self> {
        let mut ids = [None; 10];
        for (slot, id) in ids.iter_mut().zip(saved) {
            match id {
                -1 => {}
                0..=1283 => *slot = Some(id as u16),
                _ => return None,
            }
        }
        Some(Self(ids))
    }

    pub fn order(&self, compact: bool) -> [u8; 10] {
        let mut slots = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let id = |slot: u8| self.0[usize::from(slot)];

        if compact {
            slots.sort_unstable_by_key(|&slot| (id(slot).is_none(), slot));
        } else {
            for i in 0..9 {
                if let Some(mut current) = id(slots[i]) {
                    for j in i + 1..10 {
                        if let Some(next) = id(slots[j]).filter(|&next| next < current) {
                            slots.swap(i, j);
                            current = next;
                        }
                    }
                }
            }
        }
        slots
    }
}

#[cfg(test)]
mod tests {
    use super::SquadRow;

    #[test]
    fn high_ids() {
        let row = SquadRow([
            Some(65535),
            Some(1284),
            Some(32768),
            Some(1283),
            None,
            None,
            None,
            None,
            None,
            None,
        ]);
        assert_eq!(
            row.encode(),
            [-1, 1284, i16::MIN, 1283, -1, -1, -1, -1, -1, -1]
        );
        assert_eq!(row.order(false), [3, 1, 2, 0, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn every_saved_value() {
        for id in i16::MIN..=i16::MAX {
            let expected = match id {
                -1 => Some(SquadRow([None; 10])),
                0..=1283 => Some(SquadRow([Some(id as u16); 10])),
                _ => None,
            };
            assert_eq!(SquadRow::decode([id; 10]), expected);
        }
    }

    #[test]
    fn every_occupancy_mask() {
        for mask in 0..1024 {
            let row = SquadRow(std::array::from_fn(|i| {
                (mask & (1 << i) != 0).then_some(9 - i as u16)
            }));
            assert_eq!(SquadRow::decode(row.encode()), Some(row));

            for compact in [false, true] {
                let order = row.order(compact);
                let mut permutation = order;
                permutation.sort_unstable();
                assert_eq!(permutation, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

                let ordered = order.map(|slot| row.0[usize::from(slot)]);
                if compact {
                    assert!(order
                        .map(|slot| (row.0[usize::from(slot)].is_none(), slot))
                        .is_sorted());
                } else {
                    assert_eq!(ordered.map(|id| id.is_some()), row.0.map(|id| id.is_some()));
                    assert!(ordered.into_iter().flatten().is_sorted());
                }
            }
        }
    }

    #[test]
    fn duplicates_holes_and_unstable_sort() {
        let saved = [3, 3, -1, 1, -1, -1, -1, -1, -1, -1];
        let row = SquadRow::decode(saved).unwrap();
        assert_eq!(row.encode(), saved);
        assert_eq!(row.order(false), [3, 1, 2, 0, 4, 5, 6, 7, 8, 9]);
        assert_eq!(row.order(true), [0, 1, 3, 2, 4, 5, 6, 7, 8, 9]);
    }
}
