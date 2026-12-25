//! The test pictures.

use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_10X20},
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{Alignment, Text},
};

use crate::{Color, Frame, HEIGHT, WIDTH};

const W: i32 = WIDTH as i32;
const H: i32 = HEIGHT as i32;
/// Top and bottom of the colour bars.
const BARS: (i32, i32) = (60, 330);
/// Top of the fine-detail strip under the bars.
const FINE: i32 = 350;

/// The left edge of bar `i`; bar 7 is the right edge of the picture.
pub fn bar_x(i: usize) -> i32 {
    i as i32 * W / 7
}

/// The colour of bar `i` in a picture moved by `shift` bars.
pub fn bar_color(i: usize, shift: usize) -> Color {
    Color::ALL[(i + shift) % 7]
}

/// Seven labelled colour bars, moved left by `shift` bars, with a blue patch in
/// the black bar and a black patch in the blue one (the two look alike), a fine-detail strip, and marks that show which
/// way up the picture is and whether its edges are cut off.
pub fn test_card(f: &mut Frame, shift: usize, footer: &str) {
    f.fill(Color::White);
    text(f, "5.65inch e-Paper (F) test", W / 2, 36, Color::Black);
    text(f, "TOP LEFT", 62, 36, Color::Red);

    for i in 0..7 {
        let color = bar_color(i, shift);
        let (x0, x1) = (bar_x(i), bar_x(i + 1));
        block(f, x0, BARS.0, x1 - x0, BARS.1 - BARS.0, color);
        let ink = match color {
            Color::White | Color::Yellow | Color::Orange => Color::Black,
            _ => Color::White,
        };
        text(f, color.name(), (x0 + x1) / 2, (BARS.0 + BARS.1) / 2, ink);
        let patch = match color {
            Color::Black => Some(Color::Blue),
            Color::Blue => Some(Color::Black),
            _ => None,
        };
        if let Some(patch) = patch {
            block(f, (x0 + x1) / 2 - 20, BARS.1 - 60, 40, 40, patch);
        }
    }

    // 1, 2 and 4 pixel lines, upright then level, then a 1 pixel checkerboard.
    for (k, step) in [1, 2, 4].into_iter().enumerate() {
        let k = k as i32;
        for y in 0..50 {
            for x in 0..80 {
                if (x / step) % 2 == 0 {
                    f.set(
                        (20 + k * 90 + x) as usize,
                        (FINE + y) as usize,
                        Color::Black,
                    );
                }
                if (y / step) % 2 == 0 {
                    f.set(
                        (290 + k * 90 + x) as usize,
                        (FINE + y) as usize,
                        Color::Black,
                    );
                }
            }
        }
    }
    for y in 0..50 {
        for x in 0..20 {
            if (x + y) % 2 == 0 {
                f.set((560 + x) as usize, (FINE + y) as usize, Color::Black);
            }
        }
    }
    text(f, footer, W / 2, 428, Color::Black);

    // The outermost pixels, so a cut-off or shifted picture shows.
    for (x, y, w, h) in [
        (0, 0, W, 2),
        (0, H - 2, W, 2),
        (0, 0, 2, H),
        (W - 2, 0, 2, H),
    ] {
        block(f, x, y, w, h, Color::Black);
    }
}

fn block(f: &mut Frame, x: i32, y: i32, w: i32, h: i32, color: Color) {
    let Ok(()) = Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32))
        .into_styled(PrimitiveStyle::with_fill(color))
        .draw(f);
}

fn text(f: &mut Frame, s: &str, x: i32, y: i32, color: Color) {
    let style = MonoTextStyle::new(&FONT_10X20, color);
    let Ok(_) = Text::with_alignment(s, Point::new(x, y), style, Alignment::Center).draw(f);
}
