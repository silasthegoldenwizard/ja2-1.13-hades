#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameAction {
    Invalid = 0,
    Setup = 1,
    Reuse = 2,
    Changed = 3,
}

#[derive(Clone, Copy)]
pub struct InputFormat {
    pub rate: i32,
    pub format: i32,
}

#[derive(Clone, Copy)]
pub struct FrameInput {
    pub samples: i32,
    pub channels: i32,
    pub current: InputFormat,
    pub decode_error: bool,
    pub resampler_input: Option<InputFormat>,
}

pub fn frame(input: FrameInput) -> FrameAction {
    if !(1..=32_768).contains(&input.samples)
        || !(8_000..=192_000).contains(&input.current.rate)
        || !(1..=8).contains(&input.channels)
        || input.decode_error
    {
        return FrameAction::Invalid;
    }

    match input.resampler_input {
        None => FrameAction::Setup,
        Some(old) if old.rate == input.current.rate && old.format == input.current.format => {
            FrameAction::Reuse
        }
        Some(_) => FrameAction::Changed,
    }
}

#[derive(Clone, Copy)]
pub enum OutputMode {
    Normal,
    Drain,
}

pub fn limit(required: i32, mode: OutputMode) -> Option<u32> {
    let required = match mode {
        OutputMode::Normal => required,
        OutputMode::Drain => required.max(128),
    };
    (1..=65_536).contains(&required).then_some(required as u32)
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcmAction {
    Invalid = 0,
    Nonempty = 1,
    Empty = 2,
}

const MAX_PCM_SAMPLES: usize = 131_072;

pub fn pcm_prefix_len(samples: usize, frames: usize) -> Option<usize> {
    if !(2..=MAX_PCM_SAMPLES).contains(&samples) || samples & 1 != 0 || frames > samples / 2 {
        return None;
    }
    Some(frames * 2)
}

pub fn pcm(active: &[f32]) -> PcmAction {
    if active.is_empty() {
        PcmAction::Empty
    } else if active.len() > MAX_PCM_SAMPLES
        || active.len() & 1 != 0
        || active.iter().any(|sample| !sample.is_finite())
    {
        PcmAction::Invalid
    } else {
        PcmAction::Nonempty
    }
}

#[derive(Clone, Copy)]
pub enum Phase {
    Begin,
    Receive,
    Convert,
    EndCodec,
    Send,
    DropSent,
    Flush,
    DidFlush,
    Read,
    EndInput,
    Skip,
    Hold,
}

#[derive(Clone, Copy)]
pub enum Status {
    Ok,
    Eof,
    Again,
    Error,
}

#[derive(Clone, Copy, Default)]
pub struct StepFlags {
    pub packet_pending: bool,
    pub input_eof: bool,
    pub flush_sent: bool,
    pub codec_eof: bool,
    pub has_resampler: bool,
    pub has_stage_frames: bool,
    pub corrupt_packet: bool,
}

#[derive(Clone, Copy)]
pub struct Packet {
    pub bytes: i32,
    pub packet_stream: i32,
    pub stream: i32,
}

pub struct StepInput {
    pub previous: Phase,
    pub status: Status,
    pub flags: StepFlags,
    pub work: u32,
    pub packet: Packet,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepAction {
    Begin = 0,
    Receive = 1,
    Convert = 2,
    EndCodec = 3,
    Send = 4,
    DropSent = 5,
    Flush = 6,
    DidFlush = 7,
    Read = 8,
    EndInput = 9,
    Skip = 10,
    Hold = 11,
    Done = 12,
    ConvertError = 13,
    Finish = 14,
    Drain = 15,
    ReceiveError = 16,
    SendError = 17,
    Stalled = 18,
    FlushError = 19,
    ReadError = 20,
    InvalidPacket = 21,
    Exhausted = 22,
    InvalidInput = 23,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Step {
    pub action: StepAction,
    pub work: u32,
}

fn next_iteration(flags: StepFlags, work: u32) -> Step {
    use StepAction as A;

    if work >= 65_536 {
        return Step {
            action: A::Exhausted,
            work,
        };
    }

    let action = if !flags.codec_eof {
        A::Receive
    } else if flags.has_resampler {
        A::Drain
    } else {
        A::Finish
    };
    Step {
        action,
        work: work + 1,
    }
}

fn packet_action(packet: Packet, corrupt: bool) -> StepAction {
    let audio = packet.packet_stream == packet.stream;
    let limit = (if audio { 2 } else { 32 }) * 1024 * 1024;

    if !(0..=limit).contains(&packet.bytes) || corrupt {
        StepAction::InvalidPacket
    } else if audio {
        StepAction::Hold
    } else {
        StepAction::Skip
    }
}

pub fn step(input: StepInput) -> Step {
    use Phase as P;
    use Status as S;
    use StepAction as A;

    let StepInput {
        previous,
        status,
        flags,
        work,
        packet,
    } = input;

    let action = match previous {
        P::Begin | P::EndCodec | P::DropSent | P::DidFlush | P::EndInput | P::Skip | P::Hold => {
            return next_iteration(flags, work);
        }
        P::Convert => match status {
            S::Ok if flags.has_stage_frames => A::Done,
            S::Ok => return next_iteration(flags, work),
            _ => A::ConvertError,
        },
        P::Receive => match status {
            S::Ok => A::Convert,
            S::Eof => A::EndCodec,
            S::Error => A::ReceiveError,
            S::Again if flags.packet_pending => A::Send,
            S::Again if !flags.input_eof => A::Read,
            S::Again if flags.flush_sent => A::Stalled,
            S::Again => A::Flush,
        },
        P::Send => match status {
            S::Ok => A::DropSent,
            _ => A::SendError,
        },
        P::Flush => match status {
            S::Ok | S::Eof => A::DidFlush,
            _ => A::FlushError,
        },
        P::Read => match status {
            S::Ok => packet_action(packet, flags.corrupt_packet),
            S::Eof => A::EndInput,
            _ => A::ReadError,
        },
    };

    Step { action, work }
}

#[derive(Clone, Copy, Default)]
pub struct ReadFlags {
    pub error: bool,
    pub has_destination: bool,
    pub finished: bool,
    pub stage_failed: bool,
}

pub struct ReadInput {
    pub capacity: u32,
    pub written: u32,
    pub position: usize,
    pub frames: usize,
    pub flags: ReadFlags,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadAction {
    ExistingError = 0,
    InvalidBuffer = 1,
    Stage = 2,
    Copy = 3,
    Done = 4,
    Eof = 5,
    Error = 6,
    ErrorEof = 7,
    InvalidInput = 8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ReadStep {
    pub action: ReadAction,
    pub count: u32,
}

pub fn read(input: ReadInput) -> ReadStep {
    use ReadAction as A;

    let ReadInput {
        capacity,
        written,
        position,
        frames,
        flags,
    } = input;

    let eof = flags.finished && position == frames;
    let action = if written > capacity || position > frames || frames > 65_536 {
        A::InvalidInput
    } else if flags.stage_failed {
        if eof {
            A::ErrorEof
        } else {
            A::Error
        }
    } else if flags.error {
        A::ExistingError
    } else if !flags.has_destination || !(1..=16_384).contains(&capacity) {
        A::InvalidBuffer
    } else if eof {
        A::Eof
    } else if written == capacity {
        A::Done
    } else if position == frames {
        A::Stage
    } else {
        return ReadStep {
            action: A::Copy,
            count: (frames - position).min((capacity - written) as usize) as u32,
        };
    };

    ReadStep { action, count: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_bounds_and_reuse() {
        let current = InputFormat {
            rate: 192_000,
            format: -1,
        };
        let mut input = FrameInput {
            samples: 32_768,
            channels: 8,
            current,
            decode_error: false,
            resampler_input: None,
        };
        assert_eq!(frame(input), FrameAction::Setup);
        input.resampler_input = Some(current);
        assert_eq!(frame(input), FrameAction::Reuse);
        input.current.format = 7;
        assert_eq!(frame(input), FrameAction::Changed);
        input.decode_error = true;
        assert_eq!(frame(input), FrameAction::Invalid);
        input.decode_error = false;
        input.samples += 1;
        assert_eq!(frame(input), FrameAction::Invalid);
    }

    #[test]
    fn output_limits_and_active_pcm() {
        assert_eq!(limit(0, OutputMode::Normal), None);
        assert_eq!(limit(1, OutputMode::Normal), Some(1));
        assert_eq!(limit(i32::MIN, OutputMode::Drain), Some(128));
        assert_eq!(limit(65_536, OutputMode::Drain), Some(65_536));
        assert_eq!(limit(65_537, OutputMode::Drain), None);

        assert_eq!(pcm_prefix_len(2, 0), Some(0));
        assert_eq!(pcm_prefix_len(131_072, 65_536), Some(131_072));
        assert_eq!(pcm_prefix_len(2, usize::MAX), None);
        assert_eq!(pcm_prefix_len(3, 1), None);
        let data = [0.0, -1.0, f32::INFINITY, f32::NAN];
        assert_eq!(pcm(&data[..2]), PcmAction::Nonempty);
        assert_eq!(pcm(&data[..0]), PcmAction::Empty);
        assert_eq!(pcm(&data), PcmAction::Invalid);
        assert_eq!(pcm(&data[..1]), PcmAction::Invalid);
    }

    fn transition(previous: Phase, status: Status, flags: StepFlags, work: u32) -> Step {
        step(StepInput {
            previous,
            status,
            flags,
            work,
            packet: Packet {
                bytes: 2 * 1024 * 1024,
                packet_stream: 3,
                stream: 3,
            },
        })
    }

    #[test]
    fn packet_to_drain_sequence() {
        use Phase as P;
        use Status as S;
        use StepAction as A;

        let mut flags = StepFlags::default();
        let mut work = 0;
        let mut expect = |previous, status, flags, action, expected_work| {
            let result = transition(previous, status, flags, work);
            assert_eq!(
                result,
                Step {
                    action,
                    work: expected_work
                }
            );
            work = result.work;
        };

        expect(P::Begin, S::Ok, flags, A::Receive, 1);
        expect(P::Receive, S::Again, flags, A::Read, 1);
        expect(P::Read, S::Ok, flags, A::Hold, 1);
        flags.packet_pending = true;
        expect(P::Hold, S::Ok, flags, A::Receive, 2);
        expect(P::Receive, S::Again, flags, A::Send, 2);
        expect(P::Send, S::Ok, flags, A::DropSent, 2);
        flags.packet_pending = false;
        expect(P::DropSent, S::Ok, flags, A::Receive, 3);
        expect(P::Receive, S::Again, flags, A::Read, 3);
        expect(P::Read, S::Eof, flags, A::EndInput, 3);
        flags.input_eof = true;
        expect(P::EndInput, S::Ok, flags, A::Receive, 4);
        expect(P::Receive, S::Again, flags, A::Flush, 4);
        expect(P::Flush, S::Eof, flags, A::DidFlush, 4);
        flags.flush_sent = true;
        expect(P::DidFlush, S::Ok, flags, A::Receive, 5);
        expect(P::Receive, S::Eof, flags, A::EndCodec, 5);
        flags.codec_eof = true;
        flags.has_resampler = true;
        expect(P::EndCodec, S::Ok, flags, A::Drain, 6);
    }

    #[test]
    fn budget_and_receive_priorities() {
        use Phase as P;
        use Status as S;
        use StepAction as A;

        let mut flags = StepFlags {
            packet_pending: true,
            input_eof: true,
            flush_sent: true,
            ..StepFlags::default()
        };
        assert_eq!(transition(P::Receive, S::Again, flags, 9).action, A::Send);
        flags.packet_pending = false;
        assert_eq!(
            transition(P::Receive, S::Again, flags, 9).action,
            A::Stalled
        );

        flags.codec_eof = true;
        assert_eq!(
            transition(P::EndCodec, S::Ok, flags, 65_535),
            Step {
                action: A::Finish,
                work: 65_536
            }
        );
        assert_eq!(
            transition(P::EndCodec, S::Ok, flags, 65_536),
            Step {
                action: A::Exhausted,
                work: 65_536
            }
        );
        assert_eq!(
            transition(P::Convert, S::Ok, flags, 65_536).action,
            A::Exhausted
        );
        flags.has_stage_frames = true;
        assert_eq!(transition(P::Convert, S::Ok, flags, 65_536).action, A::Done);
        assert_eq!(
            transition(P::Convert, S::Error, flags, 65_536).action,
            A::ConvertError
        );
    }

    #[test]
    fn foreign_packets_are_validated_before_skipping() {
        let mut packet = Packet {
            bytes: 32 * 1024 * 1024,
            packet_stream: 1,
            stream: 0,
        };
        assert_eq!(packet_action(packet, false), StepAction::Skip);
        assert_eq!(packet_action(packet, true), StepAction::InvalidPacket);
        packet.bytes += 1;
        assert_eq!(packet_action(packet, false), StepAction::InvalidPacket);
        packet.bytes = -1;
        assert_eq!(packet_action(packet, false), StepAction::InvalidPacket);
    }

    #[test]
    fn read_priorities_and_copy_lengths() {
        use ReadAction as A;

        let flags = ReadFlags {
            error: true,
            has_destination: false,
            finished: true,
            stage_failed: true,
        };
        let run = |capacity, written, position, frames, flags| {
            read(ReadInput {
                capacity,
                written,
                position,
                frames,
                flags,
            })
        };

        assert_eq!(run(0, 1, 0, 0, flags).action, A::InvalidInput);
        assert_eq!(run(0, 0, 2, 1, flags).action, A::InvalidInput);
        assert_eq!(run(0, 0, 0, 65_537, flags).action, A::InvalidInput);
        assert_eq!(run(0, 0, 0, 0, flags).action, A::ErrorEof);
        assert_eq!(run(0, 0, 0, 1, flags).action, A::Error);
        let flags = ReadFlags {
            stage_failed: false,
            ..flags
        };
        assert_eq!(run(0, 0, 0, 0, flags).action, A::ExistingError);
        let flags = ReadFlags {
            error: false,
            ..flags
        };
        assert_eq!(run(2, 2, 0, 0, flags).action, A::InvalidBuffer);
        let flags = ReadFlags {
            has_destination: true,
            ..flags
        };
        assert_eq!(run(2, 2, 0, 0, flags).action, A::Eof);
        assert_eq!(run(2, 2, 0, 1, flags).action, A::Done);
        assert_eq!(
            run(8, 1, 65_534, 65_536, flags),
            ReadStep {
                action: A::Copy,
                count: 2
            }
        );
        let flags = ReadFlags {
            finished: false,
            ..flags
        };
        assert_eq!(run(8, 1, 1, 1, flags).action, A::Stage);
        assert_eq!(
            run(8, 7, 0, 10, flags),
            ReadStep {
                action: A::Copy,
                count: 1
            }
        );
    }
}
