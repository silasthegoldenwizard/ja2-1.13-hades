use core::ffi::c_void;
use ja2_core::light_creation::{self, Aborted, Host, Probe, MAX_TEMPLATES};
use ja2_core::light_sprite::Position;

#[repr(C)]
pub struct Ja2LightCreationHost {
    pub context: *mut c_void,
    pub flags: Option<extern "C" fn(*mut c_void, i32) -> u32>,
    pub initialize: Option<extern "C" fn(*mut c_void, i32, i16, i16, u32)>,
    pub probe: Option<extern "C" fn(*mut c_void, i32) -> u8>,
    pub load: Option<extern "C" fn(*mut c_void) -> i32>,
}

#[repr(C)]
pub struct Ja2LightCreationPlan {
    pub answer: i32,
    pub slot: i32,
    pub template_index: i32,
    pub flags_or: u32,
    pub status: u8,
    pub reserved: [u8; 3],
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<Ja2LightCreationHost>() == 5 * size_of::<*mut c_void>());
    assert!(size_of::<Ja2LightCreationPlan>() == 20);
    assert!(align_of::<Ja2LightCreationPlan>() == 4);
    assert!(offset_of!(Ja2LightCreationPlan, status) == 16);
};

struct Callbacks {
    context: *mut c_void,
    flags: extern "C" fn(*mut c_void, i32) -> u32,
    initialize: extern "C" fn(*mut c_void, i32, i16, i16, u32),
    probe: extern "C" fn(*mut c_void, i32) -> u8,
    load: extern "C" fn(*mut c_void) -> i32,
}

impl Ja2LightCreationHost {
    fn callbacks(self) -> Option<Callbacks> {
        if self.context.is_null() {
            return None;
        }
        Some(Callbacks {
            context: self.context,
            flags: self.flags?,
            initialize: self.initialize?,
            probe: self.probe?,
            load: self.load?,
        })
    }
}

impl Host for Callbacks {
    fn flags(&mut self, slot: i32) -> u32 {
        (self.flags)(self.context, slot)
    }
    fn initialize(&mut self, slot: i32, position: Position, light_type: u32) {
        (self.initialize)(self.context, slot, position.x, position.y, light_type);
    }
    fn probe(&mut self, template: i32) -> Result<Probe, Aborted> {
        match (self.probe)(self.context, template) {
            0 => Ok(Probe::Vacant),
            1 => Ok(Probe::Different),
            2 => Ok(Probe::Match),
            _ => Err(Aborted),
        }
    }
    fn load(&mut self) -> Result<i32, Aborted> {
        let index = (self.load)(self.context);
        if (-1..MAX_TEMPLATES).contains(&index) {
            Ok(index)
        } else {
            Err(Aborted)
        }
    }
}

impl Ja2LightCreationPlan {
    fn no_write(status: u8) -> Self {
        Self {
            answer: -1,
            slot: -1,
            template_index: -1,
            flags_or: 0,
            status,
            reserved: [0; 3],
        }
    }
}

/// Der Kontext bleibt gültig bis zur Rückkehr. Alle Rückrufe erfolgen synchron.
/// Status 0 übergibt den Abschluss, auch bei regulärem Ladefehler. Status 1
/// verweigert ungültige Argumente vor dem ersten Aufruf. Bei Status 2 brach
/// ein Rückruf ab. Die bereits ausgeführte Initialisierung bleibt bestehen.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_light_create(
    host: Ja2LightCreationHost,
    has_name: u8,
    light_type: u32,
    cols: i32,
    rows: i32,
) -> Ja2LightCreationPlan {
    let Some(mut callbacks) = host.callbacks().filter(|_| has_name <= 1) else {
        return Ja2LightCreationPlan::no_write(1);
    };
    match light_creation::create(&mut callbacks, has_name != 0, light_type, cols, rows) {
        Ok(Some(commit)) => Ja2LightCreationPlan {
            answer: commit.answer,
            slot: commit.slot,
            template_index: commit.template_index,
            flags_or: commit.flags_or,
            status: 0,
            reserved: [0; 3],
        },
        Ok(None) => Ja2LightCreationPlan::no_write(0),
        Err(Aborted) => Ja2LightCreationPlan::no_write(2),
    }
}
