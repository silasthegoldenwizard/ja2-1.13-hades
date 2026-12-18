use ja2_core::light_layers::Layer;
use ja2_core::light_transfer::{self, Host as TransferHost, Transfer, Write};
use ja2_core::tile_light::LightNode;
use std::ffi::c_void;
use std::mem::{align_of, size_of};

/// Op 0 wählt mit arg die Ebene des Listenkopfs. Op 1–5 fragen jeweils
/// index_valid, cliff, caves, oriented und front ab. Op 6 liest Lichtdaten
/// (arg=1 liest Fake mit). Op 7 rückt ohne Schreiben vor. Op 8 schreibt Summe
/// und Maximum, bei Bit 0 auch Fake und bei Bit 1 auch Shade. Nur nach Shade
/// prüft der Host den Editormodus für SetRenderFlags, dann rückt er vor.
/// Unbenutzte Felder und Bits sind null.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2TransferCommand {
    pub op: u8,
    pub arg: u8,
    pub sum: u8,
    pub fake: u8,
    pub maximum: u8,
    pub shade: u8,
    pub flags: u8,
    pub reserved: u8,
}

/// Bei Op 6 ist value=1 und Fake ohne Anforderung null. Sonst ist
/// value=0 oder 1 und sind alle übrigen Felder null. Reserved bleibt null.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2TransferReply {
    pub value: u8,
    pub sum: u8,
    pub fake: u8,
    pub maximum: u8,
    pub shade: u8,
    pub natural: u8,
    pub reserved0: u8,
    pub reserved1: u8,
}

pub type Ja2TransferStep =
    Option<extern "C" fn(*mut c_void, Ja2TransferCommand) -> Ja2TransferReply>;

const _: () = {
    assert!(size_of::<Ja2TransferCommand>() == 8);
    assert!(align_of::<Ja2TransferCommand>() == 1);
    assert!(size_of::<Ja2TransferReply>() == 8);
    assert!(align_of::<Ja2TransferReply>() == 1);
};

const LIGHT_ROOF_ONLY: u32 = 0x0000_1000;
const LIGHT_IGNORE_WALLS: u32 = 0x0000_2000;
const LIGHT_BACKLIGHT: u32 = 0x0000_4000;
const LIGHT_EVERYTHING: u32 = 0x0001_0000;
const LIGHT_FAKE: u32 = 0x1000_0000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct InvalidReply;

fn decode_bool(reply: Ja2TransferReply) -> Result<bool, InvalidReply> {
    match reply {
        Ja2TransferReply {
            value: value @ 0..=1,
            sum: 0,
            fake: 0,
            maximum: 0,
            shade: 0,
            natural: 0,
            reserved0: 0,
            reserved1: 0,
        } => Ok(value == 1),
        _ => Err(InvalidReply),
    }
}

fn decode_light(reply: Ja2TransferReply, read_fake: bool) -> Result<LightNode, InvalidReply> {
    match reply {
        Ja2TransferReply {
            value: 1,
            sum,
            fake,
            maximum,
            shade,
            natural,
            reserved0: 0,
            reserved1: 0,
        } if read_fake || fake == 0 => Ok(LightNode {
            sum,
            maximum,
            fake,
            natural,
            shade,
        }),
        _ => Err(InvalidReply),
    }
}

struct Host {
    context: *mut c_void,
    step: extern "C" fn(*mut c_void, Ja2TransferCommand) -> Ja2TransferReply,
}

impl Host {
    fn call(&self, command: Ja2TransferCommand) -> Ja2TransferReply {
        (self.step)(self.context, command)
    }

    fn query(&self, op: u8, arg: u8) -> Result<bool, InvalidReply> {
        decode_bool(self.call(Ja2TransferCommand {
            op,
            arg,
            ..Ja2TransferCommand::default()
        }))
    }
}

impl TransferHost for Host {
    type Error = InvalidReply;

    fn first(&mut self, layer: Layer) -> Result<bool, Self::Error> {
        self.query(0, layer as u8)
    }

    fn index_valid(&mut self) -> Result<bool, Self::Error> {
        self.query(1, 0)
    }

    fn cliff(&mut self) -> Result<bool, Self::Error> {
        self.query(2, 0)
    }

    fn caves(&mut self) -> Result<bool, Self::Error> {
        self.query(3, 0)
    }

    fn oriented(&mut self) -> Result<bool, Self::Error> {
        self.query(4, 0)
    }

    fn front(&mut self) -> Result<bool, Self::Error> {
        self.query(5, 0)
    }

    fn light(&mut self, fake: bool) -> Result<LightNode, Self::Error> {
        decode_light(
            self.call(Ja2TransferCommand {
                op: 6,
                arg: u8::from(fake),
                ..Ja2TransferCommand::default()
            }),
            fake,
        )
    }

    fn next(&mut self, write: Option<Write>) -> Result<bool, Self::Error> {
        let Some(write) = write else {
            return self.query(7, 0);
        };

        decode_bool(self.call(Ja2TransferCommand {
            op: 8,
            arg: 0,
            sum: write.sum,
            fake: write.fake.unwrap_or_default(),
            maximum: write.maximum,
            shade: write.shade.unwrap_or_default(),
            flags: u8::from(write.fake.is_some()) | (u8::from(write.shade.is_some()) << 1),
            reserved: 0,
        }))
    }
}

fn transfer(flags: u32, amount: u8, mode: u8) -> Transfer {
    Transfer {
        amount,
        subtract: mode & 1 != 0,
        wall: mode & 2 != 0,
        only_walls: mode & 4 != 0,
        fake: flags & LIGHT_FAKE != 0,
        backlight: flags & LIGHT_BACKLIGHT != 0,
        roof_only: flags & LIGHT_ROOF_ONLY != 0,
        everything: flags & LIGHT_EVERYTHING != 0,
        ignore_walls: flags & LIGHT_IGNORE_WALLS != 0,
    }
}

/// Der Host hält den Cursor aufruflokal. Rust reicht den Kontext synchron
/// durch und behält ihn nicht. Über die ABI dürfen keine Ausnahmen laufen.
/// Frühere Schreibvorgänge bleiben bei einem Fehler bestehen.
/// Bits 0 bis 2 von mode wählen Abziehen, beleuchtete Wand und nur Wände.
/// Liefert 0 bei Erfolg, 1 bei ungültigen Argumenten, 2 bei ungültiger Hostantwort.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_light_transfer(
    context: *mut c_void,
    step: Ja2TransferStep,
    flags: u32,
    amount: u8,
    mode: u8,
) -> u8 {
    let Some(step) = step else {
        return 1;
    };
    if context.is_null() || mode > 7 {
        return 1;
    }

    let mut host = Host { context, step };
    match light_transfer::apply(&mut host, transfer(flags, amount, mode)) {
        Ok(()) => 0,
        Err(InvalidReply) => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks() {
        let base = transfer(0, 37, 0);
        let known = 0x1001_7000;
        assert_eq!(base.amount, 37);
        assert_eq!(transfer(!known, 37, 0), base);
        assert_eq!(
            transfer(0, 37, 1),
            Transfer {
                subtract: true,
                ..base
            }
        );
        assert_eq!(transfer(0, 37, 2), Transfer { wall: true, ..base });
        assert_eq!(
            transfer(0, 37, 4),
            Transfer {
                only_walls: true,
                ..base
            }
        );
        assert_eq!(
            transfer(0x1000, 37, 0),
            Transfer {
                roof_only: true,
                ..base
            }
        );
        assert_eq!(
            transfer(0x2000, 37, 0),
            Transfer {
                ignore_walls: true,
                ..base
            }
        );
        assert_eq!(
            transfer(0x4000, 37, 0),
            Transfer {
                backlight: true,
                ..base
            }
        );
        assert_eq!(
            transfer(0x1_0000, 37, 0),
            Transfer {
                everything: true,
                ..base
            }
        );
        assert_eq!(
            transfer(0x1000_0000, 37, 0),
            Transfer { fake: true, ..base }
        );
    }

    #[test]
    fn replies() {
        let zero = Ja2TransferReply::default();
        let yes = Ja2TransferReply { value: 1, ..zero };
        assert_eq!(decode_bool(zero), Ok(false));
        assert_eq!(decode_bool(yes), Ok(true));
        for bad in [
            Ja2TransferReply { value: 2, ..zero },
            Ja2TransferReply { sum: 1, ..yes },
            Ja2TransferReply { fake: 1, ..yes },
            Ja2TransferReply { maximum: 1, ..yes },
            Ja2TransferReply { shade: 1, ..yes },
            Ja2TransferReply { natural: 1, ..yes },
            Ja2TransferReply {
                reserved0: 1,
                ..yes
            },
            Ja2TransferReply {
                reserved1: 1,
                ..zero
            },
        ] {
            assert_eq!(decode_bool(bad), Err(InvalidReply));
        }

        let light = Ja2TransferReply {
            sum: 11,
            fake: 7,
            maximum: 9,
            shade: 5,
            natural: 12,
            ..yes
        };
        assert_eq!(
            decode_light(light, true),
            Ok(LightNode {
                sum: 11,
                fake: 7,
                maximum: 9,
                shade: 5,
                natural: 12
            })
        );
        assert_eq!(decode_light(light, false), Err(InvalidReply));
        assert!(decode_light(Ja2TransferReply { fake: 0, ..light }, false).is_ok());
        for bad in [
            zero,
            Ja2TransferReply { value: 2, ..light },
            Ja2TransferReply {
                reserved0: 1,
                ..light
            },
            Ja2TransferReply {
                reserved1: 1,
                ..light
            },
        ] {
            assert_eq!(decode_light(bad, true), Err(InvalidReply));
        }
    }

    #[test]
    fn status() {
        extern "C" fn step(_: *mut c_void, cmd: Ja2TransferCommand) -> Ja2TransferReply {
            let expected = Ja2TransferCommand {
                arg: Layer::Struct as u8,
                ..Ja2TransferCommand::default()
            };
            Ja2TransferReply {
                value: if cmd == expected { 0 } else { 2 },
                ..Ja2TransferReply::default()
            }
        }

        let context = std::ptr::NonNull::<u8>::dangling().as_ptr().cast();
        assert_eq!(ja2_palette_light_transfer(context, Some(step), 0, 3, 7), 0);
        assert_eq!(ja2_palette_light_transfer(context, Some(step), 0, 3, 8), 1);
        assert_eq!(ja2_palette_light_transfer(context, None, 0, 3, 7), 1);
        assert_eq!(
            ja2_palette_light_transfer(std::ptr::null_mut(), Some(step), 0, 3, 7),
            1
        );
        assert_eq!(
            ja2_palette_light_transfer(context, Some(step), LIGHT_ROOF_ONLY, 3, 7),
            2
        );
    }

    #[test]
    fn next_commands() {
        extern "C" fn step(_: *mut c_void, cmd: Ja2TransferCommand) -> Ja2TransferReply {
            let valid = matches!(
                cmd,
                Ja2TransferCommand {
                    op: 7,
                    arg: 0,
                    sum: 0,
                    fake: 0,
                    maximum: 0,
                    shade: 0,
                    flags: 0,
                    reserved: 0,
                } | Ja2TransferCommand {
                    op: 8,
                    arg: 0,
                    sum: 5,
                    fake: 0,
                    maximum: 4,
                    shade: 0,
                    flags: 1,
                    reserved: 0,
                } | Ja2TransferCommand {
                    op: 8,
                    arg: 0,
                    sum: 5,
                    fake: 0,
                    maximum: 4,
                    shade: 3,
                    flags: 2,
                    reserved: 0,
                }
            );
            Ja2TransferReply {
                value: if valid { 1 } else { 2 },
                ..Ja2TransferReply::default()
            }
        }

        let mut host = Host {
            context: std::ptr::NonNull::<u8>::dangling().as_ptr().cast(),
            step,
        };
        assert_eq!(host.next(None), Ok(true));
        for (fake, shade) in [(Some(0), None), (None, Some(3))] {
            assert_eq!(
                host.next(Some(Write {
                    sum: 5,
                    fake,
                    maximum: 4,
                    shade
                })),
                Ok(true)
            );
        }
    }
}
