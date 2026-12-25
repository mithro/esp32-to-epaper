//! Test firmware for a Waveshare 5.65inch e-Paper Module (F) on an ESP32-C3 SuperMini.
//!
//! It checks the BUSY wire, then draws one of three runs of pictures. The first
//! starts by itself and the BOOT button starts the next:
//!
//! 1. Full-length drive: the same picture six times with nothing in between. The
//!    first two try two ways to make the panel use a longer drive. The rest use
//!    the first way if that made the refresh longer, and otherwise the second.
//! 2. Same picture: five times in a row at the panel's normal drive.
//! 3. Clear and redraw: three times a clear and then the colours, with the bars
//!    elsewhere each time. One more picture tells the panel that it is 4 degrees C
//!    cooler than it measures.
//!
//! Waveshare asks for at least 180 s between refreshes and for the panel not to be
//! left powered, so it sleeps for that long between pictures. Then it only reports.
//!
//! - Log: the board's own USB port. The state repeats every 10 s, so it can be
//!   read by connecting at any time.
//! - BOOT button: starts the next run when one has finished, or the same one again
//!   after a fault.
//! - Blue LED: on while drawing, a short blink every 2 s when all is well, fast
//!   blinking after a fault.
#![no_std]
#![no_main]

use core::fmt::Write;

use embedded_hal::spi::SpiBus;
use epd5in65f::{Bus, Color, Drive, Error, Frame, Panel, Refresh, pattern};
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

/// One picture of the run.
#[derive(Clone, Copy)]
struct Step {
    name: &'static str,
    /// How far the colour bars are moved, or `None` for an all-white picture.
    bars: Option<usize>,
    /// `None` picks whichever longer drive worked earlier in the run.
    drive: Option<Drive>,
}

const fn clear(name: &'static str) -> Step {
    Step {
        name,
        bars: None,
        drive: Some(Drive::NORMAL),
    }
}

const fn card(name: &'static str, shift: usize, drive: Option<Drive>) -> Step {
    Step {
        name,
        bars: Some(shift),
        drive,
    }
}

/// 25 degrees C is the middle of the panel's 15 to 35 degree range.
const FORCED: Drive = Drive {
    forced_temperature: Some(25),
    ..Drive::NORMAL
};
const SLOW: Drive = Drive {
    frame_rate: Drive::RATE_17_HZ,
    ..Drive::NORMAL
};
const COOLER: Drive = Drive {
    offset: -8,
    ..Drive::NORMAL
};
/// A normal refresh took 11.4 s here, so anything past this is a longer drive.
const LONG_REFRESH_MS: u32 = 18_000;

/// The most pictures in a run.
const MAX_STEPS: usize = 7;

const RUNS: [&[Step]; 3] = [
    // One scene: the parts of the names after the comma only show in the log.
    &[
        card("full drive, forced to 25 C", 0, Some(FORCED)),
        card("full drive, 17 Hz frames", 0, Some(SLOW)),
        card("full drive, best way", 0, None),
        card("full drive, best way", 0, None),
        card("full drive, best way", 0, None),
        card("full drive, best way", 0, None),
    ],
    &[card("same picture, no clearing", 0, Some(Drive::NORMAL)); 5],
    &[
        clear("clear 1 of 3"),
        card("colours 1 of 3", 2, Some(Drive::NORMAL)),
        clear("clear 2 of 3"),
        card("colours 2 of 3", 4, Some(Drive::NORMAL)),
        clear("clear 3 of 3"),
        card("colours 3 of 3", 0, Some(Drive::NORMAL)),
        card("colours, driven as if 4 C cooler", 0, Some(COOLER)),
    ],
];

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
enum State {
    /// Nothing drawn since this start.
    Held,
    /// The next step to draw.
    Running(usize),
    Failed(usize, Fault),
    Done,
}

#[derive(Clone, Copy)]
enum Fault {
    BusyNotDriven,
    Panel(Error),
}

fn report(
    state: State,
    now: u64,
    ready_at: u64,
    run: &[Step],
    times: &[Option<Refresh>; MAX_STEPS],
) {
    match state {
        State::Held => {
            warn!(
                "RESULT: nothing drawn, because the last restart was a fault. Press BOOT to start."
            )
        }
        State::Running(n) => info!(
            "Step {} of {} ({}) starts in {} s.",
            n + 1,
            run.len(),
            run[n].name,
            ready_at.saturating_sub(now) / 1_000
        ),
        State::Failed(n, Fault::BusyNotDriven) => error!(
            "RESULT: FAIL at step {}. Nothing is driving BUSY. Check BUSY (purple, GPIO 10), VCC (grey) and GND (brown), then press BOOT.",
            n + 1
        ),
        State::Failed(n, Fault::Panel(e)) => {
            error!(
                "RESULT: FAIL at step {}, {e:?}. {} Then press BOOT.",
                n + 1,
                e.hint()
            )
        }
        State::Done => {
            info!(
                "RESULT: DONE, all {} pictures drawn. Refresh times:",
                run.len()
            );
            for (step, time) in run.iter().zip(times) {
                if let Some(t) = time {
                    info!("  {}: {} ms", step.name, t.refresh_ms);
                }
            }
        }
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

fn draw(
    panel: &mut Panel<Board>,
    frame: &mut Frame,
    step: Step,
    drive: Drive,
) -> Result<Refresh, Fault> {
    match step.bars {
        None => frame.fill(Color::White),
        Some(shift) => {
            let mut footer = Footer::default();
            // Only the part before a comma, so that pictures of the same scene are
            // the same in every pixel.
            let name = step.name.split(',').next().unwrap_or_default();
            let _ = write!(footer, "{VERSION}: {name}");
            pattern::test_card(frame, shift, footer.as_str());
        }
    }
    panel.bus().reset(true);
    if !panel.bus().busy_is_driven() {
        return Err(Fault::BusyNotDriven);
    }
    let result = panel.init(drive).and_then(|()| panel.show(frame));
    if result.is_err() {
        panel.abort();
    }
    panel.sleep();
    result.map_err(Fault::Panel)
}

/// Text for the bottom of a picture, at most 58 letters.
struct Footer {
    text: [u8; 58],
    len: usize,
}

impl Default for Footer {
    fn default() -> Self {
        Self {
            text: [0; 58],
            len: 0,
        }
    }
}

impl Footer {
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.text[..self.len]).unwrap_or("")
    }
}

impl Write for Footer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            *self.text.get_mut(self.len).ok_or(core::fmt::Error)? = b;
            self.len += 1;
        }
        Ok(())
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

    let mut times: [Option<Refresh>; MAX_STEPS] = [None; MAX_STEPS];
    let mut last_refresh = None;
    let mut next_report = 0;
    let mut state = if restarted_by_fault() {
        State::Held
    } else {
        State::Running(0)
    };

    let mut run_index = 0;
    let mut run = RUNS[run_index];

    loop {
        let now = now_ms();
        let ready_at = last_refresh.map_or(0, |t| t + MIN_REFRESH_GAP_MS);

        if button.is_low() && !matches!(state, State::Running(_)) {
            if matches!(state, State::Done) {
                run_index = (run_index + 1) % RUNS.len();
                run = RUNS[run_index];
            }
            info!("BOOT pressed: starting a run of {} pictures.", run.len());
            times = [None; MAX_STEPS];
            state = State::Running(0);
            next_report = 0;
        }

        if let State::Running(n) = state
            && now >= ready_at
        {
            info!("Step {} of {}: drawing {}.", n + 1, run.len(), run[n].name);
            led.set_low();
            let drive = run[n].drive.unwrap_or(match times[0] {
                Some(t) if t.refresh_ms > LONG_REFRESH_MS => FORCED,
                _ => SLOW,
            });
            info!("Drive: {drive:?}");
            let result = draw(&mut panel, frame, run[n], drive);
            led.set_high();
            // After a fault the panel may still have started a refresh, so keep the gap.
            last_refresh = Some(now_ms());
            state = match result {
                Ok(refresh) => {
                    info!(
                        "Step {} of {}: OK, sent in {} ms, refreshed in {} ms, panel asleep.",
                        n + 1,
                        run.len(),
                        refresh.transfer_ms,
                        refresh.refresh_ms
                    );
                    times[n] = Some(refresh);
                    if n + 1 < run.len() {
                        State::Running(n + 1)
                    } else {
                        State::Done
                    }
                }
                Err(fault) => State::Failed(n, fault),
            };
            next_report = 0;
            continue;
        }

        if now >= next_report {
            report(state, now, ready_at, run, &times);
            next_report = now + REPORT_EVERY_MS;
        }

        let lit = if matches!(state, State::Failed(..)) {
            now % 250 < 125
        } else {
            now % 2_000 < 60
        };
        led.set_level(if lit { Level::Low } else { Level::High });
        Delay::new().delay_millis(20);
    }
}
