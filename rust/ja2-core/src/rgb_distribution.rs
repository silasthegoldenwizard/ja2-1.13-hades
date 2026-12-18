//! Entscheidet über die Wiederverwendung des Schattencaches.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observation {
    FileExists(bool),
    ResetMarkerExists(bool),
    Masks {
        // Rot, Grün und Blau. Ein unvollständig gelesenes Wort bleibt unbekannt.
        previous: [Option<u32>; 3],
        current: [u32; 3],
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    CheckResetMarker,
    ReadPreviousMasks,
    Rewrite,
    Keep,
    AbortIndeterminate,
}

pub fn decide(observation: Observation) -> Decision {
    match observation {
        Observation::FileExists(true) => Decision::CheckResetMarker,
        Observation::FileExists(false) | Observation::ResetMarkerExists(true) => Decision::Rewrite,
        Observation::ResetMarkerExists(false) => Decision::ReadPreviousMasks,
        Observation::Masks { previous, current } => {
            // Der erste unbekannte oder ungleiche Kanal entscheidet.
            for (old, new) in previous.into_iter().zip(current) {
                match old {
                    None => return Decision::AbortIndeterminate,
                    Some(old) if old != new => return Decision::Rewrite,
                    Some(_) => {}
                }
            }
            Decision::Keep
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{decide, Decision, Observation};

    #[test]
    fn existence_and_reset() {
        assert_eq!(decide(Observation::FileExists(false)), Decision::Rewrite);
        assert_eq!(
            decide(Observation::FileExists(true)),
            Decision::CheckResetMarker
        );
        assert_eq!(
            decide(Observation::ResetMarkerExists(false)),
            Decision::ReadPreviousMasks
        );
        assert_eq!(
            decide(Observation::ResetMarkerExists(true)),
            Decision::Rewrite
        );
    }

    #[test]
    fn first_nonmatching_channel_decides() {
        let check = |previous| {
            decide(Observation::Masks {
                previous,
                current: [0; 3],
            })
        };
        assert_eq!(check([Some(0); 3]), Decision::Keep);
        assert_eq!(check([Some(1 << 31), None, None]), Decision::Rewrite);
        assert_eq!(
            check([Some(0), None, Some(1 << 31)]),
            Decision::AbortIndeterminate
        );
    }
}
