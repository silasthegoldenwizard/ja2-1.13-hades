pub mod display;
pub mod geometry;
pub mod highlight;
pub mod messages;
pub mod panel;
pub mod roster;
pub mod selection;
pub mod time;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Field {
    Town = 0,
    Mine = 1,
    Teams = 2,
    Militia = 3,
    Items = 4,
}

impl Field {
    fn conflicts(self) -> &'static [Self] {
        use Field::*;
        match self {
            Town => &[Mine, Items],
            Mine => &[Town, Items],
            Teams => &[Militia, Items],
            Militia => &[Teams, Items],
            Items => &[Town, Mine, Teams, Militia],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Toggle(Field),
    ForceTeams,
    ForceItems,
}

impl Command {
    pub fn from_byte(value: u8) -> Option<Self> {
        use Field::*;
        Some(match value {
            0 => Self::Toggle(Town),
            1 => Self::Toggle(Mine),
            2 => Self::Toggle(Teams),
            3 => Self::Toggle(Militia),
            4 => Self::Toggle(Items),
            5 => Self::ForceTeams,
            6 => Self::ForceItems,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy)]
struct LegacyFlag(u8);

impl LegacyFlag {
    fn is_on(self) -> bool {
        self.0 == 1
    }

    fn is_off(self) -> bool {
        self.0 == 0
    }
}

#[derive(Clone, Copy)]
pub struct Filters([LegacyFlag; 5]);

impl Filters {
    pub fn from_bytes(bytes: [u8; 5]) -> Self {
        Self(bytes.map(LegacyFlag))
    }

    pub fn into_bytes(self) -> [u8; 5] {
        self.0.map(|flag| flag.0)
    }

    fn flag(self, field: Field) -> LegacyFlag {
        self.0[field as usize]
    }

    fn set(&mut self, field: Field, on: bool) {
        self.0[field as usize] = LegacyFlag(u8::from(on));
    }
}

#[derive(Clone, Copy)]
#[repr(u8)]
pub enum Follow {
    None = 0,
    QueryMessage = 1,
    QueryPlotState = 2,
}

pub struct Change {
    pub after: Filters,
    pub follow: Follow,
    order: [Option<Field>; 5],
}

impl Change {
    pub fn unchanged(before: Filters) -> Self {
        Self {
            after: before,
            follow: Follow::None,
            order: [None; 5],
        }
    }

    pub fn order(&self) -> impl Iterator<Item = Field> + '_ {
        self.order.iter().copied().flatten()
    }
}

pub fn apply(command: Command, before: Filters) -> Change {
    use Field::*;

    let mut change = Change::unchanged(before);
    let selected = match command {
        Command::Toggle(field) => field,
        Command::ForceTeams => Teams,
        Command::ForceItems => Items,
    };
    let flag = before.flag(selected);

    if matches!(command, Command::Toggle(_)) && flag.is_on() {
        change.after.set(selected, false);
        change.order[0] = Some(selected);
        return change;
    }
    if matches!(selected, Teams | Items) && !flag.is_off() {
        return change;
    }

    change.after.set(selected, true);
    change.order[0] = Some(selected);
    let active_conflicts = selected
        .conflicts()
        .iter()
        .copied()
        .filter(|&field| before.flag(field).is_on());
    for (slot, field) in change.order.iter_mut().skip(1).zip(active_conflicts) {
        change.after.set(field, false);
        *slot = Some(field);
    }
    change.follow = match selected {
        Militia => Follow::QueryMessage,
        Items => Follow::QueryPlotState,
        _ => Follow::None,
    };
    change
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ItemsDecision {
    None = 0,
    CancelPlotting = 1,
    CancelSelection = 2,
}

pub fn items(has_selection: bool, helicopter: bool, militia: bool, arrival: bool) -> ItemsDecision {
    if has_selection || helicopter || militia {
        ItemsDecision::CancelPlotting
    } else if arrival {
        ItemsDecision::CancelSelection
    } else {
        ItemsDecision::None
    }
}
