use super::*;
use serde_json::json;

fn project(transfers: &[Option<&str>], intent: &str) -> Project {
    let media: Vec<_> = transfers
        .iter()
        .enumerate()
        .map(|(index, transfer)| {
            json!({
                "id": format!("m{index}"), "kind": "video", "uri": format!("{index}.mp4"),
                "durationUs": 1_000_000, "width": 64, "height": 64,
                "colour": transfer.map(|transfer| json!({"standard": "BT2020", "transfer": transfer})),
            })
        })
        .collect();
    let clips: Vec<_> = (0..transfers.len())
        .map(|index| {
            json!({
                "id": format!("c{index}"), "mediaId": format!("m{index}"),
                "startUs": index as i64 * 1_000_000, "durationUs": 1_000_000,
            })
        })
        .collect();
    serde_json::from_value(json!({
        "activeSequenceId": "main",
        "media": media,
        "sequences": [{"id": "main", "width": 64, "height": 64,
            "colourPolicy": {"intent": intent},
            "tracks": [{"id": "v", "kind": "video", "clips": clips}]}]
    }))
    .expect("test project")
}

fn viewer(project: &Project, display: DisplayFacts) -> ViewerStatus {
    viewer_on(project, display, Renderer::Vulkan)
}

fn viewer_on(project: &Project, display: DisplayFacts, renderer: Renderer) -> ViewerStatus {
    let request = ViewerRequest {
        project: Box::new(project.clone()),
        software: false,
        proxies: false,
        grade_unavailable: false,
        source: false,
        media3: false,
        media3_lut_eight_bit: false,
        display,
    };
    viewer_status(&request, renderer)
}

fn facts(hdr_types: Option<Vec<i32>>, window_hdr: bool) -> DisplayFacts {
    DisplayFacts {
        hdr_types,
        window_hdr,
        surface_hdr: false,
    }
}

#[test]
fn hdr_preview_is_claimed_only_when_the_preview_surface_is_hdr() {
    let pq = project(&[Some("PQ"), None], "pq");
    let unconfirmed = viewer_on(
        &pq,
        facts(Some(vec![HDR_TYPE_HDR10]), true),
        Renderer::OpenGlEs,
    );
    assert_eq!(unconfirmed.transform, Transform::SdrSimulation);
    let confirmed = viewer_on(
        &pq,
        DisplayFacts {
            surface_hdr: true,
            ..facts(Some(vec![HDR_TYPE_HDR10]), true)
        },
        Renderer::OpenGlEs,
    );
    assert_eq!(
        (
            confirmed.transform,
            confirmed.reason,
            confirmed.wants_hdr_window
        ),
        (Transform::HdrPreview, None, true)
    );
}

#[test]
fn the_gles_route_requests_the_hdr_window_before_its_surface_is_drawn() {
    let pq = project(&[Some("PQ"), None], "pq");
    let unwindowed = viewer_on(
        &pq,
        facts(Some(vec![HDR_TYPE_HDR10]), false),
        Renderer::OpenGlEs,
    );
    assert_eq!(
        (
            unwindowed.transform,
            unwindowed.reason,
            unwindowed.wants_hdr_window
        ),
        (Transform::SdrSimulation, Some(Reason::WindowNotHdr), true)
    );
    let undrawn = viewer_on(
        &pq,
        facts(Some(vec![HDR_TYPE_HDR10]), true),
        Renderer::OpenGlEs,
    );
    assert_eq!(
        (undrawn.transform, undrawn.reason, undrawn.wants_hdr_window),
        (Transform::SdrSimulation, Some(Reason::SdrOutput), true)
    );
}

#[test]
fn hlg_master_needs_a_display_that_reports_hlg() {
    let hlg = project(&[Some("HLG")], "hlg");
    let pq_only = viewer_on(
        &hlg,
        facts(Some(vec![HDR_TYPE_HDR10]), true),
        Renderer::OpenGlEs,
    );
    assert_eq!(
        (pq_only.transform, pq_only.reason, pq_only.wants_hdr_window),
        (Transform::SdrSimulation, Some(Reason::DisplayNotHdr), false)
    );
    let hlg_capable = viewer_on(
        &hlg,
        DisplayFacts {
            surface_hdr: true,
            ..facts(Some(vec![HDR_TYPE_HLG]), true)
        },
        Renderer::OpenGlEs,
    );
    assert_eq!(
        (
            hlg_capable.transform,
            hlg_capable.reason,
            hlg_capable.wants_hdr_window
        ),
        (Transform::HdrPreview, None, true)
    );
}

#[test]
fn vulkan_can_present_hdr_and_software_keeps_the_sdr_simulation() {
    let pq = project(&[Some("PQ"), None], "pq");
    let confirmed = DisplayFacts {
        surface_hdr: true,
        ..facts(Some(vec![HDR_TYPE_HDR10]), true)
    };
    let vulkan = viewer_on(&pq, confirmed, Renderer::Vulkan);
    assert_eq!(
        (vulkan.transform, vulkan.reason, vulkan.wants_hdr_window),
        (Transform::HdrPreview, None, true)
    );
    let software = viewer_status(
        &ViewerRequest {
            project: Box::new(pq.clone()),
            software: true,
            proxies: false,
            grade_unavailable: false,
            source: false,
            media3: false,
            media3_lut_eight_bit: false,
            display: DisplayFacts {
                surface_hdr: true,
                ..facts(Some(vec![HDR_TYPE_HDR10]), true)
            },
        },
        Renderer::OpenGlEs,
    );
    assert_eq!(
        (
            software.transform,
            software.reason,
            software.wants_hdr_window
        ),
        (Transform::SdrSimulation, Some(Reason::SdrOutput), false)
    );
}

#[test]
fn viewer_status_tracks_display_changes_and_a_software_fallback() {
    let project = project(&[Some("PQ")], "pq");
    let mut request = ViewerRequest {
        project: Box::new(project),
        software: false,
        proxies: false,
        grade_unavailable: false,
        source: false,
        media3: false,
        media3_lut_eight_bit: false,
        display: facts(None, false),
    };
    let unreported = viewer_status(&request, Renderer::OpenGlEs);
    assert_eq!(
        (unreported.transform, unreported.reason),
        (Transform::SdrSimulation, Some(Reason::DisplayUnreported))
    );
    request.display = facts(Some(vec![HDR_TYPE_HDR10]), true);
    let surface_not_hdr = viewer_status(&request, Renderer::OpenGlEs);
    assert_eq!(
        (surface_not_hdr.transform, surface_not_hdr.reason),
        (Transform::SdrSimulation, Some(Reason::SdrOutput))
    );
    request.display.surface_hdr = true;
    let hdr_surface = viewer_status(&request, Renderer::OpenGlEs);
    assert_eq!(
        (hdr_surface.transform, hdr_surface.reason),
        (Transform::HdrPreview, None)
    );
    let software_fallback = viewer_status(&request, Renderer::Software);
    assert_eq!(
        (software_fallback.transform, software_fallback.reason),
        (Transform::SdrSimulation, Some(Reason::SdrOutput))
    );
}

#[test]
fn a_legacy_master_never_requests_or_claims_the_hdr_window() {
    let mut legacy = project(&[Some("PQ")], "pq");
    legacy.sequences[0].colour_policy.legacy = true;
    let status = viewer_on(
        &legacy,
        DisplayFacts {
            surface_hdr: true,
            ..facts(Some(vec![HDR_TYPE_HDR10]), true)
        },
        Renderer::OpenGlEs,
    );
    assert_eq!(
        (status.transform, status.reason, status.wants_hdr_window),
        (Transform::SdrSimulation, Some(Reason::SdrOutput), false)
    );
}

#[test]
fn the_local_surface_is_hdr_only_for_a_managed_pq_or_hlg_master() {
    let pq = project(&[Some("PQ")], "pq");
    let hlg = project(&[Some("HLG")], "hlg");
    let sdr = project(&[None], "rec709");
    let mut legacy = pq.clone();
    legacy.sequences[0].colour_policy.legacy = true;
    assert_eq!(local_hdr_transfer(&pq), Some(HdrTransfer::Pq));
    assert_eq!(local_hdr_transfer(&hlg), Some(HdrTransfer::Hlg));
    assert_eq!(local_hdr_transfer(&sdr), None);
    assert_eq!(local_hdr_transfer(&legacy), None);
}

#[test]
fn a_legacy_hdr_sequence_on_an_sdr_surface_simulates_the_master() {
    let mut legacy = project(&[Some("PQ")], "pq");
    legacy.sequences[0].colour_policy.legacy = true;
    let status = viewer(&legacy, facts(Some(vec![HDR_TYPE_HDR10]), true));
    assert_eq!(
        (
            status.master,
            status.transform,
            status.reason,
            status.wants_hdr_window
        ),
        (
            SequenceMaster::Pq,
            Transform::SdrSimulation,
            Some(Reason::SdrOutput),
            false
        )
    );
}

#[test]
fn native_sdr_output_simulates_the_master_even_on_an_hdr_display() {
    let project = project(&[Some("PQ"), None], "pq");
    let status = viewer(&project, facts(Some(vec![HDR_TYPE_HDR10]), true));
    assert_eq!(
        (
            status.master,
            status.transform,
            status.reason,
            status.wants_hdr_window
        ),
        (
            SequenceMaster::Pq,
            Transform::SdrSimulation,
            Some(Reason::SdrOutput),
            true
        )
    );
    let mut request = ViewerRequest {
        project: Box::new(project),
        software: false,
        proxies: false,
        grade_unavailable: false,
        source: false,
        media3: true,
        media3_lut_eight_bit: false,
        display: facts(Some(vec![HDR_TYPE_HDR10]), true),
    };
    let approximate = viewer_status(&request, Renderer::OpenGlEs);
    assert_eq!(approximate.transform, Transform::Approximate);
    assert!(!approximate.wants_hdr_window);
    request.source = true;
    assert_eq!(
        viewer_status(&request, Renderer::OpenGlEs).transform,
        Transform::Source
    );
}

#[test]
fn a_window_flag_alone_or_unresolved_input_never_claims_hdr_preview() {
    let hlg = project(&[Some("HLG")], "hlg");
    let flag_only = viewer(&hlg, facts(None, true));
    assert_eq!(
        (flag_only.transform, flag_only.reason),
        (Transform::SdrSimulation, Some(Reason::DisplayUnreported))
    );
    assert!(!flag_only.wants_hdr_window);
    let mixed = project(&[Some("PQ"), None], "automatic");
    let unresolved = viewer(&mixed, facts(Some(vec![HDR_TYPE_HDR10]), true));
    assert_eq!(
        (unresolved.master, unresolved.transform),
        (SequenceMaster::Unresolved, Transform::Provisional)
    );
}

#[test]
fn an_eight_bit_media3_lut_is_reported_only_for_a_project_with_a_lut_on_media3() {
    let mut project = project(&[None], "rec709");
    let request = |project: &Project, media3: bool| ViewerRequest {
        project: Box::new(project.clone()),
        software: false,
        proxies: false,
        grade_unavailable: false,
        source: false,
        media3,
        media3_lut_eight_bit: true,
        display: DisplayFacts::default(),
    };
    assert!(!viewer_status(&request(&project, true), Renderer::OpenGlEs).grade_lut_eight_bit);
    project.sequences[0].tracks[0].clips[0].lut_path = Some("look.cube".to_owned());
    assert!(viewer_status(&request(&project, true), Renderer::OpenGlEs).grade_lut_eight_bit);
    assert!(!viewer_status(&request(&project, false), Renderer::OpenGlEs).grade_lut_eight_bit);
}
