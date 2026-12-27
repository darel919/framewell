use std::fs;
use std::path::PathBuf;

use framewell_core::edit::{Command, History, ProjectEdit, TimelineEdit, apply};
use framewell_core::interpretation::{
    FactStatus, InputConfidence, SampleEncoding, effective_input, normalize_samples, signal_for,
};
use framewell_core::model::{
    Clip, ClipKind, ColorGrade, ColourIntent, ColourObservation, ColourSignal, ColourStandard,
    ColourTags, ColourTransfer, FIRST_SEQUENCE_ID, InputOverride, Media, MediaKind, Project,
    SequenceColourPolicy, SourceColorEvidence, Track, TrackKind,
};
use framewell_core::store::ProjectStore;
use serde_json::{Value, json};

const MEDIA: &str = "media-a";
const TRACK: &str = "track-v1";
const CLIP: &str = "clip-a";

fn tagged_video(signal: ColourSignal) -> Media {
    Media {
        id: MEDIA.into(),
        kind: MediaKind::Video,
        duration_us: 10_000_000,
        edge_hash: "edge-a".into(),
        colour_evidence: Some(Box::new(SourceColorEvidence {
            track_index: 0,
            container: vec![ColourObservation {
                signal,
                ..ColourObservation::default()
            }],
            ..SourceColorEvidence::default()
        })),
        ..Media::default()
    }
}

fn pq_signal() -> ColourSignal {
    ColourSignal {
        primaries: Some(9),
        transfer: Some(16),
        matrix: Some(9),
        full_range: Some(false),
    }
}

fn project_with(media: Media) -> Project {
    let mut project = Project::default();
    project.media.push(media);
    project.sequences[0].tracks.push(Track {
        id: TRACK.into(),
        kind: TrackKind::Video,
        ..Track::default()
    });
    project
}

fn add_clip() -> Command {
    Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::AddClip {
            track_id: TRACK.into(),
            clip: Clip {
                id: CLIP.into(),
                kind: ClipKind::Media,
                media_id: Some(MEDIA.into()),
                duration_us: 1_000_000,
                ..Clip::default()
            },
        },
    )
}

fn run(project: &mut Project, history: &mut History, command: Command) {
    let scope = command.undo_scope().expect("the edit is undoable");
    history.record(scope, project.clone());
    apply(project, command).expect("edit applies");
}

fn undo(project: &mut Project, history: &mut History) {
    let step = history
        .prepare_undo(project, FIRST_SEQUENCE_ID)
        .expect("undo prepares")
        .expect("an edit to undo");
    *project = history.commit(step);
}

fn redo(project: &mut Project, history: &mut History) {
    let step = history
        .prepare_redo(project, FIRST_SEQUENCE_ID)
        .expect("redo prepares")
        .expect("an edit to redo");
    *project = history.commit(step);
}

fn override_to(intent: ColourIntent) -> Option<InputOverride> {
    signal_for(intent, false).map(|signal| InputOverride { signal })
}

#[test]
fn first_interpreted_original_locks_automatic_master_in_the_same_edit() {
    let mut project = project_with(tagged_video(pq_signal()));
    let mut history = History::new(4);

    run(&mut project, &mut history, add_clip());

    let policy = &project.sequences[0].colour_policy;
    assert_eq!(policy.master(), Some(ColourIntent::Pq));
    assert_eq!(policy.origin_media_id.as_deref(), Some(MEDIA));

    undo(&mut project, &mut history);
    assert_eq!(
        project.sequences[0].colour_policy,
        SequenceColourPolicy::default()
    );
}

#[test]
fn probe_completion_resolves_the_pending_first_video_master() {
    let mut project = project_with(tagged_video(ColourSignal::default()));
    apply(&mut project, add_clip()).expect("unknown original can be inserted");
    assert_eq!(
        project.sequences[0]
            .colour_policy
            .pending_media_id
            .as_deref(),
        Some(MEDIA)
    );

    apply(
        &mut project,
        Command::Project(ProjectEdit::UpdateMedia {
            media: Box::new(tagged_video(pq_signal())),
        }),
    )
    .expect("probe evidence updates");

    let policy = &project.sequences[0].colour_policy;
    assert_eq!(policy.master(), Some(ColourIntent::Pq));
    assert_eq!(policy.origin_media_id.as_deref(), Some(MEDIA));
    assert_eq!(policy.pending_media_id, None);
}

#[test]
fn automatic_master_in_a_batch_follows_timeline_order() {
    let mut project = project_with(tagged_video(pq_signal()));
    project.media.push(Media {
        id: "media-b".into(),
        ..tagged_video(ColourSignal {
            primaries: Some(9),
            transfer: Some(18),
            matrix: Some(9),
            full_range: Some(false),
        })
    });
    apply(
        &mut project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::Batch {
                commands: vec![
                    TimelineEdit::AddClip {
                        track_id: TRACK.into(),
                        clip: Clip {
                            id: "later-pq".into(),
                            kind: ClipKind::Media,
                            media_id: Some(MEDIA.into()),
                            start_us: 1_000_000,
                            duration_us: 1_000_000,
                            ..Clip::default()
                        },
                    },
                    TimelineEdit::AddClip {
                        track_id: TRACK.into(),
                        clip: Clip {
                            id: "earlier-hlg".into(),
                            kind: ClipKind::Media,
                            media_id: Some("media-b".into()),
                            start_us: 0,
                            duration_us: 1_000_000,
                            ..Clip::default()
                        },
                    },
                ],
            },
        ),
    )
    .expect("video batch applies");

    let policy = &project.sequences[0].colour_policy;
    assert_eq!(policy.master(), Some(ColourIntent::Hlg));
    assert_eq!(policy.origin_media_id.as_deref(), Some("media-b"));
}

fn video_clip(clip_id: &str, media_id: &str, start_us: i64) -> Command {
    Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::AddClip {
            track_id: TRACK.into(),
            clip: Clip {
                id: clip_id.into(),
                kind: ClipKind::Media,
                media_id: Some(media_id.into()),
                start_us,
                duration_us: 1_000_000,
                ..Clip::default()
            },
        },
    )
}

#[test]
fn removing_the_unresolved_first_original_hands_automatic_to_the_next_video() {
    let mut unresolved = tagged_video(pq_signal());
    unresolved.offline = true;
    let mut project = project_with(unresolved);
    project.media.push(Media {
        id: "media-b".into(),
        ..tagged_video(pq_signal())
    });
    let mut history = History::new(4);

    run(&mut project, &mut history, add_clip());
    run(
        &mut project,
        &mut history,
        video_clip("clip-b", "media-b", 1_000_000),
    );
    assert_eq!(project.sequences[0].colour_policy.master(), None);

    apply(
        &mut project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::RemoveClip {
                clip_id: CLIP.into(),
                ripple: false,
            },
        ),
    )
    .expect("removing the unresolved first original applies");

    let policy = &project.sequences[0].colour_policy;
    assert_eq!(policy.master(), Some(ColourIntent::Pq));
    assert_eq!(policy.origin_media_id.as_deref(), Some("media-b"));
    assert_eq!(policy.pending_media_id, None);
}

#[test]
fn clip_override_outranks_asset_override_and_both_survive_undo_and_redo() {
    let mut project = project_with(tagged_video(pq_signal()));
    let mut history = History::new(8);
    run(&mut project, &mut history, add_clip());

    run(
        &mut project,
        &mut history,
        Command::Project(ProjectEdit::SetAssetInput {
            media_id: MEDIA.into(),
            assumption: false,
            input: override_to(ColourIntent::Hlg),
        }),
    );
    run(
        &mut project,
        &mut history,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::SetClipInput {
                clip_id: CLIP.into(),
                input: override_to(ColourIntent::Rec709),
            },
        ),
    );

    let clip_wins = effective_input(&project.media[0], &project.sequences[0].tracks[0].clips[0]);
    assert_eq!(clip_wins.signal.transfer, Some(1));
    assert_eq!(clip_wins.confidence, InputConfidence::ClipOverride);

    undo(&mut project, &mut history);
    let asset_wins = effective_input(&project.media[0], &project.sequences[0].tracks[0].clips[0]);
    assert_eq!(asset_wins.signal.transfer, Some(18));
    assert_eq!(asset_wins.confidence, InputConfidence::AssetOverride);

    undo(&mut project, &mut history);
    let detected = effective_input(&project.media[0], &project.sequences[0].tracks[0].clips[0]);
    assert_eq!(detected.signal.transfer, Some(16));
    assert_eq!(detected.confidence, InputConfidence::Detected);

    redo(&mut project, &mut history);
    redo(&mut project, &mut history);
    let restored = effective_input(&project.media[0], &project.sequences[0].tracks[0].clips[0]);
    assert_eq!(restored.signal.transfer, Some(1));
    assert_eq!(restored.confidence, InputConfidence::ClipOverride);
}

#[test]
fn v5_projects_open_as_legacy_policy_and_an_explicit_master_upgrades_them() {
    let project = project_with(tagged_video(pq_signal()));
    let mut body = serde_json::to_value(&project).expect("project encodes");
    body["formatVersion"] = json!(5);
    let dir = stage("legacy", &body, 5);

    let (_, mut opened, _) = ProjectStore::open(&dir).expect("v5 project opens");
    assert!(opened.sequences[0].colour_policy.legacy);
    assert_eq!(opened.sequences[0].colour_policy.master(), None);

    let mut history = History::new(4);
    run(
        &mut opened,
        &mut history,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::SetSequenceMaster {
                intent: ColourIntent::Hlg,
            },
        ),
    );
    assert!(!opened.sequences[0].colour_policy.legacy);
    assert_eq!(
        opened.sequences[0].colour_policy.master(),
        Some(ColourIntent::Hlg)
    );
}

#[test]
fn legacy_migration_leaves_sdr_pq_hlg_mixed_and_untagged_sequences_unchanged() {
    let cases = [
        ("sdr", vec![ColourIntent::Rec709]),
        ("pq", vec![ColourIntent::Pq]),
        ("hlg", vec![ColourIntent::Hlg]),
        (
            "mixed",
            vec![ColourIntent::Rec709, ColourIntent::Pq, ColourIntent::Hlg],
        ),
        ("untagged", vec![ColourIntent::Automatic]),
    ];
    for (name, intents) in cases {
        let mut project = project_with(Media::default());
        project.media.clear();
        for (index, intent) in intents.into_iter().enumerate() {
            let id = format!("media-{index}");
            let colour = match intent {
                ColourIntent::Automatic => None,
                ColourIntent::Rec709 => Some((ColourStandard::Bt709, ColourTransfer::Sdr)),
                ColourIntent::Pq => Some((ColourStandard::Bt2020, ColourTransfer::Pq)),
                ColourIntent::Hlg => Some((ColourStandard::Bt2020, ColourTransfer::Hlg)),
            };
            project.media.push(Media {
                id: id.clone(),
                colour: colour.map(|(standard, transfer)| ColourTags { standard, transfer }),
                ..Media::default()
            });
            project.sequences[0].tracks[0].clips.push(Clip {
                id: format!("clip-{index}"),
                media_id: Some(id),
                duration_us: 1_000_000,
                color: ColorGrade {
                    saturation: 0.75,
                    ..ColorGrade::default()
                },
                ..Clip::default()
            });
        }
        let body = serde_json::to_value(&project).expect("legacy fixture encodes");
        let dir = stage(name, &body, 5);
        let (_, opened, _) = ProjectStore::open(&dir).expect("legacy fixture opens");
        assert!(opened.sequences[0].colour_policy.legacy);
        assert_eq!(opened.sequences[0].tracks, project.sequences[0].tracks);
        assert_eq!(opened.media, project.media);
    }
}

#[test]
fn colour_policy_and_evidence_round_trip_through_the_saved_project() {
    let mut project = project_with(tagged_video(pq_signal()));
    apply(&mut project, add_clip()).expect("clip adds");
    let dir = scratch("round-trip");
    ProjectStore::create(&dir, &project).expect("project is created");

    let (_, reopened, _) = ProjectStore::open(&dir).expect("project reopens");

    assert_eq!(reopened, project);
    assert_eq!(
        reopened.sequences[0].colour_policy.master(),
        Some(ColourIntent::Pq)
    );
}

#[test]
fn unknown_future_colour_intent_is_refused_instead_of_defaulted() {
    let mut project = project_with(tagged_video(pq_signal()));
    apply(&mut project, add_clip()).expect("clip adds");
    let mut body = serde_json::to_value(&project).expect("project encodes");
    body["sequences"][0]["colourPolicy"]["intent"] = json!("dolbyVision");
    let dir = stage("future-intent", &body, 6);

    assert!(ProjectStore::open(&dir).is_err());
}

fn sd_601_signal() -> ColourSignal {
    ColourSignal {
        primaries: Some(6),
        transfer: Some(6),
        matrix: Some(6),
        full_range: Some(false),
    }
}

#[test]
fn a_genuine_601_sd_clip_is_neither_auto_locked_nor_read_as_rec709() {
    let mut project = project_with(tagged_video(sd_601_signal()));
    let mut history = History::new(4);
    run(&mut project, &mut history, add_clip());

    assert_eq!(project.sequences[0].colour_policy.master(), None);
    let clip = &project.sequences[0].tracks[0].clips[0];
    let input = effective_input(&project.media[0], clip);
    assert_eq!(input.signal, sd_601_signal());
    assert_eq!(input.confidence, InputConfidence::Detected);
    assert_eq!(input.facts.primaries.value, Some(6));
    assert_eq!(input.facts.matrix.value, Some(6));
}

#[test]
fn a_601_clip_converts_only_when_the_user_sets_rec709_on_that_clip() {
    let mut project = project_with(tagged_video(sd_601_signal()));
    let mut history = History::new(4);
    run(&mut project, &mut history, add_clip());
    run(
        &mut project,
        &mut history,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::SetClipInput {
                clip_id: CLIP.into(),
                input: override_to(ColourIntent::Rec709),
            },
        ),
    );

    let clip = &project.sequences[0].tracks[0].clips[0];
    let input = effective_input(&project.media[0], clip);
    assert_eq!(input.confidence, InputConfidence::ClipOverride);
    assert_eq!(input.signal.primaries, Some(1));
    assert_eq!(input.signal.matrix, Some(1));
    assert_eq!(input.facts.matrix.value, Some(6));
    assert_eq!(input.facts.primaries.value, Some(6));
}

#[test]
fn limited_and_full_range_ycbcr_reach_their_documented_endpoints() {
    assert_eq!(
        normalize_samples(SampleEncoding::LimitedYcbcr, 8, [235.0, 128.0, 128.0]),
        Some([1.0, 0.0, 0.0])
    );
    assert_eq!(
        normalize_samples(SampleEncoding::LimitedYcbcr, 10, [940.0, 512.0, 960.0]),
        Some([1.0, 0.0, 0.5])
    );
    assert_eq!(
        normalize_samples(SampleEncoding::FullYcbcr, 10, [1023.0, 512.0, 512.0]),
        Some([1.0, 0.0, 0.0])
    );
    assert_eq!(
        normalize_samples(SampleEncoding::Rgb, 8, [f32::NAN, 0.0, 0.0]),
        None
    );
}

#[test]
fn an_accepted_assumption_survives_an_evidence_refresh_but_not_a_relink() {
    let mut media = tagged_video(pq_signal());
    media.accepted_input = override_to(ColourIntent::Hlg);
    let mut project = project_with(media);

    let mut refreshed = project.media[0].clone();
    refreshed.colour_evidence = Some(Box::new(SourceColorEvidence {
        track_index: 0,
        mime: Some("video/hevc".into()),
        ..SourceColorEvidence::default()
    }));
    apply(
        &mut project,
        Command::Project(ProjectEdit::UpdateMedia {
            media: Box::new(refreshed),
        }),
    )
    .expect("evidence refresh applies");
    assert_eq!(
        project.media[0].accepted_input,
        override_to(ColourIntent::Hlg)
    );
    assert_eq!(project.media[0].source_revision, Some(1));

    let mut relinked = project.media[0].clone();
    relinked.uri = "file:///moved/original.mp4".into();
    apply(
        &mut project,
        Command::Project(ProjectEdit::UpdateMedia {
            media: Box::new(relinked),
        }),
    )
    .expect("relink applies");
    assert_eq!(project.media[0].accepted_input, None);
    assert_eq!(project.media[0].source_revision, Some(2));
}

#[test]
fn accepted_assumptions_resolve_conflicting_and_unsupported_source_fields() {
    let mut contradictory = tagged_video(pq_signal());
    contradictory
        .colour_evidence
        .as_mut()
        .expect("source evidence")
        .codec
        .push(ColourObservation {
            signal: ColourSignal {
                transfer: Some(18),
                ..ColourSignal::default()
            },
            ..ColourObservation::default()
        });
    contradictory.accepted_input = override_to(ColourIntent::Hlg);
    let clip = Clip::default();
    let resolved = effective_input(&contradictory, &clip);
    assert_eq!(resolved.facts.transfer.status, FactStatus::Contradictory);
    assert_eq!(resolved.signal.transfer, Some(18));
    assert_eq!(resolved.confidence, InputConfidence::AcceptedAssumption);

    let mut unsupported = tagged_video(ColourSignal {
        transfer: Some(u16::MAX),
        ..pq_signal()
    });
    unsupported.accepted_input = override_to(ColourIntent::Pq);
    let clip = Clip::default();
    let resolved = effective_input(&unsupported, &clip);
    assert_eq!(resolved.facts.transfer.status, FactStatus::Unsupported);
    assert_eq!(resolved.signal.transfer, Some(16));
    assert_eq!(resolved.confidence, InputConfidence::AcceptedAssumption);
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "framewell-source-interpretation-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn stage(name: &str, body: &Value, format_version: u32) -> PathBuf {
    let dir = scratch(name);
    fs::create_dir_all(&dir).expect("create store dir");
    let crc = crc32fast::hash(&serde_json::to_vec(body).expect("body bytes"));
    let envelope = json!({ "crc": crc, "formatVersion": format_version, "project": body });
    fs::write(
        dir.join("project.json"),
        serde_json::to_vec(&envelope).expect("envelope bytes"),
    )
    .expect("write project");
    dir
}

#[test]
fn decoder_plans_use_clip_transfer_matrix_and_range_without_reusing_the_asset_proxy() {
    let mut media = tagged_video(pq_signal());
    media.uri = "original.mp4".into();
    media.proxy_path = Some("proxy.mp4".into());
    media.input_override = Some(InputOverride {
        signal: pq_signal(),
    });
    let mut project = project_with(media);
    project.sequences[0].tracks[0].clips.push(Clip {
        id: CLIP.into(),
        media_id: Some(MEDIA.into()),
        duration_us: 1_000_000,
        input_override: Some(InputOverride {
            signal: ColourSignal {
                primaries: Some(1),
                transfer: Some(1),
                matrix: Some(6),
                full_range: Some(true),
            },
        }),
        ..Clip::default()
    });
    let preview = framewell_core::render::gles::frame_plan(&project, 0, (16, 16), true, true)
        .expect("preview plan");
    let need = preview.sources().next().expect("clip source plan");
    assert_eq!(need.location, "original.mp4");
    assert_eq!(need.hdr, None);
    assert_eq!(need.signal.transfer, Some(1));
    assert_eq!(need.signal.matrix, Some(6));
    assert_eq!(need.signal.full_range, Some(true));
    let scopes = framewell_core::render::scopes::plan::prepare(
        &project,
        framewell_core::render::scopes::tap::Tap::Source,
        Some(CLIP),
        0,
    )
    .expect("source scope plan");
    assert_eq!(scopes.range, Some(true));
    assert_eq!(
        scopes.needs.first().expect("scoped source").signal,
        need.signal
    );
}
