//! Writes the test picture to a PNG, in idealised colours:
//! `cargo run --example preview -- out.png`

use epd5in65f::{Frame, HEIGHT, WIDTH, pattern};

fn main() {
    let path = std::env::args().nth(1).expect("give the PNG to write");
    let mut frame = Box::new(Frame::new());
    pattern::test_card(
        &mut frame,
        0,
        concat!("esp32-to-epaper ", env!("CARGO_PKG_VERSION")),
    );

    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut png = png::Encoder::new(file, WIDTH as u32, HEIGHT as u32);
    png.set_color(png::ColorType::Indexed);
    png.set_depth(png::BitDepth::Four);
    // Black, white, green, blue, red, yellow, orange: the panel's own codes.
    png.set_palette(vec![
        0, 0, 0, 255, 255, 255, 0, 160, 70, 40, 60, 170, 210, 40, 40, 250, 215, 30, 240, 125, 30,
    ]);
    png.write_header()
        .unwrap()
        .write_image_data(frame.bytes())
        .unwrap();
}
