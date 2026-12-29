use framewell_core::color::source::resolve;
use framewell_core::edit::{Command, EditError, TimelineEdit, apply};
use framewell_core::model::{
    Clip, ClipKind, ColourStandard, ColourTags, ColourTransfer, FIRST_SEQUENCE_ID, Media,
    MediaKind, Project, SourceProfile, Track, TrackKind,
};
use framewell_core::store::ProjectStore;
use serde_json::json;
use std::fs;

const STANDARDS: [ColourStandard; 3] = [
    ColourStandard::Bt709,
    ColourStandard::Bt2020,
    ColourStandard::Other,
];
const TRANSFERS: [ColourTransfer; 4] = [
    ColourTransfer::Sdr,
    ColourTransfer::Hlg,
    ColourTransfer::Pq,
    ColourTransfer::Other,
];

fn tags(standard: ColourStandard, transfer: ColourTransfer) -> Option<ColourTags> {
    Some(ColourTags { standard, transfer })
}

#[test]
fn sdr_bt709_tags_resolve_auto_to_rec709() {
    let resolved = resolve(
        SourceProfile::Auto,
        tags(ColourStandard::Bt709, ColourTransfer::Sdr),
    );
    assert_eq!(resolved, SourceProfile::Rec709);
}

#[test]
fn hdr_transfer_tags_resolve_auto_to_hlg_or_pq() {
    let hlg = tags(ColourStandard::Bt2020, ColourTransfer::Hlg);
    let pq = tags(ColourStandard::Bt2020, ColourTransfer::Pq);
    assert_eq!(resolve(SourceProfile::Auto, hlg), SourceProfile::Hlg);
    assert_eq!(resolve(SourceProfile::Auto, pq), SourceProfile::Pq);
}

#[test]
fn hdr_transfer_with_non_bt2020_primaries_stays_unknown() {
    for standard in [ColourStandard::Bt709, ColourStandard::Other] {
        for transfer in [ColourTransfer::Hlg, ColourTransfer::Pq] {
            assert_eq!(
                resolve(SourceProfile::Auto, tags(standard, transfer)),
                SourceProfile::Unknown
            );
        }
    }
}

#[test]
fn auto_without_a_matching_tag_is_unknown() {
    assert_eq!(resolve(SourceProfile::Auto, None), SourceProfile::Unknown);
    let untagged = tags(ColourStandard::Other, ColourTransfer::Other);
    let wide_sdr = tags(ColourStandard::Bt2020, ColourTransfer::Sdr);
    assert_eq!(
        resolve(SourceProfile::Auto, untagged),
        SourceProfile::Unknown
    );
    assert_eq!(
        resolve(SourceProfile::Auto, wide_sdr),
        SourceProfile::Unknown
    );
}

#[test]
fn auto_never_guesses_apple_log_two() {
    for standard in STANDARDS {
        for transfer in TRANSFERS {
            let resolved = resolve(SourceProfile::Auto, tags(standard, transfer));
            assert_ne!(resolved, SourceProfile::AppleLog2);
        }
    }
}

#[test]
fn an_explicit_profile_wins_over_the_tags() {
    let bt709 = tags(ColourStandard::Bt709, ColourTransfer::Sdr);
    assert_eq!(
        resolve(SourceProfile::AppleLog2, bt709),
        SourceProfile::AppleLog2
    );
    assert_eq!(resolve(SourceProfile::Rec709, None), SourceProfile::Rec709);
}

#[test]
fn profiles_and_colour_tags_use_their_wire_names() {
    let profile = serde_json::to_value(SourceProfile::AppleLog2).expect("profile encodes");
    assert_eq!(profile, json!("appleLog2"));
    let colour = ColourTags {
        standard: ColourStandard::Bt709,
        transfer: ColourTransfer::Sdr,
    };
    let encoded = serde_json::to_value(colour).expect("tags encode");
    assert_eq!(encoded, json!({ "standard": "BT709", "transfer": "SDR" }));
}

#[test]
fn an_auto_clip_leaves_its_profile_out_of_the_saved_form() {
    let value = serde_json::to_value(Clip::default()).expect("clip encodes");
    assert!(value.get("sourceProfile").is_none());
    let clip: Clip = serde_json::from_value(value).expect("clip decodes");
    assert_eq!(clip.source_profile, SourceProfile::Auto);
}

fn project_with_clip(kind: ClipKind) -> Project {
    let mut project = Project::default();
    project.media.push(Media {
        id: "m1".into(),
        kind: MediaKind::Video,
        duration_us: 10_000_000,
        ..Media::default()
    });
    let clip = Clip {
        id: "c1".into(),
        kind,
        media_id: Some("m1".into()),
        duration_us: 1_000_000,
        ..Clip::default()
    };
    project.sequences[0].tracks.push(Track {
        id: "v1".into(),
        kind: TrackKind::Video,
        clips: vec![clip],
        ..Track::default()
    });
    project
}

fn set_profile(project: &mut Project, profile: SourceProfile) -> Result<(), EditError> {
    let edit = TimelineEdit::SetSourceProfile {
        clip_id: "c1".into(),
        profile,
    };
    apply(project, Command::timeline(FIRST_SEQUENCE_ID, edit))
}

#[test]
fn set_source_profile_changes_only_the_profile_of_a_media_clip() {
    let mut project = project_with_clip(ClipKind::Media);
    let before = project.sequences[0].tracks[0].clips[0].clone();
    set_profile(&mut project, SourceProfile::AppleLog2).expect("profile is set");
    let mut expected = before;
    expected.source_profile = SourceProfile::AppleLog2;
    assert_eq!(project.sequences[0].tracks[0].clips[0], expected);
}

#[test]
fn set_source_profile_refuses_a_clip_without_media() {
    let mut project = project_with_clip(ClipKind::Title);
    let result = set_profile(&mut project, SourceProfile::Pq);
    assert!(matches!(result, Err(EditError::Invalid(_))));
    let clip = &project.sequences[0].tracks[0].clips[0];
    assert_eq!(clip.source_profile, SourceProfile::Auto);
}

#[test]
fn a_chosen_profile_survives_save_and_reopen() {
    let dir = std::env::temp_dir().join(format!("framewell-source-profile-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut project = project_with_clip(ClipKind::Media);
    set_profile(&mut project, SourceProfile::AppleLog2).expect("profile is set");
    ProjectStore::create(&dir, &project).expect("project saves");

    let (_, reopened, _) = ProjectStore::open(&dir).expect("project reopens");

    let clip = &reopened.sequences[0].tracks[0].clips[0];
    assert_eq!(clip.source_profile, SourceProfile::AppleLog2);
    let _ = fs::remove_dir_all(&dir);
}
