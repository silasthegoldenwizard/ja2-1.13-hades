use super::{count, transfer, Count, Transfer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request<E> {
    Denied,
    Empty,
    Read(E),
    Write(E),
}

pub fn begin<E>(
    entry: Option<E>,
    write_handle: impl FnOnce(&E) -> bool,
    write_request: bool,
    has_buffer: bool,
    bytes: u32,
) -> Request<E> {
    let Some(entry) = entry else {
        return Request::Denied;
    };

    match transfer(write_handle(&entry), write_request, has_buffer, bytes) {
        Transfer::Denied => Request::Denied,
        Transfer::Empty => Request::Empty,
        Transfer::Perform if write_request => Request::Write(entry),
        Transfer::Perform => Request::Read(entry),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completion {
    Short(u32),
    Exact(u32),
    Excess,
}

pub fn complete(requested: u32, actual: usize) -> Completion {
    match count(requested, actual) {
        Count::ExceedsRequested => Completion::Excess,
        Count::Short => Completion::Short(actual as u32),
        Count::Exact => Completion::Exact(requested),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_an_entry_without_requiring_copy_or_clone() {
        #[derive(Debug, PartialEq, Eq)]
        struct Entry(bool);

        assert_eq!(
            begin(Some(Entry(true)), |e| e.0, true, true, 1),
            Request::Write(Entry(true))
        );
        assert_eq!(
            begin(Some(Entry(false)), |e| e.0, false, true, 1),
            Request::Read(Entry(false))
        );
    }

    #[test]
    fn checks_handle_and_direction_before_zero() {
        assert_eq!(
            begin(None::<bool>, |_| unreachable!(), false, false, 0),
            Request::Denied
        );
        assert_eq!(begin(Some(true), |e| *e, false, false, 0), Request::Denied);
        assert_eq!(begin(Some(false), |e| *e, false, false, 0), Request::Empty);
        assert_eq!(begin(Some(false), |e| *e, false, false, 1), Request::Denied);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn completion_compares_before_narrowing() {
        assert_eq!(complete(5, 4), Completion::Short(4));
        assert_eq!(complete(5, 5), Completion::Exact(5));
        assert_eq!(complete(5, (1usize << 32) + 5), Completion::Excess);
    }
}
