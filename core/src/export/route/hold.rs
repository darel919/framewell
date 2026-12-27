use crate::export::colour::{FieldValue, Reason, Source};
use crate::export::issue::{Hold, Recovery};
use crate::export::range::ExportRange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteProblem {
    UnresolvedTarget,
    UnsupportedColourPolicy,
    SdrOverrideRequired,
    UnresolvedHdrTarget,
    UnknownSourceTransfer(String),
    MixedSourceTransfers(String),
    DeliveryUnsupported,
    ContentUnsupported,
    MatteUnsupported,
    LutRecordInvalid(String, Reason),
    LutEightBitTexture(String),
    StillHdrLimitation(String),
    HeldHdrFrame(String),
    SourceInterpretationUnresolved(String),
    SourceInterpretationUnsupported(String),
    HeldSourceValue(String),
    RendererUnavailable,
    ReverseNeedsNative,
    NoEncoderForProfile,
    ReferenceToneNeedsNative,
    #[cfg(target_os = "android")]
    ReverseRenderFailed,
}

struct Facts {
    field: &'static str,
    expected: FieldValue,
    observed: FieldValue,
    source: Source,
    recovery: Recovery,
}

impl RouteProblem {
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnresolvedTarget => "unresolvedTarget",
            Self::UnsupportedColourPolicy => "unsupportedColourPolicy",
            Self::SdrOverrideRequired => "sdrOverrideRequired",
            Self::UnresolvedHdrTarget => "unresolvedHdrTarget",
            Self::UnknownSourceTransfer(_) => "unknownSourceTransfer",
            Self::MixedSourceTransfers(_) => "mixedSourceTransfers",
            Self::DeliveryUnsupported => "deliveryUnsupported",
            Self::ContentUnsupported => "contentUnsupported",
            Self::MatteUnsupported => "matteUnsupported",
            Self::LutRecordInvalid(..) => "lutRecordInvalid",
            Self::LutEightBitTexture(_) => "lutEightBitTexture",
            Self::StillHdrLimitation(_) => "stillHdrLimitation",
            Self::HeldHdrFrame(_) => "heldHdrFrame",
            Self::SourceInterpretationUnresolved(_) => "sourceInterpretationUnresolved",
            Self::SourceInterpretationUnsupported(_) => "sourceInterpretationUnsupported",
            Self::HeldSourceValue(_) => "heldSourceValue",
            Self::RendererUnavailable => "rendererUnavailable",
            Self::ReverseNeedsNative => "reverseNeedsNative",
            Self::NoEncoderForProfile => "noEncoderForProfile",
            Self::ReferenceToneNeedsNative => "referenceToneNeedsNative",
            #[cfg(target_os = "android")]
            Self::ReverseRenderFailed => "reverseRenderFailed",
        }
    }

    pub fn hold(&self, range: Option<ExportRange>) -> Hold {
        let facts = self.facts();
        let mut hold = Hold::new(
            facts.field,
            facts.expected,
            facts.observed,
            facts.source,
            range,
            None,
            facts.recovery,
        );
        hold.reason = match self {
            Self::LutRecordInvalid(_, reason) => Some(*reason),
            Self::StillHdrLimitation(_) => Some(Reason::Unsupported),
            _ => None,
        };
        hold
    }

    fn facts(&self) -> Facts {
        match self {
            Self::UnresolvedTarget => fact(
                "colourTarget",
                "explicitTarget",
                "unresolved",
                Source::SequencePolicy,
                Recovery::ChooseSequenceTarget,
            ),
            Self::UnsupportedColourPolicy => fact(
                "colourPolicy",
                "supported",
                "unsupported",
                Source::SequencePolicy,
                Recovery::ChooseSequenceTarget,
            ),
            Self::SdrOverrideRequired => fact(
                "hdrOutputTransform",
                "explicitTransform",
                "unset",
                Source::SequencePolicy,
                Recovery::ChooseSequenceTarget,
            ),
            Self::UnresolvedHdrTarget => fact(
                "colourTarget",
                "explicitTarget",
                "unresolved",
                Source::SequencePolicy,
                Recovery::ChooseSequenceTarget,
            ),
            Self::UnknownSourceTransfer(element) => element_fact(
                "sourceTransfer",
                "supported",
                element,
                Source::Media,
                Recovery::ChooseSequenceTarget,
            ),
            Self::MixedSourceTransfers(element) => element_fact(
                "sourceTransfer",
                "consistent",
                element,
                Source::Media,
                Recovery::ChooseSequenceTarget,
            ),
            Self::DeliveryUnsupported => fact(
                "deliveryTarget",
                "supported",
                "unsupported",
                Source::EncoderCatalog,
                Recovery::ChooseDelivery,
            ),
            Self::ContentUnsupported => fact(
                "sourceContent",
                "supported",
                "unsupported",
                Source::Media,
                Recovery::ReviseSource,
            ),
            Self::MatteUnsupported => fact(
                "backgroundMatte",
                "supported",
                "unsupported",
                Source::Media,
                Recovery::ReviseSource,
            ),
            Self::LutRecordInvalid(element, _) => element_fact(
                "lutRecord",
                "valid",
                element,
                Source::Media,
                Recovery::ReviseSource,
            ),
            Self::LutEightBitTexture(element) => element_fact(
                "lutTexture",
                "float16",
                element,
                Source::Media,
                Recovery::ReviseSource,
            ),
            Self::StillHdrLimitation(element) => element_fact(
                "stillHdr",
                "hdrCapable",
                element,
                Source::Media,
                Recovery::ReviseSource,
            ),
            Self::HeldHdrFrame(element) => element_fact(
                "heldFrame",
                "highPrecision",
                element,
                Source::ExportPlan,
                Recovery::ChooseDelivery,
            ),
            Self::SourceInterpretationUnresolved(element) => element_fact(
                "sourceInterpretation",
                "resolved",
                element,
                Source::Media,
                Recovery::ReviseSource,
            ),
            Self::SourceInterpretationUnsupported(element) => element_fact(
                "sourceInterpretation",
                "supported",
                element,
                Source::Media,
                Recovery::ChooseRenderer,
            ),
            Self::HeldSourceValue(element) => element_fact(
                "sourceValue",
                "recognised",
                element,
                Source::Media,
                Recovery::ReviseSource,
            ),
            Self::RendererUnavailable => fact(
                "renderer",
                "available",
                "unavailable",
                Source::RendererAvailability,
                Recovery::ChooseRenderer,
            ),
            Self::ReverseNeedsNative => fact(
                "renderer",
                "nativeVideoEncoder",
                "none",
                Source::EncoderCatalog,
                Recovery::ChooseRenderer,
            ),
            Self::NoEncoderForProfile => fact(
                "encoder",
                "profileAndLayout",
                "unsupported",
                Source::EncoderCatalog,
                Recovery::ChooseDelivery,
            ),
            Self::ReferenceToneNeedsNative => fact(
                "referenceTone",
                "nativeAudioRoute",
                "notUsed",
                Source::ExportPlan,
                Recovery::ChooseDelivery,
            ),
            #[cfg(target_os = "android")]
            Self::ReverseRenderFailed => fact(
                "reverseRender",
                "rendered",
                "failed",
                Source::ExportPlan,
                Recovery::ChooseRenderer,
            ),
        }
    }
}

fn fact(
    field: &'static str,
    expected: &'static str,
    observed: &'static str,
    source: Source,
    recovery: Recovery,
) -> Facts {
    Facts {
        field,
        expected: FieldValue::Code(expected),
        observed: FieldValue::Code(observed),
        source,
        recovery,
    }
}

fn element_fact(
    field: &'static str,
    expected: &'static str,
    element: &str,
    source: Source,
    recovery: Recovery,
) -> Facts {
    Facts {
        field,
        expected: FieldValue::Code(expected),
        observed: FieldValue::Text(element.to_owned()),
        source,
        recovery,
    }
}
