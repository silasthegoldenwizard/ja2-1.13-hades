use ja2_core::laptop::availability;

#[repr(C)]
pub struct Ja2LaptopAvailability {
    pub dead: u8,
    pub hireable: u8,
    pub call: u8,
    pub reset: i8,
}

#[repr(C)]
pub struct Ja2LaptopAttitude {
    pub due: u8,
    pub action: u8,
    pub level: u8,
    pub hang: u8,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_availability(status: i8, day: u32) -> Ja2LaptopAvailability {
    let result = availability::availability(status, day);
    Ja2LaptopAvailability {
        dead: u8::from(result.dead),
        hireable: u8::from(result.hireable),
        call: result.call,
        reset: result.reset,
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_attitude(last: u32, now: u32, level: u8) -> Ja2LaptopAttitude {
    let result = availability::attitude(last, now, level);
    Ja2LaptopAttitude {
        due: u8::from(result.due),
        action: result.action,
        level: result.level,
        hang: u8::from(result.hang),
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_annoyed(status: i8) -> i8 {
    availability::annoyed(status)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_expiry(minutes: u32, jitter: u32) -> u32 {
    availability::expiry(minutes, jitter)
}
