use ja2_core::light_pass::{self, Effect, Offset, Operation};
use ja2_core::light_sprite::{Position, Snapshot};
use std::mem::{align_of, offset_of, size_of};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2LightPassInput {
    pub flags: u32,
    pub cols: i32,
    pub rows: i32,
    pub x: i16,
    pub y: i16,
    pub door_x: i16,
    pub door_y: i16,
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
    pub op: u8,
    pub reserved: [u8; 3],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2LightPassResult {
    pub flags: u32,
    pub after_clear: u32,
    pub after_set: u32,
    pub effect: u8,
    pub copy_position: u8,
    pub matched: u8,
    pub ok: u8,
}

const _: () = {
    assert!(size_of::<Ja2LightPassInput>() == 32);
    assert!(align_of::<Ja2LightPassInput>() == 4);
    assert!(offset_of!(Ja2LightPassInput, flags) == 0);
    assert!(offset_of!(Ja2LightPassInput, cols) == 4);
    assert!(offset_of!(Ja2LightPassInput, rows) == 8);
    assert!(offset_of!(Ja2LightPassInput, x) == 12);
    assert!(offset_of!(Ja2LightPassInput, y) == 14);
    assert!(offset_of!(Ja2LightPassInput, door_x) == 16);
    assert!(offset_of!(Ja2LightPassInput, door_y) == 18);
    assert!(offset_of!(Ja2LightPassInput, left) == 20);
    assert!(offset_of!(Ja2LightPassInput, top) == 22);
    assert!(offset_of!(Ja2LightPassInput, right) == 24);
    assert!(offset_of!(Ja2LightPassInput, bottom) == 26);
    assert!(offset_of!(Ja2LightPassInput, op) == 28);
    assert!(offset_of!(Ja2LightPassInput, reserved) == 29);

    assert!(size_of::<Ja2LightPassResult>() == 16);
    assert!(align_of::<Ja2LightPassResult>() == 4);
    assert!(offset_of!(Ja2LightPassResult, flags) == 0);
    assert!(offset_of!(Ja2LightPassResult, after_clear) == 4);
    assert!(offset_of!(Ja2LightPassResult, after_set) == 8);
    assert!(offset_of!(Ja2LightPassResult, effect) == 12);
    assert!(offset_of!(Ja2LightPassResult, copy_position) == 13);
    assert!(offset_of!(Ja2LightPassResult, matched) == 14);
    assert!(offset_of!(Ja2LightPassResult, ok) == 15);
};

/// Bei Erfolg zuerst flags schreiben und nach dem Aufruf die aktuellen Flags ändern.
/// Bei Effekt 1 folgen Entfernen, Markieren und das Anwenden der Masken.
/// Bei Effekt 2 folgen Zeichnen, die Masken und dann das Markieren.
/// Bei copy_position zuletzt die aktuellen Koordinaten als alte Position sichern.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_light_pass(input: Ja2LightPassInput) -> Ja2LightPassResult {
    if input.reserved != [0; 3] {
        return Ja2LightPassResult::default();
    }

    let op = match input.op {
        0 => Operation::RenderAll,
        1 | 2 => {
            let door = Position {
                x: input.door_x,
                y: input.door_y,
            };
            let offset = Offset {
                left: input.left,
                top: input.top,
                right: input.right,
                bottom: input.bottom,
            };
            if input.op == 1 {
                Operation::Pre { door, offset }
            } else {
                Operation::Post { door, offset }
            }
        }
        _ => return Ja2LightPassResult::default(),
    };

    let result = light_pass::step(
        Snapshot {
            flags: input.flags,
            cols: input.cols,
            rows: input.rows,
            position: Position {
                x: input.x,
                y: input.y,
            },
        },
        op,
    );

    Ja2LightPassResult {
        flags: result.flags,
        after_clear: result.after_clear,
        after_set: result.after_set,
        effect: match result.effect {
            Effect::None => 0,
            Effect::EraseDirty => 1,
            Effect::DrawDirty => 2,
        },
        copy_position: u8::from(result.copy_position),
        matched: u8::from(result.matched),
        ok: 1,
    }
}

const _: extern "C" fn(Ja2LightPassInput) -> Ja2LightPassResult = ja2_palette_light_pass;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_abi_by_value_operation_codes_and_results() {
        let call: extern "C" fn(Ja2LightPassInput) -> Ja2LightPassResult =
            std::hint::black_box(ja2_palette_light_pass as extern "C" fn(_) -> _);
        let base = Ja2LightPassInput {
            flags: 0x8000_000b,
            cols: 32_768,
            rows: 20,
            x: i16::MAX,
            y: -2,
            door_x: i16::MIN,
            door_y: -1,
            left: 1,
            top: 1,
            right: 2,
            bottom: 1,
            ..Ja2LightPassInput::default()
        };

        // RenderAll zeichnet auch bei überschrittenen Obergrenzen.
        assert_eq!(
            call(Ja2LightPassInput {
                cols: 0,
                rows: -10,
                ..base
            }),
            Ja2LightPassResult {
                flags: 0x8000_0003,
                after_clear: 0,
                after_set: 0x08,
                effect: 2,
                copy_position: 1,
                matched: 1,
                ok: 1,
            }
        );
        assert_eq!(
            call(Ja2LightPassInput { op: 1, ..base }),
            Ja2LightPassResult {
                flags: 0x8000_000b,
                after_clear: 0x08,
                after_set: 0x10,
                effect: 1,
                copy_position: 0,
                matched: 1,
                ok: 1,
            }
        );
        let post = Ja2LightPassInput {
            op: 2,
            flags: 0x8000_0013,
            ..base
        };
        assert_eq!(
            call(post),
            Ja2LightPassResult {
                flags: 0x8000_0003,
                after_clear: 0,
                after_set: 0x08,
                effect: 2,
                copy_position: 0,
                matched: 1,
                ok: 1,
            }
        );
        assert_eq!(
            call(Ja2LightPassInput { rows: -2, ..post }),
            Ja2LightPassResult {
                flags: 0x8000_0003,
                ok: 1,
                ..Default::default()
            }
        );
        assert_eq!(
            call(Ja2LightPassInput { door_y: 0, ..post }),
            Ja2LightPassResult {
                flags: post.flags,
                ok: 1,
                ..Default::default()
            }
        );
    }

    #[test]
    fn invalid_op_or_reserved_returns_all_zero() {
        let input = Ja2LightPassInput {
            flags: u32::MAX,
            ..Default::default()
        };
        for op in 3..=u8::MAX {
            assert_eq!(
                ja2_palette_light_pass(Ja2LightPassInput { op, ..input }),
                Ja2LightPassResult::default()
            );
        }
        for op in 0..=2 {
            for reserved in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
                assert_eq!(
                    ja2_palette_light_pass(Ja2LightPassInput {
                        op,
                        reserved,
                        ..input
                    }),
                    Ja2LightPassResult::default()
                );
            }
        }
    }
}
