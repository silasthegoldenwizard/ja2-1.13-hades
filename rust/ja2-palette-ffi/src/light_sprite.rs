use ja2_core::light_sprite::{self, Action, Operation, Phase, Position, Snapshot, Write};
use std::mem::{align_of, offset_of, size_of};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2LightSpriteInput {
    pub flags: u32,
    pub cols: i32,
    pub rows: i32,
    pub x: i16,
    pub y: i16,
    pub target_x: i16,
    pub target_y: i16,
    pub op: u8,
    pub phase: u8,
    pub enabled: u8,
    pub reserved: u8,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2LightSpriteStep {
    pub flags: u32,
    pub writes: u8,
    pub effect: u8,
    pub answer: u8,
    pub ok: u8,
}

const _: () = {
    assert!(size_of::<Ja2LightSpriteInput>() == 24);
    assert!(align_of::<Ja2LightSpriteInput>() == 4);
    assert!(offset_of!(Ja2LightSpriteInput, flags) == 0);
    assert!(offset_of!(Ja2LightSpriteInput, cols) == 4);
    assert!(offset_of!(Ja2LightSpriteInput, rows) == 8);
    assert!(offset_of!(Ja2LightSpriteInput, x) == 12);
    assert!(offset_of!(Ja2LightSpriteInput, y) == 14);
    assert!(offset_of!(Ja2LightSpriteInput, target_x) == 16);
    assert!(offset_of!(Ja2LightSpriteInput, target_y) == 18);
    assert!(offset_of!(Ja2LightSpriteInput, op) == 20);
    assert!(offset_of!(Ja2LightSpriteInput, phase) == 21);
    assert!(offset_of!(Ja2LightSpriteInput, enabled) == 22);
    assert!(offset_of!(Ja2LightSpriteInput, reserved) == 23);

    assert!(size_of::<Ja2LightSpriteStep>() == 8);
    assert!(align_of::<Ja2LightSpriteStep>() == 4);
    assert!(offset_of!(Ja2LightSpriteStep, flags) == 0);
    assert!(offset_of!(Ja2LightSpriteStep, writes) == 4);
    assert!(offset_of!(Ja2LightSpriteStep, effect) == 5);
    assert!(offset_of!(Ja2LightSpriteStep, answer) == 6);
    assert!(offset_of!(Ja2LightSpriteStep, ok) == 7);
};

/// op wählt Scheinlicht, Entfernen, Versetzen, Dachwechsel oder Schalten (0 bis 4).
/// Phase 0 beginnt, 1 setzt nach Löschen und Markieren fort, 2 nach dem Zeichnen.
/// Zuerst Flags und Felder schreiben. writes 1 setzt die Zielposition, 2 den alten X-Wert.
/// effect 0 beendet, 1 löscht und markiert, 2 zeichnet, 3 markiert und beendet.
/// Nach 1 oder 2 mit derselben Operation und den aktuellen Werten weiterarbeiten.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_light_sprite(input: Ja2LightSpriteInput) -> Ja2LightSpriteStep {
    if input.enabled > 1 || input.reserved != 0 {
        return Ja2LightSpriteStep::default();
    }

    let enabled = input.enabled != 0;
    let op = match input.op {
        0 => Operation::Fake,
        1 => Operation::Destroy,
        2 => Operation::Position(Position {
            x: input.target_x,
            y: input.target_y,
        }),
        3 => Operation::RoofStatus(enabled),
        4 => Operation::Power(enabled),
        _ => return Ja2LightSpriteStep::default(),
    };
    let phase = match input.phase {
        0 => Phase::Start,
        1 => Phase::AfterEraseDirty,
        2 => Phase::AfterDraw,
        _ => return Ja2LightSpriteStep::default(),
    };
    let world = Snapshot {
        flags: input.flags,
        cols: input.cols,
        rows: input.rows,
        position: Position {
            x: input.x,
            y: input.y,
        },
    };
    let Some(step) = light_sprite::step(world, op, phase) else {
        return Ja2LightSpriteStep::default();
    };
    let writes = match step.write {
        Write::None => 0,
        Write::TargetPosition => 1,
        Write::OldXFromCols => 2,
    };
    let (effect, answer) = match step.action {
        Action::Done(answer) => (0, u8::from(answer)),
        Action::EraseDirty => (1, 0),
        Action::Draw => (2, 0),
        Action::DirtyDone => (3, 1),
    };
    Ja2LightSpriteStep {
        flags: step.flags,
        writes,
        effect,
        answer,
        ok: 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_requests_are_all_zero() {
        let base = Ja2LightSpriteInput {
            flags: u32::MAX,
            ..Ja2LightSpriteInput::default()
        };
        for input in [
            Ja2LightSpriteInput { op: 5, ..base },
            Ja2LightSpriteInput { phase: 3, ..base },
            Ja2LightSpriteInput { enabled: 2, ..base },
            Ja2LightSpriteInput {
                reserved: 1,
                ..base
            },
            Ja2LightSpriteInput { phase: 1, ..base },
            Ja2LightSpriteInput { phase: 2, ..base },
            Ja2LightSpriteInput {
                op: 1,
                phase: 2,
                ..base
            },
        ] {
            assert_eq!(
                ja2_palette_light_sprite(input),
                Ja2LightSpriteStep::default()
            );
        }
        let valid = Ja2LightSpriteInput {
            enabled: 1,
            target_x: i16::MIN,
            ..base
        };
        assert_eq!(ja2_palette_light_sprite(valid).ok, 1);
    }
}
