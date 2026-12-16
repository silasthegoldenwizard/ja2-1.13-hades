use ja2_core::laptop::web as core_web;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopVisit {
    pub action: u8,
    pub visited: u8,
    pub fast: u8,
    pub pending: u8,
    pub down: u8,
    pub first: u8,
    pub history: u8,
    pub encyclopedia: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopSubpage {
    pub pending: u8,
    pub done: u8,
    pub connecting: u8,
    pub fast: u8,
    pub visited: u8,
    pub pair: u8,
    pub bookmarks: u8,
    pub reserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopHint {
    pub base: u32,
    pub shown: u8,
    pub held: u8,
    pub redraw: u8,
    pub maximizing: u8,
    pub minimizing: u8,
    pub bookmarks: u8,
    pub reserved: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopLoad {
    pub base: u32,
    pub total: i32,
    pub unit: i32,
    pub pending: u8,
    pub done: u8,
    pub fast: u8,
    pub connecting: u8,
    pub disabled: u8,
    pub down: u8,
    pub mail: u8,
    pub redraw: u8,
    pub instant: u8,
    pub broken: u8,
    pub action: u8,
    pub segments: u8,
}

macro_rules! conversions {
    ($ffi:ident, $core:ident, $($field:ident),+ $(,)?) => {
        impl From<$ffi> for core_web::$core {
            fn from(value: $ffi) -> Self {
                let $ffi { $($field),+ } = value;
                Self { $($field),+ }
            }
        }

        impl From<core_web::$core> for $ffi {
            fn from(value: core_web::$core) -> Self {
                let core_web::$core { $($field),+ } = value;
                Self { $($field),+ }
            }
        }
    };
}

conversions!(
    Ja2LaptopVisit,
    Visit,
    action,
    visited,
    fast,
    pending,
    down,
    first,
    history,
    encyclopedia,
);
conversions!(
    Ja2LaptopSubpage,
    Subpage,
    pending,
    done,
    connecting,
    fast,
    visited,
    pair,
    bookmarks,
    reserved,
);
conversions!(
    Ja2LaptopHint,
    Hint,
    base,
    shown,
    held,
    redraw,
    maximizing,
    minimizing,
    bookmarks,
    reserved,
);
conversions!(
    Ja2LaptopLoad,
    Load,
    base,
    total,
    unit,
    pending,
    done,
    fast,
    connecting,
    disabled,
    down,
    mail,
    redraw,
    instant,
    broken,
    action,
    segments,
);

#[no_mangle]
pub extern "C" fn ja2_laptop_visit(id: i32, state: Ja2LaptopVisit) -> Ja2LaptopVisit {
    core_web::visit(id, state.into()).into()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_subpage(
    mode: u32,
    previous: u32,
    state: Ja2LaptopSubpage,
) -> Ja2LaptopSubpage {
    core_web::subpage(mode, previous, state.into()).into()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_show(mode: u32, pending: u8, bookmarks: u8) -> u8 {
    core_web::show(mode, pending, bookmarks)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_hint(mode: u32, now: u32, state: Ja2LaptopHint) -> Ja2LaptopHint {
    core_web::hint(mode, now, state.into()).into()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_load(mode: u32, now: u32, state: Ja2LaptopLoad) -> Ja2LaptopLoad {
    core_web::load(mode, now, state.into()).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout_and_signatures() {
        macro_rules! layout {
            ($ty:ty, $size:literal, $align:ty, $($field:ident: $offset:literal),+ $(,)?) => {
                assert_eq!(size_of::<$ty>(), $size);
                assert_eq!(align_of::<$ty>(), align_of::<$align>());
                $(assert_eq!(offset_of!($ty, $field), $offset);)+
            };
        }

        layout!(
            Ja2LaptopVisit, 8, u8, action: 0, visited: 1, fast: 2, pending: 3,
            down: 4, first: 5, history: 6, encyclopedia: 7,
        );
        layout!(
            Ja2LaptopSubpage, 8, u8, pending: 0, done: 1, connecting: 2, fast: 3,
            visited: 4, pair: 5, bookmarks: 6, reserved: 7,
        );
        layout!(
            Ja2LaptopHint, 12, u32, base: 0, shown: 4, held: 5, redraw: 6,
            maximizing: 7, minimizing: 8, bookmarks: 9, reserved: 10,
        );
        layout!(
            Ja2LaptopLoad, 24, u32, base: 0, total: 4, unit: 8, pending: 12, done: 13,
            fast: 14, connecting: 15, disabled: 16, down: 17, mail: 18, redraw: 19,
            instant: 20, broken: 21, action: 22, segments: 23,
        );

        let _: extern "C" fn(i32, Ja2LaptopVisit) -> Ja2LaptopVisit = ja2_laptop_visit;
        let _: extern "C" fn(u32, u32, Ja2LaptopSubpage) -> Ja2LaptopSubpage = ja2_laptop_subpage;
        let _: extern "C" fn(u32, u8, u8) -> u8 = ja2_laptop_show;
        let _: extern "C" fn(u32, u32, Ja2LaptopHint) -> Ja2LaptopHint = ja2_laptop_hint;
        let _: extern "C" fn(u32, u32, Ja2LaptopLoad) -> Ja2LaptopLoad = ja2_laptop_load;
    }

    #[test]
    fn navigation_keeps_noncanonical_bytes() {
        let visit = Ja2LaptopVisit {
            action: 255,
            visited: 3,
            fast: 4,
            pending: 5,
            down: 2,
            first: 0,
            history: 7,
            encyclopedia: 8,
        };
        assert_eq!(
            ja2_laptop_visit(3, visit),
            Ja2LaptopVisit {
                action: 1,
                fast: 1,
                pending: 1,
                ..visit
            }
        );
        let page = Ja2LaptopSubpage {
            pending: 2,
            done: 3,
            connecting: 4,
            fast: 5,
            visited: 6,
            pair: 7,
            bookmarks: 8,
            reserved: 9,
        };
        let pair = ja2_laptop_subpage(12, 13, page);
        assert_eq!(
            pair,
            Ja2LaptopSubpage {
                pending: 0,
                connecting: 1,
                fast: 0,
                visited: 1,
                pair: 1,
                reserved: 0,
                ..page
            }
        );
        assert_eq!(ja2_laptop_show(12, pair.pending, pair.bookmarks), 8);
    }

    #[test]
    fn timers_across_abi() {
        let hint = Ja2LaptopHint {
            base: u32::MAX,
            shown: 2,
            held: 4,
            redraw: 7,
            maximizing: 2,
            minimizing: 3,
            bookmarks: 5,
            reserved: [6, 7],
        };
        let exact = ja2_laptop_hint(10, 1999, hint);
        assert_eq!(
            exact,
            Ja2LaptopHint {
                shown: 6,
                held: 0,
                redraw: 1,
                ..hint
            }
        );
        assert_eq!(
            ja2_laptop_hint(10, 2000, exact),
            Ja2LaptopHint {
                base: 0,
                shown: 0,
                ..exact
            }
        );

        let load = Ja2LaptopLoad {
            base: u32::MAX,
            total: 49,
            pending: 2,
            fast: 1,
            mail: 2,
            ..Ja2LaptopLoad::default()
        };
        let back = ja2_laptop_load(10, u32::MAX - 1, load);
        assert_eq!(
            back,
            Ja2LaptopLoad {
                unit: 3,
                action: 2,
                segments: 17,
                ..load
            }
        );
        let exact = ja2_laptop_load(10, 40, back);
        assert_eq!(
            exact,
            Ja2LaptopLoad {
                base: 40,
                total: 90,
                segments: 30,
                ..back
            }
        );
        let finished = ja2_laptop_load(10, 40, exact);
        assert_eq!(
            finished,
            Ja2LaptopLoad {
                base: 0,
                total: 0,
                pending: 0,
                done: 1,
                fast: 0,
                redraw: 1,
                action: 1,
                segments: 0,
                ..exact
            }
        );
    }
}
