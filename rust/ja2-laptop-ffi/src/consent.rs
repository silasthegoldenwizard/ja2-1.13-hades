//! C-Schnittstelle für die schrittweise Einstellungsentscheidung.

use ja2_core::laptop::consent::{step, Consent, Relations};

/// Profilbeziehungen als C-Werttyp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LaptopRelations {
    pub hated: [u8; 6],
    pub buddies: [u8; 6],
    pub tolerance: [i8; 5],
    pub hate_count: i8,
    pub like_count: i8,
    pub hangover: u8,
}

/// Anfrage oder Endzustand als C-Werttyp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LaptopConsent {
    pub action: u8,
    pub hostile: u8,
    pub buddy: u8,
    pub detail: u8,
}

const _: [(); 20] = [(); core::mem::size_of::<Ja2LaptopRelations>()];
const _: [(); 4] = [(); core::mem::size_of::<Ja2LaptopConsent>()];

/// Liefert die nächste Anfrage oder das Ergebnis. `reply != 0` bedeutet Ja.
#[no_mangle]
pub extern "C" fn ja2_laptop_consent(
    data: Ja2LaptopRelations,
    state: Ja2LaptopConsent,
    reply: u8,
) -> Ja2LaptopConsent {
    let relations = Relations {
        hated: data.hated,
        buddies: data.buddies,
        tolerance: data.tolerance,
        hate_count: data.hate_count,
        like_count: data.like_count,
        hangover: data.hangover,
    };
    let state = Consent {
        action: state.action,
        hostile: state.hostile,
        buddy: state.buddy,
        detail: state.detail,
    };
    let Consent {
        action,
        hostile,
        buddy,
        detail,
    } = step(&relations, state, reply != 0);
    Ja2LaptopConsent {
        action,
        hostile,
        buddy,
        detail,
    }
}
