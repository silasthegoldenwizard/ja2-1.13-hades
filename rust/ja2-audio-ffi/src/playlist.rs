use ja2_core::audio::playlist::{search, Search};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2AudioCatalogStep {
    pub action: u32,
    pub list: u32,
    pub track: u32,
    pub name: [u8; 32],
}

/// 0 ends the scan, 1 probes a built-in entry, 2 appends a built-in hit,
/// 3 looks up a numbered file. The stem includes its NUL terminator.
#[no_mangle]
pub extern "C" fn ja2_audio_catalog(position: u32, probe_hit: u32) -> Ja2AudioCatalogStep {
    let mut step = Ja2AudioCatalogStep::default();
    match search(position, probe_hit != 0) {
        None => (),
        Some(Search::Probe(track)) => {
            step.action = 1;
            step.track = u32::from(track);
        }
        Some(Search::Original { list, track }) => {
            step.action = 2;
            step.list = u32::from(list);
            step.track = u32::from(track);
        }
        Some(Search::Numbered { list, name }) => {
            step.action = 3;
            step.list = u32::from(list);
            step.name = name;
        }
    }
    step
}
