//! Auswahl und Reihenfolge der Schattentabellen für Geländeoberflächen.

#[derive(Clone, Copy)]
pub enum Kind {
    Build,
    Destroy,
}

#[derive(Clone, Copy)]
pub struct Light {
    pub marker: bool,
    pub current: [u8; 3],
    pub previous: [u8; 3],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Missing,
    Unchanged,
    New,
    Editor,
}

pub struct Probe {
    pub limit: u32,
    pub surface: Surface,
}

// Bei einem Fehler endet der Durchlauf sofort.
pub trait Host {
    fn light(&mut self) -> Option<Light>;
    fn set_force(&mut self, force: bool) -> Option<bool>;
    fn mark_all(&mut self) -> Option<()>;
    fn probe(&mut self, index: u32) -> Option<Probe>;
    fn name(&mut self, index: u32) -> Option<[u8; 32]>;
    fn count(&mut self, index: u32) -> Option<u32>;
    fn progress(&mut self, index: u32, percent: u32) -> Option<()>;
    fn create(&mut self, index: u32, force: bool) -> Option<()>;
    fn destroy(&mut self, index: u32) -> Option<()>;
}

fn grass2(name: &[u8; 32]) -> Option<bool> {
    let mut parts = name.splitn(2, |&byte| byte == 0);
    let path = parts.next()?;
    if parts.next()?.iter().any(|&byte| byte != 0) {
        return None;
    }
    // Nur der umgekehrte Schrägstrich trennt Pfadteile. Der erste Punkt kürzt den Rest.
    let leaf = path.rsplit(|&byte| byte == b'\\').next()?;
    let root = leaf.split(|&byte| byte == b'.').next()?;
    Some(root == b"grass2")
}

pub fn run(host: &mut impl Host, kind: Kind, capacity: u32) -> Option<()> {
    if capacity == 0 {
        return None;
    }
    if let Kind::Build = kind {
        let light = host.light()?;
        let force = if light.current == [0; 3] {
            light.marker
        } else {
            light.current != light.previous
        };
        if host.set_force(force)? {
            host.mark_all()?;
        }
    }

    let mut index = 0;
    loop {
        let Probe { limit, surface } = host.probe(index)?;
        if index >= limit {
            return (surface == Surface::Missing).then_some(());
        }
        if index >= capacity {
            return None;
        }
        if matches!(surface, Surface::New | Surface::Editor) {
            match kind {
                Kind::Build => {
                    let force = grass2(&host.name(index)?)?;
                    let divisor = host.count(index)?;
                    let percent = index.wrapping_mul(100).checked_div(divisor)?;
                    host.progress(index, percent)?;
                    host.create(index, force)?;
                }
                Kind::Destroy => host.destroy(index)?,
            }
        }
        // index < limit garantiert, dass die Erhöhung nicht überläuft.
        index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Event {
        Light,
        Force(bool),
        Mark,
        Probe(u32),
        Name(u32),
        Count(u32),
        Progress(u32, u32),
        Create(u32, bool),
        Destroy(u32),
    }

    #[derive(Clone, Copy)]
    enum Reply {
        Light(Light),
        Text(bool),
        Slot(u32, Surface),
        Name([u8; 32]),
        Count(u32),
        Done,
    }

    struct Script<'a>(&'a [(Event, Option<Reply>)]);

    impl Script<'_> {
        fn take(&mut self, event: Event) -> Option<Reply> {
            assert_eq!(self.0.first().map(|step| step.0), Some(event));
            let ((_, reply), rest) = self.0.split_first()?;
            self.0 = rest;
            *reply
        }
    }

    impl Host for Script<'_> {
        fn light(&mut self) -> Option<Light> {
            match self.take(Event::Light)? {
                Reply::Light(v) => Some(v),
                _ => None,
            }
        }
        fn set_force(&mut self, force: bool) -> Option<bool> {
            match self.take(Event::Force(force))? {
                Reply::Text(v) => Some(v),
                _ => None,
            }
        }
        fn mark_all(&mut self) -> Option<()> {
            matches!(self.take(Event::Mark), Some(Reply::Done)).then_some(())
        }
        fn probe(&mut self, index: u32) -> Option<Probe> {
            match self.take(Event::Probe(index))? {
                Reply::Slot(limit, surface) => Some(Probe { limit, surface }),
                _ => None,
            }
        }
        fn name(&mut self, index: u32) -> Option<[u8; 32]> {
            match self.take(Event::Name(index))? {
                Reply::Name(v) => Some(v),
                _ => None,
            }
        }
        fn count(&mut self, index: u32) -> Option<u32> {
            match self.take(Event::Count(index))? {
                Reply::Count(v) => Some(v),
                _ => None,
            }
        }
        fn progress(&mut self, index: u32, percent: u32) -> Option<()> {
            matches!(
                self.take(Event::Progress(index, percent)),
                Some(Reply::Done)
            )
            .then_some(())
        }
        fn create(&mut self, index: u32, force: bool) -> Option<()> {
            matches!(self.take(Event::Create(index, force)), Some(Reply::Done)).then_some(())
        }
        fn destroy(&mut self, index: u32) -> Option<()> {
            matches!(self.take(Event::Destroy(index)), Some(Reply::Done)).then_some(())
        }
    }

    fn field(raw: &[u8]) -> [u8; 32] {
        let mut name = [0; 32];
        if let Some(prefix) = name.get_mut(..raw.len()) {
            prefix.copy_from_slice(raw);
        }
        name
    }

    fn check(kind: Kind, capacity: u32, steps: &[(Event, Option<Reply>)], ok: bool) {
        let mut script = Script(steps);
        assert_eq!(run(&mut script, kind, capacity).is_some(), ok);
        assert!(script.0.is_empty());
    }

    #[test]
    fn namen() {
        for (raw, expected) in [
            (&b"\xff.alt\\grass2.sti.more"[..], Some(true)),
            (&b"grass2"[..], Some(true)),
            (&b"Grass2.sti"[..], Some(false)),
            (&b"a/grass2.sti"[..], Some(false)),
            (&b"grass2\0x"[..], None),
        ] {
            assert_eq!(grass2(&field(raw)), expected);
        }
        assert_eq!(grass2(&[b'x'; 32]), None);
    }

    #[test]
    fn aufbauverlauf_mit_editor_und_live_divisor() {
        use Event::*;
        use Surface::{Editor, Missing};
        check(
            Kind::Build,
            2,
            &[
                (
                    Light,
                    Some(Reply::Light(super::Light {
                        marker: true,
                        current: [1, 2, 3],
                        previous: [1, 2, 3],
                    })),
                ),
                (Force(false), Some(Reply::Text(true))),
                (Mark, Some(Reply::Done)),
                (Probe(0), Some(Reply::Slot(9, Missing))),
                (Probe(1), Some(Reply::Slot(2, Editor))),
                (Name(1), Some(Reply::Name(field(b"tiles\\grass2.sti")))),
                (Count(1), Some(Reply::Count(3))),
                (Progress(1, 33), Some(Reply::Done)),
                (Create(1, true), Some(Reply::Done)),
                (Probe(2), Some(Reply::Slot(2, Missing))),
            ],
            true,
        );
    }

    #[test]
    fn abbau_mit_dynamischer_schranke() {
        use Event::{Destroy, Probe};
        use Surface::{Editor, Missing, Unchanged};
        check(
            Kind::Destroy,
            1,
            &[
                (Probe(0), Some(Reply::Slot(2, Editor))),
                (Destroy(0), Some(Reply::Done)),
                (Probe(1), Some(Reply::Slot(1, Missing))),
            ],
            true,
        );
        check(
            Kind::Destroy,
            1,
            &[
                (Probe(0), Some(Reply::Slot(2, Unchanged))),
                (Probe(1), Some(Reply::Slot(2, Missing))),
            ],
            false,
        );
        check(Kind::Destroy, 0, &[], false);
    }

    #[test]
    fn abbruch_beim_aufbau() {
        use Event::*;
        for divisor in [0, 1] {
            let steps = [
                (
                    Light,
                    Some(Reply::Light(super::Light {
                        marker: true,
                        current: [0; 3],
                        previous: [1; 3],
                    })),
                ),
                (Force(true), Some(Reply::Text(false))),
                (Probe(0), Some(Reply::Slot(1, Surface::New))),
                (Name(0), Some(Reply::Name(field(b"stone.sti")))),
                (Count(0), Some(Reply::Count(divisor))),
                (Progress(0, 0), None),
            ];
            check(
                Kind::Build,
                1,
                &steps[..5 + usize::from(divisor != 0)],
                false,
            );
        }
    }
}
