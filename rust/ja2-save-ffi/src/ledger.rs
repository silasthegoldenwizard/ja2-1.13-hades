use ja2_core::save::ledger::{Finance, History};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2SaveHistory {
    pub date: u32,
    pub x: i16,
    pub y: i16,
    pub code: u8,
    pub secondary: u8,
    pub z: i8,
    pub color: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2SaveFinance {
    pub date: u32,
    pub amount: i32,
    pub balance: i32,
    pub code: u8,
    pub secondary: u8,
    pub reserved: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2SaveHistoryBytes {
    pub bytes: [u8; 12],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2SaveFinanceBytes {
    pub bytes: [u8; 14],
}

#[no_mangle]
pub extern "C" fn ja2_save_history_encode(record: Ja2SaveHistory) -> Ja2SaveHistoryBytes {
    Ja2SaveHistoryBytes {
        bytes: History {
            code: record.code,
            secondary: record.secondary,
            date: record.date,
            x: record.x,
            y: record.y,
            z: record.z,
            color: record.color,
        }
        .encode(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_history_decode(data: Ja2SaveHistoryBytes) -> Ja2SaveHistory {
    let history = History::decode(data.bytes);
    Ja2SaveHistory {
        date: history.date,
        x: history.x,
        y: history.y,
        code: history.code,
        secondary: history.secondary,
        z: history.z,
        color: history.color,
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_finance_encode(record: Ja2SaveFinance) -> Ja2SaveFinanceBytes {
    Ja2SaveFinanceBytes {
        bytes: Finance {
            code: record.code,
            secondary: record.secondary,
            date: record.date,
            amount: record.amount,
            balance: record.balance,
        }
        .encode(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_finance_decode(
    data: Ja2SaveFinanceBytes,
    full_file: u8,
) -> Ja2SaveFinance {
    let finance = Finance::decode(data.bytes, full_file != 0);
    Ja2SaveFinance {
        date: finance.date,
        amount: finance.amount,
        balance: finance.balance,
        code: finance.code,
        secondary: finance.secondary,
        reserved: [0; 2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn ffi_abi() {
        assert_eq!(size_of::<Ja2SaveHistory>(), 12);
        assert_eq!(size_of::<Ja2SaveFinance>(), 16);
        assert_eq!(size_of::<Ja2SaveHistoryBytes>(), 12);
        assert_eq!(size_of::<Ja2SaveFinanceBytes>(), 14);
        assert_eq!(align_of::<Ja2SaveHistory>(), align_of::<u32>());
        assert_eq!(align_of::<Ja2SaveFinance>(), align_of::<u32>());
        assert_eq!(align_of::<Ja2SaveHistoryBytes>(), 1);
        assert_eq!(align_of::<Ja2SaveFinanceBytes>(), 1);

        let encode_history: extern "C" fn(Ja2SaveHistory) -> Ja2SaveHistoryBytes =
            ja2_save_history_encode;
        let decode_history: extern "C" fn(Ja2SaveHistoryBytes) -> Ja2SaveHistory =
            ja2_save_history_decode;
        let encode_finance: extern "C" fn(Ja2SaveFinance) -> Ja2SaveFinanceBytes =
            ja2_save_finance_encode;
        let decode_finance: extern "C" fn(Ja2SaveFinanceBytes, u8) -> Ja2SaveFinance =
            ja2_save_finance_decode;

        let history = Ja2SaveHistory {
            date: 123,
            x: -1,
            y: 2,
            code: 3,
            secondary: 4,
            z: -5,
            color: 6,
        };
        assert_eq!(decode_history(encode_history(history)), history);

        let finance = Ja2SaveFinance {
            date: 7,
            amount: -8,
            balance: 9,
            code: 10,
            secondary: 11,
            reserved: [0xff; 2],
        };
        let normalized = Ja2SaveFinance {
            reserved: [0; 2],
            ..finance
        };
        let wire = encode_finance(finance);
        assert_eq!(wire, encode_finance(normalized));
        assert_eq!(decode_finance(wire, 0), normalized);
        assert_eq!(
            decode_finance(wire, 2),
            Ja2SaveFinance {
                date: 1507,
                ..normalized
            }
        );
    }
}
