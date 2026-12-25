//! Runs the driver against a pretend panel, on the host.

use epd5in65f::{Bus, Color, Drive, Error, Frame, HEIGHT, Panel, WIDTH, pattern};

/// Records what the driver does. BUSY behaves like the real panel's, unless
/// `fault` says otherwise.
#[derive(Default)]
struct Fake {
    log: Vec<String>,
    now: u64,
    /// BUSY is low until this time.
    busy_until: u64,
    off: bool,
    fault: Option<Error>,
}

const REFRESH_MS: u64 = 30_000;

impl Bus for Fake {
    fn command(&mut self, command: u8) {
        self.log.push(format!("C {command:02x}"));
        match command {
            0x04 => {
                self.off = false;
                self.busy_until = self.now
                    + if self.fault == Some(Error::PowerOn) {
                        u64::MAX / 2
                    } else {
                        100
                    };
            }
            0x12 if self.fault == Some(Error::RefreshNotStarted) => {}
            0x12 if self.fault == Some(Error::RefreshNotFinished) => self.busy_until = u64::MAX,
            0x12 => self.busy_until = self.now + REFRESH_MS,
            0x02 if self.fault != Some(Error::PowerOff) => self.off = true,
            _ => {}
        }
    }

    fn data(&mut self, data: &[u8]) {
        if data.len() > 1 && data.iter().all(|b| *b == data[0]) {
            self.log.push(format!("F {:02x} {}", data[0], data.len()));
        } else {
            self.log.extend(data.iter().map(|b| format!("D {b:02x}")));
        }
    }

    fn reset(&mut self, high: bool) {
        self.log.push(format!("R {}", high as u8));
        if self.fault == Some(Error::NotReady) {
            self.busy_until = u64::MAX;
        }
    }

    fn busy_is_high(&mut self) -> bool {
        !self.off && self.now >= self.busy_until
    }

    fn delay_ms(&mut self, ms: u32) {
        self.now += u64::from(ms);
    }

    fn now_ms(&mut self) -> u64 {
        self.now
    }
}

fn frame() -> Box<Frame> {
    let mut f = Box::new(Frame::new());
    f.fill(Color::White);
    f
}

#[test]
fn sends_what_waveshares_driver_sends() {
    let mut panel = Panel::new(Fake::default());
    panel.init(Drive::NORMAL).unwrap();
    let r = panel.show(&frame()).unwrap();
    panel.sleep();

    // The waits are checked by the tests below; the bytes are checked here.
    let want: Vec<&str> = include_str!("waveshare.trace")
        .lines()
        .filter(|l| !l.starts_with('B'))
        .collect();
    assert_eq!(panel.bus().log, want);
    assert!((REFRESH_MS..REFRESH_MS + 100).contains(&u64::from(r.refresh_ms)));
}

#[test]
fn reports_each_fault_and_never_hangs() {
    for fault in [
        Error::NotReady,
        Error::PowerOn,
        Error::RefreshNotStarted,
        Error::RefreshNotFinished,
        Error::PowerOff,
    ] {
        let mut panel = Panel::new(Fake {
            fault: Some(fault),
            ..Fake::default()
        });
        let got = panel
            .init(Drive::NORMAL)
            .and_then(|()| panel.show(&frame()).map(drop));
        assert_eq!(got, Err(fault));
        assert!(panel.bus().now < 180_000);
    }
}

#[test]
fn packs_the_left_pixel_in_the_high_half() {
    let mut f = frame();
    f.set(0, 0, Color::Orange);
    f.set(1, 0, Color::Blue);
    f.set(WIDTH - 1, HEIGHT - 1, Color::Red);
    f.set(WIDTH, 0, Color::Red); // off the edge, ignored
    assert_eq!(f.bytes()[0], 0x63);
    assert_eq!(f.bytes()[1], 0x11);
    assert_eq!(*f.bytes().last().unwrap(), 0x14);
    assert_eq!(f.bytes()[WIDTH / 2], 0x11);
}

#[test]
fn test_card_has_every_colour_in_its_bar() {
    for shift in 0..7 {
        let mut f = frame();
        pattern::test_card(&mut f, shift, "footer");
        for (i, color) in (0..7).map(|i| (i, pattern::bar_color(i, shift))) {
            let (x0, x1) = (pattern::bar_x(i) as usize, pattern::bar_x(i + 1) as usize);
            for x in x0.max(2)..x1.min(WIDTH - 2) {
                assert_eq!(f.code(x, 100), color as u8, "bar {} at x {x}", color.name());
            }
        }
        for (x, y) in [
            (0, 0),
            (WIDTH - 1, 0),
            (0, HEIGHT - 1),
            (WIDTH - 1, HEIGHT - 1),
        ] {
            assert_eq!(f.code(x, y), Color::Black as u8);
        }
    }
}

#[test]
fn encodes_the_temperature_offset() {
    for (offset, want) in [
        (0, "D 00"),
        (-8, "D 08"),
        (-1, "D 0f"),
        (7, "D 07"),
        (-20, "D 08"),
    ] {
        let mut panel = Panel::new(Fake::default());
        panel
            .init(Drive {
                offset,
                ..Drive::NORMAL
            })
            .unwrap();
        let log = &panel.bus().log;
        let at = log.iter().position(|l| l == "C 41").unwrap();
        assert_eq!(log[at + 1], want);
    }
}

#[test]
fn longer_drives_change_only_their_own_registers() {
    let log = |drive| {
        let mut panel = Panel::new(Fake::default());
        panel.init(drive).unwrap();
        panel.bus().log.clone()
    };
    let normal = log(Drive::NORMAL);

    let slow = log(Drive {
        frame_rate: Drive::RATE_17_HZ,
        ..Drive::NORMAL
    });
    let at = normal.iter().position(|l| l == "C 30").unwrap() + 1;
    assert_eq!((normal[at].as_str(), slow[at].as_str()), ("D 3c", "D 27"));
    assert_eq!(normal.len(), slow.len());
    assert!((0..normal.len()).all(|i| i == at || normal[i] == slow[i]));

    let forced = log(Drive {
        forced_temperature: Some(25),
        ..Drive::NORMAL
    });
    assert_eq!(forced[..normal.len()], normal[..]);
    assert_eq!(forced[normal.len()..], ["C e0", "D 02", "C e5", "D 19"]);
}
