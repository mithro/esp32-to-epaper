//! Driver and test pictures for the Waveshare 5.65inch e-Paper Module (F):
//! 600 x 448 pixels, 7 colours, 4-line SPI.
//!
//! Nothing in this crate touches hardware. The board support is behind the
//! [`Bus`] trait, so the same code runs on an ESP32 and in the host tests,
//! which compare its byte stream with Waveshare's own driver.
#![no_std]

mod driver;
mod frame;
pub mod pattern;

pub use driver::{Bus, Drive, Error, Panel, Refresh};
pub use frame::{Color, FRAME_BYTES, Frame, HEIGHT, WIDTH};
