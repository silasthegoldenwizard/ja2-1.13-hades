#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct State {
    pub depth: u32,
    pub limit: u32,
    pub stage: u8,
    pub next: u8,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Step {
    pub state: State,
    pub action: u8,
    pub code: u8,
    pub amount: u32,
}

/// Verarbeitet ein XML-Ereignis und liefert den Folgezustand samt Entscheidung.
/// `kind` ist 0 für Start, 1 für Text und 2 für Ende. Andere Werte ändern nichts.
/// `action` 1 leert den Text, 2 setzt zusätzlich den Deskriptor zurück,
/// 3–8 übernehmen das jeweilige Feld, 9 meldet eine fertige Datei mit `code`.
/// `amount` begrenzt die anzuhängende Textmenge auf den freien Platz.
pub fn event(state: State, kind: u8, tag: u8, used: u32, length: u32) -> Step {
    let mut step = Step {
        state,
        ..Step::default()
    };
    let state = &mut step.state;
    let active = state.depth <= state.limit;

    match kind {
        0 => {
            if active {
                step.action = 1;
                let stage = match (state.stage, tag) {
                    (0, 1) => {
                        state.next = 100;
                        1
                    }
                    (1, 2) => {
                        step.action = 2;
                        2
                    }
                    (2, 3..=8) => 3,
                    _ => 0,
                };
                if stage != 0 {
                    state.stage = stage;
                    state.limit = state.limit.wrapping_add(1);
                }
            }
            state.depth = state.depth.wrapping_add(1);
        }
        1 if active && used < 500 => {
            step.amount = length.min(500 - used);
        }
        2 => {
            if active {
                match (state.stage, tag) {
                    (1, 1) => state.stage = 0,
                    (2, 2) => {
                        step.action = 9;
                        step.code = state.next;
                        state.next = state.next.wrapping_add(1);
                        state.stage = 1;
                    }
                    (3, _) => {
                        if (3..=8).contains(&tag) {
                            step.action = tag;
                        }
                        state.stage = 2;
                    }
                    _ => {}
                }
                state.limit = state.limit.wrapping_sub(1);
            }
            state.depth = state.depth.wrapping_sub(1);
        }
        _ => {}
    }
    step
}

/// Prüft Dateiexistenz, Namensangabe, Schriftindex und Katalognummer.
pub fn valid(exists: u8, named: u8, font: u8, code: u8) -> bool {
    exists != 0 && named != 0 && font <= 25 && (100..=199).contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transitions() {
        let list = event(State::default(), 0, 1, 0, 0);
        assert_eq!(
            (list.action, list.state.stage, list.state.next),
            (1, 1, 100)
        );
        let file = event(list.state, 0, 2, 0, 0);
        assert_eq!((file.action, file.state.stage, file.state.limit), (2, 2, 2));
        let field = event(file.state, 0, 8, 0, 0);
        assert_eq!((field.action, field.state.stage), (1, 3));
        let end = event(field.state, 2, 8, 0, 0);
        assert_eq!((end.action, end.state), (8, file.state));
        let end = event(field.state, 2, 255, 0, 0);
        assert_eq!((end.action, end.state), (0, file.state));
        let end = event(file.state, 2, 2, 0, 0);
        assert_eq!((end.action, end.code, end.state.next), (9, 100, 101));
        let end = event(end.state, 2, 1, 0, 0);
        assert_eq!(
            end.state,
            State {
                next: 101,
                ..State::default()
            }
        );
        assert_eq!(
            event(end.state, 255, 1, 0, 99),
            Step {
                state: end.state,
                ..Step::default()
            }
        );
    }

    #[test]
    fn high_depth_skips_subtree() {
        let list = event(State::default(), 0, 1, 0, 0).state;
        let unknown = event(list, 0, 0, 0, 0);
        assert_eq!((unknown.action, unknown.state.limit), (1, 1));
        let mut state = unknown.state;
        for _ in 0..70_000 {
            let step = event(state, 0, 2, 0, 0);
            assert_eq!(step.action, 0);
            state = step.state;
        }
        assert_eq!(state.depth, 70_002);
        assert_eq!(event(state, 1, 0, 0, 100).amount, 0);
        for _ in 0..70_001 {
            state = event(state, 2, 2, 0, 0).state;
        }
        assert_eq!(state, list);
    }

    #[test]
    fn wraps_unsigned_counters() {
        let max = State {
            depth: u32::MAX,
            limit: u32::MAX,
            ..State::default()
        };
        let start = event(max, 0, 1, 0, 0);
        assert_eq!((start.state.depth, start.state.limit), (0, 0));
        let end = event(State::default(), 2, 0, 0, 0);
        assert_eq!((end.state.depth, end.state.limit), (u32::MAX, u32::MAX));

        let file = State {
            depth: 2,
            limit: 2,
            stage: 2,
            next: u8::MAX,
        };
        let end = event(file, 2, 2, 0, 0);
        assert_eq!((end.action, end.code, end.state.next), (9, u8::MAX, 0));
        assert!(!valid(1, 1, 0, end.code));
    }

    #[test]
    fn text_and_validation_bounds() {
        let initial = State::default();
        assert_eq!(event(initial, 1, 0, 499, u32::MAX).amount, 1);
        assert_eq!(event(initial, 1, 0, 500, 1).amount, 0);
        assert_eq!(event(initial, 1, 0, u32::MAX, 1).amount, 0);
        assert_eq!(event(initial, 1, 0, 0, 7).amount, 7);
        assert!(valid(2, 255, 25, 199));
        assert!(valid(1, 1, 0, 100));
        assert!(!valid(0, 1, 25, 100));
        assert!(!valid(1, 0, 25, 100));
        assert!(!valid(1, 1, 26, 100));
        assert!(!valid(1, 1, 25, 99));
        assert!(!valid(1, 1, 25, 200));
    }
}
