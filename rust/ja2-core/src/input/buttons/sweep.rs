const BUTTONS: u32 = 400;
const IMAGES: u32 = 256;
const SKINS: u32 = 40;
const ICONS: u32 = 40;

const GENERIC: u32 = 32;
const SELF_DELETE_IMAGE: u32 = 128;
const DELETION_PENDING: u32 = 256;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vacancy {
    pub generation: u64,
    pub next: u64,
    pub index: u32,
}

pub fn vacancy(
    occupied: [u64; 7],
    count: u32,
    initialized: bool,
    closing: bool,
    generation: u64,
) -> Option<Vacancy> {
    if !initialized || closing || count > BUTTONS {
        return None;
    }
    let next = generation.checked_add(1)?;
    for (word, bits) in occupied.into_iter().enumerate() {
        let base = word as u32 * 64;
        if base >= count {
            break;
        }
        if bits != u64::MAX {
            let index = base + (!bits).trailing_zeros();
            return (index < count).then_some(Vacancy {
                generation,
                next,
                index,
            });
        }
    }
    None
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ButtonMatch {
    pub index: u32,
    pub flags: u32,
    pub image: u32,
}

pub trait SweepHost {
    fn find(&mut self, start: u32, required_flags: u32) -> Option<ButtonMatch>;
    fn retire(&mut self, index: u32);
    fn pending(&mut self, word: u32) -> u64;
    fn unload(&mut self, image: u32);
    fn closing(&mut self) -> bool;
    fn count(&mut self) -> u32;
    fn skin(&mut self, index: u32);
    fn icon(&mut self, index: u32);
    fn remaining(&mut self) -> bool;
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SweepStatus {
    #[default]
    Skipped,
    Done,
    ShutdownReady,
    ShutdownResourcesRemain,
    Invalid,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SweepResult {
    pub status: SweepStatus,
    pub retired: u32,
    pub automatic: u32,
    pub pending: u32,
    pub released: u32,
}

pub fn sweep<H: SweepHost>(depth: u32, dispatch: bool, host: Option<H>) -> SweepResult {
    let mut result = SweepResult::default();
    if depth != 0 || dispatch {
        return result;
    }
    result.status = SweepStatus::Invalid;
    let Some(mut host) = host else {
        return result;
    };

    let mut start = 0;
    while start < BUTTONS {
        let Some(button) = host.find(start, DELETION_PENDING) else {
            break;
        };
        if button.index < start || button.index >= BUTTONS || button.flags & DELETION_PENDING == 0 {
            return result;
        }
        host.retire(button.index);
        result.retired += 1;
        if button.flags & SELF_DELETE_IMAGE != 0
            && button.flags & GENERIC == 0
            && button.image < IMAGES
        {
            host.unload(button.image);
            result.automatic += 1;
        }
        start = button.index + 1;
    }

    for word in 0..IMAGES / 64 {
        let mut first = 0;
        while first < 64 {
            let bit = (host.pending(word) & (u64::MAX << first)).trailing_zeros();
            if bit == 64 {
                break;
            }
            host.unload(word * 64 + bit);
            result.pending += 1;
            first = bit + 1;
        }
    }

    if !host.closing() {
        result.status = SweepStatus::Done;
        return result;
    }
    if let Some(button) = host.find(0, 0) {
        if button.index < BUTTONS {
            result.status = SweepStatus::Done;
        }
        return result;
    }

    let mut index = 0;
    loop {
        let count = host.count();
        if count > IMAGES {
            return result;
        }
        if index >= count {
            break;
        }
        host.unload(index);
        result.released += 1;
        index += 1;
    }
    for index in 0..SKINS {
        host.skin(index);
    }
    for index in 0..ICONS {
        host.icon(index);
    }
    result.status = if host.remaining() {
        SweepStatus::ShutdownResourcesRemain
    } else {
        SweepStatus::ShutdownReady
    };
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Debug, Eq, PartialEq)]
    enum Call {
        Find(u32, u32),
        Retire(u32),
        Pending(u32),
        Unload(u32),
        Closing,
        Count,
        Skin(u32),
        Icon(u32),
        Remaining,
    }

    #[derive(Default)]
    struct Mock {
        trace: Vec<Call>,
        found: VecDeque<Option<ButtonMatch>>,
        counts: VecDeque<u32>,
        masks: [u64; 4],
        closing: bool,
        remaining: bool,
    }

    impl SweepHost for &mut Mock {
        fn find(&mut self, start: u32, flags: u32) -> Option<ButtonMatch> {
            self.trace.push(Call::Find(start, flags));
            self.found.pop_front().unwrap()
        }

        fn retire(&mut self, index: u32) {
            self.trace.push(Call::Retire(index));
        }

        fn pending(&mut self, word: u32) -> u64 {
            self.trace.push(Call::Pending(word));
            self.masks[word as usize]
        }

        fn unload(&mut self, image: u32) {
            self.trace.push(Call::Unload(image));
            if image == 2 {
                self.masks[0] |= (1 << 1) | (1 << 4);
            }
        }

        fn closing(&mut self) -> bool {
            self.trace.push(Call::Closing);
            self.closing
        }

        fn count(&mut self) -> u32 {
            self.trace.push(Call::Count);
            self.counts.pop_front().unwrap()
        }

        fn skin(&mut self, index: u32) {
            self.trace.push(Call::Skin(index));
        }

        fn icon(&mut self, index: u32) {
            self.trace.push(Call::Icon(index));
        }

        fn remaining(&mut self) -> bool {
            self.trace.push(Call::Remaining);
            self.remaining
        }
    }

    fn button(index: u32, flags: u32, image: u32) -> ButtonMatch {
        ButtonMatch {
            index,
            flags,
            image,
        }
    }

    fn empty_pass() -> Vec<Call> {
        use Call::*;
        vec![
            Find(0, 256),
            Pending(0),
            Pending(1),
            Pending(2),
            Pending(3),
            Closing,
        ]
    }

    #[test]
    fn vacancy_bounds_and_generation() {
        for index in 0..400 {
            let mut bits = [u64::MAX; 7];
            bits[index / 64] &= !(1 << (index % 64));
            assert_eq!(
                vacancy(bits, 400, true, false, u64::MAX - 1),
                Some(Vacancy {
                    generation: u64::MAX - 1,
                    next: u64::MAX,
                    index: index as u32,
                })
            );
            assert_eq!(vacancy(bits, index as u32, true, false, 0), None);
        }
        assert_eq!(vacancy([0; 7], 400, true, false, 7).unwrap().index, 0);
        assert_eq!(vacancy([u64::MAX; 7], 400, true, false, 0), None);
        assert_eq!(vacancy([0; 7], 401, true, false, 0), None);
        assert_eq!(vacancy([0; 7], 400, false, false, 0), None);
        assert_eq!(vacancy([0; 7], 400, true, true, 0), None);
        assert_eq!(vacancy([0; 7], 400, true, false, u64::MAX), None);
    }

    #[test]
    fn retirement_and_live_pending_order() {
        use Call::*;
        let last = 1_u64 << 63;
        let mut host = Mock {
            found: [
                Some(button(0, DELETION_PENDING | SELF_DELETE_IMAGE, 5)),
                Some(button(1, DELETION_PENDING | SELF_DELETE_IMAGE, 256)),
                Some(button(
                    399,
                    DELETION_PENDING | SELF_DELETE_IMAGE | GENERIC,
                    7,
                )),
            ]
            .into(),
            masks: [last | (1 << 2) | (1 << 5), last, last, last],
            ..Mock::default()
        };
        assert_eq!(
            sweep(0, false, Some(&mut host)),
            SweepResult {
                status: SweepStatus::Done,
                retired: 3,
                automatic: 1,
                pending: 7,
                released: 0,
            }
        );
        assert_eq!(
            host.trace,
            [
                Find(0, 256),
                Retire(0),
                Unload(5),
                Find(1, 256),
                Retire(1),
                Find(2, 256),
                Retire(399),
                Pending(0),
                Unload(2),
                Pending(0),
                Unload(4),
                Pending(0),
                Unload(5),
                Pending(0),
                Unload(63),
                Pending(1),
                Unload(127),
                Pending(2),
                Unload(191),
                Pending(3),
                Unload(255),
                Closing,
            ]
        );
    }

    #[test]
    fn skip_and_invalid_continuation() {
        use Call::*;
        let mut host = Mock::default();
        assert_eq!(sweep(1, false, Some(&mut host)), SweepResult::default());
        assert_eq!(sweep::<&mut Mock>(0, true, None), SweepResult::default());
        assert!(host.trace.is_empty());
        assert_eq!(
            sweep::<&mut Mock>(0, false, None).status,
            SweepStatus::Invalid
        );

        for bad in [button(0, 256, 0), button(400, 256, 0), button(1, 128, 0)] {
            let mut host = Mock {
                found: [Some(button(0, 384, 7)), Some(bad)].into(),
                ..Mock::default()
            };
            assert_eq!(
                sweep(0, false, Some(&mut host)),
                SweepResult {
                    status: SweepStatus::Invalid,
                    retired: 1,
                    automatic: 1,
                    ..SweepResult::default()
                }
            );
            assert_eq!(
                host.trace,
                [Find(0, 256), Retire(0), Unload(7), Find(1, 256)]
            );
        }
    }

    #[test]
    fn shutdown_short_circuits_on_any_client_or_invalid_index() {
        for (index, status) in [
            (0, SweepStatus::Done),
            (399, SweepStatus::Done),
            (400, SweepStatus::Invalid),
        ] {
            let mut host = Mock {
                found: [None, Some(button(index, 0, 0))].into(),
                closing: true,
                ..Mock::default()
            };
            let mut expected = empty_pass();
            expected.push(Call::Find(0, 0));
            assert_eq!(
                sweep(0, false, Some(&mut host)),
                SweepResult {
                    status,
                    ..SweepResult::default()
                }
            );
            assert_eq!(host.trace, expected);
        }
    }

    #[test]
    fn shutdown_rechecks_count_and_preserves_partial_release() {
        use Call::*;
        for (next_count, remaining, status) in [
            (1, false, SweepStatus::ShutdownReady),
            (1, true, SweepStatus::ShutdownResourcesRemain),
            (257, false, SweepStatus::Invalid),
        ] {
            let mut host = Mock {
                found: [None, None].into(),
                counts: [3, next_count].into(),
                closing: true,
                remaining,
                ..Mock::default()
            };
            let mut expected = empty_pass();
            expected.extend([Find(0, 0), Count, Unload(0), Count]);
            if next_count <= IMAGES {
                expected.extend((0..40).map(Skin));
                expected.extend((0..40).map(Icon));
                expected.push(Remaining);
            }
            assert_eq!(
                sweep(0, false, Some(&mut host)),
                SweepResult {
                    status,
                    released: 1,
                    ..SweepResult::default()
                }
            );
            assert_eq!(host.trace, expected);
        }
    }
}
