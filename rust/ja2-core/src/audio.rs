//! Add active stereo voices in order to a zeroed buffer, then call [`limit`] once.
//! Arithmetic follows the original operation order without fused multiply-add.
//! Rust does not guarantee the bit pattern of NaNs produced by arithmetic.

pub mod ambient;
pub mod button;
pub mod cache;
pub mod channels;
pub mod levels;
pub mod music;
pub mod playlist;
pub mod position;
pub mod refill;
pub mod schedule;
pub mod voice;

/// Voice gain and stereo balance, both in `0..=255`. Pan `128` is centered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Levels {
    pub volume: u32,
    pub pan: u32,
}

/// PCM position and increment in frames. Zero loops means infinite playback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pcm {
    pub cursor: f64,
    pub step: f64,
    pub loops: u32,
}

/// PCM state after one mix call. A finished cursor need not be in range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PcmResult {
    pub cursor: f64,
    pub loops: u32,
    pub done: bool,
}

/// Ring read position and available frame count. Terminal means EOF or failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stream {
    pub head: u32,
    pub count: u32,
    pub terminal: bool,
}

/// Updated ring state. An underrun means nonterminal data ran short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamResult {
    pub head: u32,
    pub count: u32,
    pub done: bool,
    pub underrun: bool,
}

const MAX_CURSOR: f64 = (1_u64 << 53) as f64;
const MAX_STEP: f64 = (1_u64 << 52) as f64;

fn stereo_frames(samples: usize) -> Option<usize> {
    let frames = samples / 2;
    if samples & 1 != 0 || u32::try_from(frames).is_err() {
        return None;
    }
    Some(frames)
}

fn gains(levels: Levels) -> Option<(f32, f32)> {
    let Levels { volume, pan } = levels;
    if volume > 255 || pan > 255 {
        return None;
    }

    let gain = volume as f32 / 255.0;
    let left = gain
        * if pan > 128 {
            (255 - pan) as f32 / 127.0
        } else {
            1.0
        };
    let right = gain * if pan < 128 { pan as f32 / 128.0 } else { 1.0 };
    Some((left, right))
}

#[inline]
fn interpolate(a: f32, b: f32, fraction: f32) -> f32 {
    a + (b - a) * fraction
}

/// Adds one PCM voice with linear interpolation. Invalid input leaves `dst` unchanged.
pub fn pcm(dst: &mut [f32], src: &[f32], levels: Levels, state: Pcm) -> Option<PcmResult> {
    stereo_frames(dst.len())?;
    let frames = stereo_frames(src.len())?;
    let (left, right) = gains(levels)?;
    let Pcm {
        mut cursor,
        step,
        mut loops,
    } = state;
    if frames == 0 || !(0.0..=MAX_CURSOR).contains(&cursor) || !(0.0..=MAX_STEP).contains(&step) {
        return None;
    }

    let end = frames as f64;
    let lap_frames = frames as u64;
    for out in dst.chunks_exact_mut(2) {
        if cursor >= end {
            if loops == 1 {
                break;
            }
            // Truncation retains the lap quotient; the covered frame count is exact.
            let laps = cursor as u64 / lap_frames;
            let covered = if loops == 0 {
                laps
            } else {
                let covered = laps.min(u64::from(loops - 1));
                loops -= covered as u32;
                covered
            };
            cursor -= (covered * lap_frames) as f64;
            if cursor >= end {
                break;
            }
        }

        let a = cursor as usize;
        let b = if a + 1 < frames {
            a + 1
        } else if loops == 1 {
            a
        } else {
            0
        };
        let fraction = (cursor - a as f64) as f32;
        let a = a * 2;
        let b = b * 2;
        out[0] += interpolate(src[a], src[b], fraction) * left;
        out[1] += interpolate(src[a + 1], src[b + 1], fraction) * right;
        cursor += step;
    }

    Some(PcmResult {
        cursor,
        loops,
        done: cursor >= end && loops == 1,
    })
}

/// Adds one ring voice without filling missing frames. Invalid input leaves `dst` unchanged.
pub fn stream(
    dst: &mut [f32],
    ring: &[f32],
    levels: Levels,
    state: Stream,
) -> Option<StreamResult> {
    let requested = stereo_frames(dst.len())?;
    let capacity = stereo_frames(ring.len())?;
    let (left, right) = gains(levels)?;
    let head = usize::try_from(state.head).ok()?;
    let count = usize::try_from(state.count).ok()?;
    if head >= capacity || count > capacity {
        return None;
    }

    let mixed = requested.min(count);
    let input = ring[head * 2..].chunks_exact(2).chain(ring.chunks_exact(2));
    for (out, frame) in dst.chunks_exact_mut(2).take(mixed).zip(input) {
        out[0] += frame[0] * left;
        out[1] += frame[1] * right;
    }

    let tail = capacity - head;
    let next = if mixed < tail {
        head + mixed
    } else {
        mixed - tail
    };
    let remaining = count - mixed;
    Some(StreamResult {
        head: next as u32,
        count: remaining as u32,
        done: state.terminal && remaining == 0,
        underrun: !state.terminal && mixed < requested,
    })
}

/// Clamps the completed mix to `[-1.0, 1.0]`, preserving NaNs and signed zero.
/// Returns `false` without writing if `dst` is not a valid stereo buffer.
pub fn limit(dst: &mut [f32]) -> bool {
    if stereo_frames(dst.len()).is_none() {
        return false;
    }
    for sample in dst {
        *sample = sample.clamp(-1.0, 1.0);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: Levels = Levels {
        volume: 255,
        pan: 128,
    };
    const START: Pcm = Pcm {
        cursor: 0.0,
        step: 1.0,
        loops: 1,
    };
    const READ: Stream = Stream {
        head: 0,
        count: 1,
        terminal: false,
    };

    #[test]
    fn pcm_interpolates_across_a_loop_boundary() {
        let mut dst = [0.0; 8];
        let result = pcm(
            &mut dst,
            &[2.0, 4.0, 6.0, 12.0],
            CENTER,
            Pcm {
                cursor: 0.5,
                step: 0.5,
                loops: 2,
            },
        );
        assert_eq!(dst, [4.0, 8.0, 6.0, 12.0, 4.0, 8.0, 2.0, 4.0]);
        assert_eq!(
            result,
            Some(PcmResult {
                cursor: 0.5,
                loops: 1,
                done: false
            })
        );
    }

    #[test]
    fn pcm_crosses_multiple_laps_and_retains_final_excess() {
        let src = [1.0, 10.0, 2.0, 20.0, 3.0, 30.0];
        let state = Pcm {
            cursor: 1.0,
            step: 10.0,
            loops: 3,
        };
        let mut dst = [0.0, 0.0, 7.0, 8.0];
        assert_eq!(
            pcm(&mut dst, &src, CENTER, state),
            Some(PcmResult {
                cursor: 5.0,
                loops: 1,
                done: true
            })
        );
        assert_eq!(dst, [2.0, 20.0, 7.0, 8.0]);

        let mut dst = [0.0; 4];
        assert_eq!(
            pcm(&mut dst, &src, CENTER, Pcm { loops: 0, ..state }),
            Some(PcmResult {
                cursor: 12.0,
                loops: 0,
                done: false
            })
        );
        assert_eq!(dst, [2.0, 20.0, 3.0, 30.0]);

        let mut dst = [0.0; 2];
        assert_eq!(
            pcm(
                &mut dst,
                &src,
                CENTER,
                Pcm {
                    cursor: MAX_CURSOR,
                    step: MAX_STEP,
                    loops: 0
                }
            ),
            Some(PcmResult {
                cursor: MAX_STEP + 2.0,
                loops: 0,
                done: false
            })
        );
        assert_eq!(dst, [3.0, 30.0]);
    }

    #[test]
    fn pcm_checks_completion_without_eagerly_wrapping() {
        let src = [2.0, 4.0, 6.0, 12.0];
        let mut dst = [0.0; 2];
        let state = Pcm {
            cursor: 1.5,
            step: 0.5,
            loops: 1,
        };
        assert_eq!(
            pcm(&mut dst, &src, CENTER, state),
            Some(PcmResult {
                cursor: 2.0,
                loops: 1,
                done: true
            })
        );
        assert_eq!(dst, [6.0, 12.0]);
        assert_eq!(
            pcm(
                &mut [],
                &src,
                CENTER,
                Pcm {
                    cursor: 2.0,
                    ..state
                }
            ),
            Some(PcmResult {
                cursor: 2.0,
                loops: 1,
                done: true
            })
        );

        let mut dst = [0.0; 2];
        assert_eq!(
            pcm(
                &mut dst,
                &src,
                CENTER,
                Pcm {
                    cursor: 1.0,
                    loops: 2,
                    ..START
                }
            ),
            Some(PcmResult {
                cursor: 2.0,
                loops: 2,
                done: false
            })
        );
        assert_eq!(
            pcm(
                &mut [],
                &src,
                CENTER,
                Pcm {
                    cursor: 2.0,
                    loops: 2,
                    ..START
                }
            ),
            Some(PcmResult {
                cursor: 2.0,
                loops: 2,
                done: false
            })
        );
    }

    #[test]
    fn stream_wraps_and_handles_an_exact_drain() {
        let ring = [1.0, 10.0, 2.0, 20.0, 3.0, 30.0];
        for terminal in [false, true] {
            let mut dst = [0.0; 6];
            assert_eq!(
                stream(
                    &mut dst,
                    &ring,
                    CENTER,
                    Stream {
                        head: 2,
                        count: 3,
                        terminal
                    }
                ),
                Some(StreamResult {
                    head: 2,
                    count: 0,
                    done: terminal,
                    underrun: false
                })
            );
            assert_eq!(dst, [3.0, 30.0, 1.0, 10.0, 2.0, 20.0]);
        }

        let mut dst = [0.0; 2];
        assert_eq!(
            stream(
                &mut dst,
                &ring,
                CENTER,
                Stream {
                    head: 2,
                    count: 2,
                    terminal: true
                }
            ),
            Some(StreamResult {
                head: 0,
                count: 1,
                done: false,
                underrun: false
            })
        );
        assert_eq!(dst, [3.0, 30.0]);
    }

    #[test]
    fn stream_short_read_leaves_the_tail_alone() {
        for terminal in [false, true] {
            let mut dst = [1.0, 2.0, 7.0, 8.0];
            assert_eq!(
                stream(&mut dst, &[3.0, 4.0], CENTER, Stream { terminal, ..READ }),
                Some(StreamResult {
                    head: 0,
                    count: 0,
                    done: terminal,
                    underrun: !terminal
                })
            );
            assert_eq!(dst, [4.0, 6.0, 7.0, 8.0]);
        }
    }

    #[test]
    fn stream_empty_output_does_not_underrun() {
        let ring = [1.0, 2.0];
        for terminal in [false, true] {
            let state = Stream {
                count: 0,
                terminal,
                ..READ
            };
            assert_eq!(
                stream(&mut [], &ring, CENTER, state),
                Some(StreamResult {
                    head: 0,
                    count: 0,
                    done: terminal,
                    underrun: false
                })
            );
        }
    }

    #[test]
    fn invalid_pcm_never_writes() {
        let src = [1.0, 2.0];
        let mut dst = [3.0, 4.0];
        for state in [
            Pcm {
                cursor: f64::NAN,
                ..START
            },
            Pcm {
                cursor: -0.5,
                ..START
            },
            Pcm {
                cursor: MAX_CURSOR + 2.0,
                ..START
            },
            Pcm {
                step: f64::INFINITY,
                ..START
            },
            Pcm {
                step: -1.0,
                ..START
            },
            Pcm {
                step: MAX_STEP + 1.0,
                ..START
            },
        ] {
            assert_eq!(pcm(&mut dst, &src, CENTER, state), None);
        }
        assert_eq!(pcm(&mut dst, &[], CENTER, START), None);
        assert_eq!(pcm(&mut dst, &src[..1], CENTER, START), None);
        assert_eq!(pcm(&mut dst[..1], &src, CENTER, START), None);
        assert_eq!(
            pcm(
                &mut dst,
                &src,
                Levels {
                    volume: 256,
                    ..CENTER
                },
                START
            ),
            None
        );
        assert_eq!(dst, [3.0, 4.0]);
    }

    #[test]
    fn invalid_stream_never_writes() {
        let ring = [1.0, 2.0];
        let mut dst = [3.0, 4.0];
        assert_eq!(
            stream(&mut dst, &ring, CENTER, Stream { head: 1, ..READ }),
            None
        );
        assert_eq!(
            stream(&mut dst, &ring, CENTER, Stream { count: 2, ..READ }),
            None
        );
        assert_eq!(stream(&mut dst, &[], CENTER, READ), None);
        assert_eq!(stream(&mut dst, &ring[..1], CENTER, READ), None);
        assert_eq!(stream(&mut dst[..1], &ring, CENTER, READ), None);
        assert_eq!(
            stream(&mut dst, &ring, Levels { pan: 256, ..CENTER }, READ),
            None
        );
        assert_eq!(dst, [3.0, 4.0]);
    }

    #[test]
    fn gain_and_pan_use_the_original_channel_factors() {
        let src = [1.0, 1.0];
        let gain = 127.0_f32 / 255.0;
        for (pan, expected) in [
            (0, [gain, 0.0]),
            (64, [gain, gain * 0.5]),
            (128, [gain, gain]),
            (192, [gain * (63.0 / 127.0), gain]),
            (255, [0.0, gain]),
        ] {
            let levels = Levels { volume: 127, pan };
            let mut dst = [0.0; 2];
            assert!(pcm(&mut dst, &src, levels, START).is_some());
            assert_eq!(dst.map(f32::to_bits), expected.map(f32::to_bits));

            let mut dst = [0.0; 2];
            assert!(stream(&mut dst, &src, levels, READ).is_some());
            assert_eq!(dst.map(f32::to_bits), expected.map(f32::to_bits));
        }
    }

    #[test]
    fn voices_add_before_the_single_limit_pass() {
        let mut dst = [0.0; 4];
        let voice = [0.75, -0.75, 0.75, -0.75];
        assert!(pcm(&mut dst, &voice, CENTER, START).is_some());
        assert!(stream(&mut dst, &voice, CENTER, Stream { count: 2, ..READ }).is_some());
        assert_eq!(dst, [1.5, -1.5, 1.5, -1.5]);
        assert!(pcm(&mut dst, &[-0.75, 0.75], CENTER, START).is_some());
        assert!(limit(&mut dst));
        assert_eq!(dst, [0.75, -0.75, 1.0, -1.0]);
    }

    #[test]
    fn limit_preserves_signed_zero_and_nan_bits() {
        let nan = f32::from_bits(0xffc0_1234);
        let mut dst = [f32::INFINITY, f32::NEG_INFINITY, -0.0, 0.0, nan, 0.25];
        assert!(limit(&mut dst));
        assert_eq!(
            dst.map(f32::to_bits),
            [1.0_f32, -1.0, -0.0, 0.0, nan, 0.25].map(f32::to_bits)
        );

        let mut odd = [3.0];
        assert!(!limit(&mut odd));
        assert_eq!(odd, [3.0]);
        assert!(limit(&mut []));
    }
}
