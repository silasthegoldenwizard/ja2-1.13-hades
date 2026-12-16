use ja2_core::save::squads::SquadRow;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2SquadRow {
    pub ids: [u16; 10],
    pub occupied: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2SquadSaved {
    pub ids: [i16; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2SquadOrder {
    pub slots: [u8; 10],
}

impl From<Ja2SquadRow> for SquadRow {
    fn from(row: Ja2SquadRow) -> Self {
        Self(std::array::from_fn(|i| {
            (row.occupied & (1 << i) != 0).then_some(row.ids[i])
        }))
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_squad_encode(row: Ja2SquadRow) -> Ja2SquadSaved {
    Ja2SquadSaved {
        ids: SquadRow::from(row).encode(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_squad_decode(saved: Ja2SquadSaved) -> Ja2SquadRow {
    let Some(SquadRow(slots)) = SquadRow::decode(saved.ids) else {
        return Ja2SquadRow {
            ids: [0; 10],
            occupied: u16::MAX,
        };
    };

    let mut row = Ja2SquadRow {
        ids: [0; 10],
        occupied: 0,
    };
    for (i, slot) in slots.into_iter().enumerate() {
        if let Some(id) = slot {
            row.ids[i] = id;
            row.occupied |= 1 << i;
        }
    }
    row
}

#[no_mangle]
pub extern "C" fn ja2_save_squad_order(row: Ja2SquadRow, compact: u8) -> Ja2SquadOrder {
    Ja2SquadOrder {
        slots: SquadRow::from(row).order(compact != 0),
    }
}
