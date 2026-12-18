// Einzelknoten-Referenz für den nativen Vergleich und die Rust-Tests.
#![deny(improper_ctypes_definitions, unsafe_code)]

#[cfg(not(test))]
#[path = "../../ja2-core/src/tile_light.rs"]
mod core_light;
use core_light::{LightChange, LightNode};
#[cfg(test)]
use ja2_core::tile_light as core_light;
use std::mem::{align_of, size_of};

/// `op` wählt Add (0), Subtract (1), SetNatural (2) oder Reset (3).
/// `amount` ist bei SetNatural der neue natürliche Schattenwert, bei Reset unbenutzt.
/// In `flags` bedeutet Bit 0 Fake (nur Add/Subtract) und Bit 1 Editor.
/// Nicht gelesene alte Knotenwerte dürfen als 0 übergeben werden.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2TileLightInput {
    pub sum: u8,
    pub maximum: u8,
    pub fake: u8,
    pub natural: u8,
    pub shade: u8,
    pub amount: u8,
    pub op: u8,
    pub flags: u8,
}

/// Bei `ok = 1` gelten die Knotenwerte vor dem optionalen Neuzeichnen.
/// `fake` nur bei gesetztem Fake-Flag übernehmen. Bei `clear_fake_after = 1`
/// nach dem optionalen Neuzeichnen nur `fake` am Knoten auf 0 setzen.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2TileLightResult {
    pub sum: u8,
    pub maximum: u8,
    pub fake: u8,
    pub natural: u8,
    pub shade: u8,
    pub redraw: u8,
    pub clear_fake_after: u8,
    pub ok: u8,
}

const _: () = {
    assert!(size_of::<Ja2TileLightInput>() == 8);
    assert!(align_of::<Ja2TileLightInput>() == 1);
    assert!(size_of::<Ja2TileLightResult>() == 8);
    assert!(align_of::<Ja2TileLightResult>() == 1);
};

/// Ungültige Operationen oder Flagkombinationen liefern ausschließlich Nullen.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_tile_light(input: Ja2TileLightInput) -> Ja2TileLightResult {
    if input.flags & !0b11 != 0 {
        return Ja2TileLightResult::default();
    }

    let fake = input.flags & 1 != 0;
    let editor = input.flags & 2 != 0;
    let amount = input.amount;
    let change = match input.op {
        0 => LightChange::Add { amount, fake },
        1 => LightChange::Subtract { amount, fake },
        2 if !fake => LightChange::SetNatural(amount),
        3 if !fake => LightChange::Reset,
        _ => return Ja2TileLightResult::default(),
    };
    let node = LightNode {
        sum: input.sum,
        maximum: input.maximum,
        fake: input.fake,
        natural: input.natural,
        shade: input.shade,
    };
    let result = core_light::change(node, change, editor);
    Ja2TileLightResult {
        sum: result.node.sum,
        maximum: result.node.maximum,
        fake: result.node.fake,
        natural: result.node.natural,
        shade: result.node.shade,
        redraw: u8::from(result.redraw),
        clear_fake_after: u8::from(result.clear_fake_after),
        ok: 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_op_or_flags_return_zero() {
        for (op, flags) in [(0, 4), (1, 0x80), (4, 0), (2, 1), (3, 3)] {
            let input = Ja2TileLightInput {
                sum: 9,
                op,
                flags,
                ..Default::default()
            };
            assert_eq!(ja2_palette_tile_light(input), Ja2TileLightResult::default());
        }
    }

    #[test]
    fn fake_add_updates_node_but_editor_suppresses_redraw() {
        let input = Ja2TileLightInput {
            sum: 2,
            maximum: 2,
            fake: 1,
            natural: 12,
            shade: 10,
            amount: 4,
            op: 0,
            flags: 1,
        };
        let expected = Ja2TileLightResult {
            sum: 6,
            maximum: 4,
            fake: 5,
            natural: 12,
            shade: 8,
            redraw: 1,
            clear_fake_after: 0,
            ok: 1,
        };
        assert_eq!(ja2_palette_tile_light(input), expected);
        assert_eq!(
            ja2_palette_tile_light(Ja2TileLightInput { flags: 3, ..input }),
            Ja2TileLightResult {
                redraw: 0,
                ..expected
            },
        );
    }

    #[test]
    fn reset_preserves_fake_in_result_and_requests_clear_even_without_redraw() {
        let input = Ja2TileLightInput {
            sum: 8,
            maximum: 7,
            fake: 3,
            natural: 9,
            shade: 9,
            amount: 0,
            op: 3,
            flags: 0,
        };
        assert_eq!(
            ja2_palette_tile_light(input),
            Ja2TileLightResult {
                sum: 0,
                maximum: 0,
                fake: 3,
                natural: 9,
                shade: 9,
                redraw: 0,
                clear_fake_after: 1,
                ok: 1,
            }
        );
    }
}
