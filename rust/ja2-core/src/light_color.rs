//! Berechnet die Lichtfarben für `LightSetColors` und addiert je eine
//! Lichtfarbe kanalweise zu einer RGB-Palettenbank mit 256 Einträgen.
//! Die Erzeugung der 16-Bit-Schattentabellen bleibt unverändert.

/// RGB-Farbe mit acht Bit pro Kanal.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// Eine Primärfarbe und gegebenenfalls eine zweite Farbe zum Mischen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LightInput {
    One(Rgb),
    Two(Rgb, Rgb),
}

/// Primärfarbe, optionale Mischfarben und Entscheidung zum Neuladen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LightChange {
    pub primary: Rgb,
    /// Zuerst die Mischung 50/50, dann 30/70.
    pub mixed: Option<[Rgb; 2]>,
    pub reload: bool,
}

/// Vergleicht nur die Primärfarbe mit der bisherigen Primärfarbe.
pub fn light_change(old_primary: Rgb, input: LightInput) -> LightChange {
    let (primary, mixed) = match input {
        LightInput::One(first) => (first, None),
        LightInput::Two(first, second) => (
            first,
            Some([mix(first, second, 50, 50), mix(first, second, 30, 70)]),
        ),
    };

    LightChange {
        primary,
        mixed,
        reload: primary != old_primary,
    }
}

fn mix(first: Rgb, second: Rgb, first_percent: u16, second_percent: u16) -> Rgb {
    let channel = |a: u8, b: u8| {
        // Beide Anteile werden wie im Original vor der Addition abgerundet.
        let first_part = u16::from(a) * first_percent / 100;
        let second_part = u16::from(b) * second_percent / 100;
        (first_part + second_part).min(255) as u8
    };

    Rgb {
        red: channel(first.red, second.red),
        green: channel(first.green, second.green),
        blue: channel(first.blue, second.blue),
    }
}

/// Liefert die beleuchteten Farben der gesamten Bank in Indexreihenfolge.
/// `color_at` liefert die Einträge 0 bis 255 ohne zusätzliche Zwischenkopie.
pub fn lit_palette(
    light: Rgb,
    color_at: impl Fn(usize) -> Rgb,
) -> impl ExactSizeIterator<Item = Rgb> {
    (0..256).map(move |index| {
        let color = color_at(index);
        Rgb {
            red: color.red.saturating_add(light.red),
            green: color.green.saturating_add(light.green),
            blue: color.blue.saturating_add(light.blue),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(red: u8, green: u8, blue: u8) -> Rgb {
        Rgb { red, green, blue }
    }

    #[test]
    fn mixes_truncate_each_weighted_term_before_adding() {
        let first = rgb(101, 3, 255);

        assert_eq!(
            light_change(first, LightInput::Two(first, rgb(203, 1, 255))),
            LightChange {
                primary: first,
                mixed: Some([rgb(151, 1, 254), rgb(172, 0, 254)]),
                reload: false,
            }
        );
    }

    #[test]
    fn each_primary_channel_can_trigger_reload_without_mixed_colors() {
        let first = rgb(1, 2, 3);
        assert_eq!(
            light_change(first, LightInput::One(first)),
            LightChange {
                primary: first,
                mixed: None,
                reload: false,
            }
        );

        for old in [rgb(0, 2, 3), rgb(1, 0, 3), rgb(1, 2, 0)] {
            assert_eq!(
                light_change(old, LightInput::One(first)),
                LightChange {
                    primary: first,
                    mixed: None,
                    reload: true,
                }
            );
        }
    }

    #[test]
    fn bank_adds_with_independent_channel_saturation_in_index_order() {
        let bank = lit_palette(rgb(1, 2, 3), |index| rgb(index as u8, 253, 253));
        assert_eq!(bank.len(), 256);

        for (index, color) in bank.enumerate() {
            assert_eq!(color, rgb((index + 1).min(255) as u8, 255, 255));
        }

        let mut bank = lit_palette(rgb(255, 0, 1), |_| rgb(0, 7, 253));
        assert_eq!(bank.next(), Some(rgb(255, 7, 254)));
        assert_eq!(bank.last(), Some(rgb(255, 7, 254)));
    }
}
