//! The panel's command sequence.
//!
//! The commands and their data follow Waveshare's `epd5in65f.py` (waveshareteam/e-Paper,
//! commit d28b3c4), and `tests/sequence.rs` checks that they still do. The
//! additions are timeouts on every wait, and a check that a refresh really starts.

use crate::{Frame, HEIGHT, WIDTH};

/// What the driver needs from a board.
pub trait Bus {
    /// Sends one byte with DC low.
    fn command(&mut self, command: u8);
    /// Sends bytes with DC high.
    fn data(&mut self, data: &[u8]);
    /// Drives the RST wire.
    fn reset(&mut self, high: bool);
    /// Reads the BUSY wire. The panel holds it low while it is working.
    fn busy_is_high(&mut self) -> bool;
    fn delay_ms(&mut self, ms: u32);
    /// Milliseconds since any fixed moment.
    fn now_ms(&mut self) -> u64;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// BUSY stayed low after a reset.
    NotReady,
    /// BUSY stayed low after the panel was told to switch its supplies on.
    PowerOn,
    /// BUSY never went low, so the panel didn't act on the refresh command.
    RefreshNotStarted,
    /// BUSY stayed low for longer than any refresh should take.
    RefreshNotFinished,
    /// BUSY stayed high after the panel was told to switch its supplies off.
    PowerOff,
}

impl Error {
    pub fn hint(self) -> &'static str {
        match self {
            Error::NotReady => {
                "BUSY stayed low after reset. Check VCC (grey), GND (brown) and RST (white)."
            }
            Error::PowerOn => {
                "The panel didn't finish powering on. Check VCC (grey) and the panel's ribbon."
            }
            Error::RefreshNotStarted => {
                "The panel ignored the refresh command. Check DIN (blue), CLK (yellow), CS (orange) and DC (green)."
            }
            Error::RefreshNotFinished => {
                "The refresh didn't finish in time. The panel may be cold or faulty."
            }
            Error::PowerOff => "The picture was drawn, but the panel didn't confirm powering off.",
        }
    }
}

/// How hard the panel drives its pixels. The default is what Waveshare sends.
///
/// The panel holds a waveform for each of ten temperature ranges and picks one by
/// its own temperature reading. A warmer reading picks a shorter waveform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drive {
    /// Added to the panel's temperature reading, in half degrees C from -8 to 7.
    pub offset: i8,
    /// Register 0x30, `00 MMM NNN` for about 29 Hz x M / N. A lower rate makes
    /// every pulse of the waveform longer.
    pub frame_rate: u8,
    /// Replaces the panel's temperature reading, in degrees C. Related controllers
    /// have this (registers 0xe0 and 0xe5), but this one's datasheet doesn't list
    /// it, so check the refresh time to see whether it did anything.
    pub forced_temperature: Option<u8>,
}

impl Drive {
    /// About 17 Hz in place of 50, so a refresh takes three times as long.
    pub const RATE_17_HZ: u8 = 0b00_100_111;

    pub const NORMAL: Self = Self {
        offset: 0,
        frame_rate: 0x3c,
        forced_temperature: None,
    };
}

impl Default for Drive {
    fn default() -> Self {
        Self::NORMAL
    }
}

/// How long each part of drawing a picture took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refresh {
    pub transfer_ms: u32,
    pub refresh_ms: u32,
}

const READY_TIMEOUT_MS: u64 = 10_000;
const REFRESH_START_TIMEOUT_MS: u64 = 1_000;
/// Waveshare gives 35 s for a full refresh.
const REFRESH_TIMEOUT_MS: u64 = 150_000;
const POLL_MS: u32 = 10;

pub struct Panel<B> {
    bus: B,
}

impl<B: Bus> Panel<B> {
    pub fn new(bus: B) -> Self {
        Self { bus }
    }

    pub fn bus(&mut self) -> &mut B {
        &mut self.bus
    }

    /// Resets the panel and sends its settings.
    pub fn init(&mut self, drive: Drive) -> Result<(), Error> {
        self.bus.reset(true);
        self.bus.delay_ms(600);
        self.bus.reset(false);
        self.bus.delay_ms(2);
        self.bus.reset(true);
        self.bus.delay_ms(200);
        self.wait(true, READY_TIMEOUT_MS, Error::NotReady)?;

        self.send(0x00, &[0xef, 0x08]); // panel setting
        self.send(0x01, &[0x37, 0x00, 0x23, 0x23]); // power setting
        self.send(0x03, &[0x00]); // power off sequence
        self.send(0x06, &[0xc7, 0xc7, 0x1d]); // booster soft start
        self.send(0x30, &[drive.frame_rate]); // refresh clock
        self.send(0x41, &[drive.offset.clamp(-8, 7) as u8 & 0x0f]); // use the panel's own temperature sensor
        self.send(0x50, &[0x37]); // white border, data interval
        self.send(0x60, &[0x22]); // gate and source timing
        self.resolution();
        self.send(0xe3, &[0xaa]); // power saving
        self.bus.delay_ms(100);
        self.send(0x50, &[0x37]);
        if let Some(celsius) = drive.forced_temperature {
            self.send(0xe0, &[0x02]); // take the temperature from 0xe5
            self.send(0xe5, &[celsius]);
        }
        Ok(())
    }

    /// Sends a picture, refreshes the panel and switches its supplies off.
    pub fn show(&mut self, frame: &Frame) -> Result<Refresh, Error> {
        let start = self.bus.now_ms();
        self.resolution();
        self.bus.command(0x10);
        self.bus.data(frame.bytes());
        let transfer_ms = (self.bus.now_ms() - start) as u32;

        self.bus.command(0x04); // power on
        self.wait(true, READY_TIMEOUT_MS, Error::PowerOn)?;

        self.bus.command(0x12); // refresh
        let start = self.bus.now_ms();
        self.wait(false, REFRESH_START_TIMEOUT_MS, Error::RefreshNotStarted)?;
        self.wait(true, REFRESH_TIMEOUT_MS, Error::RefreshNotFinished)?;
        let refresh_ms = (self.bus.now_ms() - start) as u32;

        self.bus.command(0x02); // power off
        self.wait(false, READY_TIMEOUT_MS, Error::PowerOff)?;
        self.bus.delay_ms(500);
        Ok(Refresh {
            transfer_ms,
            refresh_ms,
        })
    }

    /// Switches the panel's supplies off after an error, without waiting on BUSY.
    pub fn abort(&mut self) {
        self.bus.command(0x02);
        self.bus.delay_ms(500);
    }

    /// Puts the panel into deep sleep. Only [`Panel::init`] wakes it.
    pub fn sleep(&mut self) {
        self.bus.delay_ms(500);
        self.send(0x07, &[0xa5]);
        self.bus.reset(false);
    }

    fn resolution(&mut self) {
        let [w1, w0] = (WIDTH as u16).to_be_bytes();
        let [h1, h0] = (HEIGHT as u16).to_be_bytes();
        self.send(0x61, &[w1, w0, h1, h0]);
    }

    fn send(&mut self, command: u8, data: &[u8]) {
        self.bus.command(command);
        for byte in data {
            self.bus.data(core::slice::from_ref(byte));
        }
    }

    fn wait(&mut self, high: bool, timeout_ms: u64, error: Error) -> Result<(), Error> {
        let start = self.bus.now_ms();
        while self.bus.busy_is_high() != high {
            if self.bus.now_ms() - start > timeout_ms {
                return Err(error);
            }
            self.bus.delay_ms(POLL_MS);
        }
        Ok(())
    }
}
