//! Natürliches Licht für alle Schichten eines Kartenfelds.
use crate::base_light::{base_light, BaseLightAction};
use crate::tile_light::{self, LightChange, LightNode};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Layer {
    Land = 0,
    Struct = 1,
    Object = 2,
    Roof = 3,
    OnRoof = 4,
    Topmost = 5,
    Merc = 6,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NaturalAction {
    Set(u8),
    Reset,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Node {
    pub shade: u8,
    /// Nur bei Reset benötigt.
    pub natural: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Write {
    pub sum: u8,
    pub maximum: u8,
    pub natural: Option<u8>,
    pub shade: Option<u8>,
    pub clear_fake_after: bool,
}

pub trait Layers {
    type Error;

    fn first(&mut self, layer: Layer) -> Result<Option<Node>, Self::Error>;

    /// Übernimmt die Änderung, bevor der Nachfolger gelesen wird.
    /// Ein Lesefehler macht bereits ausgeführte Änderungen nicht rückgängig.
    fn commit_and_next(&mut self, layer: Layer, write: Write) -> Result<Option<Node>, Self::Error>;
}

fn node_write(node: Node, change: LightChange) -> Write {
    // Der Host prüft den Editormodus erst nach dem Schreiben von Shade.
    let result = tile_light::change(
        LightNode {
            sum: 0,
            maximum: 0,
            fake: 0,
            natural: node.natural,
            shade: node.shade,
        },
        change,
        false,
    );

    Write {
        sum: result.node.sum,
        maximum: result.node.maximum,
        natural: matches!(change, LightChange::SetNatural(_)).then_some(result.node.natural),
        shade: result.redraw.then_some(result.node.shade),
        clear_fake_after: result.clear_fake_after,
    }
}

pub fn apply<L: Layers>(layers: &mut L, action: NaturalAction) -> Result<(), L::Error> {
    let change = match action {
        NaturalAction::Set(amount) => {
            LightChange::SetNatural(base_light(BaseLightAction::Set, 0, amount).tile)
        }
        NaturalAction::Reset => LightChange::Reset,
    };

    for layer in [
        Layer::Land,
        Layer::Struct,
        Layer::Object,
        Layer::Roof,
        Layer::OnRoof,
        Layer::Topmost,
        Layer::Merc,
    ] {
        let mut next = layers.first(layer)?;
        while let Some(node) = next {
            next = layers.commit_and_next(layer, node_write(node, change))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Layer::*;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    struct ReadError;

    type Reply = Result<Option<Node>, ReadError>;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Call {
        First(Layer),
        Commit(Layer, Write),
    }

    struct Script<'a>(&'a [(Call, Reply)]);

    impl Script<'_> {
        fn reply(&mut self, call: Call) -> Reply {
            let (&(expected, reply), rest) = self.0.split_first().expect("Zusatzaufruf");
            assert_eq!(call, expected);
            self.0 = rest;
            reply
        }
    }

    impl Layers for Script<'_> {
        type Error = ReadError;

        fn first(&mut self, layer: Layer) -> Reply {
            self.reply(Call::First(layer))
        }

        fn commit_and_next(&mut self, layer: Layer, write: Write) -> Reply {
            self.reply(Call::Commit(layer, write))
        }
    }

    const EMPTY: [(Call, Reply); 7] = [
        (Call::First(Land), Ok(None)),
        (Call::First(Struct), Ok(None)),
        (Call::First(Object), Ok(None)),
        (Call::First(Roof), Ok(None)),
        (Call::First(OnRoof), Ok(None)),
        (Call::First(Topmost), Ok(None)),
        (Call::First(Merc), Ok(None)),
    ];

    fn node(shade: u8, natural: u8) -> Reply {
        Ok(Some(Node { shade, natural }))
    }

    fn commit(layer: Layer, natural: Option<u8>, shade: Option<u8>) -> Call {
        Call::Commit(
            layer,
            Write {
                sum: 0,
                maximum: 0,
                natural,
                shade,
                clear_fake_after: natural.is_none(),
            },
        )
    }

    fn check(steps: &[(Call, Reply)], action: NaturalAction, expected: Result<(), ReadError>) {
        let mut script = Script(steps);
        assert_eq!(apply(&mut script, action), expected);
        assert!(script.0.is_empty());
    }

    #[test]
    fn empty_lists() {
        check(&EMPTY, NaturalAction::Set(8), Ok(()));
    }

    #[test]
    fn exact_order_and_two_nodes() {
        let mut steps = EMPTY.to_vec();
        steps.splice(
            2..3,
            [
                (Call::First(Object), node(6, 0)),
                (commit(Object, Some(8), Some(8)), node(8, 0)),
                (commit(Object, Some(8), None), Ok(None)),
            ],
        );
        check(&steps, NaturalAction::Set(8), Ok(()));
    }

    #[test]
    fn late_end_or_error_after_commit() {
        for (reply, expected) in [(Ok(None), Ok(())), (Err(ReadError), Err(ReadError))] {
            let mut steps = EMPTY.to_vec();
            steps[6].1 = node(9, 4);
            steps.push((commit(Merc, None, Some(4)), node(4, 4)));
            steps.push((commit(Merc, None, None), reply));
            check(&steps, NaturalAction::Reset, expected);
        }
    }

    #[test]
    fn first_error_stops_traversal() {
        check(
            &[
                (Call::First(Land), node(1, 0)),
                (commit(Land, Some(8), Some(8)), Ok(None)),
                (Call::First(Struct), Err(ReadError)),
            ],
            NaturalAction::Set(8),
            Err(ReadError),
        );
    }

    #[test]
    fn set_clamps_both_extremes() {
        for (amount, shade) in [(0, 1), (255, 15)] {
            let mut steps = EMPTY.to_vec();
            steps[6].1 = node(8, 0);
            steps.push((commit(Merc, Some(shade), Some(shade)), Ok(None)));
            check(&steps, NaturalAction::Set(amount), Ok(()));
        }
    }

    #[test]
    fn reset_preserves_both_extremes() {
        let mut steps = EMPTY.to_vec();
        steps[6].1 = node(8, 0);
        steps.push((commit(Merc, None, Some(0)), node(0, 255)));
        steps.push((commit(Merc, None, Some(255)), Ok(None)));
        check(&steps, NaturalAction::Reset, Ok(()));
    }
}
