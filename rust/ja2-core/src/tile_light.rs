#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightNode {
    pub sum: u8,
    pub maximum: u8,
    pub fake: u8,
    pub natural: u8,
    pub shade: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightChange {
    Add { amount: u8, fake: bool },
    Subtract { amount: u8, fake: bool },
    SetNatural(u8),
    Reset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightResult {
    pub node: LightNode,
    pub redraw: bool,
    pub clear_fake_after: bool,
}

const SHADE_MAX: i16 = 1;
const SHADE_MIN: i16 = 15;

fn lit_shade(node: LightNode) -> u8 {
    // Vor dem Begrenzen vorzeichenbehaftet rechnen. Die Differenz kann negativ sein.
    (i16::from(node.natural) - i16::from(node.maximum)).clamp(SHADE_MAX, SHADE_MIN) as u8
}

pub fn change(mut node: LightNode, change: LightChange, editor: bool) -> LightResult {
    let old_shade = node.shade;
    node.shade = match change {
        LightChange::Add { amount, fake } => {
            node.sum = node.sum.wrapping_add(amount);
            if fake {
                node.fake = node.fake.wrapping_add(amount);
            }
            // Nach einem Überlauf darf das Maximum größer als die Summe sein.
            node.maximum = node.maximum.max(amount);
            lit_shade(node)
        }
        LightChange::Subtract { amount, fake } => {
            node.sum = node.sum.saturating_sub(amount);
            if fake {
                node.fake = node.fake.saturating_sub(amount);
            }
            node.maximum = node.maximum.min(node.sum);
            lit_shade(node)
        }
        LightChange::SetNatural(shade) => {
            node.sum = 0;
            node.maximum = 0;
            node.natural = shade;
            shade
        }
        LightChange::Reset => {
            node.sum = 0;
            node.maximum = 0;
            node.natural
        }
    };

    // Den Knoten vor dem Renderaufruf übernehmen. Danach nur bei Reset
    // das aktuelle Fake-Feld löschen, auch wenn kein Renderaufruf nötig war.
    LightResult {
        node,
        redraw: !editor && node.shade != old_shade,
        clear_fake_after: matches!(change, LightChange::Reset),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: LightNode = LightNode {
        sum: 0,
        maximum: 0,
        fake: 0,
        natural: 12,
        shade: 12,
    };

    fn add(amount: u8, fake: bool) -> LightChange {
        LightChange::Add { amount, fake }
    }

    fn subtract(amount: u8, fake: bool) -> LightChange {
        LightChange::Subtract { amount, fake }
    }

    #[test]
    fn strongest_light_controls_shade_until_sum_falls_below_it() {
        let first = change(BASE, add(5, true), false);
        assert_eq!(
            first,
            LightResult {
                node: LightNode {
                    sum: 5,
                    maximum: 5,
                    fake: 5,
                    shade: 7,
                    ..BASE
                },
                redraw: true,
                clear_fake_after: false,
            }
        );

        let second = change(first.node, add(3, false), false);
        assert_eq!(
            second.node,
            LightNode {
                sum: 8,
                ..first.node
            }
        );
        assert!(!second.redraw);

        let third = change(second.node, subtract(5, true), false);
        assert_eq!(
            third.node,
            LightNode {
                sum: 3,
                maximum: 3,
                shade: 9,
                ..BASE
            }
        );
        assert!(third.redraw);
        assert!(!third.clear_fake_after);
        assert_eq!(change(third.node, subtract(3, false), false).node, BASE);
    }

    #[test]
    fn adding_wraps_and_subtracting_zero_can_lower_maximum() {
        let first = change(BASE, add(250, true), false);
        let second = change(first.node, add(10, true), false);
        assert_eq!(
            second.node,
            LightNode {
                sum: 4,
                maximum: 250,
                fake: 4,
                shade: 1,
                ..BASE
            }
        );
        assert!(!second.redraw);

        let third = change(second.node, subtract(0, false), false);
        assert_eq!(
            third.node,
            LightNode {
                maximum: 4,
                shade: 8,
                ..second.node
            }
        );
        assert!(third.redraw);
    }

    #[test]
    fn sum_and_fake_saturate_independently() {
        let node = change(BASE, add(7, true), false).node;
        let node = change(node, subtract(9, false), false).node;
        assert_eq!(node, LightNode { fake: 7, ..BASE });
        let node = change(node, subtract(3, true), false).node;
        assert_eq!(node, LightNode { fake: 4, ..BASE });
        assert_eq!(change(node, subtract(5, true), false).node, BASE);

        let node = change(BASE, add(9, false), false).node;
        let node = change(node, add(2, true), false).node;
        let node = change(node, subtract(3, true), false).node;
        assert_eq!(
            node,
            LightNode {
                sum: 8,
                maximum: 8,
                shade: 4,
                ..BASE
            }
        );
    }

    #[test]
    fn set_natural_keeps_fake_and_does_not_clamp() {
        let lit = change(BASE, add(4, true), false).node;
        for (natural, clamped) in [(0, 1), (255, 15)] {
            let result = change(lit, LightChange::SetNatural(natural), false);
            assert_eq!(
                result,
                LightResult {
                    node: LightNode {
                        fake: 4,
                        natural,
                        shade: natural,
                        ..BASE
                    },
                    redraw: true,
                    clear_fake_after: false,
                }
            );
            let unchanged = change(result.node, LightChange::SetNatural(natural), false);
            assert_eq!(unchanged.node, result.node);
            assert!(!unchanged.redraw);
            assert_eq!(
                change(result.node, add(0, false), false).node.shade,
                clamped
            );
        }
    }

    #[test]
    fn editor_updates_shade_without_redraw() {
        let result = change(BASE, add(3, false), true);
        assert_eq!(result.node.shade, 9);
        assert!(!result.redraw);
    }

    #[test]
    fn reset_exposes_old_fake_until_after_reentry() {
        let lit = change(BASE, add(4, true), false).node;
        let initial = LightNode {
            natural: 255,
            ..lit
        };

        for (operation, expected_fake) in
            [(LightChange::Reset, 0), (LightChange::SetNatural(255), 7)]
        {
            let result = change(initial, operation, false);
            assert!(result.redraw);
            let mut current = result.node;
            assert_eq!(
                current,
                LightNode {
                    fake: 4,
                    natural: 255,
                    shade: 255,
                    ..BASE
                }
            );

            current = change(current, add(3, true), false).node;
            assert_eq!(current.fake, 7);
            if result.clear_fake_after {
                current.fake = 0;
            }
            assert_eq!(
                current,
                LightNode {
                    sum: 3,
                    maximum: 3,
                    fake: expected_fake,
                    natural: 255,
                    shade: 15,
                }
            );
        }
    }

    #[test]
    fn reset_requests_fake_cleanup_even_without_redraw() {
        let lit = change(BASE, add(4, true), false).node;
        for (node, editor) in [(lit, true), (LightNode { shade: 12, ..lit }, false)] {
            assert_eq!(
                change(node, LightChange::Reset, editor),
                LightResult {
                    node: LightNode { fake: 4, ..BASE },
                    redraw: false,
                    clear_fake_after: true,
                }
            );
        }
    }
}
