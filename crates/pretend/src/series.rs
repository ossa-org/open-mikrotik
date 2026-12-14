use crate::drawing::picture;

const COLUMNS: u32 = 384;
const TALLEST: f64 = 117.0;

/// Bits in a second for every column of a graph, the newest last.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub down: Vec<f64>,
    pub up: Vec<f64>,
}

/// The traffic of an interface for a graph, from the one of a day to the one of a year.
pub fn series(interface: &str, step: usize) -> Series {
    let strength = match interface {
        "ether1" | "bridge" => 1.0,
        "ether5" => 0.6,
        _ => 0.0,
    };
    let columns = || (0..COLUMNS).map(f64::from);
    let busy = |column: f64| {
        let wave = (column / 46.0).sin().max(0.0);
        let burst = (column * 0.83).sin().powi(8) + (column * 0.31).cos().powi(16);
        let spike = if (column - 270.0).abs() < 0.5 {
            1.0
        } else {
            0.0
        };
        (wave * burst).mul_add(0.42, spike).min(1.0)
    };
    let grows = f64::from(u32::try_from(step).unwrap_or(0)).mul_add(1.3, 1.0);
    let down = columns().map(|column| strength * grows * 42e6_f64.mul_add(busy(column), 4e5));
    let up = columns().map(|column| strength * 5e6_f64.mul_add(busy(column + 9.0), 3e5));
    Series {
        down: down.collect(),
        up: up.collect(),
    }
}

impl Series {
    /// The same as a picture, on the scale of the higher direction, as a router does it.
    pub fn drawn(&self) -> Vec<u8> {
        let both = self.down.iter().chain(&self.up);
        let most = both.copied().fold(1.0, f64::max);
        let heights = |values: &[f64]| -> Vec<u32> {
            values.iter().map(|value| pixels(value / most)).collect()
        };
        picture(&heights(&self.down), &heights(&self.up))
    }
}

fn pixels(share: f64) -> u32 {
    let wanted = (share * TALLEST).round();
    (0..=117)
        .find(|height| f64::from(*height) >= wanted)
        .unwrap_or(0)
}
