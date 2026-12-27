use serde::Serialize;

pub(crate) const SHARED_PROGRAM_SLOTS: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Rgba8,
    Rgba16F,
    Rgba32Ui,
}

impl Format {
    fn bytes_per_pixel(self) -> u64 {
        match self {
            Self::Rgba8 => 4,
            Self::Rgba16F => 8,
            Self::Rgba32Ui => 16,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Buffer {
    pub width: u32,
    pub height: u32,
    pub format: Format,
}

impl Buffer {
    fn bytes(self) -> Result<u64, String> {
        if self.width == 0 || self.height == 0 {
            return Err("memory report needs non-zero buffer dimensions".to_owned());
        }
        u64::from(self.width)
            .checked_mul(u64::from(self.height))
            .and_then(|pixels| pixels.checked_mul(self.format.bytes_per_pixel()))
            .ok_or_else(|| "memory report buffer size overflows".to_owned())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryReport {
    pub surfaces: u32,
    pub staging_buffers: u32,
    pub surface_bytes: u64,
    pub staging_bytes_per_frame: u64,
    pub peak_bytes: u64,
}

pub fn report(
    surface: Buffer,
    staging: Buffer,
    surfaces: u32,
    staging_buffers: u32,
) -> Result<MemoryReport, String> {
    if surfaces == 0 || staging_buffers == 0 {
        return Err("memory report needs at least one surface and one staging buffer".to_owned());
    }
    let surface_bytes = surface.bytes()?;
    let staging_bytes_per_frame = staging.bytes()?;
    let peak_bytes = u64::from(surfaces)
        .checked_mul(surface_bytes)
        .zip(u64::from(staging_buffers).checked_mul(staging_bytes_per_frame))
        .and_then(|(surface_total, staging_total)| surface_total.checked_add(staging_total))
        .ok_or_else(|| "memory report peak overflows".to_owned())?;
    Ok(MemoryReport {
        surfaces,
        staging_buffers,
        surface_bytes,
        staging_bytes_per_frame,
        peak_bytes,
    })
}

pub fn output_report(
    surface: Option<(u32, u32)>,
    picture: Option<(u32, u32)>,
    hdr: bool,
    gpu: bool,
) -> Option<MemoryReport> {
    let (width, height) = surface?;
    let (picture_width, picture_height) = picture?;
    let surface_format = if hdr { Format::Rgba16F } else { Format::Rgba8 };
    let (staging_format, staging_buffers) = if gpu {
        (Format::Rgba32Ui, SHARED_PROGRAM_SLOTS)
    } else {
        (Format::Rgba8, 1)
    };
    report(
        Buffer {
            width,
            height,
            format: surface_format,
        },
        Buffer {
            width: picture_width,
            height: picture_height,
            format: staging_format,
        },
        1,
        staging_buffers,
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uhd(format: Format) -> Buffer {
        Buffer {
            width: 3840,
            height: 2160,
            format,
        }
    }

    #[test]
    fn a_4k_rgba16f_frame_reports_width_times_height_times_eight_bytes_for_one_surface() {
        let frame = uhd(Format::Rgba16F);
        let memory = report(frame, frame, 1, 1).expect("a valid 4K frame reports");
        assert_eq!(memory.surfaces, 1);
        assert_eq!(memory.staging_bytes_per_frame, 3840 * 2160 * 8);
        assert_eq!(memory.peak_bytes, 2 * 3840 * 2160 * 8);
    }

    #[test]
    fn zero_surfaces_or_a_zero_dimension_is_an_error_not_an_empty_report() {
        let frame = uhd(Format::Rgba16F);
        assert!(report(frame, frame, 0, 1).is_err());
        let flat = Buffer { height: 0, ..frame };
        assert!(report(flat, frame, 1, 1).is_err());
        assert!(report(frame, flat, 1, 1).is_err());
    }
}
