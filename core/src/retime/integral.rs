use std::iter;

use super::SpeedCurve;
use crate::model::Us;

const SAMPLES: i64 = 32;

impl SpeedCurve {
    pub fn source_at(&self, timeline_us: Us) -> Us {
        self.integrate(timeline_us).round() as Us
    }

    pub(crate) fn source_span(&self, offset_us: Us) -> Us {
        if self.keys.is_empty() {
            return (offset_us as f64 * f64::from(self.default_speed)).floor() as Us;
        }
        if offset_us < 0 {
            self.source_at(offset_us.saturating_neg()).saturating_neg()
        } else {
            self.source_at(offset_us)
        }
    }

    pub fn timeline_for_source(&self, source_us: Us) -> Us {
        if source_us <= 0 {
            return 0;
        }
        let target = source_us as f64;
        let mut low = 0;
        let mut high = (target / f64::from(self.slowest())).ceil() as Us;
        while high - low > 1 {
            let mid = low + (high - low) / 2;
            if self.integrate(mid) < target {
                low = mid;
            } else {
                high = mid;
            }
        }
        if self.source_at(high) > source_us {
            low
        } else {
            high
        }
    }

    fn integrate(&self, timeline_us: Us) -> f64 {
        let boundaries = self
            .keys
            .iter()
            .map(|key| key.time_us)
            .filter(|&time| time > 0 && time < timeline_us)
            .chain(iter::once(timeline_us));
        let mut start = 0;
        let mut total = 0.0;
        for end in boundaries {
            total += self.simpson(start, end);
            start = end;
        }
        total
    }

    fn simpson(&self, from: Us, to: Us) -> f64 {
        let span = to - from;
        if span <= 0 {
            return 0.0;
        }
        let weighted: f64 = (0..=SAMPLES)
            .map(|index| {
                let offset = span / SAMPLES * index + span % SAMPLES * index / SAMPLES;
                let at = (from + offset).min(to - 1);
                simpson_weight(index) * f64::from(self.speed_at(at))
            })
            .sum();
        weighted * span as f64 / (3.0 * SAMPLES as f64)
    }

    pub(super) fn slowest(&self) -> f32 {
        self.keys
            .iter()
            .map(|key| key.value)
            .fold(self.default_speed, f32::min)
    }
}

fn simpson_weight(index: i64) -> f64 {
    if index == 0 || index == SAMPLES {
        1.0
    } else if index % 2 == 1 {
        4.0
    } else {
        2.0
    }
}
