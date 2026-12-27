pub type Coordinate = (usize, usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean: f64,
    pub p95: f64,
    pub max: f64,
    pub worst: Coordinate,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub mean: f64,
    pub max: f64,
}

impl Limits {
    pub fn accepts(self, summary: &Summary) -> bool {
        summary.mean.is_finite()
            && summary.mean <= self.mean
            && summary.max.is_finite()
            && summary.max <= self.max
    }
}

pub fn summarise(samples: &[(Coordinate, f64)]) -> Option<Summary> {
    let (worst, max) = largest(samples)?;
    let count = samples.len();
    let mean = samples.iter().map(|(_, value)| value).sum::<f64>() / count as f64;
    Some(Summary {
        count,
        mean,
        p95: percentile95(samples),
        max,
        worst,
    })
}

fn largest(samples: &[(Coordinate, f64)]) -> Option<(Coordinate, f64)> {
    samples.iter().copied().reduce(|best, candidate| {
        if best.1.is_nan() || (!candidate.1.is_nan() && candidate.1 <= best.1) {
            best
        } else {
            candidate
        }
    })
}

fn percentile95(samples: &[(Coordinate, f64)]) -> f64 {
    let mut values: Vec<f64> = samples.iter().map(|(_, value)| *value).collect();
    values.sort_by(f64::total_cmp);
    let rank = (0.95 * values.len() as f64).ceil() as usize;
    values
        .get(rank.saturating_sub(1))
        .copied()
        .unwrap_or(f64::NAN)
}
