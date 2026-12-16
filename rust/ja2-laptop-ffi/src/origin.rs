use ja2_core::laptop::origin;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2MailPlan {
    pub count: u16,
    pub supported: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2MailLine {
    pub seek: u32,
    pub slot: u16,
    pub kind: u8,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_origin_plan(version: u8, length: u16) -> Ja2MailPlan {
    let (count, supported) = match origin::plan(version, length) {
        origin::Plan::Unsupported => (0, 0),
        origin::Plan::Supported(count) => (count, 1),
    };
    Ja2MailPlan { count, supported }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_origin_row(
    version: u8,
    length: u16,
    offset: u16,
    index: u16,
) -> Ja2MailLine {
    // Nur hier werden ABI-Tags vergeben.
    let (seek, slot, kind) = match origin::row(version, length, offset, index) {
        origin::Row::Missing => (0, 0, 0),
        origin::Row::Xml { slot } => (0, slot, 2),
        origin::Row::Edt { seek, action } => {
            let (slot, kind) = match action {
                origin::EdtAction::Keep => (0, 1),
                origin::EdtAction::ReplaceSingle(slot) => (slot, 3),
                origin::EdtAction::Clear => (0, 4),
                origin::EdtAction::ReplacePaired(slot) => (slot, 5),
            };
            (seek, slot, kind)
        }
    };
    Ja2MailLine { seek, slot, kind }
}

#[cfg(test)]
mod tests {
    use super::{ja2_laptop_origin_plan, ja2_laptop_origin_row};

    #[test]
    fn ffi_values() {
        for (version, length, count, supported) in [(2, 170, 0, 0), (0, 0, 0, 1), (0, 170, 2, 1)] {
            let plan = ja2_laptop_origin_plan(version, length);
            assert_eq!((plan.count, plan.supported), (count, supported));
        }
        for (version, length, index, expected) in [
            (2, 170, 0, (0, 0, 0)),
            (0, 170, 2, (0, 0, 0)),
            (1, 170, 0, (640, 0, 1)),
            (18, u16::MAX, u16::MAX - 1, (0, u16::MAX - 1, 2)),
            (0, 168, 1, (1280, 3, 3)),
            (0, 170, 0, (640, 0, 4)),
            (0, 177, 1, (1280, 15, 5)),
        ] {
            let line = ja2_laptop_origin_row(version, length, 1, index);
            assert_eq!((line.seek, line.slot, line.kind), expected);
        }
    }
}
