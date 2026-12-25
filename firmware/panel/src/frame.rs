//! The picture in memory: 4 bits per pixel, left pixel in the high half.

use embedded_graphics::{pixelcolor::raw::RawU4, prelude::*, primitives::Rectangle};

pub const WIDTH: usize = 600;
pub const HEIGHT: usize = 448;
pub const FRAME_BYTES: usize = WIDTH * HEIGHT / 2;

/// The panel's seven colours, with the codes it takes over SPI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0,
    White = 1,
    Green = 2,
    Blue = 3,
    Red = 4,
    Yellow = 5,
    Orange = 6,
}

impl Color {
    pub const ALL: [Color; 7] = [
        Color::Black,
        Color::White,
        Color::Green,
        Color::Blue,
        Color::Red,
        Color::Yellow,
        Color::Orange,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Color::Black => "BLACK",
            Color::White => "WHITE",
            Color::Green => "GREEN",
            Color::Blue => "BLUE",
            Color::Red => "RED",
            Color::Yellow => "YELLOW",
            Color::Orange => "ORANGE",
        }
    }
}

impl PixelColor for Color {
    type Raw = RawU4;
}

pub struct Frame {
    data: [u8; FRAME_BYTES],
}

impl Frame {
    /// A black picture. It is all zeros, so a `static` one takes no flash.
    pub const fn new() -> Self {
        Self {
            data: [0; FRAME_BYTES],
        }
    }

    pub fn fill(&mut self, color: Color) {
        self.data.fill((color as u8) << 4 | color as u8);
    }

    pub fn set(&mut self, x: usize, y: usize, color: Color) {
        if x < WIDTH && y < HEIGHT {
            let byte = &mut self.data[(y * WIDTH + x) / 2];
            *byte = if x % 2 == 0 {
                (*byte & 0x0f) | (color as u8) << 4
            } else {
                (*byte & 0xf0) | color as u8
            };
        }
    }

    /// The colour code at a pixel.
    pub fn code(&self, x: usize, y: usize) -> u8 {
        let byte = self.data[(y * WIDTH + x) / 2];
        if x % 2 == 0 { byte >> 4 } else { byte & 0x0f }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.data
    }
}

impl Default for Frame {
    fn default() -> Self {
        Self::new()
    }
}

impl OriginDimensions for Frame {
    fn size(&self) -> Size {
        Size::new(WIDTH as u32, HEIGHT as u32)
    }
}

impl DrawTarget for Frame {
    type Color = Color;
    type Error = core::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Color>>,
    {
        for Pixel(p, color) in pixels {
            if p.x >= 0 && p.y >= 0 {
                self.set(p.x as usize, p.y as usize, color);
            }
        }
        Ok(())
    }

    fn fill_solid(&mut self, area: &Rectangle, color: Color) -> Result<(), Self::Error> {
        for p in area.intersection(&self.bounding_box()).points() {
            self.set(p.x as usize, p.y as usize, color);
        }
        Ok(())
    }
}
