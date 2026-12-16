#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    In,
    Out,
}

pub struct Request {
    pub direction: Direction,
    pub value: i8,
    pub delay: u8,
}

pub fn request(direction: Direction, requested: bool) -> Option<Request> {
    requested.then_some(Request {
        direction,
        value: 35,
        delay: 5,
    })
}

#[derive(Debug, Default, Eq, PartialEq)]
pub struct Callback {
    pub consume: bool,
    pub invoke: bool,
    pub clear: bool,
    pub success: bool,
}

pub fn callback(direction: Direction, done: bool, hook: bool) -> Callback {
    if !done {
        return Callback::default();
    }

    let clear = hook || direction == Direction::In;
    Callback {
        consume: true,
        invoke: hook,
        clear,
        success: clear,
    }
}

pub struct Setup {
    pub limit: i16,
    pub shown: i16,
    pub prepare: bool,
}

pub fn setup(direction: Direction) -> Setup {
    let (limit, prepare) = match direction {
        Direction::In => (8, true),
        Direction::Out => (10, false),
    };
    Setup {
        limit,
        shown: -1,
        prepare,
    }
}

pub fn due(now: u32, base: u32, delay: u32) -> bool {
    now.wrapping_sub(base) > delay
}

#[derive(Debug, Eq, PartialEq)]
pub struct Step {
    pub count: i16,
    pub finish: bool,
    pub black: bool,
}

pub fn step(count: i16, limit: i16, direction: Option<Direction>) -> Step {
    let count = count.wrapping_add(1);
    let finish = count > limit;
    Step {
        count,
        finish,
        black: finish && direction == Some(Direction::Out),
    }
}

pub enum ShadeCheck {
    NewFrame { shown: i16 },
    Pass(i32),
}

pub fn shade(count: i16, limit: i16, check: ShadeCheck) -> bool {
    match check {
        ShadeCheck::NewFrame { shown } => shown != count,
        ShadeCheck::Pass(pass) => (0..(i32::from(limit) - i32::from(count))).contains(&pass),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_asymmetry() {
        for direction in [Direction::In, Direction::Out] {
            for hook in [false, true] {
                assert_eq!(callback(direction, false, hook), Callback::default());
                let clear = hook || direction == Direction::In;
                assert_eq!(
                    callback(direction, true, hook),
                    Callback {
                        consume: true,
                        invoke: hook,
                        clear,
                        success: clear,
                    }
                );
            }
        }
    }

    #[test]
    fn delay_and_clock_wrap() {
        let base = u32::MAX - 2;
        assert!(!due(base, base, 5));
        assert!(!due(2, base, 5));
        assert!(due(3, base, 5));
        assert!(due(4, base, 5));
        assert!(!due(base, base, 0));
        assert!(due(base + 1, base, 0));
        assert!(!due(0, 1, u32::MAX));
    }

    #[test]
    fn signed_step_and_shade_bounds() {
        assert_eq!(
            step(i16::MAX, 0, Some(Direction::Out)),
            Step {
                count: i16::MIN,
                finish: false,
                black: false,
            }
        );
        assert!(!step(-2, -1, Some(Direction::Out)).finish);
        assert!(step(-1, -1, Some(Direction::Out)).black);
        let other = step(0, 0, None);
        assert!(other.finish);
        assert!(!other.black);

        assert!(shade(i16::MIN, i16::MAX, ShadeCheck::Pass(65_534)));
        assert!(!shade(i16::MIN, i16::MAX, ShadeCheck::Pass(65_535)));
        assert!(!shade(i16::MIN, i16::MAX, ShadeCheck::Pass(-2)));
        assert!(!shade(i16::MAX, i16::MIN, ShadeCheck::Pass(0)));
        assert!(shade(9, 8, ShadeCheck::NewFrame { shown: 8 }));
        assert!(!shade(9, 8, ShadeCheck::NewFrame { shown: 9 }));
    }

    #[test]
    fn real_fade_sequence() {
        for (direction, frames, shadows, black) in [
            (Direction::In, 9, 36, false),
            (Direction::Out, 11, 11, true),
        ] {
            let Setup {
                limit, mut shown, ..
            } = setup(direction);
            let mut count = 0;
            let mut total_shadows = 0;
            let base = 100;

            for frame in 1..=frames {
                let now = base + 5 + frame;
                assert!(due(now, base, 5));
                assert!(shade(count, limit, ShadeCheck::NewFrame { shown }));
                match direction {
                    Direction::In => {
                        let mut pass = 0;
                        while shade(count, limit, ShadeCheck::Pass(pass)) {
                            pass += 1;
                        }
                        total_shadows += pass;
                    }
                    Direction::Out => total_shadows += 1,
                }
                shown = count;
                assert!(!shade(count, limit, ShadeCheck::NewFrame { shown }));

                let next = step(count, limit, Some(direction));
                assert_eq!(next.finish, frame == frames);
                assert_eq!(next.black, frame == frames && black);
                count = next.count;
            }

            assert_eq!(u32::try_from(count), Ok(frames));
            assert_eq!(total_shadows, shadows);
        }
    }
}
