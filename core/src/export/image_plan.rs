use super::image_png::Depth;
use super::naming::gallery_file_name;
use super::timing::{index_at_or_after, time_us};
use crate::model::Rate;

const CHECKPOINT_ALLOWANCE: u64 = 16 * 1024;
const ROW_ALLOWANCE: u64 = 8 * 1024;

pub struct Plan {
    start_us: i64,
    count: i64,
    rate: Rate,
    stem: String,
    digits: usize,
    bytes_per_frame: u64,
}

impl Plan {
    pub fn new(
        name: &str,
        start_us: i64,
        end_us: i64,
        rate: Rate,
        size: (u32, u32),
        depth: Depth,
    ) -> Result<Self, String> {
        let (width, height) = size;
        if start_us < 0
            || end_us <= start_us
            || width == 0
            || height == 0
            || width > i32::MAX as u32
            || height > i32::MAX as u32
        {
            return Err("Invalid image sequence range or dimensions".into());
        }
        let count = index_at_or_after(rate, end_us - start_us);
        if count == 0 || count == i64::MAX {
            return Err("Image sequence frame count is unsupported".into());
        }
        let sample_bytes = match depth {
            Depth::Eight => 1_u64,
            Depth::Sixteen => 2,
        };
        let raw = u64::from(width)
            .checked_mul(3)
            .and_then(|n| n.checked_mul(sample_bytes))
            .and_then(|n| n.checked_add(1))
            .and_then(|n| n.checked_mul(u64::from(height)))
            .ok_or("Image sequence size overflow")?;
        let blocks = raw.div_ceil(65535);
        let bytes_per_frame = raw
            .checked_add(
                blocks
                    .checked_mul(5)
                    .ok_or("Image sequence size overflow")?,
            )
            .and_then(|n| n.checked_add(79))
            .ok_or("Image sequence size overflow")?;
        if raw
            .checked_add(blocks * 5)
            .and_then(|n| n.checked_add(6))
            .is_none_or(|n| n > i32::MAX as u64)
        {
            return Err("PNG frame is too large".into());
        }

        let filename = gallery_file_name(name);
        let stem = filename.strip_suffix(".mp4").ok_or("Invalid export name")?;
        let stem = safe_stem(stem);
        let plan = Self {
            start_us,
            count,
            rate,
            stem,
            digits: count.to_string().len().max(6),
            bytes_per_frame,
        };
        plan.space_for(count)?;
        Ok(plan)
    }

    pub fn count(&self) -> i64 {
        self.count
    }

    pub fn required_bytes(&self) -> u64 {
        self.space_for(self.count)
            .map_or(u64::MAX, |(local, output)| local + output)
    }

    pub fn space_for(&self, remaining: i64) -> Result<(u64, u64), String> {
        if !(0..=self.count).contains(&remaining) {
            return Err("Invalid image sequence frame count".into());
        }
        if remaining == 0 {
            return Ok((0, 0));
        }
        let remaining = remaining as u64;
        let space = || {
            let local = CHECKPOINT_ALLOWANCE
                .checked_mul(remaining)?
                .checked_add(self.bytes_per_frame.checked_mul(2)?)?;
            let output = self
                .bytes_per_frame
                .checked_add(ROW_ALLOWANCE)?
                .checked_mul(remaining)?;
            i64::try_from(local.checked_add(output)?).ok()?;
            Some((local, output))
        };
        space().ok_or_else(|| "Image sequence size overflow".into())
    }

    pub fn frame(&self, index: i64) -> Result<(i64, String), String> {
        if !(0..self.count).contains(&index) {
            return Err("Image sequence frame is outside the range".into());
        }
        let time = self
            .start_us
            .checked_add(time_us(self.rate, index))
            .ok_or("Image sequence time overflow")?;
        Ok((
            time,
            format!(
                "{}_{:0width$}.png",
                self.stem,
                index + 1,
                width = self.digits
            ),
        ))
    }
}

fn safe_stem(value: &str) -> String {
    let mut stem = String::new();
    for ch in value.trim_start_matches('.').chars() {
        let ch = if ch.is_control() { '_' } else { ch };
        if stem.len() + ch.len_utf8() > 200 {
            break;
        }
        stem.push(ch);
    }
    if stem.trim().is_empty() {
        "Framewell export".into()
    } else {
        stem
    }
}

#[cfg(test)]
mod tests {
    use super::{Depth, Plan, Rate};

    #[test]
    fn plans_range_names_and_space() {
        let rate = Rate::new(24, 1).expect("rate");
        let plan =
            Plan::new("A/B", 1_000_000, 1_100_000, rate, (1, 1), Depth::Sixteen).expect("plan");
        assert_eq!(plan.count(), 3);
        assert_eq!(
            plan.frame(1).expect("frame"),
            (1_041_666, "A_B_000002.png".into())
        );
        let png_bytes = 7 + 5 + 79;
        assert_eq!(
            plan.space_for(3),
            Ok((
                3 * super::CHECKPOINT_ALLOWANCE + 2 * png_bytes,
                3 * (png_bytes + super::ROW_ALLOWANCE)
            ))
        );
    }

    #[test]
    fn rejects_invalid_range() {
        let rate = Rate::new(24, 1).expect("rate");
        assert!(Plan::new("", 10, 10, rate, (1, 1), Depth::Eight).is_err());
    }
}
