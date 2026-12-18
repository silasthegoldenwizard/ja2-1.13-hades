//! Synchrone Übergabe von Befehlen und Werten für die Geländeoberflächen.
//! Der Kontext gehört C++ und ist nur während dieses Aufrufs gültig.
//! Rust leitet ihn unverändert weiter und speichert keine Zeiger über den Aufruf hinaus.

use core::ffi::c_void;
use ja2_core::shade_surfaces::{run, Host, Kind, Light, Probe, Surface};

#[repr(C)]
#[derive(Default)]
pub struct Ja2ShadeSurfaceRequest {
    pub index: u32,
    pub value: u32,
    pub op: u8,
    pub flag: u8,
    pub reserved: u16,
}

#[repr(C)]
#[derive(Default, PartialEq, Eq)]
pub struct Ja2ShadeSurfaceReply {
    pub value: u32,
    pub extra: u32,
    pub name: [u8; 32],
    pub flags: u8,
    pub ok: u8,
    pub reserved: u16,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    macro_rules! layout {
        ($ty:ty, $size:literal; $($field:ident = $offset:literal),+ $(,)?) => {
            assert!(size_of::<$ty>() == $size);
            assert!(align_of::<$ty>() == 4);
            $(assert!(offset_of!($ty, $field) == $offset);)+
        };
    }
    layout!(Ja2ShadeSurfaceRequest, 12; index = 0, value = 4, op = 8, flag = 9, reserved = 10);
    layout!(Ja2ShadeSurfaceReply, 44;
        value = 0, extra = 4, name = 8, flags = 40, ok = 41, reserved = 42);
};

pub type Ja2ShadeSurfaceStep =
    Option<extern "C" fn(*mut c_void, Ja2ShadeSurfaceRequest) -> Ja2ShadeSurfaceReply>;

struct Adapter {
    context: *mut c_void,
    step: extern "C" fn(*mut c_void, Ja2ShadeSurfaceRequest) -> Ja2ShadeSurfaceReply,
}

impl Adapter {
    fn call(&self, op: u8, index: u32, value: u32, flag: u8) -> Option<Ja2ShadeSurfaceReply> {
        let reply = (self.step)(
            self.context,
            Ja2ShadeSurfaceRequest {
                index,
                value,
                op,
                flag,
                reserved: 0,
            },
        );
        let mut expected = Ja2ShadeSurfaceReply {
            ok: 1,
            ..Default::default()
        };
        match op {
            1 if reply.flags <= 1 && (reply.value | reply.extra) <= 0x00ff_ffff => {
                expected.value = reply.value;
                expected.extra = reply.extra;
                expected.flags = reply.flags;
            }
            2 if reply.flags <= 1 => expected.flags = reply.flags,
            4 if matches!(reply.flags, 0 | 1 | 3 | 5)
                && (index < reply.value || reply.flags == 0) =>
            {
                expected.value = reply.value;
                expected.flags = reply.flags;
            }
            5 => expected.name = reply.name, // Abschluss und Füllbytes prüft der Kern.
            6 => expected.value = reply.value,
            3 | 7..=9 => {}
            _ => return None,
        }
        (reply == expected).then_some(reply)
    }
}

impl Host for Adapter {
    fn light(&mut self) -> Option<Light> {
        let r = self.call(1, 0, 0, 0)?;
        let [red, green, blue, _] = r.value.to_le_bytes();
        let [last_red, last_green, last_blue, _] = r.extra.to_le_bytes();
        Some(Light {
            marker: r.flags == 1,
            current: [red, green, blue],
            previous: [last_red, last_green, last_blue],
        })
    }

    fn set_force(&mut self, force: bool) -> Option<bool> {
        Some(self.call(2, 0, 0, u8::from(force))?.flags == 1)
    }

    fn mark_all(&mut self) -> Option<()> {
        self.call(3, 0, 0, 0).map(|_| ())
    }

    fn probe(&mut self, index: u32) -> Option<Probe> {
        let r = self.call(4, index, 0, 0)?;
        let surface = match r.flags {
            0 => Surface::Missing,
            1 => Surface::Unchanged,
            3 => Surface::New,
            5 => Surface::Editor,
            _ => return None,
        };
        Some(Probe {
            limit: r.value,
            surface,
        })
    }

    fn name(&mut self, index: u32) -> Option<[u8; 32]> {
        Some(self.call(5, index, 0, 0)?.name)
    }

    fn count(&mut self, index: u32) -> Option<u32> {
        Some(self.call(6, index, 0, 0)?.value)
    }

    fn progress(&mut self, index: u32, percent: u32) -> Option<()> {
        self.call(7, index, percent, 0).map(|_| ())
    }

    fn create(&mut self, index: u32, force: bool) -> Option<()> {
        self.call(8, index, 0, u8::from(force)).map(|_| ())
    }

    fn destroy(&mut self, index: u32) -> Option<()> {
        self.call(9, index, 0, 0).map(|_| ())
    }
}

// C++ übergibt NUMBEROFTILETYPES und fängt alle Ausnahmen im Rückruf ab.
// Bei Op 4 liest C++ erst die laufende Grenze. Am Ende und außerhalb
// des Arrays liefert es diese mit flags=0, ohne einen Slot zu lesen.
// Bei Op 8 und 9 liest C++ das aktuelle vo erst im jeweiligen Rückruf.
// Rückgaben der Spielroutinen werden nicht als Protokollstatus verwendet.
// Beim Aufbau liegen Zählerreset und Startuhr vor dem Exportaufruf.
// Nur bei Rückgabe 1 speichert C++ danach das dann aktuelle RGB und
// liest anschließend die Testuhr.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_shade_surfaces(
    context: *mut c_void,
    step: Ja2ShadeSurfaceStep,
    kind: u8,
    capacity: u32,
) -> u8 {
    if context.is_null() || capacity == 0 {
        return 0;
    }
    let Some(step) = step else { return 0 };
    let kind = match kind {
        0 => Kind::Build,
        1 => Kind::Destroy,
        _ => return 0,
    };
    u8::from(run(&mut Adapter { context, step }, kind, capacity).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, ptr};

    thread_local! {
        static CALLS: Cell<u32> = const { Cell::new(0) };
    }

    extern "C" fn empty(_: *mut c_void, req: Ja2ShadeSurfaceRequest) -> Ja2ShadeSurfaceReply {
        CALLS.set(CALLS.get() + 1);
        let ok = u8::from(
            req.op == 4 && req.index == 0 && req.flag == 0 && req.value == 0 && req.reserved == 0,
        );
        Ja2ShadeSurfaceReply {
            ok,
            ..Default::default()
        }
    }

    #[test]
    fn eingabe_vor_dem_ersten_aufruf_pruefen() {
        let p = ptr::dangling_mut::<u8>().cast();
        CALLS.set(0);
        assert_eq!(ja2_palette_shade_surfaces(p, None, 1, 1), 0);
        assert_eq!(
            ja2_palette_shade_surfaces(ptr::null_mut(), Some(empty), 1, 1),
            0
        );
        assert_eq!(ja2_palette_shade_surfaces(p, Some(empty), 1, 0), 0);
        for kind in 2..=u8::MAX {
            assert_eq!(ja2_palette_shade_surfaces(p, Some(empty), kind, 1), 0);
        }
        assert_eq!(CALLS.get(), 0);
        assert_eq!(ja2_palette_shade_surfaces(p, Some(empty), 1, 1), 1);
        assert_eq!(CALLS.get(), 1);
    }

    #[test]
    fn ungenutzte_felder_und_unmoegliche_antworten_abweisen() {
        extern "C" fn invalid(_: *mut c_void, req: Ja2ShadeSurfaceRequest) -> Ja2ShadeSurfaceReply {
            let mut r = Ja2ShadeSurfaceReply {
                ok: 1,
                ..Default::default()
            };
            match req.flag {
                1 => r.reserved = 1,
                2 => r.ok = 2,
                3 => r.ok = 0,
                4 => r.flags = 1,
                5 => r.value = 1 << 24,
                6 => r.extra = 1 << 24,
                7 => r.name[17] = 1,
                8 => {
                    r.value = 1;
                    r.flags = req.value as u8;
                }
                _ => {}
            }
            r
        }
        let host = Adapter {
            context: ptr::dangling_mut::<u8>().cast(),
            step: invalid,
        };
        for op in 1..=9 {
            assert!(host.call(op, 0, 0, 0).is_some());
            for flag in 1..=7 {
                let allowed = matches!((op, flag), (1 | 2, 4) | (4 | 6, 5) | (5, 7));
                assert_eq!(host.call(op, 0, 0, flag).is_some(), allowed, "{op} {flag}");
            }
        }
        for flags in 0..=255 {
            assert_eq!(
                host.call(4, 0, flags, 8).is_some(),
                matches!(flags, 0 | 1 | 3 | 5)
            );
        }
    }
}
