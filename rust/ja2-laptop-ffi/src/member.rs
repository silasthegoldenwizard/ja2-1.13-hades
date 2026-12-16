use ja2_core::laptop::member;

#[repr(C)]
pub struct Ja2LaptopContact {
    pub video: u8,
    pub first: u8,
    pub dismiss: u8,
    pub back: u8,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_member_move(
    index: u8,
    count: u8,
    forward: u8,
    ten: u8,
    control: u8,
) -> u8 {
    member::move_index(index, count, forward != 0, ten != 0, control != 0)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_member_color(value: i8) -> u8 {
    member::color(value)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_member_contact(
    source: u8,
    video: u8,
    first: u8,
    popup: u8,
    dead: u8,
) -> Ja2LaptopContact {
    let member::Contact {
        video,
        first,
        dismiss,
        back,
    } = member::contact(source, video, first, popup, dead != 0);
    Ja2LaptopContact {
        video,
        first,
        dismiss: u8::from(dismiss),
        back: u8::from(back),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noncanonical_flags() {
        for (ten, control) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            assert_eq!(ja2_laptop_member_move(19, 20, 1, ten, control), 0);
            assert_eq!(ja2_laptop_member_move(0, 20, 0, ten, control), 19);
        }
        assert_eq!(ja2_laptop_member_move(3, 20, 2, 255, 0), 13);
        assert_eq!(ja2_laptop_member_move(3, 20, 2, 255, 7), 19);
        assert_eq!(ja2_laptop_member_move(0, 0, 0, 255, 7), 255);

        let result = ja2_laptop_member_contact(1, 0, 255, 3, 2);
        assert_eq!(
            (result.video, result.first, result.dismiss, result.back),
            (0, 255, 0, 0)
        );

        let result = ja2_laptop_member_contact(2, 0, 255, 3, 2);
        assert_eq!(
            (result.video, result.first, result.dismiss, result.back),
            (1, 1, 1, 0)
        );
    }
}
