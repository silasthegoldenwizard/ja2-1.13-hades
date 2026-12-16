use ja2_core::laptop::terms;

#[repr(C)]
pub struct Ja2LaptopPrice {
    pub weekly: u32,
    pub biweekly: u32,
    pub daily: i16,
    pub deposit: u16,
    pub extra: u16,
    pub duration: u8,
    pub medical: i8,
    pub client: u8,
    pub buy: u8,
    pub reserved: u16,
}

#[repr(C)]
pub struct Ja2LaptopLights {
    pub y: [u32; 5],
    pub x: [u16; 2],
    pub green: u32,
}

#[repr(C)]
pub struct Ja2LaptopTerms {
    pub down: u8,
    pub up: u8,
    pub lost: u8,
    pub clock: u8,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_price(price: Ja2LaptopPrice) -> i32 {
    terms::price(terms::Price {
        weekly: price.weekly,
        biweekly: price.biweekly,
        daily: price.daily,
        deposit: price.deposit,
        extra: price.extra,
        duration: price.duration,
        medical: price.medical != 0,
        client: price.client != 0,
        buy: price.buy != 0,
    })
}

#[no_mangle]
pub extern "C" fn ja2_laptop_lights(
    left: u16,
    right: u16,
    top: u16,
    duration: u8,
    buy: u8,
    press_duration: u8,
    press_buy: u8,
) -> Ja2LaptopLights {
    let result = terms::lights(
        left,
        right,
        top,
        duration,
        buy,
        press_duration != 0,
        press_buy != 0,
    );
    Ja2LaptopLights {
        y: result.y,
        x: result.x,
        green: result.green,
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_terms(flags: u32, reason: u32, choice: u8) -> Ja2LaptopTerms {
    let result = terms::terms(flags, reason, choice);
    Ja2LaptopTerms {
        down: u8::from(result.down),
        up: u8::from(result.up),
        lost: u8::from(result.lost),
        clock: result.clock,
    }
}
