pub fn faces(mut index: [u16; 200], face0: u16, offsets: [i8; 4]) -> [u16; 200] {
    if index[0] == 0 && face0 == 0 && offsets == [0; 4] {
        index[0] = u16::MAX;
    }
    for value in &mut index[1..] {
        if *value == 0 {
            *value = u16::MAX;
        }
    }
    index
}

pub fn archive(face_ids: [i16; 255]) -> ([u8; 255], u8) {
    let mut source = [u8::MAX; 255];
    let mut kept = 0_u8;
    for (position, face_id) in (0..u8::MAX).zip(face_ids) {
        if face_id != -1 {
            source[usize::from(kept)] = position;
            kept += 1;
        }
    }
    (source, kept)
}

#[cfg(test)]
mod tests {
    use super::{archive, faces};

    #[test]
    fn face_zero_rule() {
        for index0 in [0, 1, 0x8000, u16::MAX] {
            for face0 in [0, 1, 0x8000, u16::MAX] {
                for mask in 0..16 {
                    let offsets = core::array::from_fn(|i| {
                        if mask & (1 << i) == 0 {
                            0
                        } else {
                            [i8::MIN, -1, 1, i8::MAX][i]
                        }
                    });
                    let mut input = [0; 200];
                    input[0] = index0;
                    input[199] = 0x8000;
                    let mut expected = [u16::MAX; 200];
                    if index0 != 0 || face0 != 0 || mask != 0 {
                        expected[0] = index0;
                    }
                    expected[199] = 0x8000;
                    let output = faces(input, face0, offsets);
                    assert_eq!(output, expected);
                    assert_eq!(faces(output, face0, offsets), output);
                }
            }
        }
    }

    #[test]
    fn face_index_bits() {
        for base in (0..=u16::MAX).step_by(199) {
            let mut input = core::array::from_fn(|i| base.wrapping_add(i as u16).wrapping_sub(1));
            input[0] = 0;
            let output = faces(input, 1, [0; 4]);
            assert_eq!(output[0], 0);
            assert!(output[1..]
                .iter()
                .zip(&input[1..])
                .all(|(&out, &value)| { out == if value == 0 { u16::MAX } else { value } }));
            assert_eq!(faces(output, 1, [0; 4]), output);
        }
    }

    fn check_plan(ids: [i16; 255]) {
        let (source, kept) = archive(ids);
        let (prefix, tail) = source.split_at(usize::from(kept));
        let expected = ids
            .into_iter()
            .enumerate()
            .filter(|&(_, id)| id != -1)
            .map(|(i, _)| i);
        assert!(prefix.iter().copied().map(usize::from).eq(expected));
        assert!(tail.iter().all(|&position| position == u8::MAX));
    }

    #[test]
    fn archive_small_masks() {
        let positions = [0, 1, 2, 63, 127, 128, 253, 254];
        let tags = [i16::MIN, -2, 0, 1, 2, 256, i16::MAX - 1, i16::MAX];
        for mask in 0..256 {
            let mut ids = [-1; 255];
            for (bit, (position, tag)) in positions.into_iter().zip(tags).enumerate() {
                if mask & (1 << bit) != 0 {
                    ids[position] = tag;
                }
            }
            check_plan(ids);
        }
    }

    #[test]
    fn archive_all_signed_identity_bits() {
        for base in (0..=u16::MAX).step_by(255) {
            check_plan(core::array::from_fn(|i| {
                i16::from_ne_bytes(base.wrapping_add(i as u16).to_ne_bytes())
            }));
        }
    }

    fn compact(records: &mut [(i16, usize); 255]) -> usize {
        let (source, kept) = archive(records.map(|record| record.0));
        let kept = usize::from(kept);
        for (dest, &src) in source[..kept].iter().enumerate() {
            records[dest] = records[usize::from(src)];
        }
        for record in records[kept..].iter_mut().rev() {
            record.0 = -1;
        }
        kept
    }

    #[test]
    fn archive_repeated_compaction() {
        for ids in [
            [-1; 255],
            [0; 255],
            core::array::from_fn(|i| if i % 2 == 0 { -2 } else { -1 }),
            core::array::from_fn(|i| if i % 2 == 0 { -1 } else { i16::MAX }),
        ] {
            check_plan(ids);
            let original = core::array::from_fn(|i| (ids[i], i));
            let mut records = original;
            let kept = compact(&mut records);
            assert!(records[..kept]
                .iter()
                .copied()
                .eq(original.into_iter().filter(|&(id, _)| id != -1)));
            assert!(records[kept..]
                .iter()
                .zip(&original[kept..])
                .all(|(&record, &(_, payload))| record == (-1, payload)));
            let once = records;
            assert_eq!(compact(&mut records), kept);
            assert_eq!(records, once);
        }
    }
}
