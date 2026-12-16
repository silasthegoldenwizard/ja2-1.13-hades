//! Bildgeometrie, Zeit und Dekodierschritte. Speicher und FFmpeg-Aufrufe bleiben beim Aufrufer.

pub const NO_PTS: i64 = i64::MIN;
const MAX_PACKET_BYTES: i32 = 32 * 1024 * 1024;
const WORK_LIMIT: u32 = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub pitch: u32,
    pub bytes: u32,
}

pub fn layout(width: i32, height: i32) -> Option<Layout> {
    if !(1..=4096).contains(&width) || !(1..=4096).contains(&height) {
        return None;
    }
    let (width, height) = (width as u32, height as u32);
    if width * height > 4096 * 2160 {
        return None;
    }
    let pitch = (width * 2 + 63) & !63;
    Some(Layout {
        pitch,
        bytes: pitch * height,
    })
}

pub fn cadence(num: i32, den: i32) -> u32 {
    if num <= 0 || den <= 0 {
        return 0;
    }
    let rate = f64::from(num) / f64::from(den);
    if !(0.1..=1000.0).contains(&rate) {
        return 0;
    }
    // Nur die Bereichsprüfung verwendet Gleitkomma.
    let num = i64::from(num);
    ((1000 * i64::from(den) + num / 2) / num).max(1) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimePhase {
    Begin,
    ScaledTime(i64),
    ScaledDuration { at: u64, ms: i64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    pub first: i64,
    pub pts: i64,
    pub duration: i64,
    pub last: u64,
    pub next: u64,
    pub default_ms: u64,
    pub phase: TimePhase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeAction {
    ScaleTime(i64),
    ScaleDuration { scale: i64, at: u64 },
    InvalidPts,
    Nonmonotonic,
    Beyond,
    Ready { at: u64, duration: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub first: i64,
    pub action: TimeAction,
}

pub fn time(clock: Clock) -> Time {
    let mut first = clock.first;
    let action = match clock.phase {
        TimePhase::Begin if clock.pts == NO_PTS => duration_at(clock, clock.next),
        TimePhase::Begin => {
            if first == NO_PTS {
                first = clock.pts;
            }
            match clock.pts.checked_sub(first) {
                Some(delta) if delta >= 0 => TimeAction::ScaleTime(delta),
                _ => TimeAction::InvalidPts,
            }
        }
        TimePhase::ScaledTime(ms) if ms < 0 || (ms as u64) < clock.last => TimeAction::Nonmonotonic,
        TimePhase::ScaledTime(ms) => duration_at(clock, ms as u64),
        TimePhase::ScaledDuration { at, ms } => {
            let duration = if ms > 0 { ms as u64 } else { clock.default_ms };
            bounded_time(at, duration)
        }
    };
    Time { first, action }
}

fn duration_at(clock: Clock, at: u64) -> TimeAction {
    if clock.duration > 0 {
        TimeAction::ScaleDuration {
            scale: clock.duration,
            at,
        }
    } else {
        bounded_time(at, clock.default_ms)
    }
}

fn bounded_time(at: u64, duration: u64) -> TimeAction {
    let limit = u64::from(u32::MAX);
    if duration > 10_000 || at > limit || duration > limit - at {
        TimeAction::Beyond
    } else {
        TimeAction::Ready { at, duration }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopPhase {
    Begin,
    Receive,
    Flush,
    Read,
    ReadEnd,
    Skip,
    Send,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    Eof,
    Again,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub error: bool,
    pub finished: bool,
    pub input_eof: bool,
    pub flush_sent: bool,
    pub corrupt_packet: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Packet {
    pub bytes: i32,
    pub packet_stream: i32,
    pub stream: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepAction {
    Receive,
    Convert,
    Finish,
    ExistingError,
    AlreadyFinished,
    ReceiveError,
    Stalled,
    Flush,
    FlushError,
    Read,
    ReadEnd,
    ReadError,
    InvalidPacket,
    Skip,
    Send,
    SendError,
    Exhausted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub action: StepAction,
    pub work: u32,
}

pub fn step(phase: LoopPhase, status: Status, flags: Flags, work: u32, packet: Packet) -> Step {
    use StepAction as A;
    let action = match phase {
        LoopPhase::Begin if flags.error => A::ExistingError,
        LoopPhase::Begin if flags.finished => A::AlreadyFinished,
        LoopPhase::Begin | LoopPhase::ReadEnd | LoopPhase::Skip => A::Receive,
        LoopPhase::Receive => match status {
            Status::Ok => A::Convert,
            Status::Eof => A::Finish,
            Status::Again if !flags.input_eof => A::Read,
            Status::Again if flags.flush_sent => A::Stalled,
            Status::Again => A::Flush,
            Status::Other => A::ReceiveError,
        },
        LoopPhase::Flush => match status {
            Status::Ok | Status::Eof => A::Receive,
            Status::Again | Status::Other => A::FlushError,
        },
        LoopPhase::Read => match status {
            Status::Eof => A::ReadEnd,
            Status::Again | Status::Other => A::ReadError,
            Status::Ok
                if flags.corrupt_packet || !(0..=MAX_PACKET_BYTES).contains(&packet.bytes) =>
            {
                A::InvalidPacket
            }
            Status::Ok if packet.packet_stream != packet.stream => A::Skip,
            Status::Ok => A::Send,
        },
        LoopPhase::Send if status == Status::Ok => A::Receive,
        LoopPhase::Send => A::SendError,
    };
    if action != A::Receive {
        Step { action, work }
    } else if work >= WORK_LIMIT {
        Step {
            action: A::Exhausted,
            work,
        }
    } else {
        Step {
            action,
            work: work + 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::{LoopPhase as P, Status as S, StepAction as A, TimeAction as T, TimePhase as Q};

    #[test]
    fn layout_und_kadenz() {
        assert_eq!(
            layout(33, 1),
            Some(Layout {
                pitch: 128,
                bytes: 128
            })
        );
        assert_eq!(
            layout(4096, 2160),
            Some(Layout {
                pitch: 8192,
                bytes: 8192 * 2160
            })
        );
        assert!(layout(2160, 4096).is_some());
        for (w, h) in [
            (0, 1),
            (1, -1),
            (1, 4097),
            (4096, 2161),
            (i32::MAX, i32::MIN),
        ] {
            assert_eq!(layout(w, h), None);
        }
        for (n, d, expected) in [
            (16, 1, 63),
            (32, 1, 31),
            (1000, 1, 1),
            (1001, 1, 0),
            (1, 10, 10_000),
            (1, 11, 0),
            (i32::MAX, i32::MAX, 1000),
            (i32::MAX, 1, 0),
            (1, i32::MAX, 0),
            (i32::MIN, 1, 0),
            (1, 0, 0),
        ] {
            assert_eq!(cadence(n, d), expected);
        }
    }

    fn clock() -> Clock {
        Clock {
            first: NO_PTS,
            pts: -20,
            duration: 7,
            last: 0,
            next: 0,
            default_ms: 40,
            phase: Q::Begin,
        }
    }

    #[test]
    fn zeitfolge() {
        let mut c = clock();
        let start = time(c);
        assert_eq!(
            start,
            Time {
                first: -20,
                action: T::ScaleTime(0)
            }
        );
        c.first = start.first;
        c.phase = Q::ScaledTime(0);
        let T::ScaleDuration { scale: 7, at } = time(c).action else {
            panic!("Dauerumrechnung erwartet");
        };
        c.phase = Q::ScaledDuration { at, ms: i64::MIN };
        assert_eq!(
            time(c).action,
            T::Ready {
                at: 0,
                duration: 40
            }
        );
        c.phase = Q::ScaledDuration { at, ms: 12 };
        assert_eq!(
            time(c).action,
            T::Ready {
                at: 0,
                duration: 12
            }
        );

        c.phase = Q::Begin;
        c.pts = NO_PTS;
        c.duration = 0;
        c.next = 12;
        c.last = 100;
        assert_eq!(
            time(c),
            Time {
                first: -20,
                action: T::Ready {
                    at: 12,
                    duration: 40
                }
            }
        );
        for ms in [-1, 99] {
            c.phase = Q::ScaledTime(ms);
            assert_eq!(
                time(c),
                Time {
                    first: -20,
                    action: T::Nonmonotonic
                }
            );
        }
        c.phase = Q::ScaledTime(100);
        assert_eq!(
            time(c).action,
            T::Ready {
                at: 100,
                duration: 40
            }
        );
    }

    #[test]
    fn zeitgrenzen() {
        let mut c = Clock {
            first: -1,
            pts: i64::MAX,
            ..clock()
        };
        assert_eq!(
            time(c),
            Time {
                first: -1,
                action: T::InvalidPts
            }
        );
        c.first = 0;
        assert_eq!(time(c).action, T::ScaleTime(i64::MAX));
        c.pts = -1;
        assert_eq!(time(c).action, T::InvalidPts);

        let max = u64::from(u32::MAX);
        for (at, ms, default_ms, expected) in [
            (
                max,
                0,
                0,
                T::Ready {
                    at: max,
                    duration: 0,
                },
            ),
            (
                max - 10_000,
                10_000,
                u64::MAX,
                T::Ready {
                    at: max - 10_000,
                    duration: 10_000,
                },
            ),
            (max, 1, 0, T::Beyond),
            (max + 1, 0, 0, T::Beyond),
            (u64::MAX, 0, 0, T::Beyond),
            (0, 10_001, 0, T::Beyond),
            (0, i64::MAX, 0, T::Beyond),
            (0, 0, u64::MAX, T::Beyond),
        ] {
            c.phase = Q::ScaledDuration { at, ms };
            c.default_ms = default_ms;
            assert_eq!(
                time(c),
                Time {
                    first: 0,
                    action: expected
                }
            );
        }
    }

    #[test]
    fn decoderfolge() {
        let packet = Packet {
            bytes: MAX_PACKET_BYTES,
            packet_stream: 3,
            stream: 3,
        };
        let mut flags = Flags::default();
        let mut work = 0;
        for (phase, status, action, count) in [
            (P::Begin, S::Ok, A::Receive, 1),
            (P::Receive, S::Again, A::Read, 1),
            (P::Read, S::Ok, A::Send, 1),
            (P::Send, S::Ok, A::Receive, 2),
            (P::Receive, S::Again, A::Read, 2),
            (P::Read, S::Eof, A::ReadEnd, 2),
            (P::ReadEnd, S::Eof, A::Receive, 3),
            (P::Receive, S::Again, A::Flush, 3),
            (P::Flush, S::Eof, A::Receive, 4),
            (P::Receive, S::Again, A::Stalled, 4),
            (P::Receive, S::Eof, A::Finish, 4),
        ] {
            flags.input_eof |= phase == P::ReadEnd;
            flags.flush_sent |= phase == P::Flush;
            let result = step(phase, status, flags, work, packet);
            assert_eq!(
                result,
                Step {
                    action,
                    work: count
                }
            );
            work = result.work;
        }
    }

    #[test]
    fn decodergrenzen_und_vorrang() {
        let packet = Packet {
            bytes: MAX_PACKET_BYTES + 1,
            packet_stream: -1,
            stream: 0,
        };
        let flags = Flags::default();
        let max = u32::MAX;
        let run = |phase, status, work| step(phase, status, flags, work, packet);
        assert_eq!(
            run(P::Skip, S::Other, WORK_LIMIT - 1),
            Step {
                action: A::Receive,
                work: WORK_LIMIT
            }
        );
        assert_eq!(
            run(P::Skip, S::Ok, WORK_LIMIT),
            Step {
                action: A::Exhausted,
                work: WORK_LIMIT
            }
        );
        for (phase, status, action) in [
            (P::Begin, S::Ok, A::Exhausted),
            (P::Send, S::Ok, A::Exhausted),
            (P::Send, S::Eof, A::SendError),
            (P::Flush, S::Again, A::FlushError),
            (P::Receive, S::Ok, A::Convert),
            (P::Read, S::Eof, A::ReadEnd),
            (P::Read, S::Again, A::ReadError),
            (P::Read, S::Ok, A::InvalidPacket),
        ] {
            assert_eq!(run(phase, status, max), Step { action, work: max });
        }
        let packet = Packet { bytes: 0, ..packet };
        assert_eq!(step(P::Read, S::Ok, flags, max, packet).action, A::Skip);
        let corrupt = Flags {
            corrupt_packet: true,
            ..flags
        };
        assert_eq!(
            step(P::Read, S::Ok, corrupt, max, packet).action,
            A::InvalidPacket
        );
        let both = Flags {
            error: true,
            finished: true,
            ..flags
        };
        assert_eq!(
            step(P::Begin, S::Ok, both, max, packet).action,
            A::ExistingError
        );
    }
}
