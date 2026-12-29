use super::*;

fn tv(id: i32) -> Display {
    Display {
        id,
        name: format!("Display {id}"),
        valid: true,
        presentation: true,
        width: 1920,
        height: 1080,
        refresh_millihz: 59_940,
        rotation: 0,
        hdr_types: vec![],
        modes: vec![],
    }
}

fn discover(monitor: &mut Monitor, displays: Vec<Display>) -> Snapshot<'_> {
    monitor.apply(Event::Discover {
        host: 7,
        active: true,
        reported_displays: displays.clone(),
        displays,
        connection_changed: None,
    })
}

fn project<'a>(monitor: &'a mut Monitor, key: &str) -> Snapshot<'a> {
    monitor.apply(Event::Program {
        key: Some(key.into()),
        picture: None,
        master: Master::Sdr,
        signal: Signal::Sdr8,
        hdr_route: false,
        rate: None,
        source: MonitorSource::Software,
        identity: None,
    })
}

#[test]
fn disconnect_and_reused_display_id_ignore_old_surface_callbacks() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let obsolete = discover(&mut monitor, vec![tv(8)]).ticket;
    discover(&mut monitor, vec![]);
    let current = discover(&mut monitor, vec![tv(8)]).ticket;
    assert_ne!(obsolete, current);
    let old = monitor.apply(Event::Ready {
        ticket: obsolete,
        width: 1280,
        height: 720,
        replaced: false,
        hdr: 0,
    });
    assert_eq!(old.status, Status::Opening);
    monitor.apply(Event::Ready {
        ticket: current,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    let duplicate_dismissal = monitor.apply(Event::Failed { ticket: obsolete });
    assert_eq!(duplicate_dismissal.status, Status::Waiting);
    let first = monitor.apply(Event::Submitted {
        ticket: current,
        dropped: 0,
        pts_us: 2_000_000,
        sample: Sample::default(),
    });
    assert_eq!(first.status, Status::Active);
    assert_eq!(first.pts_us, Some(2_000_000));
}

#[test]
fn project_boundary_blackout_and_off_reject_in_flight_frames() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let old = discover(&mut monitor, vec![tv(8)]).ticket;
    monitor.apply(Event::Ready {
        ticket: old,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    let window = monitor.snapshot().window_generation;
    let next = project(&mut monitor, "b");
    assert_ne!(old.project, next.ticket.project);
    assert_eq!(next.window_generation, window);
    assert_eq!(
        monitor
            .apply(Event::Submitted {
                ticket: old,
                dropped: 0,
                pts_us: 42,
                sample: Sample::default(),
            })
            .pts_us,
        None
    );
    monitor.apply(Event::Blackout { enabled: true });
    discover(&mut monitor, vec![]);
    let ticket = discover(&mut monitor, vec![tv(8)]).ticket;
    let blank = monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    assert_eq!(blank.status, Status::Blackout);
    assert!(blank.show);
    assert!(!blank.feed);
    monitor.apply(Event::Off { off: true });
    assert_eq!(discover(&mut monitor, vec![tv(8)]).status, Status::Off);
    assert!(!Monitor::new(true).snapshot().show);
}

#[test]
fn selection_uses_platform_order_excludes_host_and_keeps_equivalent_window() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let first = discover(&mut monitor, vec![tv(7), tv(8), tv(9)]);
    assert_eq!(first.display.map(|d| d.id), Some(8));
    let ticket = first.ticket;
    assert_eq!(discover(&mut monitor, vec![tv(9), tv(8)]).ticket, ticket);
    assert_eq!(
        monitor.apply(Event::Select { id: 9 }).display.map(|d| d.id),
        Some(9)
    );
    let selected = monitor.snapshot().ticket;
    let mut mode_changed = tv(9);
    mode_changed.refresh_millihz = 50_000;
    assert_ne!(
        discover(&mut monitor, vec![tv(8), mode_changed]).ticket,
        selected
    );
    assert_eq!(
        discover(&mut monitor, vec![tv(8)]).display.map(|d| d.id),
        Some(8)
    );
}

#[test]
fn discovery_rejects_invalid_and_non_presentation_displays_in_rust() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let mut invalid = tv(8);
    invalid.valid = false;
    let mut non_presentation = tv(9);
    non_presentation.presentation = false;
    let opening = discover(&mut monitor, vec![invalid, non_presentation, tv(10)]);
    assert_eq!(opening.status, Status::Opening);
    assert_eq!(opening.display.map(|display| display.id), Some(10));

    let mut external = tv(9);
    external.presentation = false;
    let unavailable = monitor.apply(Event::Discover {
        host: 7,
        active: true,
        displays: vec![],
        reported_displays: vec![external],
        connection_changed: None,
    });
    assert_eq!(unavailable.status, Status::NoPresentation);
    assert_eq!(unavailable.display, None);
}

#[test]
fn switching_program_sources_keeps_the_window_but_rejects_old_frames() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let opening = discover(&mut monitor, vec![tv(8)]);
    let window_generation = opening.window_generation;
    let previous = opening.ticket;
    monitor.apply(Event::Ready {
        ticket: previous,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    monitor.apply(Event::Submitted {
        ticket: previous,
        dropped: 0,
        pts_us: 1_000_000,
        sample: Sample::default(),
    });

    let switched = monitor.apply(Event::Program {
        key: Some("a".into()),
        picture: None,
        master: Master::Sdr,
        signal: Signal::Sdr8,
        hdr_route: false,
        rate: None,
        source: MonitorSource::Gpu,
        identity: None,
    });
    assert_eq!(switched.source, MonitorSource::Gpu);
    assert_eq!(switched.window_generation, window_generation);
    assert_ne!(switched.ticket.surface, previous.surface);
    let stale = monitor.apply(Event::Submitted {
        ticket: previous,
        dropped: 0,
        pts_us: 1_033_333,
        sample: Sample::default(),
    });
    assert_eq!(stale.pts_us, None);
}

#[test]
fn failed_window_retries_only_on_changed_configuration_or_resume() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let ticket = discover(&mut monitor, vec![tv(8)]).ticket;
    assert_eq!(
        monitor.apply(Event::Failed { ticket }).status,
        Status::Failed
    );
    assert_eq!(discover(&mut monitor, vec![tv(8)]).status, Status::Failed);
    monitor.apply(Event::Discover {
        host: 7,
        active: false,
        displays: vec![],
        reported_displays: vec![],
        connection_changed: None,
    });
    assert_eq!(discover(&mut monitor, vec![tv(8)]).status, Status::Opening);
}

#[test]
fn inaccessible_preferred_display_falls_back_and_resize_ignores_old_submissions() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let first = discover(&mut monitor, vec![tv(8), tv(9)]).ticket;
    let fallback = monitor.apply(Event::Failed { ticket: first });
    assert_eq!(fallback.display.map(|display| display.id), Some(9));
    let ticket = fallback.ticket;
    monitor.apply(Event::Ready {
        ticket,
        width: 1280,
        height: 720,
        replaced: false,
        hdr: 0,
    });
    let resized = monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: true,
        hdr: 0,
    });
    let fresh = resized.ticket;
    assert_ne!(fresh, ticket);
    assert_eq!(
        monitor
            .apply(Event::Submitted {
                ticket,
                dropped: 0,
                pts_us: 100,
                sample: Sample::default(),
            })
            .status,
        Status::Waiting
    );
    assert_eq!(
        monitor
            .apply(Event::Submitted {
                ticket: fresh,
                dropped: 0,
                pts_us: 100,
                sample: Sample::default(),
            })
            .status,
        Status::Active
    );
}

#[test]
fn hdr_probe_and_submission_belong_to_the_matching_surface_generation() {
    let mut monitor = Monitor::new(false);
    monitor.apply(Event::Program {
        key: Some("hdr project".into()),
        picture: None,
        master: Master::Pq,
        signal: Signal::SdrSimulation8,
        hdr_route: true,
        rate: None,
        source: MonitorSource::Software,
        identity: None,
    });
    let mut display = tv(8);
    display.hdr_types = vec![2, 3];
    let starting = discover(&mut monitor, vec![display.clone()]);
    assert_eq!(starting.hdr_request, 1);
    assert_eq!(starting.path, OutputPath::Unavailable);
    let pq = starting.ticket;
    let ready = |ticket, hdr| Event::Ready {
        ticket,
        hdr,
        width: 1920,
        height: 1080,
        replaced: false,
    };
    assert!(!monitor.apply(ready(pq, 2)).feed);
    let confirmed = monitor.apply(ready(pq, 1));
    assert_eq!(confirmed.path, OutputPath::Pq);
    assert!(!confirmed.reveal);

    let active = monitor.apply(Event::Submitted {
        ticket: pq,
        dropped: 0,
        pts_us: 24_000,
        sample: Sample::default(),
    });
    assert!(active.reveal);
    let fallback = monitor.apply(Event::HdrFailed { ticket: pq });
    assert_eq!(fallback.path, OutputPath::PqInSdr);
    assert_eq!(fallback.hdr_request, 0);
    assert!(!fallback.reveal);
    let sdr = fallback.ticket;
    assert!(!monitor.apply(ready(pq, 1)).feed);
    assert_eq!(monitor.apply(ready(sdr, 0)).path, OutputPath::PqInSdr);
    assert_eq!(discover(&mut monitor, vec![display.clone()]).ticket, sdr);

    display.hdr_types = vec![3];
    let hlg_only = discover(&mut monitor, vec![display.clone()]);
    assert_eq!(hlg_only.hdr_request, 0);
    assert_eq!(hlg_only.path, OutputPath::PqInSdr);
    display.hdr_types = vec![2];
    let retry = discover(&mut monitor, vec![display]);
    assert_eq!(retry.hdr_request, 1);
    assert_eq!(retry.path, OutputPath::Unavailable);
}

#[test]
fn first_submission_is_measured_once_for_each_surface_generation() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let ticket = discover(&mut monitor, vec![tv(8)]).ticket;
    monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    let timed = |ready_us, external_us| Sample {
        ready_us: Some(ready_us),
        local_us: None,
        external_us: Some(external_us),
        render_us: None,
    };
    let first = monitor.apply(Event::Submitted {
        ticket,
        dropped: 0,
        pts_us: 1,
        sample: timed(100, 130),
    });
    assert_eq!(first.first_submission_us, Some(30));
    let second = monitor.apply(Event::Submitted {
        ticket,
        dropped: 0,
        pts_us: 2,
        sample: timed(200, 260),
    });
    assert_eq!(second.first_submission_us, Some(30));
    let resized = monitor.apply(Event::Ready {
        ticket,
        width: 1280,
        height: 720,
        replaced: true,
        hdr: 0,
    });
    assert_eq!(resized.first_submission_us, None);
    let fresh = resized.ticket;
    let again = monitor.apply(Event::Submitted {
        ticket: fresh,
        dropped: 0,
        pts_us: 3,
        sample: timed(300, 345),
    });
    assert_eq!(again.first_submission_us, Some(45));
}

#[test]
fn thirty_attach_and_remove_cycles_never_let_a_stale_surface_submit() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    for cycle in 0..30 {
        let pending = discover(&mut monitor, vec![tv(8)]).ticket;
        let removed = discover(&mut monitor, vec![]);
        assert_eq!(removed.status, Status::NoDisplay, "cycle {cycle}");
        let late_ready = monitor.apply(Event::Ready {
            ticket: pending,
            width: 1920,
            height: 1080,
            replaced: false,
            hdr: 0,
        });
        assert_eq!(late_ready.status, Status::NoDisplay, "cycle {cycle}");
        let late_submit = monitor.apply(Event::Submitted {
            ticket: pending,
            dropped: 0,
            pts_us: 2_000_000,
            sample: Sample::default(),
        });
        assert_eq!(late_submit.status, Status::NoDisplay, "cycle {cycle}");
    }
    let current = discover(&mut monitor, vec![tv(8)]).ticket;
    monitor.apply(Event::Ready {
        ticket: current,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    let first = monitor.apply(Event::Submitted {
        ticket: current,
        dropped: 0,
        pts_us: 2_000_000,
        sample: Sample::default(),
    });
    assert_eq!(first.status, Status::Active);
}

#[test]
fn audio_drift_is_measured_from_the_first_frame_of_each_surface() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let ticket = discover(&mut monitor, vec![tv(8)]).ticket;
    monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    monitor.apply(Event::Submitted {
        ticket,
        dropped: 0,
        pts_us: 1_000_000,
        sample: Sample::default(),
    });
    let anchored = monitor.apply(Event::Playhead {
        ticket,
        clock_us: 1_020_000,
    });
    assert_eq!(anchored.audio_drift_us, Some(0));
    monitor.apply(Event::Submitted {
        ticket,
        dropped: 0,
        pts_us: 2_000_000,
        sample: Sample::default(),
    });
    let ahead = monitor.apply(Event::Playhead {
        ticket,
        clock_us: 2_050_000,
    });
    assert_eq!(ahead.audio_drift_us, Some(30_000));
    assert_eq!(ahead.audio_drift_worst_us, Some(30_000));
    let behind = monitor.apply(Event::Playhead {
        ticket,
        clock_us: 1_990_000,
    });
    assert_eq!(behind.audio_drift_us, Some(-30_000));
    assert_eq!(behind.audio_drift_worst_us, Some(30_000));
}

#[test]
fn graphics_memory_is_reported_only_when_the_platform_gave_a_value() {
    let mut monitor = Monitor::new(false);
    assert_eq!(monitor.snapshot().graphics_kib, None);
    let reported = monitor.apply(Event::GraphicsMemory { kib: Some(204_800) });
    assert_eq!(reported.graphics_kib, Some(204_800));
    let unavailable = monitor.apply(Event::GraphicsMemory { kib: None });
    assert_eq!(unavailable.graphics_kib, None);
}

#[path = "state_tests_lifecycle.rs"]
mod lifecycle;
