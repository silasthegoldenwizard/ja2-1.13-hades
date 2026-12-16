use ja2_core::laptop::noise;

#[repr(C)]
pub struct Ja2LaptopNoiseFrame {
    pub last: u32,
    pub frame: u16,
    pub count: u8,
    pub next: u8,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_noise_tick(last: u32, now: u32) -> u8 {
    u8::from(noise::tick(last, now))
}

#[no_mangle]
pub extern "C" fn ja2_laptop_noise_sample(value: u8) -> u8 {
    noise::sample(value)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_noise_frame(
    last: u32,
    now: u32,
    count: u8,
    kind: u8,
    mode: u8,
    limit: u8,
    forward: u8,
) -> Ja2LaptopNoiseFrame {
    let result = noise::frame(last, now, count, kind, mode, limit, forward != 0);
    Ja2LaptopNoiseFrame {
        last: result.last,
        frame: result.frame,
        count: result.count,
        next: result.next,
    }
}
