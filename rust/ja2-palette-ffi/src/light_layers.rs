use ja2_core::light_layers::{self, Layer, Layers, NaturalAction, Node, Write};
use std::ffi::c_void;
use std::mem::{align_of, size_of};

/// Op 0 wählt den Listenkopf. Op 1 schreibt Summe und Maximum, dann
/// Natural (Bit 0) und Shade (Bit 1). Nach Shade prüft der Host
/// gfEditMode und ruft ggf. SetRenderFlags auf. Danach löscht er
/// Fake (Bit 2) und liest erst dann pNext.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2NaturalCommand {
    pub op: u8,
    pub layer: u8,
    pub sum: u8,
    pub maximum: u8,
    pub natural: u8,
    pub shade: u8,
    pub flags: u8,
    pub reserved: u8,
}

/// Vier Nullbytes beenden die Liste. Bei present=1 liefert der Host
/// Shade und nur bei Reset auch Natural. Reserved bleibt null.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2NaturalNode {
    pub present: u8,
    pub shade: u8,
    pub natural: u8,
    pub reserved: u8,
}

pub type Ja2NaturalStep = Option<extern "C" fn(*mut c_void, Ja2NaturalCommand) -> Ja2NaturalNode>;

const _: () = {
    assert!(size_of::<Ja2NaturalCommand>() == 8);
    assert!(align_of::<Ja2NaturalCommand>() == 1);
    assert!(size_of::<Ja2NaturalNode>() == 4);
    assert!(align_of::<Ja2NaturalNode>() == 1);
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct InvalidReply;

fn decode(reply: Ja2NaturalNode, reset: bool) -> Result<Option<Node>, InvalidReply> {
    match reply {
        Ja2NaturalNode {
            present: 0,
            shade: 0,
            natural: 0,
            reserved: 0,
        } => Ok(None),
        Ja2NaturalNode {
            present: 1,
            shade,
            natural,
            reserved: 0,
        } if reset || natural == 0 => Ok(Some(Node { shade, natural })),
        _ => Err(InvalidReply),
    }
}

struct Host {
    context: *mut c_void,
    step: extern "C" fn(*mut c_void, Ja2NaturalCommand) -> Ja2NaturalNode,
    reset: bool,
}

impl Host {
    fn call(&self, command: Ja2NaturalCommand) -> Result<Option<Node>, InvalidReply> {
        decode((self.step)(self.context, command), self.reset)
    }
}

impl Layers for Host {
    type Error = InvalidReply;

    fn first(&mut self, layer: Layer) -> Result<Option<Node>, Self::Error> {
        self.call(Ja2NaturalCommand {
            layer: layer as u8,
            ..Ja2NaturalCommand::default()
        })
    }

    fn commit_and_next(&mut self, layer: Layer, write: Write) -> Result<Option<Node>, Self::Error> {
        self.call(Ja2NaturalCommand {
            op: 1,
            layer: layer as u8,
            sum: write.sum,
            maximum: write.maximum,
            natural: write.natural.unwrap_or_default(),
            shade: write.shade.unwrap_or_default(),
            flags: u8::from(write.natural.is_some())
                | (u8::from(write.shade.is_some()) << 1)
                | (u8::from(write.clear_fake_after) << 2),
            reserved: 0,
        })
    }
}

/// Der Host markiert das Feld vor dem Aufruf und hält den Cursor aufruflokal.
/// Rust reicht den Kontext synchron durch und behält keine Zeiger.
/// Über die ABI dürfen keine Ausnahmen laufen. Bei einem Fehler bleiben
/// frühere Änderungen bestehen. 0 bedeutet Erfolg, 1 ungültige Argumente
/// und 2 eine ungültige Antwort des Hosts.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_natural_tile(
    context: *mut c_void,
    step: Ja2NaturalStep,
    reset: u8,
    amount: u8,
) -> u8 {
    let Some(step) = step else {
        return 1;
    };
    if context.is_null() {
        return 1;
    }

    let action = match reset {
        0 => NaturalAction::Set(amount),
        1 if amount == 0 => NaturalAction::Reset,
        _ => return 1,
    };

    let mut host = Host {
        context,
        step,
        reset: reset == 1,
    };
    match light_layers::apply(&mut host, action) {
        Ok(()) => 0,
        Err(InvalidReply) => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_noncanonical_replies() {
        let empty = Ja2NaturalNode::default();
        for reply in [
            Ja2NaturalNode {
                present: 2,
                ..empty
            },
            Ja2NaturalNode { shade: 1, ..empty },
            Ja2NaturalNode {
                natural: 1,
                ..empty
            },
            Ja2NaturalNode {
                reserved: 1,
                ..empty
            },
            Ja2NaturalNode {
                present: 1,
                reserved: 1,
                ..empty
            },
        ] {
            assert_eq!(decode(reply, false), Err(InvalidReply));
            assert_eq!(decode(reply, true), Err(InvalidReply));
        }

        let node = Ja2NaturalNode {
            present: 1,
            shade: 255,
            natural: 255,
            reserved: 0,
        };
        assert_eq!(decode(node, false), Err(InvalidReply));
        assert_eq!(
            decode(node, true),
            Ok(Some(Node {
                shade: 255,
                natural: 255
            }))
        );
        assert_eq!(
            decode(Ja2NaturalNode { natural: 0, ..node }, false),
            Ok(Some(Node {
                shade: 255,
                natural: 0
            }))
        );
        assert_eq!(decode(empty, false), Ok(None));
    }

    extern "C" fn invalid_reply(_: *mut c_void, _: Ja2NaturalCommand) -> Ja2NaturalNode {
        Ja2NaturalNode {
            present: 2,
            shade: 0,
            natural: 0,
            reserved: 0,
        }
    }

    #[test]
    fn reports_invalid_arguments_and_host_reply() {
        let mut token = 0u8;
        let context = std::ptr::from_mut(&mut token).cast::<c_void>();
        let step: Ja2NaturalStep = Some(invalid_reply);
        assert_eq!(
            ja2_palette_natural_tile(std::ptr::null_mut(), step, 0, 8),
            1
        );
        assert_eq!(ja2_palette_natural_tile(context, None, 0, 8), 1);
        assert_eq!(ja2_palette_natural_tile(context, step, 2, 0), 1);
        assert_eq!(ja2_palette_natural_tile(context, step, 1, 8), 1);
        assert_eq!(ja2_palette_natural_tile(context, step, 0, 8), 2);
    }
}
