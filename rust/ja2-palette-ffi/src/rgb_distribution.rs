//! Wert-ABI für die RGB-Maskenprüfung. C++ führt alle Dateizugriffe aus.

use ja2_core::rgb_distribution::{decide, Decision, Observation};
use std::mem::{align_of, offset_of, size_of};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2RgbMasks {
    pub red: u32,
    pub green: u32,
    pub blue: u32,
}

const _: () = {
    assert!(size_of::<Ja2RgbMasks>() == 12);
    assert!(align_of::<Ja2RgbMasks>() == 4);
    assert!(offset_of!(Ja2RgbMasks, red) == 0);
    assert!(offset_of!(Ja2RgbMasks, green) == 4);
    assert!(offset_of!(Ja2RgbMasks, blue) == 8);
};

impl Ja2RgbMasks {
    const ZERO: Self = Self {
        red: 0,
        green: 0,
        blue: 0,
    };

    fn channels(self) -> [u32; 3] {
        [self.red, self.green, self.blue]
    }
}

fn decode(
    phase: u8,
    status: u8,
    previous: Ja2RgbMasks,
    current: Ja2RgbMasks,
) -> Option<Observation> {
    match phase {
        0 | 1 if status <= 1 && previous == Ja2RgbMasks::ZERO && current == Ja2RgbMasks::ZERO => {
            Some(if phase == 0 {
                Observation::FileExists(status == 1)
            } else {
                Observation::ResetMarkerExists(status == 1)
            })
        }
        2 if status <= 7 => {
            let mut slots = [None; 3];
            for ((slot, value), bit) in slots.iter_mut().zip(previous.channels()).zip([1, 2, 4]) {
                if status & bit != 0 {
                    *slot = Some(value);
                } else if value != 0 {
                    return None;
                }
            }
            Some(Observation::Masks {
                previous: slots,
                current: current.channels(),
            })
        }
        _ => None,
    }
}

// C++ prüft den Resetmarker nur nach Code 1. Phase 2 folgt erst auf alle
// drei Leseversuche und die erfolgreiche Abfrage der aktuellen Masken.
// Jedes Statusbit kennzeichnet ein vollständig gelesenes Vierbytewort.
// Bei Code 3 versucht C++ wie bisher, den Cache zu leeren und RGBDist.dat zu schreiben,
// aber erst nach erfolgreicher Maskenabfrage, auch wenn Code 3 vor Phase 2 kam.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_rgb_distribution(
    phase: u8,
    status: u8,
    previous: Ja2RgbMasks,
    current: Ja2RgbMasks,
) -> u8 {
    match decode(phase, status, previous, current).map(decide) {
        None => 0,
        Some(Decision::CheckResetMarker) => 1,
        Some(Decision::ReadPreviousMasks) => 2,
        Some(Decision::Rewrite) => 3,
        Some(Decision::Keep) => 4,
        Some(Decision::AbortIndeterminate) => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::{ja2_palette_rgb_distribution as step, Ja2RgbMasks};

    const ZERO: Ja2RgbMasks = Ja2RgbMasks::ZERO;

    fn masks([red, green, blue]: [u32; 3]) -> Ja2RgbMasks {
        Ja2RgbMasks { red, green, blue }
    }

    #[test]
    fn all_phases_and_statuses_with_zero_masks() {
        for phase in 0..=u8::MAX {
            for status in 0..=u8::MAX {
                let expected = match (phase, status) {
                    (0, 0) | (1, 1) => 3,
                    (0, 1) => 1,
                    (1, 0) => 2,
                    (2, 7) => 4,
                    (2, 0..=6) => 5,
                    _ => 0,
                };
                assert_eq!(step(phase, status, ZERO, ZERO), expected);
            }
        }
    }

    #[test]
    fn all_validity_and_difference_masks() {
        for valid in 0_u8..8 {
            for different in 0_u8..8 {
                let previous = [1, 2, 4].map(|bit| if valid & bit == 0 { 0 } else { 42 });
                let current = std::array::from_fn(|i| {
                    previous[i] ^ (u32::from((different & (1 << i)) != 0) << 31)
                });

                // Das niedrigste gesetzte Bit markiert den ersten entscheidenden Kanal.
                let decisive = (valid ^ 7) | different;
                let first = decisive & decisive.wrapping_neg();
                let expected = if first == 0 {
                    4
                } else if valid & first == 0 {
                    5
                } else {
                    3
                };
                assert_eq!(step(2, valid, masks(previous), masks(current)), expected);
            }
        }
    }

    #[test]
    fn unused_values_must_be_zero() {
        for channel in 0..3 {
            let mut values = [0; 3];
            values[channel] = 1 << 31;
            let nonzero = masks(values);

            for phase in [0, 1] {
                for status in [0, 1] {
                    assert_eq!(step(phase, status, nonzero, ZERO), 0);
                    assert_eq!(step(phase, status, ZERO, nonzero), 0);
                }
            }

            for status in 0..8 {
                if status & (1 << channel) == 0 {
                    assert_eq!(step(2, status, nonzero, ZERO), 0);
                }
            }
        }
    }
}
