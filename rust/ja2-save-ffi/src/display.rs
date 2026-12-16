use core::ffi::c_void;
use ja2_core::message_display::{self, Abort, Host, Rect};

// SETUP liefert den Startindex in Bit 0 bis 7 und die Schrifthöhe ab Bit 8.
// BOUNDS liefert die Zeilengrenze in den unteren 32 Bit. Nur wenn noch
// Zeilen darstellbar sind, folgt ab Bit 32 der Endindex.
// COLOR meldet einen 16-Bit-Farbwert oder EMPTY. Andere Aktionen quittieren mit 0.
pub const JA2_DISPLAY_CLIP: u8 = 1;
pub const JA2_DISPLAY_SETUP: u8 = 2;
pub const JA2_DISPLAY_BOUNDS: u8 = 3;
pub const JA2_DISPLAY_COLOR: u8 = 4;
pub const JA2_DISPLAY_DRAW: u8 = 5;
pub const JA2_DISPLAY_RESET: u8 = 6;
pub const JA2_DISPLAY_EMPTY: u64 = 65_536;
pub const JA2_DISPLAY_ERROR: u64 = 0xffff_ffff_ffff_ffff;

#[repr(C)]
pub struct Ja2DisplayHost {
    pub context: *mut c_void,
    pub event: Option<unsafe extern "C" fn(*mut c_void, u8, i32, i32, i32, i32) -> u64>,
}

struct CallbackHost {
    context: *mut c_void,
    event: unsafe extern "C" fn(*mut c_void, u8, i32, i32, i32, i32) -> u64,
}

impl CallbackHost {
    fn call(&mut self, action: u8, [a, b, c, d]: [i32; 4]) -> Result<u64, Abort> {
        // SAFETY: Der Export bindet Callback und Kontext für diesen synchronen Aufruf.
        let reply = unsafe { (self.event)(self.context, action, a, b, c, d) };
        if reply == JA2_DISPLAY_ERROR {
            Err(Abort)
        } else {
            Ok(reply)
        }
    }

    fn ack(&mut self, action: u8, args: [i32; 4]) -> Result<(), Abort> {
        if self.call(action, args)? == 0 {
            Ok(())
        } else {
            Err(Abort)
        }
    }

    fn rect(&mut self, action: u8, r: Rect) -> Result<(), Abort> {
        self.ack(action, [r.left, r.top, r.right, r.bottom])
    }
}

impl Host for CallbackHost {
    fn clip(&mut self, rect: Rect) -> Result<(), Abort> {
        self.rect(JA2_DISPLAY_CLIP, rect)
    }

    fn setup_font(&mut self) -> Result<(u8, u16), Abort> {
        let reply = self.call(JA2_DISPLAY_SETUP, [0; 4])?;
        if reply >> 24 != 0 {
            return Err(Abort);
        }
        Ok((reply as u8, (reply >> 8) as u16))
    }

    fn bounds(&mut self, printed: u8) -> Result<(i32, u8), Abort> {
        let reply = self.call(JA2_DISPLAY_BOUNDS, [i32::from(printed), 0, 0, 0])?;
        let limit = reply as u32 as i32;
        let end = (reply >> 32) as u8;
        if reply >> 40 != 0 || (i32::from(printed) >= limit && end != 0) {
            return Err(Abort);
        }
        Ok((limit, end))
    }

    fn color(&mut self, index: u8) -> Result<Option<u16>, Abort> {
        match self.call(JA2_DISPLAY_COLOR, [i32::from(index), 0, 0, 0])? {
            JA2_DISPLAY_EMPTY => Ok(None),
            reply => u16::try_from(reply).map(Some).map_err(|_| Abort),
        }
    }

    fn draw(&mut self, index: u8, x: i32, y: i32, color: u8) -> Result<(), Abort> {
        self.ack(JA2_DISPLAY_DRAW, [i32::from(index), x, y, i32::from(color)])
    }

    fn reset_clip(&mut self, rect: Rect) -> Result<(), Abort> {
        self.rect(JA2_DISPLAY_RESET, rect)
    }
}

/// Liefert den 8-Bit-Zeilenzähler plus eins, bei ungültigem Host oder Abbruch null.
///
/// # Safety
/// `event` muss `None` oder ein gültiger Funktionszeiger mit der angegebenen
/// C-ABI sein. Sind Callback und Kontext vorhanden, muss der Kontext für alle
/// synchronen Aufrufe bis zur Rückkehr die Gültigkeits- und Aliasinganforderungen
/// des Callbacks erfüllen. Der Callback darf den Kontext nicht entweichen lassen
/// und nicht über die ABI-Grenze abwickeln, auch nicht per C++-Exception.
/// Rust reicht den Kontext synchron durch und dereferenziert ihn nie.
#[no_mangle]
pub unsafe extern "C" fn ja2_save_message_display(
    width: u16,
    height: u16,
    interface_width: i32,
    wide: u8,
    host: Ja2DisplayHost,
) -> u16 {
    let Some(event) = host.event else {
        return 0;
    };
    if host.context.is_null() {
        return 0;
    }
    let mut adapter = CallbackHost {
        context: host.context,
        event,
    };
    match message_display::display(width, height, interface_width, wide != 0, &mut adapter) {
        Ok(printed) => u16::from(printed) + 1,
        Err(Abort) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Step = (u8, [i32; 4], u64);

    const NORMAL: [Step; 7] = [
        (JA2_DISPLAY_CLIP, [17, 366, 310, 467], 0),
        (JA2_DISPLAY_SETUP, [0; 4], (12 << 8) | 255),
        (JA2_DISPLAY_BOUNDS, [0; 4], 9),
        (JA2_DISPLAY_COLOR, [255, 0, 0, 0], 0xabcd),
        (JA2_DISPLAY_DRAW, [255, 20, 377, 0xcd], 0),
        (JA2_DISPLAY_BOUNDS, [1, 0, 0, 0], 9),
        (JA2_DISPLAY_RESET, [0, 0, 640, 480], 0),
    ];

    struct Script<'a> {
        steps: &'a [Step],
        calls: usize,
        mismatch: bool,
    }

    unsafe extern "C" fn scripted(
        context: *mut c_void,
        action: u8,
        a: i32,
        b: i32,
        c: i32,
        d: i32,
    ) -> u64 {
        // SAFETY: run übergibt seinen lebenden, exklusiven Script-Kontext.
        let script = unsafe { &mut *context.cast::<Script<'_>>() };
        let step = script.steps.get(script.calls).copied();
        script.calls += 1;
        match step {
            Some((op, args, reply)) if (op, args) == (action, [a, b, c, d]) => reply,
            _ => {
                script.mismatch = true;
                JA2_DISPLAY_ERROR
            }
        }
    }

    fn run(steps: &[Step]) -> (u16, usize, bool) {
        let mut script = Script {
            steps,
            calls: 0,
            mismatch: false,
        };
        let host = Ja2DisplayHost {
            context: core::ptr::addr_of_mut!(script).cast(),
            event: Some(scripted),
        };
        // SAFETY: Der Script-Kontext bleibt exklusiv und lebt bis zur Rückkehr.
        let result = unsafe { ja2_save_message_display(640, 480, 640, 0, host) };
        (result, script.calls, script.mismatch)
    }

    #[test]
    fn callback_vertrag_und_rueckgabewert() {
        assert_eq!(run(&NORMAL), (2, NORMAL.len(), false));

        let empty = [
            NORMAL[0],
            NORMAL[1],
            NORMAL[2],
            (JA2_DISPLAY_COLOR, [255, 0, 0, 0], JA2_DISPLAY_EMPTY),
            NORMAL[6],
        ];
        assert_eq!(run(&empty), (1, empty.len(), false));

        let signed_limit = [
            NORMAL[0],
            NORMAL[1],
            (JA2_DISPLAY_BOUNDS, [0; 4], u64::from(i32::MIN as u32)),
            NORMAL[6],
        ];
        assert_eq!(run(&signed_limit), (1, signed_limit.len(), false));
    }

    #[test]
    fn fehler_beendet_sofort_jede_aktion() {
        for i in 0..NORMAL.len() {
            let mut steps = NORMAL;
            steps[i].2 = JA2_DISPLAY_ERROR;
            assert_eq!(run(&steps), (0, i + 1, false));
        }
    }

    #[test]
    fn ungueltige_antworten() {
        for (i, reply) in [
            (0, 1),
            (1, 1 << 24),
            (2, 1 << 40),
            (2, 1 << 32),
            (3, JA2_DISPLAY_EMPTY + 1),
            (4, 1),
            (6, 1),
        ] {
            let mut steps = NORMAL;
            steps[i].2 = reply;
            assert_eq!(run(&steps), (0, i + 1, false));
        }
    }

    #[test]
    fn ungueltiger_host() {
        unsafe extern "C" fn never(_: *mut c_void, _: u8, _: i32, _: i32, _: i32, _: i32) -> u64 {
            std::process::abort()
        }

        let mut token = 0u8;
        for host in [
            Ja2DisplayHost {
                context: core::ptr::addr_of_mut!(token).cast(),
                event: None,
            },
            Ja2DisplayHost {
                context: core::ptr::null_mut(),
                event: Some(never),
            },
        ] {
            // SAFETY: Beide Hosts werden vor dem ersten Callback abgewiesen.
            assert_eq!(
                unsafe { ja2_save_message_display(640, 480, 640, 0, host) },
                0
            );
        }
    }
}
