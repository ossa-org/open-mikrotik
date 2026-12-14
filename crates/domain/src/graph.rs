/// Bits in a second, towards the home and away from it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Traffic {
    pub down: f64,
    pub up: f64,
}

/// The four graphs that a router keeps of everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Period {
    Day,
    Week,
    Month,
    Year,
}

impl Period {
    pub const ALL: [Self; 4] = [Self::Day, Self::Week, Self::Month, Self::Year];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }

    /// The seconds that one column of the graph stands for.
    pub const fn step(self) -> u32 {
        match self {
            Self::Day => 5 * 60,
            Self::Week => 30 * 60,
            Self::Month => 2 * 60 * 60,
            Self::Year => 24 * 60 * 60,
        }
    }

    /// How many columns make up the period. A router draws some more.
    pub const fn columns(self) -> usize {
        match self {
            Self::Day => 288,
            Self::Week => 336,
            Self::Month => 360,
            Self::Year => 365,
        }
    }
}

/// What a router writes under a graph.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Summary {
    pub most: Traffic,
    pub average: Traffic,
    pub now: Traffic,
}

/// The traffic of an interface over a period, the newest last.
#[derive(Debug, Clone, PartialEq)]
pub struct Graph {
    pub period: Period,
    pub down: Vec<f64>,
    pub up: Vec<f64>,
}

impl Graph {
    /// Reads the heights of a drawn graph.
    ///
    /// A picture has only about a hundred heights, but the router writes the highest value and the
    /// average of all columns as text. The highest gives the scale. The average then corrects what
    /// was lost to rounding, so a sum of the columns is as good as the text.
    pub fn read(period: Period, down: &[u32], up: &[u32], summary: &Summary) -> Self {
        Self {
            period,
            down: last(
                scaled(down, summary.most.down, summary.average.down),
                period,
            ),
            up: last(scaled(up, summary.most.up, summary.average.up), period),
        }
    }

    /// The highest values towards the home and away from it, within the period.
    pub fn most(&self) -> Traffic {
        let most = |values: &[f64]| values.iter().copied().fold(0.0, f64::max);
        Traffic {
            down: most(&self.down),
            up: most(&self.up),
        }
    }

    /// All that went through in the period, in bytes.
    pub fn total(&self) -> Traffic {
        let bytes =
            |values: &[f64]| values.iter().sum::<f64>() * f64::from(self.period.step()) / 8.0;
        Traffic {
            down: bytes(&self.down),
            up: bytes(&self.up),
        }
    }
}

/// The scale stays below the highest value, which is exact, and only the rest is corrected.
fn scaled(heights: &[u32], most: f64, average: f64) -> Vec<f64> {
    let top = heights.iter().copied().max().unwrap_or(0);
    if top == 0 || most <= 0.0 {
        return vec![0.0; heights.len()];
    }
    let values: Vec<f64> = heights
        .iter()
        .map(|height| f64::from(*height) / f64::from(top) * most)
        .collect();
    let count = f64::from(u32::try_from(values.len()).unwrap_or(u32::MAX));
    let peaks: f64 = values.iter().filter(|value| **value >= most).sum();
    let rest = values.iter().sum::<f64>() - peaks;
    let wanted = average.mul_add(count, -peaks);
    if rest <= 0.0 || wanted <= 0.0 {
        return values;
    }
    let correction = wanted / rest;
    values
        .into_iter()
        .map(|value| {
            if value >= most {
                value
            } else {
                (value * correction).min(most)
            }
        })
        .collect()
}

fn last(mut values: Vec<f64>, period: Period) -> Vec<f64> {
    let extra = values.len().saturating_sub(period.columns());
    values.split_off(extra)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(most: f64, average: f64) -> Summary {
        let both = |value| Traffic {
            down: value,
            up: value,
        };
        Summary {
            most: both(most),
            average: both(average),
            now: both(0.0),
        }
    }

    #[test]
    fn the_text_corrects_what_the_picture_rounds() {
        let heights = [0, 10, 100, 10];
        let graph = Graph::read(Period::Day, &heights, &[0; 4], &summary(1000.0, 310.0));
        assert_eq!(graph.down, [0.0, 120.0, 1000.0, 120.0]);
        assert_eq!(graph.up, [0.0; 4]);
        assert_eq!(graph.most().down, 1000.0);
        assert_eq!(graph.total().down, 1240.0 * 300.0 / 8.0);
    }

    #[test]
    fn only_the_period_itself_is_kept() {
        let mut heights = vec![100; 100];
        heights.extend(vec![50; 288]);
        let graph = Graph::read(Period::Day, &heights, &heights, &summary(8.0, 5.0));
        assert_eq!(graph.down.len(), 288);
        assert!(graph.most().down < 8.0);
    }

    #[test]
    fn a_quiet_interface_is_flat() {
        for (heights, most) in [(vec![0, 0], 5.0), (vec![3, 3], 0.0), (vec![], 1.0)] {
            let graph = Graph::read(Period::Year, &heights, &heights, &summary(most, 0.0));
            assert_eq!(graph.total(), Traffic::default());
        }
    }

    #[test]
    fn an_average_that_makes_no_sense_changes_nothing() {
        let graph = Graph::read(Period::Week, &[100, 50], &[1, 1], &summary(10.0, 0.0));
        assert_eq!(graph.down, [10.0, 5.0]);
        assert_eq!(graph.up, [10.0, 10.0]);
    }
}
