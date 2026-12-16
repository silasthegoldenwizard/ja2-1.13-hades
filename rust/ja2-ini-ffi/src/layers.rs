use ja2_formats::ini::layers;

/// Rückgabe mit Profilindex, nächster Aktion und bisherigem Lesestatus.
#[repr(C)]
pub struct Ja2IniLayer {
    pub index: usize,
    pub phase: u32,
    pub found: u32,
}

/// Liefert den nächsten Schritt der INI-Lesereihenfolge.
#[no_mangle]
pub extern "C" fn ja2_ini_layer(
    remaining: usize,
    phase: u8,
    found: u8,
    mode: u8,
    loaded: u8,
) -> Ja2IniLayer {
    let layer = layers::next(remaining, phase, found != 0, mode, loaded != 0);
    Ja2IniLayer {
        index: layer.index,
        phase: layer.step as u32,
        found: u32::from(layer.found),
    }
}
