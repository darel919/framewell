use super::identity::CODEC;
use super::report::{FileReport, VideoReport};
use super::signal::{Class, MATRIX_BT709, classify};
use crate::model::Rate;
use serde::{Deserialize, Serialize};

const SDR_SIGNAL: &str = "sdr bt709 limited";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub index: usize,
    pub length_us: i64,
    pub route: String,
    pub probe: Option<Box<FileReport>>,
}

#[derive(Debug, Deserialize)]
pub struct Query {
    pub segments: Vec<Segment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mismatch {
    pub index: usize,
    pub route: String,
    pub field: &'static str,
    pub expected: String,
    pub observed: String,
}

pub fn check(query: &Query) -> Vec<Mismatch> {
    let reference = query
        .segments
        .iter()
        .find_map(|segment| segment.probe.as_deref());
    query
        .segments
        .iter()
        .flat_map(|segment| compare(segment, reference))
        .collect()
}

fn compare(segment: &Segment, reference: Option<&FileReport>) -> Vec<Mismatch> {
    let Some(report) = segment.probe.as_deref() else {
        return vec![segment.mismatch("readable", "readable file", "no readable file")];
    };
    let mut found = intrinsic(segment, report);
    if let Some(reference) = reference {
        found.extend(consistent(segment, report, reference));
    }
    found
}

fn intrinsic(segment: &Segment, report: &FileReport) -> Vec<Mismatch> {
    let Some(video) = report.video() else {
        return vec![segment.mismatch("video", "video track", "none")];
    };
    let mut found = Vec::new();
    let signal = video.signal();
    if classify(signal) != Class::Sdr {
        found.push(segment.mismatch("signal", SDR_SIGNAL, format!("{signal:?}")));
    }
    if video.colour_conflict {
        found.push(segment.mismatch("signalConflict", "no conflict", "conflicting tags"));
    }
    if video.colour_matrix != Some(MATRIX_BT709) {
        found.push(segment.mismatch(
            "matrix",
            MATRIX_BT709.to_string(),
            format!("{:?}", video.colour_matrix),
        ));
    }
    if video.mime != CODEC {
        found.push(segment.mismatch("mime", CODEC, video.mime.clone()));
    }
    if !video.bitstream_complete {
        found.push(segment.mismatch("bitstream", "complete", "incomplete"));
    }
    if video.bit_depth() != Some(8) {
        found.push(segment.mismatch("bitDepth", "8", format!("{:?}", video.bit_depth())));
    }
    if !report.duration_matches(segment.length_us) {
        let observed = format!("{} us", report.duration_us);
        found.push(segment.mismatch("duration", format!("{} us", segment.length_us), observed));
    }
    found.extend(start_issue(segment, report));
    found
}

fn start_issue(segment: &Segment, report: &FileReport) -> Option<Mismatch> {
    let tolerance = report.frame_duration_us();
    match report.video().and_then(|video| video.first_us) {
        None => Some(segment.mismatch("firstPts", "measured first sample", "unavailable")),
        Some(first) if first.unsigned_abs() > tolerance => Some(segment.mismatch(
            "firstPts",
            format!("0 us within {tolerance} us"),
            format!("{first} us"),
        )),
        Some(_) => None,
    }
}

fn consistent(segment: &Segment, report: &FileReport, reference: &FileReport) -> Vec<Mismatch> {
    let mut found = Vec::new();
    if (report.width, report.height) != (reference.width, reference.height) {
        let expected = format!("{}x{}", reference.width, reference.height);
        let observed = format!("{}x{}", report.width, report.height);
        found.push(segment.mismatch("dimensions", expected, observed));
    }
    if report.has_audio != reference.has_audio || report.audio_mime != reference.audio_mime {
        let expected = audio_text(reference);
        found.push(segment.mismatch("audio", expected, audio_text(report)));
    }
    match (reference.frame_rate, report.frame_rate) {
        (Some(expected), Some(observed)) if expected != observed => {
            found.push(segment.mismatch("frameRate", rate_text(expected), rate_text(observed)));
        }
        (Some(expected), None) => {
            found.push(segment.mismatch("frameRate", rate_text(expected), "unavailable"));
        }
        (None, Some(observed)) => {
            found.push(segment.mismatch("frameRate", "unavailable", rate_text(observed)));
        }
        _ => {}
    }
    if let (Some(video), Some(expected)) = (report.video(), reference.video()) {
        found.extend(codec_mismatches(segment, video, expected));
    }
    found
}

fn codec_mismatches(
    segment: &Segment,
    video: &VideoReport,
    expected: &VideoReport,
) -> Vec<Mismatch> {
    let mut found = Vec::new();
    match (video.profile, expected.profile) {
        (Some(profile), Some(expected_profile)) if profile != expected_profile => {
            found.push(segment.mismatch(
                "profile",
                format!("{expected_profile:?}"),
                format!("{profile:?}"),
            ));
        }
        _ => {}
    }
    let rotation = video.rotation.unwrap_or(0);
    let expected_rotation = expected.rotation.unwrap_or(0);
    if rotation != expected_rotation {
        let observed = format!("{rotation} degrees");
        found.push(segment.mismatch("rotation", format!("{expected_rotation} degrees"), observed));
    }
    found
}

fn audio_text(report: &FileReport) -> String {
    let mime = report.audio_mime.as_deref().unwrap_or("none");
    format!("audio {mime}, present {}", report.has_audio)
}

fn rate_text(rate: Rate) -> String {
    let (num, den) = rate.parts();
    format!("{num}/{den}")
}

impl Segment {
    fn mismatch(
        &self,
        field: &'static str,
        expected: impl Into<String>,
        observed: impl Into<String>,
    ) -> Mismatch {
        Mismatch {
            index: self.index,
            route: self.route.clone(),
            field,
            expected: expected.into(),
            observed: observed.into(),
        }
    }
}
