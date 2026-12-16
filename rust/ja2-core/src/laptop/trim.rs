/// Im Ergebnisblock sind die ersten `written` Einheiten belegt.
pub struct Block {
    pub units: [i32; 64],
    pub written: u8,
    pub consumed: u8,
}

/// Entfernt Steuerzeichen. Ein Leerzeichen nach einem Code darf auch
/// jenseits des Budgets verbraucht werden.
pub fn strip(units: &[i32; 65], budget: u8) -> Block {
    let mut out = Block {
        units: [0; 64],
        written: 0,
        consumed: 0,
    };
    if !(1..=64).contains(&budget) {
        return out;
    }

    while out.consumed < budget {
        let i = usize::from(out.consumed);
        let current = units[i];
        if current == 0 {
            break;
        }
        let next = units[i + 1];
        out.consumed += 1;
        if next == 0 {
            break;
        }
        match current {
            177 => {}
            178..=181 => out.consumed += u8::from(next == 32),
            _ => {
                out.units[usize::from(out.written)] = current;
                out.written += 1;
            }
        }
    }
    out
}

/// Text ablehnen, unverändert lassen oder nach so vielen Einheiten kürzen.
#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Reject,
    Keep,
    Prefix(u16),
}

/// Bestimmt die Länge des Präfixes vor drei Punkten.
pub fn prefix(
    text: &[i32],
    width: u32,
    total: i16,
    mut measure: impl FnMut(&[i32]) -> i16,
) -> Decision {
    if text.len() >= 1024 || text.contains(&0) {
        return Decision::Reject;
    }
    if total as u32 <= width {
        return Decision::Keep;
    }

    let mut used = measure(&[46, 46, 46]) as u32;
    if text.len() < 3 || used > width {
        return Decision::Reject;
    }
    let mut count = 0;
    while count + 3 < text.len() {
        let advance = measure(&text[count..count + 1]) as u32;
        if advance > width - used {
            break;
        }
        used += advance;
        count += 1;
    }
    Decision::Prefix(count as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letztes_zeichen_entfaellt() {
        let mut units = [0; 65];
        units[..3].copy_from_slice(&[32, 177, 70]);
        let block = strip(&units, 64);
        assert_eq!((block.written, block.consumed), (1, 3));
        assert_eq!(block.units[0], 32);
        assert_eq!(block.units[1..], [0; 63]);
    }

    #[test]
    fn leerzeichen_hinter_blockgrenze_wird_verbraucht() {
        let mut units = [65; 65];
        units[63..].copy_from_slice(&[181, 32]);
        let block = strip(&units, 64);
        assert_eq!((block.written, block.consumed), (63, 65));
        assert_eq!(block.units[..63], [65; 63]);
        assert_eq!(block.units[63], 0);
    }

    #[test]
    fn vorzeichen_und_messreihenfolge() {
        assert_eq!(
            prefix(&[10], u32::MAX, -1, |_| panic!("keine Messung")),
            Decision::Keep
        );
        let expected: &[(&[i32], i16)] = &[(&[46, 46, 46], 3), (&[10], 2), (&[20], -1)];
        let mut calls = expected.iter();
        let result = prefix(&[10, 20, 30, 40, 50, 60], 7, -1, |part| {
            let &(want, advance) = calls.next().expect("zusätzliche Messung");
            assert_eq!(part, want);
            advance
        });
        assert_eq!(result, Decision::Prefix(1));
        assert!(calls.next().is_none());
    }
}
