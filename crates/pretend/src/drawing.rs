use std::borrow::Cow;

use gif::{Encoder, Frame};

const WIDTH: u16 = 500;
const HEIGHT: u16 = 170;
const LEFT: usize = 106;
const FLOOR: usize = 149;
const PALETTE: [u8; 15] = [255, 255, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255];
const GREEN: u8 = 3;
const BLUE: u8 = 4;

/// Draws a graph the way a router does: what comes in as a green area, what goes out as a blue
/// line over it. The numbers are heights in pixels.
pub fn picture(down: &[u32], up: &[u32]) -> Vec<u8> {
    let width = usize::from(WIDTH);
    let mut pixels = vec![0_u8; width * usize::from(HEIGHT)];
    let height = |value: u32| usize::try_from(value).unwrap_or(0).min(FLOOR);
    for (column, value) in down.iter().enumerate() {
        for y in 0..=height(*value) {
            pixels[(FLOOR - y) * width + LEFT + column] = GREEN;
        }
    }
    for (column, value) in up.iter().enumerate() {
        pixels[(FLOOR - height(*value)) * width + LEFT + column] = BLUE;
    }
    for x in LEFT..LEFT + 384 {
        pixels[(FLOOR + 1) * width + x] = 1;
    }
    let frame = Frame {
        width: WIDTH,
        height: HEIGHT,
        buffer: Cow::Owned(pixels),
        ..Frame::default()
    };
    let mut drawn = Vec::new();
    let mut encoder =
        Encoder::new(&mut drawn, WIDTH, HEIGHT, &PALETTE).expect("the palette is small");
    encoder
        .write_frame(&frame)
        .expect("a list takes every byte");
    drop(encoder);
    drawn
}
