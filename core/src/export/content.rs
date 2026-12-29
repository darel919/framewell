use crate::interpretation::{InputConfidence, effective_input, recognized_master};
use crate::model::{
    Clip, ClipKind, ColourIntent, ColourTransfer, Media, MediaKind, Project, SourceColorEvidence,
};
use crate::reference::timeline::selection::media_of;
use crate::reference::timeline::source::has_manual_input;

pub const DYNAMIC_METADATA_DISCLOSURE: &str = "dynamicMetadataNotCarried";
pub const HDR_METADATA_DISCLOSURE: &str = "contentLightMeasuredOnEveryPqFrameOnly";

pub fn dynamic_metadata_disclosure<'a>(
    sources: impl IntoIterator<Item = &'a SourceColorEvidence>,
) -> Option<&'static str> {
    sources
        .into_iter()
        .any(|evidence| evidence.dynamic_hdr.is_some())
        .then_some(DYNAMIC_METADATA_DISCLOSURE)
}

#[derive(Default)]
pub struct Content {
    pub unresolved_element: Option<String>,
    pub unsupported_element: Option<String>,
    pub held_element: Option<String>,
    pub native_interpretation: bool,
    pub selected_video_track: bool,
    pub selected_video_tracks: Vec<(String, u32)>,
}

impl Content {
    pub fn classify<'a>(
        project: &Project,
        clips: impl Iterator<Item = &'a Clip>,
    ) -> Result<Self, String> {
        let mut content = Self::default();
        for clip in clips {
            content.add(project, clip)?;
        }
        Ok(content)
    }

    fn add(&mut self, project: &Project, clip: &Clip) -> Result<(), String> {
        match clip.kind {
            ClipKind::Title | ClipKind::Caption if clip.text.is_none() => {
                return Err(format!("{} has no text style.", element_name(clip, None)));
            }
            ClipKind::Adjustment | ClipKind::Title | ClipKind::Caption | ClipKind::Generator => {
                return Ok(());
            }
            ClipKind::Media => {}
        }
        let media = media_of(project, clip)
            .ok_or_else(|| format!("{} has unresolved media.", element_name(clip, None)))?;
        if project.held_on(clip).is_some() {
            self.held_element
                .get_or_insert_with(|| element_name(clip, Some(media)));
        }
        match media.kind {
            MediaKind::Image => Ok(()),
            MediaKind::Video => {
                let name = element_name(clip, Some(media));
                let selected = media
                    .selected_video_track_index
                    .ok_or_else(|| format!("{name} has no selected source video track."))?;
                if !media
                    .video_tracks
                    .iter()
                    .any(|track| track.index == selected && track.mime.starts_with("video/"))
                {
                    return Err(format!(
                        "{name} no longer has its selected source video track."
                    ));
                }
                let first = media
                    .video_tracks
                    .iter()
                    .find(|track| track.mime.starts_with("video/"))
                    .map(|track| track.index);
                self.selected_video_track |= Some(selected) != first;
                self.selected_video_tracks
                    .push((media.id.clone(), selected));
                if media
                    .colour_evidence
                    .as_deref()
                    .and_then(|evidence| evidence.dynamic_hdr)
                    == Some(crate::model::DynamicHdr::DolbyVision)
                {
                    return Err(format!(
                        "{name} uses Dolby Vision without a verified compatible base layer."
                    ));
                }
                self.inspect_video(media, clip);
                Ok(())
            }
            _ => Err(format!(
                "{} is not video media.",
                element_name(clip, Some(media))
            )),
        }
    }

    fn inspect_video(&mut self, media: &Media, clip: &Clip) {
        self.native_interpretation |= has_manual_input(media, clip);
        let input = effective_input(media, clip);
        let transfer = match (input.confidence, recognized_master(input.signal)) {
            (InputConfidence::Unresolved, _) => ColourTransfer::Other,
            (_, Some(ColourIntent::Rec709)) => ColourTransfer::Sdr,
            (_, Some(ColourIntent::Pq)) => ColourTransfer::Pq,
            (_, Some(ColourIntent::Hlg)) => ColourTransfer::Hlg,
            _ => ColourTransfer::Other,
        };
        if transfer == ColourTransfer::Other {
            self.unresolved_element
                .get_or_insert_with(|| element_name(clip, Some(media)));
        }
        let unsupported = input.signal.matrix == Some(0)
            || (transfer == ColourTransfer::Sdr && !input.pre_mapping.is_default());
        if unsupported {
            self.unsupported_element
                .get_or_insert_with(|| element_name(clip, Some(media)));
        }
    }
}

pub(super) fn element_name(clip: &Clip, media: Option<&Media>) -> String {
    (!clip.name.trim().is_empty())
        .then_some(clip.name.trim())
        .or_else(|| {
            media
                .map(|item| item.name.trim())
                .filter(|name| !name.is_empty())
        })
        .or_else(|| (!clip.id.trim().is_empty()).then_some(clip.id.trim()))
        .or_else(|| media.map(|item| item.id.as_str()))
        .unwrap_or("video element")
        .to_owned()
}
