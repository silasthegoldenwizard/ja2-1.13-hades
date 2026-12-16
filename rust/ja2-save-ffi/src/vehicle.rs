use ja2_core::save::vehicle;

#[repr(C)]
pub struct Ja2VehicleSeats {
    pub profiles: [u8; 10],
    pub occupied: u16,
}

#[repr(C)]
pub struct Ja2VehicleSaved {
    pub codes: [u8; 10],
}

#[repr(C)]
pub struct Ja2VehicleGroups {
    pub stored: u8,
    pub create: u8,
}

#[no_mangle]
pub extern "C" fn ja2_save_vehicle_encode(seats: Ja2VehicleSeats) -> Ja2VehicleSaved {
    let profiles =
        core::array::from_fn(|k| (seats.occupied & (1 << k) != 0).then_some(seats.profiles[k]));
    Ja2VehicleSaved {
        codes: vehicle::encode(profiles),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_vehicle_decode(
    saved: Ja2VehicleSaved,
    high: u16,
    version: u32,
) -> Ja2VehicleSeats {
    let seats = vehicle::decode(saved.codes, high, version);
    let mut occupied = 0;
    let profiles = core::array::from_fn(|k| {
        if let Some(profile) = seats[k] {
            occupied |= 1 << k;
            profile
        } else {
            0
        }
    });
    Ja2VehicleSeats { profiles, occupied }
}

#[no_mangle]
pub extern "C" fn ja2_save_vehicle_count(count: u8) -> u8 {
    u8::from(vehicle::valid_count(count))
}

#[no_mangle]
pub extern "C" fn ja2_save_vehicle_slot(flag: u8) -> u8 {
    vehicle::slot(flag).map_or(2, u8::from)
}

#[no_mangle]
pub extern "C" fn ja2_save_vehicle_groups(legacy: u8) -> Ja2VehicleGroups {
    let vehicle::GroupCounts { stored, create } = vehicle::groups(legacy != 0);
    Ja2VehicleGroups { stored, create }
}
