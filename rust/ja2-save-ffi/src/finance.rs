use crate::ledger::Ja2SaveFinance;
use ja2_core::save::finance::{debits, Filter, Query, Scan};
use ja2_core::save::ledger::Finance;

#[repr(C)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
pub struct Ja2SaveScan {
    pub value: i32,
    pub date: u32,
    pub eligible: u32,
    pub stop: u32,
}

#[no_mangle]
pub extern "C" fn ja2_save_finance_scan(
    mode: u8,
    minutes: u32,
    row: Ja2SaveFinance,
    state: Ja2SaveScan,
) -> Ja2SaveScan {
    if state.stop != 0 {
        return state;
    }
    let Ok(query) = Query::try_from(mode) else {
        return state;
    };

    let next = query.scan(
        minutes,
        Finance {
            date: row.date,
            amount: row.amount,
            balance: row.balance,
            code: row.code,
            secondary: row.secondary,
        },
        Scan {
            value: state.value,
            date: state.date,
            eligible: state.eligible != 0,
            stop: false,
        },
    );
    Ja2SaveScan {
        value: next.value,
        date: next.date,
        eligible: u32::from(next.eligible),
        stop: u32::from(next.stop),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_finance_sum(
    mode: u8,
    total: u32,
    query: u32,
    date: u32,
    amount: i32,
) -> u32 {
    match Filter::try_from(mode) {
        Ok(filter) => filter.sum(total, query, date, amount),
        Err(()) => total,
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_finance_debits(
    balance: i32,
    previous: i32,
    mine: i32,
    other: i32,
) -> i32 {
    debits(balance, previous, mine, other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, size_of};

    fn row(date: u32, code: u8) -> Ja2SaveFinance {
        Ja2SaveFinance {
            date,
            amount: 1,
            balance: -8,
            code,
            secondary: 9,
            reserved: [3, 7],
        }
    }

    #[test]
    fn abi() {
        let _: extern "C" fn(u8, u32, Ja2SaveFinance, Ja2SaveScan) -> Ja2SaveScan =
            ja2_save_finance_scan;
        let _: extern "C" fn(u8, u32, u32, u32, i32) -> u32 = ja2_save_finance_sum;
        let _: extern "C" fn(i32, i32, i32, i32) -> i32 = ja2_save_finance_debits;
        assert_eq!(
            (size_of::<Ja2SaveScan>(), align_of::<Ja2SaveScan>()),
            (16, 4)
        );
        assert_eq!(
            (size_of::<Ja2SaveFinance>(), align_of::<Ja2SaveFinance>()),
            (16, 4)
        );
    }

    #[test]
    fn passthrough_and_integer_flags() {
        let state = Ja2SaveScan {
            value: i32::MAX,
            date: 99,
            eligible: 8,
            stop: 0,
        };
        assert_eq!(ja2_save_finance_scan(6, 7200, row(4260, 0), state), state);
        let stopped = Ja2SaveScan { stop: 9, ..state };
        assert_eq!(
            ja2_save_finance_scan(4, 7200, row(4260, 0), stopped),
            stopped
        );
        assert_eq!(
            ja2_save_finance_scan(4, 7200, row(4260, 0), state),
            Ja2SaveScan {
                value: i32::MIN,
                date: 5760,
                eligible: 0,
                stop: 1
            }
        );
        assert_eq!(ja2_save_finance_sum(5, 9, 0, 0, i32::MIN), 9);
    }

    #[test]
    fn scan_and_sum_use_different_dates() {
        let zero = Ja2SaveScan::default();
        let partial = ja2_save_finance_scan(1, 4320, row(u32::MAX, 0), zero);
        assert_eq!(partial, Ja2SaveScan { date: 1499, ..zero });
        assert_eq!(
            ja2_save_finance_scan(1, 4320, row(1379, 0), partial),
            Ja2SaveScan { date: 2879, ..zero }
        );
        assert_eq!(
            ja2_save_finance_scan(1, 4320, row(1380, 0), partial),
            Ja2SaveScan {
                value: -8,
                date: 2880,
                stop: 1,
                ..zero
            }
        );
        assert_eq!(
            ja2_save_finance_scan(5, 1440, row(u32::MAX - 1499, 0), zero),
            Ja2SaveScan {
                value: 1,
                eligible: 1,
                stop: 1,
                ..zero
            }
        );
        assert_eq!(ja2_save_finance_sum(3, u32::MAX, 0, 1380, 1), 0);
        assert_eq!(
            ja2_save_finance_sum(4, 0, u32::MAX, 1439, i32::MIN),
            1 << 31
        );
        assert_eq!(ja2_save_finance_debits(i32::MIN, 1, i32::MIN, 1), -2);
    }
}
