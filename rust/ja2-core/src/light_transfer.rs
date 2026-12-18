use crate::light_layers::Layer;
use crate::tile_light::{self, LightChange, LightNode};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Transfer {
    pub amount: u8,
    pub subtract: bool,
    pub wall: bool,
    pub only_walls: bool,
    pub fake: bool,
    pub backlight: bool,
    pub roof_only: bool,
    pub everything: bool,
    pub ignore_walls: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Write {
    pub sum: u8,
    pub fake: Option<u8>,
    pub maximum: u8,
    pub shade: Option<u8>,
}

pub trait Host {
    type Error;

    /// Setzt die Listenposition auf den ersten Knoten. Liest keine Knotenfelder.
    fn first(&mut self, layer: Layer) -> Result<bool, Self::Error>;

    fn index_valid(&mut self) -> Result<bool, Self::Error>;
    fn cliff(&mut self) -> Result<bool, Self::Error>;
    fn caves(&mut self) -> Result<bool, Self::Error>;
    fn oriented(&mut self) -> Result<bool, Self::Error>;
    fn front(&mut self) -> Result<bool, Self::Error>;

    /// Liest die Lichtfelder und übernimmt `fake` nur bei aktivem Fake-Licht.
    /// Für das nicht gelesene Fake-Feld liefert der Host einen Ersatzwert.
    fn light(&mut self, fake: bool) -> Result<LightNode, Self::Error>;

    /// Bei `Some` Summe, optional Fake, Maximum und optional Shade schreiben.
    /// Nur nach einem Shade-Schreibvorgang den Editormodus unmittelbar vor
    /// `SetRenderFlags` prüfen. Erst danach den Nachfolger lesen und vorrücken.
    /// Bei `None` nur vorrücken. Ein Lesefehler nimmt keine Schreibvorgänge zurück.
    fn next(&mut self, write: Option<Write>) -> Result<bool, Self::Error>;
}

fn structure_amount<H: Host>(host: &mut H, t: Transfer) -> Result<Option<u8>, H::Error> {
    if !host.index_valid()? {
        return Ok(Some(t.amount));
    }
    if host.cliff()? && !t.everything {
        return Ok(None);
    }
    if t.ignore_walls || host.caves()? {
        return Ok(Some(t.amount));
    }
    if t.wall {
        // Die Vorlage fragt gfCaves hier erneut ab.
        if host.caves()? {
            let amount = if t.subtract {
                t.amount.saturating_sub(5)
            } else {
                t.amount.min(6) // SHADE_MAX + 5
            };
            return Ok(Some(amount));
        }
        return Ok(host.front()?.then_some(t.amount));
    }
    if t.only_walls {
        return Ok(None);
    }
    Ok((!host.index_valid()? || !host.oriented()? || host.front()?).then_some(t.amount))
}

fn walk<H: Host>(host: &mut H, layer: Layer, t: Transfer, amount: u8) -> Result<(), H::Error> {
    let fake = t.fake && matches!(layer, Layer::Land | Layer::Roof);
    let mut present = host.first(layer)?;
    while present {
        let selected = match layer {
            Layer::Struct => structure_amount(host, t)?,
            Layer::Land => (host.caves()? || !t.wall).then_some(amount),
            Layer::Object | Layer::Roof => host.index_valid()?.then_some(amount),
            Layer::OnRoof => (!t.subtract || host.index_valid()?).then_some(amount),
            Layer::Merc => Some(amount),
            Layer::Topmost => None,
        };

        let write = if let Some(amount) = selected {
            let node = host.light(fake)?;
            let change = if t.subtract {
                LightChange::Subtract { amount, fake }
            } else {
                LightChange::Add { amount, fake }
            };
            let result = tile_light::change(node, change, false);
            Some(Write {
                sum: result.node.sum,
                fake: fake.then_some(result.node.fake),
                maximum: result.node.maximum,
                shade: result.redraw.then_some(result.node.shade),
            })
        } else {
            None
        };

        present = host.next(write)?;
    }
    Ok(())
}

pub fn apply<H: Host>(host: &mut H, t: Transfer) -> Result<(), H::Error> {
    let mut amount = t.amount;

    if !t.roof_only || t.everything {
        walk(host, Layer::Struct, t, amount)?;
        if !t.only_walls {
            walk(host, Layer::Land, t, amount)?;
            walk(host, Layer::Object, t, amount)?;
            if t.backlight {
                amount = (u16::from(amount) * 7 / 10) as u8;
            }
            walk(host, Layer::Merc, t, amount)?;
        }
    }

    if t.roof_only || t.everything {
        walk(host, Layer::Roof, t, amount)?;
        walk(host, Layer::OnRoof, t, amount)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Layer::*;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    struct Error;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Meta {
        Index,
        Cliff,
        Caves,
        Oriented,
        Front,
    }

    #[derive(Clone, Copy, Debug)]
    enum Step {
        First(Layer, bool),
        Query(Meta, bool),
        Light(bool, LightNode),
        Next(Option<Write>, Result<bool, Error>),
    }

    struct Script<'a>(std::slice::Iter<'a, Step>);

    impl Script<'_> {
        fn take(&mut self) -> Step {
            *self.0.next().expect("unerwarteter Host-Aufruf")
        }

        fn query(&mut self, meta: Meta) -> Result<bool, Error> {
            match self.take() {
                Step::Query(expected, value) if meta == expected => Ok(value),
                step => panic!("{meta:?}: {step:?}"),
            }
        }
    }

    impl Host for Script<'_> {
        type Error = Error;

        fn first(&mut self, layer: Layer) -> Result<bool, Error> {
            match self.take() {
                Step::First(expected, value) if layer == expected => Ok(value),
                step => panic!("first({layer:?}): {step:?}"),
            }
        }

        fn index_valid(&mut self) -> Result<bool, Error> {
            self.query(Meta::Index)
        }

        fn cliff(&mut self) -> Result<bool, Error> {
            self.query(Meta::Cliff)
        }

        fn caves(&mut self) -> Result<bool, Error> {
            self.query(Meta::Caves)
        }

        fn oriented(&mut self) -> Result<bool, Error> {
            self.query(Meta::Oriented)
        }

        fn front(&mut self) -> Result<bool, Error> {
            self.query(Meta::Front)
        }

        fn light(&mut self, fake: bool) -> Result<LightNode, Error> {
            match self.take() {
                Step::Light(expected, node) if fake == expected => Ok(node),
                step => panic!("light({fake}): {step:?}"),
            }
        }

        fn next(&mut self, write: Option<Write>) -> Result<bool, Error> {
            match self.take() {
                Step::Next(expected, result) if write == expected => result,
                step => panic!("next({write:?}): {step:?}"),
            }
        }
    }

    const BASE: Transfer = Transfer {
        amount: 255,
        subtract: false,
        wall: false,
        only_walls: false,
        fake: false,
        backlight: false,
        roof_only: false,
        everything: false,
        ignore_walls: false,
    };

    const HIGH: LightNode = LightNode {
        sum: 250,
        maximum: 3,
        fake: 254,
        natural: 255,
        shade: 15,
    };

    fn write(sum: u8, fake: Option<u8>, maximum: u8, shade: Option<u8>) -> Option<Write> {
        Some(Write {
            sum,
            fake,
            maximum,
            shade,
        })
    }

    fn run(t: Transfer, steps: &[Step], expected: Result<(), Error>) {
        let mut host = Script(steps.iter());
        assert_eq!(apply(&mut host, t), expected);
        assert!(host.0.as_slice().is_empty(), "{:?}", host.0.as_slice());
    }

    use Meta::*;
    use Step::*;

    #[test]
    fn everything_backlight_and_fake_in_list_order() {
        run(
            Transfer {
                everything: true,
                roof_only: true,
                backlight: true,
                fake: true,
                ..BASE
            },
            &[
                First(Struct, true),
                Query(Index, true),
                Query(Cliff, true),
                Query(Caves, false),
                Query(Index, true),
                Query(Oriented, true),
                Query(Front, false),
                Next(None, Ok(true)),
                Query(Index, false),
                Light(false, HIGH),
                Next(write(249, None, 255, Some(1)), Ok(false)),
                First(Land, true),
                Query(Caves, false),
                Light(true, HIGH),
                Next(write(249, Some(253), 255, Some(1)), Ok(false)),
                First(Object, true),
                Query(Index, false),
                Next(None, Ok(false)),
                First(Merc, true),
                Light(false, HIGH),
                Next(write(172, None, 178, None), Ok(false)),
                First(Roof, true),
                Query(Index, true),
                Light(true, HIGH),
                Next(write(172, Some(176), 178, None), Ok(false)),
                First(OnRoof, true),
                Light(false, HIGH),
                Next(write(172, None, 178, None), Ok(false)),
            ],
            Ok(()),
        );
    }

    #[test]
    fn wall_rechecks_caves_and_cliff_short_circuits() {
        let node = LightNode {
            sum: 4,
            maximum: 250,
            natural: 0,
            shade: 1,
            ..HIGH
        };
        for (subtract, amount, expected_sum, expected_maximum) in
            [(false, 255, 10, 250), (true, 255, 0, 0), (true, 4, 4, 4)]
        {
            run(
                Transfer {
                    subtract,
                    amount,
                    wall: true,
                    only_walls: true,
                    ..BASE
                },
                &[
                    First(Struct, true),
                    Query(Index, true),
                    Query(Cliff, true),
                    Next(None, Ok(true)),
                    Query(Index, true),
                    Query(Cliff, false),
                    Query(Caves, false),
                    Query(Caves, true),
                    Light(false, node),
                    Next(write(expected_sum, None, expected_maximum, None), Ok(false)),
                ],
                Ok(()),
            );
        }
    }

    #[test]
    fn roof_only_subtraction_checks_on_roof_index_and_propagates_next_error() {
        run(
            Transfer {
                roof_only: true,
                backlight: true,
                subtract: true,
                fake: true,
                ..BASE
            },
            &[
                First(Roof, true),
                Query(Index, true),
                Light(true, HIGH),
                Next(write(0, Some(0), 0, None), Ok(false)),
                First(OnRoof, true),
                Query(Index, false),
                Next(None, Ok(true)),
                Query(Index, true),
                Light(false, HIGH),
                Next(write(0, None, 0, None), Err(Error)),
            ],
            Err(Error),
        );
    }

    #[test]
    fn ignore_walls_skips_caves_and_zero_still_commits_fake() {
        run(
            Transfer {
                amount: 0,
                ignore_walls: true,
                fake: true,
                everything: true,
                ..BASE
            },
            &[
                First(Struct, true),
                Query(Index, true),
                Query(Cliff, false),
                Light(false, HIGH),
                Next(write(250, None, 3, None), Ok(false)),
                First(Land, true),
                Query(Caves, false),
                Light(true, HIGH),
                Next(write(250, Some(254), 3, None), Ok(false)),
                First(Object, false),
                First(Merc, false),
                First(Roof, false),
                First(OnRoof, false),
            ],
            Ok(()),
        );
    }
}
