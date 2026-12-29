use super::colour::{FieldValue, Finding, Reason, Source};
use super::geometry::Size;
use super::range::ExportRange;
use crate::render::fault::{Backend, Substitution};
use serde::Serialize;

const RETRY: Recovery = Recovery::RetryAfterFix;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Issue {
    FrameCount {
        found: i64,
        expected: i64,
    },
    RepeatedFrame {
        at_us: i64,
    },
    OffGridFrame {
        at_us: i64,
        offset_us: i64,
        frame_us: i64,
    },
    Duration {
        actual_us: i64,
        planned_us: i64,
    },
    Raster {
        found: Size,
        expected: Size,
    },
    Delivery {
        #[serde(skip)]
        finding: Finding,
    },
    RequiredStage {
        clip_id: String,
        stage: String,
        renderer: Backend,
        start_us: i64,
        end_us: i64,
    },
    AudioMissing,
    AudioChannels {
        found: i64,
        expected: i64,
    },
    AudioStart {
        offset_us: i64,
        limit_us: i64,
    },
    AudioEnd {
        offset_us: i64,
        limit_us: i64,
    },
    AudioGap {
        at_us: i64,
        gap_us: i64,
    },
    AudioOrder {
        at_us: i64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Recovery {
    RetryAfterFix,
    ChooseSequenceTarget,
    ChooseDelivery,
    ChooseRenderer,
    ReviseSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hold {
    pub field: &'static str,
    pub expected: FieldValue,
    pub observed: FieldValue,
    pub source: Source,
    pub reason: Option<Reason>,
    pub range: Option<ExportRange>,
    pub route: Option<String>,
    pub recovery: Recovery,
}

impl Hold {
    pub fn new(
        field: &'static str,
        expected: FieldValue,
        observed: FieldValue,
        source: Source,
        range: Option<ExportRange>,
        route: Option<&str>,
        recovery: Recovery,
    ) -> Self {
        Self {
            field,
            expected,
            observed,
            source,
            reason: None,
            range,
            route: route.map(str::to_owned),
            recovery,
        }
    }
}

type Facts = (
    &'static str,
    FieldValue,
    FieldValue,
    Source,
    Option<ExportRange>,
);

impl Issue {
    pub fn required_stage(refusal: Substitution) -> Self {
        Self::RequiredStage {
            clip_id: refusal.clip_id,
            stage: refusal.stage,
            renderer: refusal.backend,
            start_us: refusal.start_us,
            end_us: refusal.end_us,
        }
    }

    pub fn hold(&self, range: Option<ExportRange>, route: Option<&str>) -> Hold {
        let (field, expected, observed, source, affected) = self.facts();
        let mut hold = Hold::new(
            field,
            expected,
            observed,
            source,
            affected.or(range),
            route,
            RETRY,
        );
        hold.reason = self.reason();
        hold
    }

    fn reason(&self) -> Option<Reason> {
        match self {
            Self::Delivery { finding } => Some(finding.reason),
            _ => None,
        }
    }

    fn facts(&self) -> Facts {
        match self {
            Self::FrameCount { found, expected } => {
                numbers("sampleCount", *expected, *found, Source::EncodedVideo, None)
            }
            Self::RepeatedFrame { at_us } => coded(
                "frameTiming",
                "uniqueTimestamps",
                *at_us,
                Source::EncodedVideo,
                point(*at_us),
            ),
            Self::OffGridFrame {
                at_us, offset_us, ..
            } => numbers(
                "frameTiming",
                0,
                *offset_us,
                Source::EncodedVideo,
                point(*at_us),
            ),
            Self::Duration {
                actual_us,
                planned_us,
            } => numbers(
                "duration",
                *planned_us,
                *actual_us,
                Source::EncodedVideo,
                None,
            ),
            Self::Raster { found, expected } => text(
                "raster",
                size_text(expected),
                size_text(found),
                Source::EncodedVideo,
            ),
            Self::Delivery { finding } => (
                finding.field,
                finding.expected.clone(),
                finding.observed.clone(),
                finding.source,
                None,
            ),
            Self::RequiredStage {
                start_us, end_us, ..
            } => code(
                "requiredEffect",
                "allEffectsCompleted",
                "faulted",
                Source::RenderFaultLedger,
                Some(ExportRange {
                    start_us: *start_us,
                    end_us: *end_us,
                }),
            ),
            Self::AudioMissing => code("audio", "present", "absent", Source::EncodedAudio, None),
            Self::AudioChannels { found, expected } => numbers(
                "audioChannels",
                *expected,
                *found,
                Source::EncodedAudio,
                None,
            ),
            Self::AudioStart {
                offset_us,
                limit_us,
            } => numbers(
                "audioStart",
                *limit_us,
                *offset_us,
                Source::EncodedAudio,
                None,
            ),
            Self::AudioEnd {
                offset_us,
                limit_us,
            } => numbers(
                "audioEnd",
                *limit_us,
                *offset_us,
                Source::EncodedAudio,
                None,
            ),
            Self::AudioGap { at_us, gap_us } => numbers(
                "audioGap",
                0,
                *gap_us,
                Source::EncodedAudio,
                span(*at_us, *gap_us),
            ),
            Self::AudioOrder { at_us } => code(
                "audioOrder",
                "ascending",
                "outOfOrder",
                Source::EncodedAudio,
                point(*at_us),
            ),
        }
    }
}

fn numbers(
    field: &'static str,
    expected: i64,
    observed: i64,
    source: Source,
    range: Option<ExportRange>,
) -> Facts {
    (
        field,
        FieldValue::from(expected),
        FieldValue::from(observed),
        source,
        range,
    )
}

fn coded(
    field: &'static str,
    expected: &'static str,
    observed: i64,
    source: Source,
    range: Option<ExportRange>,
) -> Facts {
    (
        field,
        FieldValue::Code(expected),
        FieldValue::from(observed),
        source,
        range,
    )
}

fn code(
    field: &'static str,
    expected: &'static str,
    observed: &'static str,
    source: Source,
    range: Option<ExportRange>,
) -> Facts {
    (
        field,
        FieldValue::Code(expected),
        FieldValue::Code(observed),
        source,
        range,
    )
}

fn text(field: &'static str, expected: String, observed: String, source: Source) -> Facts {
    (
        field,
        FieldValue::Text(expected),
        FieldValue::Text(observed),
        source,
        None,
    )
}

fn point(at_us: i64) -> Option<ExportRange> {
    Some(ExportRange {
        start_us: at_us,
        end_us: at_us,
    })
}

fn span(at_us: i64, length_us: i64) -> Option<ExportRange> {
    Some(ExportRange {
        start_us: at_us,
        end_us: at_us.saturating_add(length_us),
    })
}

fn size_text(size: &Size) -> String {
    format!("{}x{}", size.width, size.height)
}

#[cfg(test)]
mod tests;

#[derive(Serialize)]
pub struct Reported<'a> {
    #[serde(flatten)]
    issue: &'a Issue,
    hold: Hold,
}

impl<'a> Reported<'a> {
    pub fn of(issue: &'a Issue, range: Option<ExportRange>, route: Option<&str>) -> Self {
        Self {
            issue,
            hold: issue.hold(range, route),
        }
    }
}
