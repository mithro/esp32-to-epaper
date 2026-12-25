//! Test firmware for a Waveshare 5.65inch e-Paper Module (F) on an ESP32-C3 SuperMini.
//!
//! It checks the BUSY wire, draws one test picture, puts the panel to sleep and
//! then only reports. It never refreshes by itself again: Waveshare asks for at
//! least 180 s between refreshes and for the panel not to be left powered.
//!
//! - Log: the board's own USB port. The result repeats every 10 s, so it can be
//!   read by connecting at any time.
//! - BOOT button: draws the next picture (all white, then the test picture
//!   again), no sooner than 180 s after the last refresh.
//! - Blue LED: on while drawing, a short blink every 2 s when all is well, fast
//!   blinking after a fault.
#![no_std]
#![no_main]

use embedded_hal::spi::SpiBus;
use epd5in65f::{Bus, Color, Error, Frame, Panel, Refresh, pattern};
use esp_backtrace as _;
use esp_hal::{
    Blocking,
    clock::CpuClock,
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
    rtc_cntl::SocResetReason,
    spi::{
        Mode,
        master::{Config as SpiConfig, Spi},
    },
    time::{Instant, Rate},
};
use log::{error, info, warn};
use static_cell::ConstStaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

const VERSION: &str = concat!("esp32-to-epaper ", env!("CARGO_PKG_VERSION"));
const MIN_REFRESH_GAP_MS: u64 = 180_000;
const REPORT_EVERY_MS: u64 = 10_000;

struct Board {
    spi: Spi<'static, Blocking>,
    cs: Output<'static>,
    dc: Output<'static>,
    rst: Output<'static>,
    busy: Input<'static>,
}

impl Board {
    fn send(&mut self, data_mode: bool, bytes: &[u8]) {
        self.dc
            .set_level(if data_mode { Level::High } else { Level::Low });
        self.cs.set_low();
        // Only a bad length can fail here, and that would be a bug.
        self.spi
            .write(bytes)
            .and_then(|()| self.spi.flush())
            .expect("SPI write");
        self.cs.set_high();
    }

    /// Whether something holds BUSY at a level against this chip's own weak
    /// pull resistors. A loose wire just follows them.
    fn busy_is_driven(&mut self) -> bool {
        let mut read = |pull| {
            self.busy
                .apply_config(&InputConfig::default().with_pull(pull));
            Delay::new().delay_millis(5);
            self.busy.is_high()
        };
        let (up, down) = (read(Pull::Up), read(Pull::Down));
        self.busy
            .apply_config(&InputConfig::default().with_pull(Pull::None));
        up == down
    }
}

impl Bus for Board {
    fn command(&mut self, command: u8) {
        self.send(false, &[command]);
    }

    fn data(&mut self, data: &[u8]) {
        self.send(true, data);
    }

    fn reset(&mut self, high: bool) {
        self.rst
            .set_level(if high { Level::High } else { Level::Low });
    }

    fn busy_is_high(&mut self) -> bool {
        self.busy.is_high()
    }

    fn delay_ms(&mut self, ms: u32) {
        Delay::new().delay_millis(ms);
    }

    fn now_ms(&mut self) -> u64 {
        now_ms()
    }
}

fn now_ms() -> u64 {
    Instant::now().duration_since_epoch().as_millis()
}

#[derive(Clone, Copy)]
enum Outcome {
    /// Nothing drawn since this start.
    Held,
    BusyNotDriven,
    Failed(Error),
    Drawn(&'static str, Refresh),
}

impl Outcome {
    fn report(self) {
        match self {
            Outcome::Held => warn!(
                "RESULT: nothing drawn, because the last restart was a fault. Press BOOT to draw."
            ),
            Outcome::BusyNotDriven => error!(
                "RESULT: FAIL. Nothing is driving BUSY. Check BUSY (purple, GPIO 10), VCC (grey) and GND (brown), then press BOOT."
            ),
            Outcome::Failed(e) => error!("RESULT: FAIL, {e:?}. {} Then press BOOT.", e.hint()),
            Outcome::Drawn(what, r) => info!(
                "RESULT: OK. Drew the {what} (sent in {} ms, refreshed in {} ms) and put the panel to sleep.",
                r.transfer_ms, r.refresh_ms
            ),
        }
    }

    fn is_fault(self) -> bool {
        matches!(self, Outcome::BusyNotDriven | Outcome::Failed(_))
    }
}

/// True after a restart that a weak supply or a crash caused. Drawing again
/// then could refresh the panel over and over.
fn restarted_by_fault() -> bool {
    use SocResetReason::*;
    let reason = esp_hal::system::reset_reason();
    info!("Restart reason: {reason:?}");
    // esptool and espflash restart this chip through its RTC watchdog, which this
    // firmware never uses, so those count as an ordinary start.
    !matches!(
        reason,
        Some(ChipPowerOn | CoreUsbUart | CoreUsbJtag | CoreRtcWdt | Cpu0RtcWdt | SysRtcWdt)
    )
}

fn draw(panel: &mut Panel<Board>, frame: &Frame, what: &'static str) -> Outcome {
    panel.bus().reset(true);
    if !panel.bus().busy_is_driven() {
        return Outcome::BusyNotDriven;
    }
    info!("Drawing the {what}. The panel flashes through its colours for about 35 s.");
    match panel.init().and_then(|()| panel.show(frame)) {
        Ok(refresh) => {
            panel.sleep();
            Outcome::Drawn(what, refresh)
        }
        Err(e) => {
            panel.abort();
            panel.sleep();
            Outcome::Failed(e)
        }
    }
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_log::init_usb!(p);

    // Same pins as docs/images/wiring-esp32-c3-supermini.svg.
    let out = OutputConfig::default();
    let board = Board {
        spi: Spi::new(
            p.SPI2,
            SpiConfig::default()
                .with_frequency(Rate::from_mhz(2))
                .with_mode(Mode::_0),
        )
        .expect("SPI settings")
        .with_mosi(p.GPIO3)
        .with_sck(p.GPIO4),
        cs: Output::new(p.GPIO5, Level::High, out),
        dc: Output::new(p.GPIO6, Level::Low, out),
        rst: Output::new(p.GPIO7, Level::High, out),
        busy: Input::new(p.GPIO10, InputConfig::default()),
    };
    let mut led = Output::new(p.GPIO8, Level::High, out); // on when low
    let button = Input::new(p.GPIO9, InputConfig::default().with_pull(Pull::Up));
    let mut panel = Panel::new(board);

    // Time for a computer to open the USB port, so the log starts at the top.
    Delay::new().delay_millis(3_000);
    info!("{VERSION}: Waveshare 5.65inch e-Paper Module (F) test");
    info!("Pins: DIN 3, CLK 4, CS 5, DC 6, RST 7, BUSY 10");

    // Too big for the stack.
    static FRAME: ConstStaticCell<Frame> = ConstStaticCell::new(Frame::new());
    let frame = FRAME.take();

    let mut show_card = true;
    let mut last_refresh = None;
    let mut outcome = Outcome::Held;
    let mut wanted = !restarted_by_fault();
    let mut next_report = 0;

    loop {
        let now = now_ms();

        if button.is_low() && !wanted {
            info!("BOOT pressed: drawing the next picture.");
            wanted = true;
        }

        let ready_at = last_refresh.map_or(0, |t| t + MIN_REFRESH_GAP_MS);
        if wanted && now >= ready_at {
            wanted = false;
            led.set_low();
            let what = if show_card {
                "test picture"
            } else {
                "white picture"
            };
            if show_card {
                pattern::test_card(frame, VERSION);
            } else {
                frame.fill(Color::White);
            }
            outcome = draw(&mut panel, frame, what);
            led.set_high();
            match outcome {
                Outcome::Drawn(..) => {
                    show_card = !show_card;
                    last_refresh = Some(now_ms());
                }
                // The panel may have started a refresh, so keep the gap.
                Outcome::Failed(Error::RefreshNotFinished | Error::PowerOff) => {
                    last_refresh = Some(now_ms())
                }
                _ => {}
            }
            next_report = 0;
        }

        if now >= next_report {
            outcome.report();
            if wanted {
                info!(
                    "Next picture in {} s: the panel needs 180 s between refreshes.",
                    (ready_at - now) / 1_000
                );
            }
            next_report = now_ms() + REPORT_EVERY_MS;
        }

        let lit = if outcome.is_fault() {
            now % 250 < 125
        } else {
            now % 2_000 < 60
        };
        led.set_level(if lit { Level::Low } else { Level::High });
        Delay::new().delay_millis(20);
    }
}
