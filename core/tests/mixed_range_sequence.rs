use framewell_core::color::hdr::pq_oetf;
use framewell_core::color::master::{Contributor, Master, encode_composite, to_composite};
use framewell_core::edit::{Command, ProjectEdit, TimelineEdit, apply};
use framewell_core::model::{
    Clip, ClipKind, ColourIntent, ColourObservation, ColourSignal, ColourStandard, ColourTags,
    ColourTransfer, FIRST_SEQUENCE_ID, Media, MediaKind, Project, SequenceColourPolicy,
    SourceColorEvidence, Track, TrackKind,
};

const TRACK_ID: &str = "video-1";
const CLIP_US: i64 = 1_000_000;

fn media(id: &str, transfer: ColourTransfer) -> Media {
    Media {
        id: id.into(),
        uri: format!("content://{id}"),
        duration_us: 20 * CLIP_US,
        kind: MediaKind::Video,
        colour: Some(ColourTags {
            standard: if transfer == ColourTransfer::Sdr {
                ColourStandard::Bt709
            } else {
                ColourStandard::Bt2020
            },
            transfer,
        }),
        ..Media::default()
    }
}

fn probed_media(id: &str, transfer: ColourTransfer, transfer_code: u16) -> Media {
    let mut original = media(id, transfer);
    original.colour_evidence = Some(Box::new(SourceColorEvidence {
        container: vec![ColourObservation {
            signal: ColourSignal {
                primaries: Some(if transfer == ColourTransfer::Sdr {
                    1
                } else {
                    9
                }),
                transfer: Some(transfer_code),
                matrix: Some(if transfer == ColourTransfer::Sdr {
                    1
                } else {
                    9
                }),
                full_range: Some(false),
            },
            ..ColourObservation::default()
        }],
        ..SourceColorEvidence::default()
    }));
    original
}

fn project_with(media: Vec<Media>) -> Project {
    let mut project = Project {
        media,
        ..Project::default()
    };
    project.sequences[0].tracks.push(Track {
        id: TRACK_ID.into(),
        kind: TrackKind::Video,
        ..Track::default()
    });
    project
}

fn set_master(project: &mut Project, intent: ColourIntent) {
    apply(
        project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::SetSequenceMaster { intent },
        ),
    )
    .expect("sequence master changes");
}

fn add_clip(
    project: &mut Project,
    id: &str,
    media_id: Option<&str>,
    start_us: i64,
    kind: ClipKind,
) {
    apply(
        project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::AddClip {
                track_id: TRACK_ID.into(),
                clip: Clip {
                    id: id.into(),
                    kind,
                    media_id: media_id.map(str::to_owned),
                    start_us,
                    duration_us: CLIP_US,
                    ..Clip::default()
                },
            },
        ),
    )
    .expect("clip adds");
}

#[test]
fn m01_sdr_master_stays_locked_and_hdr_highlights_remain_separated_before_mapping() {
    let mut project = project_with(vec![
        media("sdr-a", ColourTransfer::Sdr),
        media("pq", ColourTransfer::Pq),
        media("hlg", ColourTransfer::Hlg),
        media("sdr-b", ColourTransfer::Sdr),
    ]);
    set_master(&mut project, ColourIntent::Rec709);
    for (index, id) in ["sdr-a", "pq", "hlg", "sdr-b"].into_iter().enumerate() {
        add_clip(
            &mut project,
            id,
            Some(id),
            index as i64 * CLIP_US,
            ClipKind::Media,
        );
    }
    assert_eq!(
        project.sequences[0].colour_policy.master(),
        Some(ColourIntent::Rec709)
    );
    let encoded = [1000.0, 2000.0].map(|nits| {
        let code = pq_oetf(nits) as f32;
        let composite = to_composite(Contributor::Pq, Master::Sdr, [code; 3], Default::default());
        encode_composite(Master::Sdr, ColourTransfer::Sdr, composite)[0]
    });
    assert!(encoded[1] > encoded[0]);
    assert_eq!(
        encoded.map(|code| (code * 1023.0).round() as u16),
        [1017, 1019]
    );
}

#[test]
fn m02_and_m03_pq_and_hlg_masters_survive_sdr_majority_reversal() {
    for (intent, hdr_transfer) in [
        (ColourIntent::Pq, ColourTransfer::Pq),
        (ColourIntent::Hlg, ColourTransfer::Hlg),
    ] {
        let mut assets = (0..10)
            .map(|index| media(&format!("hdr-{index}"), hdr_transfer))
            .collect::<Vec<_>>();
        assets.extend((0..12).map(|index| media(&format!("sdr-{index}"), ColourTransfer::Sdr)));
        let mut project = project_with(assets);
        set_master(&mut project, intent);
        for index in 0..10 {
            add_clip(
                &mut project,
                &format!("hdr-clip-{index}"),
                Some(&format!("hdr-{index}")),
                index * CLIP_US,
                ClipKind::Media,
            );
        }
        for index in 0..12 {
            add_clip(
                &mut project,
                &format!("sdr-clip-{index}"),
                Some(&format!("sdr-{index}")),
                (10 + index) * CLIP_US,
                ClipKind::Media,
            );
        }
        assert_eq!(project.sequences[0].colour_policy.master(), Some(intent));
    }
}

#[test]
fn m04_explicit_hdr_master_survives_removing_hdr_clips_and_reopening_project_data() {
    let mut project = project_with(vec![
        media("pq-a", ColourTransfer::Pq),
        media("pq-b", ColourTransfer::Pq),
        media("sdr-a", ColourTransfer::Sdr),
        media("sdr-b", ColourTransfer::Sdr),
    ]);
    set_master(&mut project, ColourIntent::Pq);
    add_clip(&mut project, "pq-clip-a", Some("pq-a"), 0, ClipKind::Media);
    add_clip(
        &mut project,
        "sdr-clip-a",
        Some("sdr-a"),
        CLIP_US,
        ClipKind::Media,
    );
    add_clip(
        &mut project,
        "pq-clip-b",
        Some("pq-b"),
        2 * CLIP_US,
        ClipKind::Media,
    );
    add_clip(
        &mut project,
        "sdr-clip-b",
        Some("sdr-b"),
        3 * CLIP_US,
        ClipKind::Media,
    );
    for id in ["pq-clip-a", "pq-clip-b"] {
        apply(
            &mut project,
            Command::timeline(
                FIRST_SEQUENCE_ID,
                TimelineEdit::RemoveClip {
                    clip_id: id.into(),
                    ripple: false,
                },
            ),
        )
        .expect("HDR clip removes");
    }
    let bytes = serde_json::to_vec(&project).expect("project serializes");
    let reopened: Project = serde_json::from_slice(&bytes).expect("project reopens");
    assert_eq!(
        reopened.sequences[0].colour_policy.master(),
        Some(ColourIntent::Pq)
    );
}

#[test]
fn m05_titles_do_not_lock_automatic_and_unknown_first_video_prompts_once() {
    let mut unknown = Media {
        id: "unknown".into(),
        uri: "content://unknown".into(),
        duration_us: 4 * CLIP_US,
        ..Media::default()
    };
    unknown.colour_evidence = Some(Box::new(
        framewell_core::model::SourceColorEvidence::default(),
    ));
    let pq = Media {
        colour_evidence: Some(Box::new(framewell_core::model::SourceColorEvidence {
            container: vec![ColourObservation {
                signal: ColourSignal {
                    primaries: Some(9),
                    transfer: Some(16),
                    matrix: Some(9),
                    full_range: Some(false),
                },
                ..ColourObservation::default()
            }],
            ..framewell_core::model::SourceColorEvidence::default()
        })),
        ..media("pq", ColourTransfer::Pq)
    };
    let mut project = project_with(vec![unknown, pq]);
    add_clip(&mut project, "title", None, 0, ClipKind::Title);
    assert_eq!(
        project.sequences[0].colour_policy,
        SequenceColourPolicy::default()
    );
    add_clip(
        &mut project,
        "unknown-clip",
        Some("unknown"),
        CLIP_US,
        ClipKind::Media,
    );
    add_clip(
        &mut project,
        "pq-clip",
        Some("pq"),
        2 * CLIP_US,
        ClipKind::Media,
    );
    assert_eq!(project.sequences[0].colour_policy.automatic_master, None);
    assert_eq!(
        project.sequences[0]
            .colour_policy
            .pending_media_id
            .as_deref(),
        Some("unknown")
    );

    let pq = Media {
        colour_evidence: Some(Box::new(framewell_core::model::SourceColorEvidence {
            container: vec![ColourObservation {
                signal: ColourSignal {
                    primaries: Some(9),
                    transfer: Some(16),
                    matrix: Some(9),
                    full_range: Some(false),
                },
                ..ColourObservation::default()
            }],
            ..framewell_core::model::SourceColorEvidence::default()
        })),
        ..media("timeline-pq", ColourTransfer::Pq)
    };
    let hlg = Media {
        id: "timeline-hlg".into(),
        uri: "content://timeline-hlg".into(),
        duration_us: 4 * CLIP_US,
        colour_evidence: Some(Box::new(framewell_core::model::SourceColorEvidence {
            container: vec![ColourObservation {
                signal: ColourSignal {
                    primaries: Some(9),
                    transfer: Some(18),
                    matrix: Some(9),
                    full_range: Some(false),
                },
                ..ColourObservation::default()
            }],
            ..framewell_core::model::SourceColorEvidence::default()
        })),
        ..Media::default()
    };
    let mut out_of_probe_order = project_with(vec![pq, hlg]);
    set_master(&mut out_of_probe_order, ColourIntent::Rec709);
    add_clip(
        &mut out_of_probe_order,
        "later-pq",
        Some("timeline-pq"),
        2 * CLIP_US,
        ClipKind::Media,
    );
    add_clip(
        &mut out_of_probe_order,
        "earlier-hlg",
        Some("timeline-hlg"),
        CLIP_US,
        ClipKind::Media,
    );
    set_master(&mut out_of_probe_order, ColourIntent::Automatic);
    assert_eq!(
        out_of_probe_order.sequences[0].colour_policy.master(),
        Some(ColourIntent::Hlg)
    );
}

#[test]
fn automatic_pending_source_follows_a_new_earlier_video_in_timeline_order() {
    let mut unknown = media("unknown", ColourTransfer::Other);
    unknown.colour_evidence = Some(Box::new(SourceColorEvidence::default()));
    let mut project = project_with(vec![
        unknown,
        probed_media("later-pq", ColourTransfer::Pq, 16),
        probed_media("earlier-hlg", ColourTransfer::Hlg, 18),
    ]);
    add_clip(
        &mut project,
        "unknown-clip",
        Some("unknown"),
        CLIP_US,
        ClipKind::Media,
    );
    add_clip(
        &mut project,
        "later-pq-clip",
        Some("later-pq"),
        2 * CLIP_US,
        ClipKind::Media,
    );
    assert_eq!(
        project.sequences[0]
            .colour_policy
            .pending_media_id
            .as_deref(),
        Some("unknown")
    );

    add_clip(
        &mut project,
        "earlier-hlg-clip",
        Some("earlier-hlg"),
        0,
        ClipKind::Media,
    );

    let policy = &project.sequences[0].colour_policy;
    assert_eq!(policy.master(), Some(ColourIntent::Hlg));
    assert_eq!(policy.origin_media_id.as_deref(), Some("earlier-hlg"));
    assert_eq!(policy.pending_media_id, None);
}

#[test]
fn m09_duplicate_and_queued_snapshot_keep_independent_sequence_masters() {
    let mut project = project_with(vec![media("pq", ColourTransfer::Pq)]);
    set_master(&mut project, ColourIntent::Pq);
    let queued_snapshot = project.clone();
    let snapshot = "3a7bd3e2360a3d29eea436fcfb7e44c735d117c42d1c1835420b6b9942dd4f1b";
    let queued = framewell_core::export::call(serde_json::json!({
        "op": "batchAdd",
        "queue": "",
        "job": {
            "id": "m09-export",
            "projectName": "Framewell",
            "sequenceId": FIRST_SEQUENCE_ID,
            "snapshotSha256": snapshot,
            "preset": {
                "id": "hevc-main10",
                "videoMime": "video/hevc",
                "videoBitrate": 12000000,
                "frameRate": {"num": 30, "den": 1},
                "hdr": true,
                "shortEdge": 1080,
                "delivery": null,
            },
            "hdrOverride": "pq",
            "audioOnly": false,
            "startUs": 0,
        },
    }))
    .expect("export queues with its captured target");
    let queue = queued["queue"]
        .as_str()
        .expect("queued export serializes")
        .to_owned();
    apply(
        &mut project,
        Command::Project(ProjectEdit::DuplicateSequence {
            sequence_id: FIRST_SEQUENCE_ID.into(),
            name: "SDR proof".into(),
        }),
    )
    .expect("sequence duplicates");
    let duplicate_id = project.active_sequence_id.clone();
    let change = Command::timeline(
        &duplicate_id,
        TimelineEdit::SetSequenceMaster {
            intent: ColourIntent::Rec709,
        },
    );
    let before_change = project.clone();
    apply(&mut project, change.clone()).expect("duplicate master changes");
    let mut history = framewell_core::edit::History::new(4);
    history.record(
        change.undo_scope().expect("master change is undoable"),
        before_change,
    );
    assert_eq!(
        project
            .sequence(FIRST_SEQUENCE_ID)
            .expect("original sequence remains")
            .colour_policy
            .master(),
        Some(ColourIntent::Pq)
    );
    assert_eq!(
        project
            .sequence(&duplicate_id)
            .expect("duplicate sequence remains")
            .colour_policy
            .master(),
        Some(ColourIntent::Rec709)
    );
    assert_eq!(
        queued_snapshot.sequences[0].colour_policy.master(),
        Some(ColourIntent::Pq)
    );
    let undo = history
        .prepare_undo(&project, &duplicate_id)
        .expect("undo prepares")
        .expect("master change is available to undo");
    project = history.commit(undo);
    assert_eq!(
        project
            .sequence(&duplicate_id)
            .expect("duplicate sequence remains")
            .colour_policy
            .master(),
        Some(ColourIntent::Pq)
    );
    let redo = history
        .prepare_redo(&project, &duplicate_id)
        .expect("redo prepares")
        .expect("master change is available to redo");
    project = history.commit(redo);
    assert_eq!(
        project
            .sequence(&duplicate_id)
            .expect("duplicate sequence remains")
            .colour_policy
            .master(),
        Some(ColourIntent::Rec709)
    );
    let next = framewell_core::export::call(serde_json::json!({
        "op": "batchNext",
        "queue": queue,
    }))
    .expect("queued export starts");
    assert_eq!(next["job"]["sequenceId"], FIRST_SEQUENCE_ID);
    assert_eq!(next["job"]["snapshotSha256"], snapshot);
    assert_eq!(next["job"]["hdrOverride"], "pq");
}

fn sdr_patch_code(project: &Project) -> [u16; 3] {
    let master = project.sequences[0]
        .colour_policy
        .master()
        .and_then(Master::of)
        .expect("sequence has an explicit master");
    let composite = to_composite(Contributor::Sdr, master, [0.5; 3], Default::default());
    encode_composite(master, ColourTransfer::Sdr, composite)
        .map(|channel| (channel * 255.0).round() as u16)
}

#[test]
fn m01_pq_and_hlg_inserted_between_sdr_clips_five_and_six_leave_the_sdr_master_and_patch_unchanged()
{
    let sdr_media: Vec<Media> = (0..10)
        .map(|index| media(&format!("sdr-{index}"), ColourTransfer::Sdr))
        .collect();
    let mut project = project_with(sdr_media.clone());
    set_master(&mut project, ColourIntent::Rec709);
    for index in 0..10_usize {
        add_clip(
            &mut project,
            &format!("sdr-{index}"),
            Some(&format!("sdr-{index}")),
            index as i64 * CLIP_US,
            ClipKind::Media,
        );
    }
    let before = sdr_patch_code(&project);
    let mut with_inserts = project_with(
        sdr_media
            .into_iter()
            .chain([
                media("pq", ColourTransfer::Pq),
                media("hlg", ColourTransfer::Hlg),
            ])
            .collect(),
    );
    set_master(&mut with_inserts, ColourIntent::Rec709);
    for index in 0..5_usize {
        add_clip(
            &mut with_inserts,
            &format!("sdr-{index}"),
            Some(&format!("sdr-{index}")),
            index as i64 * CLIP_US,
            ClipKind::Media,
        );
    }
    add_clip(
        &mut with_inserts,
        "pq",
        Some("pq"),
        5 * CLIP_US,
        ClipKind::Media,
    );
    add_clip(
        &mut with_inserts,
        "hlg",
        Some("hlg"),
        6 * CLIP_US,
        ClipKind::Media,
    );
    for index in 5..10_usize {
        add_clip(
            &mut with_inserts,
            &format!("sdr-{index}"),
            Some(&format!("sdr-{index}")),
            (index as i64 + 2) * CLIP_US,
            ClipKind::Media,
        );
    }
    assert_eq!(
        with_inserts.sequences[0].colour_policy.master(),
        Some(ColourIntent::Rec709)
    );
    assert_eq!(sdr_patch_code(&with_inserts), before);
}
