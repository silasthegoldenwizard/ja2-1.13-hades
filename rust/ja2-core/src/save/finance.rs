use super::ledger::Finance;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
pub struct Scan {
    pub value: i32,
    pub date: u32,
    pub eligible: bool,
    pub stop: bool,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Query {
    PreviousBalance,
    TodayBalance,
    PreviousMine,
    TodayMine,
    TodayOther,
    PreviousOther,
}

impl TryFrom<u8> for Query {
    type Error = ();

    fn try_from(mode: u8) -> Result<Self, Self::Error> {
        match mode {
            0 => Ok(Self::PreviousBalance),
            1 => Ok(Self::TodayBalance),
            2 => Ok(Self::PreviousMine),
            3 => Ok(Self::TodayMine),
            4 => Ok(Self::TodayOther),
            5 => Ok(Self::PreviousOther),
            _ => Err(()),
        }
    }
}

impl Query {
    pub fn scan(self, minutes: u32, row: Finance, mut state: Scan) -> Scan {
        if state.stop {
            return state;
        }

        state.date = row.date.wrapping_add(1500);
        let day = state.date / 1440;
        let today = minutes / 1440;
        let yesterday = today.wrapping_sub(1);

        match self {
            Self::PreviousBalance => {
                let base_day = minutes.wrapping_sub(1440) / 1440;
                let target = base_day.wrapping_sub(2);
                if day == target {
                    state.value = row.balance;
                }
                state.stop = day == target || base_day < 2 || day < target;
            }
            Self::TodayBalance => {
                state.stop = day == yesterday;
                if state.stop {
                    state.value = row.balance;
                }
            }
            Self::PreviousMine | Self::PreviousOther | Self::TodayMine | Self::TodayOther => {
                let previous = matches!(self, Self::PreviousMine | Self::PreviousOther);
                if previous {
                    state.stop = day <= today.wrapping_sub(2);
                    state.eligible |= day == yesterday;
                } else {
                    state.stop = day == yesterday;
                    state.eligible |= day > yesterday;
                }

                let mine = matches!(row.code, 16 | 17);
                let accepts = match self {
                    Self::PreviousMine | Self::TodayMine => mine,
                    _ => !mine && row.amount > 0,
                };
                if state.eligible && accepts {
                    state.value = state.value.wrapping_add(row.amount);
                    state.eligible = previous;
                }
            }
        }
        state
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Filter {
    Debits,
    Credits,
    CreditsOnDay,
    DebitsOnDay,
    ThroughDay,
}

impl TryFrom<u8> for Filter {
    type Error = ();

    fn try_from(mode: u8) -> Result<Self, Self::Error> {
        match mode {
            0 => Ok(Self::Debits),
            1 => Ok(Self::Credits),
            2 => Ok(Self::CreditsOnDay),
            3 => Ok(Self::DebitsOnDay),
            4 => Ok(Self::ThroughDay),
            _ => Err(()),
        }
    }
}

impl Filter {
    pub fn sum(self, total: u32, query: u32, date: u32, amount: i32) -> u32 {
        let day = date / 1440;
        let accepts = match self {
            Self::Debits => amount > 0,
            Self::Credits => amount < 0,
            Self::CreditsOnDay => amount < 0 && day == query,
            Self::DebitsOnDay => amount > 0 && day == query,
            Self::ThroughDay => day as i32 <= (query as i32) / 1440,
        };
        if accepts {
            total.wrapping_add(amount as u32)
        } else {
            total
        }
    }
}

pub fn debits(balance: i32, previous: i32, mine: i32, other: i32) -> i32 {
    balance
        .wrapping_sub(previous)
        .wrapping_sub(mine)
        .wrapping_sub(other)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(day: u32, code: u8, amount: i32) -> Finance {
        Finance {
            date: (day * 1440).wrapping_sub(1500),
            amount,
            balance: -27,
            code,
            secondary: 0,
        }
    }

    #[test]
    fn balances_and_partial_reads() {
        let zero = Scan::default();
        let previous = Query::PreviousBalance;
        let today = Query::TodayBalance;
        let partial = today.scan(4320, row(1, 0, 0), zero);
        assert_eq!(partial, Scan { date: 1440, ..zero });
        let terminal = today.scan(4320, row(2, 0, 0), partial);
        assert_eq!(
            terminal,
            Scan {
                value: -27,
                date: 2880,
                stop: true,
                ..zero
            }
        );
        assert_eq!(today.scan(0, row(3, 0, 0), terminal), terminal);

        assert_eq!(
            previous.scan(4319, row(0, 0, 0), zero),
            Scan { stop: true, ..zero }
        );
        assert_eq!(previous.scan(4320, row(0, 0, 0), zero).value, -27);
        assert_eq!(previous.scan(0, row(2_982_613, 0, 0), zero).value, -27);
        let carried = Scan {
            value: 9,
            eligible: true,
            ..zero
        };
        assert_eq!(
            previous.scan(7200, row(1, 0, 0), carried),
            Scan {
                date: 1440,
                stop: true,
                ..carried
            }
        );
    }

    #[test]
    fn eligible_carries_across_unsorted_rows_and_into_terminal_rows() {
        let zero = Scan::default();
        let previous = Query::PreviousMine;
        let first = previous.scan(7200, row(4, 16, i32::MIN), zero);
        let unsorted = previous.scan(7200, row(6, 17, -1), first);
        assert_eq!(
            unsorted,
            Scan {
                value: i32::MAX,
                date: 8640,
                eligible: true,
                stop: false
            }
        );
        let terminal = previous.scan(7200, row(3, 16, 1), unsorted);
        assert_eq!(
            terminal,
            Scan {
                value: i32::MIN,
                date: 4320,
                eligible: true,
                stop: true
            }
        );

        let today = Query::TodayOther;
        let pending = today.scan(7200, row(5, 17, 9), zero);
        let pending = today.scan(7200, row(2, 18, -9), pending);
        assert_eq!(
            pending,
            Scan {
                date: 2880,
                eligible: true,
                ..zero
            }
        );
        assert_eq!(
            today.scan(7200, row(4, 18, 7), pending),
            Scan {
                value: 7,
                date: 5760,
                stop: true,
                ..zero
            }
        );
        assert_eq!(
            Query::TodayMine.scan(7200, row(5, 16, -8), zero),
            Scan {
                value: -8,
                date: 7200,
                ..zero
            }
        );

        let early = Query::PreviousOther.scan(1440, row(0, 18, 5), zero);
        assert_eq!(
            early,
            Scan {
                value: 5,
                eligible: true,
                stop: true,
                ..zero
            }
        );
        assert!(previous.scan(0, row(1, 16, 9), zero).stop);
        assert!(!Query::TodayMine.scan(0, row(1, 16, 9), zero).eligible);
    }

    #[test]
    fn sum_boundaries_and_wrapping() {
        assert_eq!(Filter::Debits.sum(u32::MAX, 0, 0, 1), 0);
        assert_eq!(Filter::Credits.sum(0, 0, 0, i32::MIN), 1 << 31);
        assert_eq!(Filter::CreditsOnDay.sum(0, 1, 1439, -1), 0);
        assert_eq!(Filter::CreditsOnDay.sum(0, 1, 1440, -1), u32::MAX);
        assert_eq!(Filter::DebitsOnDay.sum(3, 1, 2879, 2), 5);
        assert_eq!(Filter::DebitsOnDay.sum(3, 1, 2880, 2), 3);
        assert_eq!(Filter::ThroughDay.sum(0, u32::MAX, 1439, -1), u32::MAX);
        assert_eq!(Filter::ThroughDay.sum(0, u32::MAX, 1440, -1), 0);
        assert_eq!(Filter::ThroughDay.sum(0, (-1440_i32) as u32, 0, 1), 0);
        assert_eq!(debits(i32::MIN, 1, i32::MIN, 1), -2);
    }
}
