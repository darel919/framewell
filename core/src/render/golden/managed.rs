use super::pixels::coordinates;
use crate::color::difference::ciede2000;
use crate::color::difference::cielab::{self, Lab};
use crate::color::difference::itp::{self, Ictcp};
use crate::color::difference::summary::{Coordinate, Limits, Summary, summarise};
use crate::compositor::Frame;

const BT1886_GAMMA: f64 = 2.4;
const SDR_PATCH_LIMITS: Limits = Limits {
    mean: 1.0,
    max: 3.0,
};
const HDR_PATCH_LIMITS: Limits = Limits {
    mean: 1.0,
    max: 3.0,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    Sdr,
    Hdr,
}

impl Domain {
    pub fn limits(self) -> Limits {
        match self {
            Self::Sdr => SDR_PATCH_LIMITS,
            Self::Hdr => HDR_PATCH_LIMITS,
        }
    }
}

pub fn measure(domain: Domain, reference: &Frame, sample: &Frame) -> Result<Summary, String> {
    let size = (reference.width(), reference.height());
    if size != (sample.width(), sample.height()) {
        return Err(format!(
            "the frames are {}x{} and {}x{}, so they cannot be compared pixel for pixel",
            size.0,
            size.1,
            sample.width(),
            sample.height()
        ));
    }
    if !(opaque(reference) && opaque(sample)) {
        return Err("flatten both frames onto their backdrop before comparing patches".to_owned());
    }
    let samples: Vec<(Coordinate, f64)> = coordinates(size.0, size.1)
        .map(|(x, y)| {
            let difference = pixel_difference(domain, reference.pixel(x, y), sample.pixel(x, y));
            ((x, y), difference)
        })
        .collect();
    summarise(&samples).ok_or_else(|| "the frames have no pixels to compare".to_owned())
}

pub fn preview_matches_delivery(
    domain: Domain,
    preview: &Frame,
    delivery: &Frame,
) -> Result<Summary, String> {
    let summary = measure(domain, preview, delivery)?;
    if domain.limits().accepts(&summary) {
        Ok(summary)
    } else {
        Err(describe(&summary, domain.limits()))
    }
}

fn describe(summary: &Summary, limits: Limits) -> String {
    format!(
        "mean {:.3} (limit {:.3}), max {:.3} (limit {:.3}) at {:?}, p95 {:.3}",
        summary.mean, limits.mean, summary.max, limits.max, summary.worst, summary.p95
    )
}

fn opaque(frame: &Frame) -> bool {
    coordinates(frame.width(), frame.height()).all(|(x, y)| frame.pixel(x, y)[3] == 1.0)
}

fn pixel_difference(domain: Domain, reference: [f32; 4], sample: [f32; 4]) -> f64 {
    if !reference
        .iter()
        .chain(&sample)
        .all(|value| value.is_finite())
    {
        return f64::NAN;
    }
    match domain {
        Domain::Sdr => ciede2000::delta_e(sdr_lab(reference), sdr_lab(sample)),
        Domain::Hdr => itp::delta_e_itp(hdr_ictcp(reference), hdr_ictcp(sample)),
    }
}

fn rgb(pixel: [f32; 4]) -> [f64; 3] {
    let [red, green, blue, _] = pixel;
    [red, green, blue].map(f64::from)
}

fn sdr_lab(pixel: [f32; 4]) -> Lab {
    cielab::rec709_to_lab(rgb(pixel).map(bt1886_display))
}

fn bt1886_display(code: f64) -> f64 {
    if code <= 0.0 {
        0.0
    } else {
        code.powf(BT1886_GAMMA)
    }
}

fn hdr_ictcp(pixel: [f32; 4]) -> Ictcp {
    itp::ictcp_from_nits(itp::nits_from_pq(rgb(pixel)))
}
