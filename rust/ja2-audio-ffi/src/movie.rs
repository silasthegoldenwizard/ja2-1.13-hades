use ja2_core::movie::{
    self, Clock, Flags, LoopPhase, Packet, Status, StepAction, TimeAction, TimePhase,
};

#[repr(C)]
pub struct Ja2MovieLayout {
    pub pitch: u32,
    pub bytes: u32,
}

#[repr(C)]
pub struct Ja2MovieClock {
    pub first: i64,
    pub pts: i64,
    pub duration: i64,
    pub ms: i64,
    pub last: u64,
    pub next: u64,
    pub default_ms: u64,
    pub at: u64,
    pub previous: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct Ja2MovieTime {
    pub first: i64,
    pub scale: i64,
    pub at: u64,
    pub duration: u64,
    pub action: u32,
    pub reserved: u32,
}

#[repr(C)]
pub struct Ja2MovieStep {
    pub action: u32,
    pub work: u32,
}

const _: [(); 8] = [(); std::mem::size_of::<Ja2MovieLayout>()];
const _: [(); 72] = [(); std::mem::size_of::<Ja2MovieClock>()];
const _: [(); 40] = [(); std::mem::size_of::<Ja2MovieTime>()];
const _: [(); 8] = [(); std::mem::size_of::<Ja2MovieStep>()];

#[no_mangle]
pub extern "C" fn ja2_audio_movie_layout(width: i32, height: i32) -> Ja2MovieLayout {
    match movie::layout(width, height) {
        Some(layout) => Ja2MovieLayout {
            pitch: layout.pitch,
            bytes: layout.bytes,
        },
        None => Ja2MovieLayout { pitch: 0, bytes: 0 },
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_movie_cadence(num: i32, den: i32) -> u32 {
    movie::cadence(num, den)
}

#[no_mangle]
pub extern "C" fn ja2_audio_movie_time(input: Ja2MovieClock) -> Ja2MovieTime {
    let phase = match (input.previous, input.reserved) {
        (0, 0) => TimePhase::Begin,
        (1, 0) => TimePhase::ScaledTime(input.ms),
        (2, 0) => TimePhase::ScaledDuration {
            at: input.at,
            ms: input.ms,
        },
        _ => {
            return Ja2MovieTime {
                first: input.first,
                action: 7,
                ..Ja2MovieTime::default()
            };
        }
    };
    let result = movie::time(Clock {
        first: input.first,
        pts: input.pts,
        duration: input.duration,
        last: input.last,
        next: input.next,
        default_ms: input.default_ms,
        phase,
    });
    let (action, scale, at, duration) = match result.action {
        TimeAction::ScaleTime(scale) => (1, scale, 0, 0),
        TimeAction::ScaleDuration { scale, at } => (2, scale, at, 0),
        TimeAction::InvalidPts => (3, 0, 0, 0),
        TimeAction::Nonmonotonic => (4, 0, 0, 0),
        TimeAction::Beyond => (5, 0, 0, 0),
        TimeAction::Ready { at, duration } => (6, 0, at, duration),
    };
    Ja2MovieTime {
        first: result.first,
        scale,
        at,
        duration,
        action,
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_movie_step(
    previous: u32,
    status: u32,
    flags: u32,
    work: u32,
    packet_bytes: i32,
    packet_stream: i32,
    stream: i32,
) -> Ja2MovieStep {
    let invalid = Ja2MovieStep { action: 18, work };
    if flags > 31 {
        return invalid;
    }
    let phase = match previous {
        0 => LoopPhase::Begin,
        1 => LoopPhase::Receive,
        8 => LoopPhase::Flush,
        10 => LoopPhase::Read,
        11 => LoopPhase::ReadEnd,
        14 => LoopPhase::Skip,
        15 => LoopPhase::Send,
        _ => return invalid,
    };
    let status = match status {
        0 => Status::Ok,
        1 => Status::Eof,
        2 => Status::Again,
        3 => Status::Other,
        _ => return invalid,
    };
    let flags = Flags {
        error: flags & 1 != 0,
        finished: flags & 2 != 0,
        input_eof: flags & 4 != 0,
        flush_sent: flags & 8 != 0,
        corrupt_packet: flags & 16 != 0,
    };
    let packet = Packet {
        bytes: packet_bytes,
        packet_stream,
        stream,
    };
    let result = movie::step(phase, status, flags, work, packet);
    let action = match result.action {
        StepAction::Receive => 1,
        StepAction::Convert => 2,
        StepAction::Finish => 3,
        StepAction::ExistingError => 4,
        StepAction::AlreadyFinished => 5,
        StepAction::ReceiveError => 6,
        StepAction::Stalled => 7,
        StepAction::Flush => 8,
        StepAction::FlushError => 9,
        StepAction::Read => 10,
        StepAction::ReadEnd => 11,
        StepAction::ReadError => 12,
        StepAction::InvalidPacket => 13,
        StepAction::Skip => 14,
        StepAction::Send => 15,
        StepAction::SendError => 16,
        StepAction::Exhausted => 17,
    };
    Ja2MovieStep {
        action,
        work: result.work,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ungueltige_abi_eingaben() {
        for (previous, reserved) in [(3, 0), (u32::MAX, 0), (2, 1)] {
            let result = ja2_audio_movie_time(Ja2MovieClock {
                first: -17,
                pts: i64::MAX,
                duration: 1,
                ms: 1,
                last: 0,
                next: 1,
                default_ms: 40,
                at: u64::MAX,
                previous,
                reserved,
            });
            assert_eq!(
                (
                    result.first,
                    result.scale,
                    result.at,
                    result.duration,
                    result.action,
                    result.reserved
                ),
                (-17, 0, 0, 0, 7, 0),
            );
        }
        for (previous, status, flags) in [(2, 0, 0), (0, 4, 0), (1, 0, 32)] {
            let result = ja2_audio_movie_step(previous, status, flags, u32::MAX, -1, -1, 0);
            assert_eq!((result.action, result.work), (18, u32::MAX));
        }
    }
}
