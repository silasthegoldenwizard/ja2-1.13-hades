use ja2_core::audio::channels;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2AudioIds {
    pub ids: [u32; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2AudioSlot {
    pub slot: u32,
    pub id: u32,
    pub next_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2AudioSettings {
    pub volume: u32,
    pub pan: u32,
    pub loops: u32,
    pub priority: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2AudioEntry {
    pub hits: u32,
    pub present: u8,
    pub locked: u8,
    pub used: u8,
    pub reserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2AudioCache {
    pub slots: [Ja2AudioEntry; 128],
}

#[no_mangle]
pub extern "C" fn ja2_audio_allocate(ids: Ja2AudioIds, next_id: u32) -> Ja2AudioSlot {
    match channels::allocate(&ids.ids, next_id) {
        Some(allocation) => Ja2AudioSlot {
            slot: allocation.slot as u32,
            id: allocation.id,
            next_id: allocation.next_id,
        },
        None => Ja2AudioSlot {
            slot: channels::NO_SAMPLE,
            id: channels::NO_SAMPLE,
            next_id,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_settings(
    volume: u32,
    pan: u32,
    loops: u32,
    priority: u32,
    default_volume: u32,
) -> Ja2AudioSettings {
    let channels::Settings {
        volume,
        pan,
        loops,
        priority,
    } = channels::settings(volume, pan, loops, priority, default_volume);
    Ja2AudioSettings {
        volume,
        pan,
        loops,
        priority,
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_outcome(failed: u8, done: u8, eof: u8, count: u32, retired: u8) -> u32 {
    match channels::outcome(failed != 0, done != 0, eof != 0, count, retired != 0) {
        channels::Outcome::Active => 1,
        channels::Outcome::Finished => 2,
        channels::Outcome::Retired => 3,
        channels::Outcome::Failed => 4,
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_evict(table: Ja2AudioCache) -> u32 {
    let entries = table.slots.into_iter().map(|entry| channels::CacheEntry {
        hits: entry.hits,
        present: entry.present != 0,
        locked: entry.locked != 0,
        used: entry.used != 0,
    });
    channels::evict(entries).map_or(channels::NO_SAMPLE, |slot| slot as u32)
}
