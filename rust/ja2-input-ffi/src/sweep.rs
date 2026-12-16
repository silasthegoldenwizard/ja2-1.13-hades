#![deny(unsafe_op_in_unsafe_fn)]

use ja2_core::input::buttons::sweep::{self, ButtonMatch, SweepHost, SweepStatus};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2ButtonOccupancy {
    pub bits: [u64; 7],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2ButtonVacancy {
    pub generation: u64,
    pub next: u64,
    pub index: i32,
    pub valid: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2SweepMatch {
    pub index: u32,
    pub flags: u32,
    pub image: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2SweepHost {
    pub find: Option<extern "C" fn(u32, u32) -> Ja2SweepMatch>,
    pub retire: Option<extern "C" fn(u32)>,
    pub pending: Option<extern "C" fn(u32) -> u64>,
    pub unload: Option<extern "C" fn(u32)>,
    pub closing: Option<extern "C" fn() -> u8>,
    pub count: Option<extern "C" fn() -> u32>,
    pub skin: Option<extern "C" fn(u32)>,
    pub icon: Option<extern "C" fn(u32)>,
    pub remaining: Option<extern "C" fn() -> u8>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2SweepResult {
    pub status: u32,
    pub retired: u32,
    pub automatic: u32,
    pub pending: u32,
    pub released: u32,
}

struct Callbacks {
    find: extern "C" fn(u32, u32) -> Ja2SweepMatch,
    retire: extern "C" fn(u32),
    pending: extern "C" fn(u32) -> u64,
    unload: extern "C" fn(u32),
    closing: extern "C" fn() -> u8,
    count: extern "C" fn() -> u32,
    skin: extern "C" fn(u32),
    icon: extern "C" fn(u32),
    remaining: extern "C" fn() -> u8,
}

impl Ja2SweepHost {
    fn callbacks(self) -> Option<Callbacks> {
        Some(Callbacks {
            find: self.find?,
            retire: self.retire?,
            pending: self.pending?,
            unload: self.unload?,
            closing: self.closing?,
            count: self.count?,
            skin: self.skin?,
            icon: self.icon?,
            remaining: self.remaining?,
        })
    }
}

impl SweepHost for Callbacks {
    fn find(&mut self, start: u32, flags: u32) -> Option<ButtonMatch> {
        let found = (self.find)(start, flags);
        (found.index != u32::MAX).then_some(ButtonMatch {
            index: found.index,
            flags: found.flags,
            image: found.image,
        })
    }

    fn retire(&mut self, index: u32) {
        (self.retire)(index);
    }

    fn pending(&mut self, word: u32) -> u64 {
        (self.pending)(word)
    }

    fn unload(&mut self, image: u32) {
        (self.unload)(image);
    }

    fn closing(&mut self) -> bool {
        (self.closing)() != 0
    }

    fn count(&mut self) -> u32 {
        (self.count)()
    }

    fn skin(&mut self, index: u32) {
        (self.skin)(index);
    }

    fn icon(&mut self, index: u32) {
        (self.icon)(index);
    }

    fn remaining(&mut self) -> bool {
        (self.remaining)() != 0
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_vacancy(
    occupied: Ja2ButtonOccupancy,
    count: u32,
    initialized: u8,
    closing: u8,
    generation: u64,
) -> Ja2ButtonVacancy {
    match sweep::vacancy(
        occupied.bits,
        count,
        initialized != 0,
        closing != 0,
        generation,
    ) {
        Some(slot) => Ja2ButtonVacancy {
            generation: slot.generation,
            next: slot.next,
            index: slot.index as i32,
            valid: 1,
        },
        None => Ja2ButtonVacancy {
            generation,
            next: generation,
            index: -1,
            valid: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_sweep(
    depth: u32,
    dispatch: u8,
    host: Ja2SweepHost,
) -> Ja2SweepResult {
    let result = sweep::sweep(depth, dispatch != 0, host.callbacks());
    Ja2SweepResult {
        status: match result.status {
            SweepStatus::Skipped => 0,
            SweepStatus::Done => 1,
            SweepStatus::ShutdownReady => 2,
            SweepStatus::ShutdownResourcesRemain => 3,
            SweepStatus::Invalid => 4,
        },
        retired: result.retired,
        automatic: result.automatic,
        pending: result.pending,
        released: result.released,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

    #[derive(Clone, Copy, Default)]
    enum Mode {
        #[default]
        Normal,
        Malformed,
        Client,
        InvalidCount,
        Ready,
    }

    struct State {
        trace: Vec<Call>,
        mode: Mode,
    }

    std::thread_local! {
        static STATE: RefCell<State> = const {
            RefCell::new(State { trace: Vec::new(), mode: Mode::Normal })
        };
    }

    fn reset(mode: Mode) {
        STATE.with(|state| {
            *state.borrow_mut() = State {
                trace: Vec::new(),
                mode,
            };
        });
    }

    fn record(call: Call) {
        STATE.with(|state| state.borrow_mut().trace.push(call));
    }

    fn trace() -> Vec<Call> {
        STATE.with(|state| std::mem::take(&mut state.borrow_mut().trace))
    }

    extern "C" fn find(start: u32, flags: u32) -> Ja2SweepMatch {
        record(Call::Find(start, flags));
        let mode = STATE.with(|state| state.borrow().mode);
        let (index, flags, image) = match (start, flags, mode) {
            (0, 256, _) => (0, 384, 5),
            (1, 256, Mode::Malformed) => (0, 256, 5),
            (1, 256, _) => (399, 416, 8),
            (0, 0, Mode::Client) => (399, 0, 0),
            _ => (u32::MAX, 0, 0),
        };
        Ja2SweepMatch {
            index,
            flags,
            image,
        }
    }

    extern "C" fn retire(index: u32) {
        record(Call::Retire(index));
    }

    extern "C" fn pending(word: u32) -> u64 {
        record(Call::Pending(word));
        let mut mask = 1_u64 << 63;
        if word == 0 {
            mask |= (1 << 2) | (1 << 5);
            if STATE.with(|state| state.borrow().trace.contains(&Call::Unload(2))) {
                mask |= (1 << 1) | (1 << 4);
            }
        }
        mask
    }

    extern "C" fn unload(image: u32) {
        record(Call::Unload(image));
    }

    extern "C" fn closing() -> u8 {
        record(Call::Closing);
        2
    }

    extern "C" fn count() -> u32 {
        record(Call::Count);
        STATE.with(|state| {
            let state = state.borrow();
            if !state.trace.contains(&Call::Unload(0)) {
                3
            } else if matches!(state.mode, Mode::InvalidCount) {
                257
            } else {
                1
            }
        })
    }

    extern "C" fn skin(index: u32) {
        record(Call::Skin(index));
    }

    extern "C" fn icon(index: u32) {
        record(Call::Icon(index));
    }

    extern "C" fn remaining() -> u8 {
        record(Call::Remaining);
        STATE.with(|state| {
            if matches!(state.borrow().mode, Mode::Ready) {
                0
            } else {
                2
            }
        })
    }

    fn host() -> Ja2SweepHost {
        Ja2SweepHost {
            find: Some(find),
            retire: Some(retire),
            pending: Some(pending),
            unload: Some(unload),
            closing: Some(closing),
            count: Some(count),
            skin: Some(skin),
            icon: Some(icon),
            remaining: Some(remaining),
        }
    }

    #[test]
    fn ordered_traces_and_status_codes() {
        use Call::*;
        for (mode, status) in [
            (Mode::Normal, 3),
            (Mode::Ready, 2),
            (Mode::Client, 1),
            (Mode::InvalidCount, 4),
            (Mode::Malformed, 4),
        ] {
            reset(mode);
            let mut expected = vec![Find(0, 256), Retire(0), Unload(5), Find(1, 256)];
            let mut result = Ja2SweepResult {
                status,
                retired: 1,
                automatic: 1,
                ..Ja2SweepResult::default()
            };
            if !matches!(mode, Mode::Malformed) {
                result.retired = 2;
                result.pending = 7;
                expected.extend([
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
                    Find(0, 0),
                ]);
                if !matches!(mode, Mode::Client) {
                    result.released = 1;
                    expected.extend([Count, Unload(0), Count]);
                    if !matches!(mode, Mode::InvalidCount) {
                        expected.extend((0..40).map(Skin));
                        expected.extend((0..40).map(Icon));
                        expected.push(Remaining);
                    }
                }
            }
            assert_eq!(ja2_input_gui_sweep(0, 0, host()), result);
            assert_eq!(trace(), expected);
        }
    }

    #[test]
    fn skips_and_missing_callback_have_no_effects() {
        reset(Mode::Normal);
        assert_eq!(ja2_input_gui_sweep(1, 0, host()), Ja2SweepResult::default());
        assert_eq!(
            ja2_input_gui_sweep(0, 2, Ja2SweepHost::default()),
            Ja2SweepResult::default()
        );
        let invalid = Ja2SweepResult {
            status: 4,
            ..Ja2SweepResult::default()
        };
        assert_eq!(
            ja2_input_gui_sweep(
                0,
                0,
                Ja2SweepHost {
                    remaining: None,
                    ..host()
                }
            ),
            invalid
        );
        assert_eq!(ja2_input_gui_sweep(0, 0, Ja2SweepHost::default()), invalid);
        assert!(trace().is_empty());
    }

    #[test]
    fn vacancy_abi() {
        for index in 0..400 {
            let mut bits = [u64::MAX; 7];
            bits[index / 64] &= !(1 << (index % 64));
            assert_eq!(
                ja2_input_gui_vacancy(Ja2ButtonOccupancy { bits }, 400, 2, 0, 9),
                Ja2ButtonVacancy {
                    generation: 9,
                    next: 10,
                    index: index as i32,
                    valid: 1
                }
            );
        }
        for (bits, count, initialized, closing, generation) in [
            ([u64::MAX; 7], 400, 1, 0, 9),
            ([0; 7], 400, 1, 0, u64::MAX),
            ([0; 7], 401, 1, 0, 9),
            ([0; 7], 400, 0, 0, 9),
            ([0; 7], 400, 1, 2, 9),
        ] {
            assert_eq!(
                ja2_input_gui_vacancy(
                    Ja2ButtonOccupancy { bits },
                    count,
                    initialized,
                    closing,
                    generation,
                ),
                Ja2ButtonVacancy {
                    generation,
                    next: generation,
                    index: -1,
                    valid: 0
                }
            );
        }
    }

    #[cfg(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_pointer_width = "64"
    ))]
    #[test]
    fn abi_sizes() {
        use std::mem::size_of;
        assert_eq!(size_of::<Ja2ButtonOccupancy>(), 56);
        assert_eq!(size_of::<Ja2ButtonVacancy>(), 24);
        assert_eq!(size_of::<Ja2SweepMatch>(), 12);
        assert_eq!(size_of::<Ja2SweepHost>(), 72);
        assert_eq!(size_of::<Ja2SweepResult>(), 20);
    }
}
