use std::io::Read;

const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const MOST_PIXELS: usize = 4_000_000;

/// The heights of the columns in a graph, in pixels, the newest last.
#[derive(Debug, PartialEq, Eq)]
pub struct Heights {
    pub green: Vec<u32>,
    pub blue: Vec<u32>,
}

/// Reads a graph that a router drew. What comes in is green and what goes out is blue.
///
/// Every column is one measurement. A router that is younger than the period leaves the columns
/// before it empty, and they are not counted.
pub fn heights(picture: impl Read) -> Option<Heights> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::Indexed);
    let mut decoder = options.read_info(picture).ok()?;
    let palette = decoder.global_palette().map(<[u8]>::to_vec);
    let frame = decoder.read_next_frame().ok()??;
    let palette = frame.palette.clone().or(palette)?;
    let (width, height) = (usize::from(frame.width), usize::from(frame.height));
    if width == 0 || width * height > MOST_PIXELS {
        return None;
    }
    let is_of = |index: u8, color: [u8; 3]| {
        let at = usize::from(index) * 3;
        palette.get(at..at + 3) == Some(&color[..])
    };
    let mut tops = vec![[None::<usize>; 2]; width];
    let mut floor = 0;
    for (y, row) in frame.buffer.chunks_exact(width).enumerate() {
        for (top, index) in tops.iter_mut().zip(row) {
            for (top, color) in top.iter_mut().zip([GREEN, BLUE]) {
                if is_of(*index, color) {
                    top.get_or_insert(y);
                    floor = y;
                }
            }
        }
    }
    let is_drawn = |top: &[Option<usize>; 2]| top.iter().any(Option::is_some);
    let first = tops.iter().position(is_drawn)?;
    let last = tops.iter().rposition(is_drawn)?;
    let of = |color: usize| {
        let height = |top: &[Option<usize>; 2]| {
            let height = top[color].map_or(0, |top| floor - top);
            u32::try_from(height).unwrap_or(0)
        };
        tops[first..=last].iter().map(height).collect()
    };
    Some(Heights {
        green: of(0),
        blue: of(1),
    })
}

#[cfg(test)]
mod tests {
    use open_mikrotik_pretend::picture;

    use super::*;

    #[test]
    fn a_drawn_graph_is_read_back() {
        let down = [0, 5, 100, 40, 7];
        let up = [0, 2, 10, 50, 0];
        let read = heights(&picture(&down, &up)[..]).expect("heights");
        assert_eq!(read.green, down);
        assert_eq!(read.blue, up);
    }

    #[test]
    fn what_is_no_graph_is_refused() {
        assert_eq!(heights(&b"GIF89a"[..]), None);
        assert_eq!(heights(&b"<html>"[..]), None);
        assert_eq!(heights(&picture(&[], &[])[..]), None);
    }
}
