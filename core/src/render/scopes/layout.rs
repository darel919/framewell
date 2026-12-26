use super::bins::{BINS, DISPLAY};
use super::measurement::Measurement;

pub const SCHEMA: i32 = 3;
pub const HEADER_LEN: usize = 16;
pub const PLANES: usize = 6;
pub const LEN: usize = HEADER_LEN + BINS + PLANES * DISPLAY * DISPLAY;

pub fn flatten(measurement: &Measurement) -> Vec<i32> {
    let mut values = header(measurement);
    values.reserve(LEN - HEADER_LEN);
    values.extend(measurement.histogram.iter().map(|&count| count_i32(count)));
    let raster = &measurement.raster;
    for plane in [
        &raster.waveform,
        &raster.luminance,
        &raster.parade,
        &raster.vectorscope,
    ] {
        values.extend(plane.iter().map(|&count| count_i32(count)));
    }
    values
}

fn header(measurement: &Measurement) -> Vec<i32> {
    let clipping = &measurement.clipping;
    let mut values = vec![
        SCHEMA,
        measurement.signal.code(),
        measurement.depth.bits(),
        count_i32(measurement.width as u32),
        count_i32(measurement.height as u32),
        count_i32(measurement.samples),
        count_i32(measurement.invalid),
    ];
    let excursions = std::iter::once(clipping.luma).chain(clipping.rgb);
    for excursion in excursions {
        values.push(count_i32(excursion.under));
        values.push(count_i32(excursion.over));
    }
    values.push(measurement.sampling.code());
    values
}

fn count_i32(count: u32) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}
