use ja2_core::laptop::catalog;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2CatalogState {
    pub depth: u32,
    pub limit: u32,
    pub stage: u8,
    pub next: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2CatalogStep {
    pub state: Ja2CatalogState,
    pub action: u8,
    pub code: u8,
    pub amount: u32,
}

/// Liefert für einen Expat-Callback den Folgezustand und die C++-Aktion.
#[no_mangle]
pub extern "C" fn ja2_laptop_catalog_event(
    state: Ja2CatalogState,
    kind: u8,
    tag: u8,
    used: u32,
    length: u32,
) -> Ja2CatalogStep {
    let step = catalog::event(
        catalog::State {
            depth: state.depth,
            limit: state.limit,
            stage: state.stage,
            next: state.next,
        },
        kind,
        tag,
        used,
        length,
    );
    Ja2CatalogStep {
        state: Ja2CatalogState {
            depth: step.state.depth,
            limit: step.state.limit,
            stage: step.state.stage,
            next: step.state.next,
        },
        action: step.action,
        code: step.code,
        amount: step.amount,
    }
}

/// Gibt für einen gültigen Katalogeintrag 1 zurück, sonst 0.
#[no_mangle]
pub extern "C" fn ja2_laptop_catalog_valid(exists: u8, named: u8, font: u8, code: u8) -> u8 {
    u8::from(catalog::valid(exists, named, font, code))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_by_value() {
        let event: extern "C" fn(Ja2CatalogState, u8, u8, u32, u32) -> Ja2CatalogStep =
            ja2_laptop_catalog_event;
        let valid: extern "C" fn(u8, u8, u8, u8) -> u8 = ja2_laptop_catalog_valid;
        let state = Ja2CatalogState {
            depth: 2,
            limit: 2,
            stage: 2,
            next: 199,
        };
        let step = event(state, 2, 2, 0, 0);
        assert_eq!((step.action, step.code, step.amount), (9, 199, 0));
        let s = step.state;
        assert_eq!((s.depth, s.limit, s.stage, s.next), (1, 1, 1, 200));
        assert_eq!(
            (valid(2, 3, 25, step.code), valid(2, 3, 25, s.next)),
            (1, 0)
        );
        assert_eq!(offset_of!(Ja2CatalogState, stage), 2 * size_of::<u32>());
        let state_size = size_of::<Ja2CatalogState>();
        assert_eq!(offset_of!(Ja2CatalogStep, action), state_size);
        assert_eq!(offset_of!(Ja2CatalogStep, code), state_size + 1);
        let align = align_of::<u32>();
        assert_eq!(
            offset_of!(Ja2CatalogStep, amount),
            (state_size + 2).div_ceil(align) * align
        );
    }
}
