//! Synchrone FFI für den Wanddurchlauf einer vorhandenen Lichtvorlage.

use crate::light_ray::Ja2LightRayPoint;
use ja2_core::light_sprite::Position;
use ja2_core::wall_pass::{self, Error, Host, Operation, Pass};
use std::ffi::c_void;
use std::mem::{align_of, offset_of, size_of};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2WallPass {
    pub origin: Ja2LightRayPoint,
    pub cols: i32,
    pub rows: i32,
    pub nodes: u16,
    pub words: u16,
    /// 0 löscht, 1 setzt die Wandmarkierung, 2 löscht im Diagnosepfad.
    pub mode: u8,
    /// Muss vollständig null sein.
    pub reserved: [u8; 3],
}

const _: () = {
    assert!(size_of::<Ja2WallPass>() == 20 && align_of::<Ja2WallPass>() == 4);
    assert!(offset_of!(Ja2WallPass, cols) == 4);
    assert!(offset_of!(Ja2WallPass, nodes) == 12);
    assert!(offset_of!(Ja2WallPass, mode) == 16);
};

/// Argumente und Antworten sind numerisch gepackt und unabhängig von der Byteordnung.
/// 0 liest ein Wort (Index → u16). 1 liest einen Offset (Index → dx unten,
/// dy oben, je vorzeichenbehaftete 16 Bit, ohne weitere Bits).
/// 2 selektiert ein Feld (x unten, y oben, je 16 Bit → 0).
/// 3 fragt nach einem Zaun (0 → 0 oder 1).
/// 4 beginnt und 5 durchläuft die Wandliste (0 → Orientierung als u16
/// oder exakt 2^32 für Listenende).
/// 6 ändert die aktuelle Markierung (0 löschen, 1 setzen → 0).
/// 7 fordert das Rendern an (0 vollständig, 1 markierte Felder → 0).
pub type Ja2WallStep = Option<unsafe extern "C" fn(*mut c_void, u8, u32) -> u64>;

const END: u64 = 1 << 32;

#[repr(u8)]
enum Op {
    Word = 0,
    Offset = 1,
    Select = 2,
    Fence = 3,
    First = 4,
    Next = 5,
    Mark = 6,
    Redraw = 7,
}

struct CallbackHost {
    context: *mut c_void,
    read: unsafe extern "C" fn(*mut c_void, u8, u32) -> u64,
}

impl CallbackHost {
    #[allow(unsafe_code)]
    fn call(&self, op: Op, arg: u32) -> u64 {
        // SAFETY: Das Paar stammt aus dem synchronen Export. Alle Befehle
        // bleiben innerhalb seiner Laufzeit und verwenden denselben Kontext.
        unsafe { (self.read)(self.context, op as u8, arg) }
    }

    fn ack(&self, op: Op, arg: u32) -> Result<(), Error> {
        match self.call(op, arg) {
            0 => Ok(()),
            _ => Err(Error::Reply),
        }
    }

    fn orientation(&self, op: Op) -> Result<Option<u16>, Error> {
        match self.call(op, 0) {
            END => Ok(None),
            value => u16::try_from(value).map(Some).map_err(|_| Error::Reply),
        }
    }
}

impl Host for CallbackHost {
    fn word(&mut self, index: u16) -> Result<u16, Error> {
        u16::try_from(self.call(Op::Word, u32::from(index))).map_err(|_| Error::Reply)
    }

    fn offset(&mut self, index: u16) -> Result<Position, Error> {
        let packed =
            u32::try_from(self.call(Op::Offset, u32::from(index))).map_err(|_| Error::Reply)?;
        let [x0, x1, y0, y1] = packed.to_le_bytes();
        Ok(Position {
            x: i16::from_le_bytes([x0, x1]),
            y: i16::from_le_bytes([y0, y1]),
        })
    }

    fn select(&mut self, target: Position) -> Result<(), Error> {
        let [x0, x1] = target.x.to_le_bytes();
        let [y0, y1] = target.y.to_le_bytes();
        self.ack(Op::Select, u32::from_le_bytes([x0, x1, y0, y1]))
    }

    fn fence(&mut self) -> Result<bool, Error> {
        match self.call(Op::Fence, 0) {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Error::Reply),
        }
    }

    fn first(&mut self) -> Result<Option<u16>, Error> {
        self.orientation(Op::First)
    }

    fn next(&mut self) -> Result<Option<u16>, Error> {
        self.orientation(Op::Next)
    }

    fn mark(&mut self, reveal: bool) -> Result<(), Error> {
        self.ack(Op::Mark, u32::from(reveal))
    }

    fn redraw(&mut self, marked: bool) -> Result<(), Error> {
        self.ack(Op::Redraw, u32::from(marked))
    }
}

/// Der Kern prüft Kartengrenzen (1 bis 32768 je Achse) bei Nicht-Marker-Wörtern.
/// Bereits ausgeführte Änderungen bleiben bei einem Fehler bestehen.
/// Liefert 0 bei Erfolg, 1 bei ungültiger Eingabe, 2 bei ungültigem Index
/// und 3 bei einer fehlerhaften Antwort.
///
/// # Safety
/// Für ein nicht leeres Kontext-Callback-Paar muss `read` alle synchronen
/// Befehle gemäß `Ja2WallStep` mit diesem Kontext verarbeiten können.
/// C++ hält Welt, Lichtvorlage, ihre Längen und den jeweils aktiven
/// Listeneintrag gültig. Jeder Durchlauf hat einen eigenen Cursor.
/// Rust speichert keine Zeiger über den Aufruf hinaus und übernimmt kein
/// Eigentum. Der Callback darf weder Ausnahmen noch Panics durchreichen.
#[allow(unsafe_code)]
#[no_mangle]
pub unsafe extern "C" fn ja2_palette_wall_pass(
    input: Ja2WallPass,
    context: *mut c_void,
    read: Ja2WallStep,
) -> u8 {
    let Some(read) = read else {
        return 1;
    };
    if context.is_null() || input.reserved != [0; 3] {
        return 1;
    }

    let pass = Pass {
        origin: Position {
            x: input.origin.x,
            y: input.origin.y,
        },
        cols: input.cols,
        rows: input.rows,
        nodes: input.nodes,
        words: input.words,
        operation: match input.mode {
            0 => Operation::Hide,
            1 => Operation::Reveal,
            2 => Operation::HideRays,
            _ => return 1,
        },
    };
    match wall_pass::run(&mut CallbackHost { context, read }, pass) {
        Ok(()) => 0,
        Err(Error::Input) => 1,
        Err(Error::Index) => 2,
        Err(Error::Reply) => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: Ja2WallPass = Ja2WallPass {
        origin: Ja2LightRayPoint { x: 4, y: 5 },
        cols: 8,
        rows: 8,
        nodes: 1,
        words: 1,
        mode: 1,
        reserved: [0; 3],
    };

    extern "C" fn good(_: *mut c_void, op: u8, arg: u32) -> u64 {
        match (op, arg) {
            (0 | 3, 0) | (2, 0x0002_0002) | (6 | 7, 0 | 1) => 0,
            (1, 0) => 0xfffd_fffe,
            (4, 0) => END,
            (5, 0) => u64::from(u16::MAX),
            _ => u64::MAX,
        }
    }

    extern "C" fn bad(_: *mut c_void, op: u8, _: u32) -> u64 {
        match op {
            0 | 5 => 0x1_0000,
            1 => END,
            3 => 2,
            4 => END | 1,
            _ => 1,
        }
    }

    #[allow(unsafe_code)]
    fn check(
        input: Ja2WallPass,
        ctx: *mut c_void,
        read: Option<extern "C" fn(*mut c_void, u8, u32) -> u64>,
    ) -> u8 {
        // SAFETY: Diese Testfunktionen sind für jeden Kontext sicher. Sie
        // verwenden nur die übergebenen Werte und dereferenzieren nichts.
        unsafe {
            ja2_palette_wall_pass(
                input,
                ctx,
                read.map(|f| f as unsafe extern "C" fn(*mut c_void, u8, u32) -> u64),
            )
        }
    }

    #[test]
    fn status_codes() {
        let mut token = 0_u8;
        let ctx = std::ptr::from_mut(&mut token).cast();
        assert_eq!(check(INPUT, ctx, Some(good)), 0);
        assert_eq!(check(INPUT, ctx, Some(bad)), 3);
        assert_eq!(check(INPUT, ctx, None), 1);
        assert_eq!(check(INPUT, std::ptr::null_mut(), Some(good)), 1);

        for input in [
            Ja2WallPass {
                reserved: [0, 1, 0],
                ..INPUT
            },
            Ja2WallPass { mode: 3, ..INPUT },
            Ja2WallPass { cols: 0, ..INPUT },
        ] {
            assert_eq!(check(input, ctx, Some(good)), 1);
        }
        let input = Ja2WallPass { nodes: 0, ..INPUT };
        assert_eq!(check(input, ctx, Some(good)), 2);
    }

    #[test]
    fn reply_encoding() {
        let mut token = 0_u8;
        let mut host = CallbackHost {
            context: std::ptr::from_mut(&mut token).cast(),
            read: good,
        };
        assert_eq!(host.offset(0).map(|p| (p.x, p.y)), Ok((-2, -3)));
        assert_eq!(host.first(), Ok(None));
        assert_eq!(host.next(), Ok(Some(u16::MAX)));
        assert_eq!(host.mark(false), Ok(()));
        assert_eq!(host.mark(true), Ok(()));
        assert_eq!(host.redraw(false), Ok(()));
        assert_eq!(host.redraw(true), Ok(()));

        host.read = bad;
        assert_eq!(host.word(0), Err(Error::Reply));
        assert_eq!(host.offset(0).map(|p| (p.x, p.y)), Err(Error::Reply));
        assert_eq!(host.select(Position { x: 0, y: 0 }), Err(Error::Reply));
        assert_eq!(host.fence(), Err(Error::Reply));
        assert_eq!(host.first(), Err(Error::Reply));
        assert_eq!(host.next(), Err(Error::Reply));
        assert_eq!(host.mark(true), Err(Error::Reply));
        assert_eq!(host.redraw(false), Err(Error::Reply));
    }
}
