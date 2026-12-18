//! Je Platz kennzeichnet 0 einen leeren oder ausgelassenen Verweis.
//! Sonst bezeichnet der Wert den ersten gleichen Platz von 1 bis 48.
//! 49 steht nur im Basisfeld für eine separate, eigene Palette.
//! In der Reihenfolge markiert das hohe Bit das Nullen vor der Freigabe.
//! Der Aufrufer prüft den vollständigen Plan, bevor er ihn anwendet.

use ja2_core::object_palette::{
    creation_recipe, plan, Action, Base, Finish, Glow, Operation, Ownership,
};
use std::mem::{align_of, offset_of, size_of};

const SEPARATE_BASE: u8 = 49;
const CLEAR_DUPLICATE: u8 = 0x80;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2ObjectPaletteInput {
    pub slots: [u8; 48],
    pub base: u8,
    pub shared: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2ObjectPalettePlan {
    pub order: [u8; 48],
    pub count: u8,
    pub finish: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2ObjectPaletteRecipe {
    pub scales: [u16; 16],
    pub glow: [u8; 3],
    pub tag: u8,
}

const _: () = {
    assert!(size_of::<Ja2ObjectPaletteInput>() == 50);
    assert!(align_of::<Ja2ObjectPaletteInput>() == 1);
    assert!(offset_of!(Ja2ObjectPaletteInput, slots) == 0);
    assert!(offset_of!(Ja2ObjectPaletteInput, base) == 48);
    assert!(offset_of!(Ja2ObjectPaletteInput, shared) == 49);

    assert!(size_of::<Ja2ObjectPalettePlan>() == 50);
    assert!(align_of::<Ja2ObjectPalettePlan>() == 1);
    assert!(offset_of!(Ja2ObjectPalettePlan, order) == 0);
    assert!(offset_of!(Ja2ObjectPalettePlan, count) == 48);
    assert!(offset_of!(Ja2ObjectPalettePlan, finish) == 49);

    assert!(size_of::<Ja2ObjectPaletteRecipe>() == 36);
    assert!(align_of::<Ja2ObjectPaletteRecipe>() == 2);
    assert!(offset_of!(Ja2ObjectPaletteRecipe, scales) == 0);
    assert!(offset_of!(Ja2ObjectPaletteRecipe, glow) == 32);
    assert!(offset_of!(Ja2ObjectPaletteRecipe, tag) == 35);
};

impl Ja2ObjectPalettePlan {
    const INVALID: Self = Self {
        order: [0; 48],
        count: 0,
        finish: 0,
    };
}

impl Ja2ObjectPaletteRecipe {
    const INVALID: Self = Self {
        scales: [0; 16],
        glow: [0; 3],
        tag: 0,
    };
}

fn decode(kind: u8, input: Ja2ObjectPaletteInput) -> Option<Ja2ObjectPalettePlan> {
    let operation = match kind {
        0 => Operation::Destroy,
        1 => Operation::Replace,
        _ => return None,
    };
    let ownership = match input.shared {
        0 => Ownership::Private,
        1 => Ownership::Shared,
        _ => return None,
    };
    let base = match input.base {
        0 => Base::Absent,
        SEPARATE_BASE => Base::Separate,
        1..=48 => Base::Slot(usize::from(input.base - 1)),
        _ => return None,
    };
    let slots = input.slots.map(|slot| slot.checked_sub(1).map(usize::from));
    let plan = plan(operation, ownership, slots, base)?;
    let mut output = Ja2ObjectPalettePlan::INVALID;

    for (byte, action) in output.order.iter_mut().zip(plan.actions) {
        let Some(action) = action else {
            break;
        };
        let (index, flags) = match action {
            Action::ClearDuplicate(index) => (index, CLEAR_DUPLICATE),
            Action::ReleaseTable(index) | Action::ReplaceAlias(index) => (index, 0),
        };
        *byte = u8::try_from(index + 1).ok()? | flags;
        output.count += 1;
    }
    output.finish = match plan.finish {
        Finish::NoBase => 1,
        Finish::ReleaseBase => 2,
        Finish::NoSeparateRelease => 3,
    };
    Some(output)
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_object_palette(
    kind: u8,
    input: Ja2ObjectPaletteInput,
) -> Ja2ObjectPalettePlan {
    decode(kind, input).unwrap_or(Ja2ObjectPalettePlan::INVALID)
}

#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_object_palette_recipe(kind: u8) -> Ja2ObjectPaletteRecipe {
    let Some(glow) = Glow::from_u8(kind) else {
        return Ja2ObjectPaletteRecipe::INVALID;
    };
    let recipe = creation_recipe(glow);
    Ja2ObjectPaletteRecipe {
        scales: recipe.scales,
        glow: recipe.glow,
        tag: 1,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ja2_palette_object_palette, ja2_palette_object_palette_recipe, Ja2ObjectPaletteInput,
        Ja2ObjectPalettePlan, Ja2ObjectPaletteRecipe,
    };
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn recipe_layout_values_and_invalid_kinds_are_stable() {
        assert_eq!(size_of::<Ja2ObjectPaletteRecipe>(), 36);
        assert_eq!(align_of::<Ja2ObjectPaletteRecipe>(), 2);
        assert_eq!(offset_of!(Ja2ObjectPaletteRecipe, scales), 0);
        assert_eq!(offset_of!(Ja2ObjectPaletteRecipe, glow), 32);
        assert_eq!(offset_of!(Ja2ObjectPaletteRecipe, tag), 35);

        let scales = [
            0, 293, 281, 268, 255, 195, 165, 135, 105, 75, 45, 36, 27, 18, 9, 0,
        ];
        for (kind, glow) in [[0, 255, 0], [0, 0, 255], [255, 255, 0], [255, 0, 0]]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                ja2_palette_object_palette_recipe(kind as u8),
                Ja2ObjectPaletteRecipe {
                    scales,
                    glow,
                    tag: 1,
                }
            );
        }
        for kind in 4..=u8::MAX {
            assert_eq!(
                ja2_palette_object_palette_recipe(kind),
                Ja2ObjectPaletteRecipe {
                    scales: [0; 16],
                    glow: [0; 3],
                    tag: 0,
                }
            );
        }
    }

    fn input(base: u8, shared: u8, occupied: &[(usize, u8)]) -> Ja2ObjectPaletteInput {
        let mut slots = [0; 48];
        for &(index, first) in occupied {
            slots[index] = first;
        }
        Ja2ObjectPaletteInput {
            slots,
            base,
            shared,
        }
    }

    fn check(kind: u8, input: Ja2ObjectPaletteInput, order: &[u8], finish: u8) {
        let mut expected = Ja2ObjectPalettePlan {
            order: [0; 48],
            count: order.len() as u8,
            finish,
        };
        expected.order[..order.len()].copy_from_slice(order);
        assert_eq!(ja2_palette_object_palette(kind, input), expected);
    }

    #[test]
    fn private_destroy_groups_interleaved_duplicates_before_their_owner() {
        let occupied = &[(0, 1), (2, 3), (3, 1), (4, 3), (45, 1), (46, 47), (47, 3)];
        let order = &[0x84, 0xae, 1, 0x85, 0xb0, 3, 47];
        check(0, input(3, 0, occupied), order, 3);
        check(0, input(49, 0, occupied), order, 2);
        check(0, input(0, 0, occupied), order, 1);
    }

    #[test]
    fn private_destroy_uses_all_48_entries_with_or_without_duplicates() {
        let distinct = std::array::from_fn(|i| (i + 1) as u8);
        check(
            0,
            Ja2ObjectPaletteInput {
                slots: distinct,
                base: 48,
                shared: 0,
            },
            &distinct,
            3,
        );

        let duplicates_then_owner: [u8; 48] =
            std::array::from_fn(|i| if i == 47 { 1 } else { 0x82 + i as u8 });
        check(
            0,
            Ja2ObjectPaletteInput {
                slots: [1; 48],
                base: 49,
                shared: 0,
            },
            &duplicates_then_owner,
            2,
        );
    }

    #[test]
    fn private_replace_repeatedly_moves_only_the_old_base_aliases() {
        let mut shades = [0; 48];
        shades[2] = 11;
        shades[4] = 17;
        shades[17] = 11;
        shades[46] = 17;
        shades[47] = 11;
        let mut base = 11;

        for replacement in [21, 22, 23] {
            let first = shades.iter().position(|&shade| shade == base).unwrap();
            let first = (first + 1) as u8;
            let request = Ja2ObjectPaletteInput {
                slots: shades.map(|shade| if shade == base { first } else { 0 }),
                base: first,
                shared: 0,
            };

            check(1, request, &[3, 18, 48], 2);
            let result = ja2_palette_object_palette(1, request);
            let mut expected = shades;
            for shade in &mut expected {
                if *shade == base {
                    *shade = replacement;
                }
            }
            for &slot in &result.order[..usize::from(result.count)] {
                shades[usize::from(slot - 1)] = replacement;
            }
            assert_eq!(shades, expected);
            base = replacement;
        }
    }

    #[test]
    fn shared_only_decides_whether_the_base_is_borrowed() {
        for kind in [0, 1] {
            check(kind, input(0, 1, &[]), &[], 1);
            check(kind, input(49, 1, &[]), &[], 2);
            check(kind, input(1, 1, &[(0, 1)]), &[], 3);
            check(kind, input(48, 1, &[(47, 48)]), &[], 3);
        }
    }

    #[test]
    fn private_replace_handles_missing_separate_and_last_slot_base() {
        check(1, input(0, 0, &[]), &[], 1);
        check(1, input(49, 0, &[]), &[], 2);
        check(1, input(48, 0, &[(47, 48)]), &[48], 2);
        check(0, input(0, 0, &[]), &[], 1);
    }

    #[test]
    fn rejects_inconsistent_topologies_and_unknown_abi_values() {
        let invalid = [
            (2, input(0, 0, &[])),
            (0, input(0, 2, &[])),
            (1, input(50, 0, &[])),
            (0, input(0, 0, &[(47, 49)])),
            (0, input(0, 0, &[(0, 2), (1, 2)])),
            (0, input(0, 0, &[(47, 1)])),
            (0, input(0, 0, &[(0, 1), (1, 1), (2, 2)])),
            (0, input(2, 0, &[(0, 1), (1, 1)])),
            (0, input(48, 0, &[])),
            (1, input(0, 0, &[(0, 1)])),
            (1, input(49, 0, &[(47, 48)])),
            (1, input(1, 0, &[(0, 1), (47, 48)])),
            (0, input(0, 1, &[(0, 1)])),
            (1, input(49, 1, &[(47, 48)])),
            (0, input(1, 1, &[(0, 1), (47, 1)])),
            (1, input(48, 1, &[(0, 1), (47, 48)])),
        ];
        for (kind, request) in invalid {
            check(kind, request, &[], 0);
        }
    }
}
