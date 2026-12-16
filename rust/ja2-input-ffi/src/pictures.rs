use std::ffi::c_void;

use ja2_core::input::buttons::pictures as core;

use super::Ja2InputFrames;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2PictureLedger {
    pub owned: [u64; 4],
    pub pending: [u64; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PictureMask {
    pub bits: [u64; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PictureFrame {
    pub width: u16,
    pub height: u16,
    pub x: i16,
    pub y: i16,
}

pub type Ja2ReadFrame = Option<unsafe extern "C" fn(*const c_void, u16) -> Ja2PictureFrame>;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2PictureAdded {
    pub ledger: Ja2PictureLedger,
    pub slot: i32,
    pub width: u32,
    pub height: u32,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PictureClient {
    pub flags: u32,
    pub image: u32,
    pub present: u32,
}

pub type Ja2ReadClient = Option<extern "C" fn(u32) -> Ja2PictureClient>;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2PictureDropped {
    pub ledger: Ja2PictureLedger,
    pub action: u32,
    pub successor: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2PictureSwap {
    pub flags: u32,
    pub image: u32,
    pub accepted: u32,
    pub release: u32,
}

impl From<Ja2PictureLedger> for core::Ledger {
    fn from(value: Ja2PictureLedger) -> Self {
        Self {
            owned: value.owned,
            pending: value.pending,
        }
    }
}

impl From<core::Ledger> for Ja2PictureLedger {
    fn from(value: core::Ledger) -> Self {
        Self {
            owned: value.owned,
            pending: value.pending,
        }
    }
}

/// # Safety
/// If invoked, `read` must be callable with `context` and any index below
/// `count` for the duration of this call, and must not unwind.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_gui_picture_add(
    ledger: Ja2PictureLedger,
    occupied: Ja2PictureMask,
    frames: Ja2InputFrames,
    count: u16,
    kind: u8,
    context: *const c_void,
    read: Ja2ReadFrame,
) -> Ja2PictureAdded {
    let failure = Ja2PictureAdded {
        ledger,
        slot: -1,
        width: 0,
        height: 0,
        flags: 0,
    };
    let kind = match kind {
        0 => core::Kind::Owned,
        1 => core::Kind::Alias,
        2 => core::Kind::Borrowed,
        _ => return failure,
    };
    let Some(read) = read else {
        return failure;
    };
    let request = core::AddRequest {
        occupied: occupied.bits,
        frames: [
            frames.gray,
            frames.off,
            frames.off_hover,
            frames.on,
            frames.on_hover,
        ],
        count,
        kind,
    };
    let Some(added) = core::add(ledger.into(), request, |index| {
        // The caller keeps the frame array live and the core bounds-checks this index.
        let frame = unsafe { read(context, index) };
        core::Frame {
            width: frame.width,
            height: frame.height,
            x: frame.x,
            y: frame.y,
        }
    }) else {
        return failure;
    };
    Ja2PictureAdded {
        ledger: added.ledger.into(),
        slot: i32::from(added.slot),
        width: added.width,
        height: added.height,
        flags: added.kind as u32,
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_picture_drop(
    ledger: Ja2PictureLedger,
    image: u32,
    related: Ja2PictureMask,
    clients: u32,
    read: Ja2ReadClient,
) -> Ja2PictureDropped {
    let dropped = core::drop_picture(
        ledger.into(),
        image,
        related.bits,
        clients,
        read.map(|callback| {
            move |index| {
                let client = callback(index);
                core::Client {
                    flags: client.flags,
                    image: client.image,
                    present: client.present != 0,
                }
            }
        }),
    );
    let (action, successor) = match dropped.action {
        core::DropAction::Keep => (0, -1),
        core::DropAction::Defer => (1, -1),
        core::DropAction::Release => (2, -1),
        core::DropAction::Transfer { successor } => (3, i32::from(successor)),
        core::DropAction::Delete => (4, -1),
    };
    Ja2PictureDropped {
        ledger: dropped.ledger.into(),
        action,
        successor,
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_picture_swap(
    flags: u32,
    old: u32,
    image: u32,
    valid: u8,
) -> Ja2PictureSwap {
    let swapped = core::swap(flags, old, image, valid != 0);
    Ja2PictureSwap {
        flags: swapped.flags,
        image: swapped.image,
        accepted: u32::from(swapped.accepted),
        release: u32::from(swapped.release),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::mem::{align_of, offset_of, size_of};
    use std::ptr;

    #[test]
    fn linux_x86_64_abi() {
        fn layout<T>() -> (usize, usize) {
            (size_of::<T>(), align_of::<T>())
        }

        assert_eq!(layout::<Ja2PictureLedger>(), (64, 8));
        assert_eq!(offset_of!(Ja2PictureLedger, pending), 32);
        assert_eq!(layout::<Ja2PictureMask>(), (32, 8));
        assert_eq!(layout::<Ja2InputFrames>(), (20, 4));
        assert_eq!(layout::<Ja2PictureFrame>(), (8, 2));
        assert_eq!(offset_of!(Ja2PictureFrame, height), 2);
        assert_eq!(offset_of!(Ja2PictureFrame, x), 4);
        assert_eq!(offset_of!(Ja2PictureFrame, y), 6);
        assert_eq!(layout::<Ja2ReadFrame>(), (8, 8));
        assert_eq!(layout::<Ja2PictureAdded>(), (80, 8));
        assert_eq!(offset_of!(Ja2PictureAdded, slot), 64);
        assert_eq!(offset_of!(Ja2PictureAdded, width), 68);
        assert_eq!(offset_of!(Ja2PictureAdded, height), 72);
        assert_eq!(offset_of!(Ja2PictureAdded, flags), 76);
        assert_eq!(layout::<Ja2PictureClient>(), (12, 4));
        assert_eq!(offset_of!(Ja2PictureClient, image), 4);
        assert_eq!(offset_of!(Ja2PictureClient, present), 8);
        assert_eq!(layout::<Ja2ReadClient>(), (8, 8));
        assert_eq!(layout::<Ja2PictureDropped>(), (72, 8));
        assert_eq!(offset_of!(Ja2PictureDropped, action), 64);
        assert_eq!(offset_of!(Ja2PictureDropped, successor), 68);
        assert_eq!(layout::<Ja2PictureSwap>(), (16, 4));
        assert_eq!(offset_of!(Ja2PictureSwap, image), 4);
        assert_eq!(offset_of!(Ja2PictureSwap, accepted), 8);
        assert_eq!(offset_of!(Ja2PictureSwap, release), 12);
    }

    const FALLBACK: Ja2PictureFrame = Ja2PictureFrame {
        width: 1,
        height: 1,
        x: i16::MIN,
        y: i16::MIN,
    };
    const WIDE: Ja2PictureFrame = Ja2PictureFrame {
        width: 15,
        height: 3,
        x: 2,
        y: 0,
    };
    const TALL: Ja2PictureFrame = Ja2PictureFrame {
        width: 3,
        height: 21,
        x: 0,
        y: 2,
    };

    struct Reader {
        calls: RefCell<Vec<u16>>,
        frames: [Ja2PictureFrame; 3],
    }

    impl Reader {
        fn new(frames: [Ja2PictureFrame; 3]) -> Self {
            Self {
                calls: RefCell::new(Vec::new()),
                frames,
            }
        }

        fn add(
            &self,
            ledger: Ja2PictureLedger,
            occupied: Ja2PictureMask,
            states: [i32; 5],
            count: u16,
            kind: u8,
        ) -> Ja2PictureAdded {
            // SAFETY: The context points to this Reader throughout the synchronous call.
            unsafe {
                ja2_input_gui_picture_add(
                    ledger,
                    occupied,
                    frames(states),
                    count,
                    kind,
                    ptr::from_ref(self).cast(),
                    Some(read_frame),
                )
            }
        }
    }

    unsafe extern "C" fn read_frame(context: *const c_void, index: u16) -> Ja2PictureFrame {
        // SAFETY: The test passes a live shared Reader as the context.
        let reader = unsafe { &*context.cast::<Reader>() };
        reader.calls.borrow_mut().push(index);
        reader
            .frames
            .get(usize::from(index))
            .copied()
            .unwrap_or(Ja2PictureFrame {
                width: 0,
                height: 0,
                x: 0,
                y: 0,
            })
    }

    fn frames([gray, off, off_hover, on, on_hover]: [i32; 5]) -> Ja2InputFrames {
        Ja2InputFrames {
            gray,
            off,
            off_hover,
            on,
            on_hover,
        }
    }

    fn mask(indices: &[usize]) -> Ja2PictureMask {
        let mut bits = [0; 4];
        for &index in indices {
            bits[index / 64] |= 1u64 << (index % 64);
        }
        Ja2PictureMask { bits }
    }

    fn ledger(owned: &[usize], pending: &[usize]) -> Ja2PictureLedger {
        Ja2PictureLedger {
            owned: mask(owned).bits,
            pending: mask(pending).bits,
        }
    }

    fn failed(ledger: Ja2PictureLedger) -> Ja2PictureAdded {
        Ja2PictureAdded {
            ledger,
            slot: -1,
            width: 0,
            height: 0,
            flags: 0,
        }
    }

    #[test]
    fn add_marshals_order_extents_and_ownership_across_words() {
        for (slot, kind) in [(63, 0), (64, 1), (127, 2), (255, 0)] {
            let reader = Reader::new([FALLBACK, WIDE, TALL]);
            let occupied = Ja2PictureMask {
                bits: mask(&[slot]).bits.map(|word| !word),
            };
            let initial = ledger(&[5, 64, 127], &[slot, 200]);
            let result = reader.add(initial, occupied, [2, 1, -1, 2, 1], 3, kind);
            assert_eq!(reader.calls.into_inner(), [2, 1, 2, 1, 0]);
            let owners: &[usize] = match slot {
                63 => &[5, 63, 64, 127],
                64 => &[5, 127],
                127 => &[5, 64],
                _ => &[5, 64, 127, 255],
            };
            assert_eq!(
                result,
                Ja2PictureAdded {
                    ledger: ledger(owners, &[slot, 200]),
                    slot: slot as i32,
                    width: 17,
                    height: 23,
                    flags: u32::from(kind),
                }
            );
        }
    }

    #[test]
    fn add_failures_return_original_ledger_and_stop_reads() {
        let initial = ledger(&[0, 255], &[1, 64]);
        let empty = mask(&[]);
        let reader = Reader::new([FALLBACK, WIDE, TALL]);
        for (states, count, kind) in [([1; 5], 0, 0), ([1; 5], 3, 255), ([-1; 5], 3, 0)] {
            assert_eq!(
                reader.add(initial, empty, states, count, kind),
                failed(initial)
            );
        }
        assert!(reader.calls.borrow().is_empty());

        // SAFETY: There is no callback to invoke.
        let missing = unsafe {
            ja2_input_gui_picture_add(initial, empty, frames([1; 5]), 3, 0, ptr::null(), None)
        };
        assert_eq!(missing, failed(initial));

        for bad in [-2, 3] {
            assert_eq!(
                reader.add(initial, empty, [1, bad, 2, 1, 2], 3, 0),
                failed(initial)
            );
            assert_eq!(*reader.calls.borrow(), [1]);
            reader.calls.borrow_mut().clear();
        }

        let bad_state = Reader::new([FALLBACK, WIDE, Ja2PictureFrame { width: 0, ..TALL }]);
        assert_eq!(
            bad_state.add(initial, empty, [1, 2, 1, -1, -1], 3, 0),
            failed(initial)
        );
        assert_eq!(bad_state.calls.into_inner(), [1, 2]);

        let bad_fallback = Reader::new([
            Ja2PictureFrame {
                height: 0,
                ..FALLBACK
            },
            WIDE,
            TALL,
        ]);
        assert_eq!(
            bad_fallback.add(initial, empty, [1, 2, -1, -1, -1], 3, 0),
            failed(initial)
        );
        assert_eq!(bad_fallback.calls.into_inner(), [1, 2, 0]);

        let full = Ja2PictureMask {
            bits: [u64::MAX; 4],
        };
        assert_eq!(
            reader.add(initial, full, [-1, 1, -1, 2, -1], 3, 1),
            failed(initial)
        );
        assert_eq!(reader.calls.into_inner(), [1, 2, 0]);
    }

    extern "C" fn read_client(index: u32) -> Ja2PictureClient {
        let (flags, image, present) = match index {
            0 => (0, 64, 0),
            1 => (32, 64, 1),
            2 => (64, 64, 1),
            3 => (0, 63, 1),
            4 => (256, 64, 2),
            _ => (0, 64, 1),
        };
        Ja2PictureClient {
            flags,
            image,
            present,
        }
    }

    #[test]
    fn drop_actions_and_ledger_commit_sequence() {
        let initial = ledger(&[64, 255], &[4, 63, 127]);
        let related = mask(&[63, 64, 127]);
        let keep = Ja2PictureDropped {
            ledger: initial,
            action: 0,
            successor: -1,
        };
        for (image, clients, read) in [
            (
                256,
                6,
                Some(read_client as extern "C" fn(u32) -> Ja2PictureClient),
            ),
            (255, 6, Some(read_client)),
            (64, 401, Some(read_client)),
            (64, 1, None),
            (64, 6, Some(read_client)),
        ] {
            assert_eq!(
                ja2_input_gui_picture_drop(initial, image, related, clients, read),
                keep
            );
        }

        let deferred = ja2_input_gui_picture_drop(initial, 64, related, 5, Some(read_client));
        assert_eq!(
            deferred,
            Ja2PictureDropped {
                ledger: ledger(&[64, 255], &[4, 63, 64, 127]),
                action: 1,
                successor: -1,
            }
        );

        let transfer = ja2_input_gui_picture_drop(deferred.ledger, 64, related, 0, None);
        assert_eq!(
            transfer,
            Ja2PictureDropped {
                ledger: ledger(&[63, 255], &[4, 63, 127]),
                action: 3,
                successor: 63,
            }
        );

        let release = ja2_input_gui_picture_drop(transfer.ledger, 127, mask(&[63, 127]), 0, None);
        assert_eq!(
            release,
            Ja2PictureDropped {
                ledger: ledger(&[63, 255], &[4, 63]),
                action: 2,
                successor: -1
            }
        );

        let delete = ja2_input_gui_picture_drop(release.ledger, 63, mask(&[63]), 0, None);
        assert_eq!(
            delete,
            Ja2PictureDropped {
                ledger: ledger(&[255], &[4]),
                action: 4,
                successor: -1
            }
        );
        assert_eq!(
            ja2_input_gui_picture_drop(release.ledger, 63, mask(&[63]), 0, None),
            delete
        );
    }

    #[test]
    fn swap_maps_flags_and_nonzero_validity() {
        let unrelated = 256 | (1 << 31);
        let flags = unrelated | 128;
        for (extra, valid) in [(32, 1), (64, 1), (0, 0)] {
            assert_eq!(
                ja2_input_gui_picture_swap(flags | extra, 63, 64, valid),
                Ja2PictureSwap {
                    flags: flags | extra,
                    image: 63,
                    accepted: 0,
                    release: 0
                }
            );
        }
        assert_eq!(
            ja2_input_gui_picture_swap(flags, 63, 63, 2),
            Ja2PictureSwap {
                flags: flags | 1024,
                image: 63,
                accepted: 1,
                release: 0
            }
        );
        let changed = ja2_input_gui_picture_swap(flags, 63, 64, 255);
        assert_eq!(
            changed,
            Ja2PictureSwap {
                flags: unrelated | 1024,
                image: 64,
                accepted: 1,
                release: 1
            }
        );
        assert_eq!(
            ja2_input_gui_picture_swap(changed.flags, 64, 63, 1).release,
            0
        );
    }
}
