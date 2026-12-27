use super::*;

fn tv(id: i32) -> Display {
    Display {
        id,
        name: format!("Display {id}"),
        width: 1920,
        height: 1080,
        refresh_millihz: 59_940,
        rotation: 0,
        hdr_types: vec![],
    }
}

fn discover(monitor: &mut Monitor, displays: Vec<Display>) -> Snapshot<'_> {
    monitor.apply(Event::Discover {
        host: 7,
        active: true,
        displays,
        another_display_reported: false,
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
        another_display_reported: false,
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

fn submit(monitor: &mut Monitor, ticket: Ticket, pts_us: i64) -> Snapshot<'_> {
    monitor.apply(Event::Submitted {
        ticket,
        dropped: 0,
        pts_us,
        sample: Sample::default(),
    })
}

#[test]
fn hdmi_plugged_mid_playback_follows_the_program_and_unplug_while_scrubbing_drops_frames() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    discover(&mut monitor, vec![]);
    let plugged = discover(&mut monitor, vec![tv(8)]);
    assert_eq!(plugged.status, Status::Opening);
    let ticket = plugged.ticket;
    let program = ticket.project;
    monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    let playing = submit(&mut monitor, ticket, 1_000_000);
    assert_eq!(playing.status, Status::Active);
    assert_eq!(playing.pts_us, Some(1_000_000));
    let advanced = submit(&mut monitor, ticket, 1_033_333);
    assert_eq!(advanced.pts_us, Some(1_033_333));
    assert_eq!(
        advanced.ticket.project, program,
        "plugging in reset the program"
    );
    let scrubbed = submit(&mut monitor, ticket, 5_000_000);
    assert_eq!(scrubbed.pts_us, Some(5_000_000));

    let unplugged = discover(&mut monitor, vec![]);
    assert_eq!(unplugged.status, Status::NoDisplay);
    let late = submit(&mut monitor, ticket, 5_100_000);
    assert_eq!(late.status, Status::NoDisplay);
    assert_eq!(late.pts_us, None);

    let replugged = discover(&mut monitor, vec![tv(8)]);
    assert_ne!(replugged.ticket, ticket);
    assert_eq!(replugged.ticket.project, program);
    let fresh = replugged.ticket;
    monitor.apply(Event::Ready {
        ticket: fresh,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    let resumed = submit(&mut monitor, fresh, 5_200_000);
    assert_eq!(resumed.status, Status::Active);
    assert_eq!(resumed.pts_us, Some(5_200_000));
}

#[test]
fn background_and_blackout_keep_old_frames_out_and_never_resume_by_themselves() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let first = discover(&mut monitor, vec![tv(8)]).ticket;
    monitor.apply(Event::Ready {
        ticket: first,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    let playing = monitor.apply(Event::Submitted {
        ticket: first,
        dropped: 0,
        pts_us: 1_000_000,
        sample: Sample::default(),
    });
    assert_eq!(playing.status, Status::Active);

    let backgrounded = monitor.apply(Event::Discover {
        host: 7,
        active: false,
        displays: vec![tv(8)],
        another_display_reported: false,
        connection_changed: None,
    });
    assert_eq!(backgrounded.status, Status::Suspended);
    assert!(!backgrounded.show);
    assert!(!backgrounded.feed);
    let stale = monitor.apply(Event::Submitted {
        ticket: first,
        dropped: 0,
        pts_us: 1_033_333,
        sample: Sample::default(),
    });
    assert_eq!(stale.pts_us, None);
    let late_ready = monitor.apply(Event::Ready {
        ticket: first,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    assert_eq!(late_ready.status, Status::Suspended);

    monitor.apply(Event::Blackout { enabled: true });
    let resumed = monitor.apply(Event::Discover {
        host: 7,
        active: true,
        displays: vec![tv(8)],
        another_display_reported: false,
        connection_changed: None,
    });
    assert_eq!(resumed.status, Status::Opening);
    let ticket = resumed.ticket;
    assert_ne!(ticket, first);
    let blank = monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    assert_eq!(blank.status, Status::Blackout);
    assert!(!blank.feed);
    let held = monitor.apply(Event::Submitted {
        ticket,
        dropped: 0,
        pts_us: 2_000_000,
        sample: Sample::default(),
    });
    assert_eq!(held.status, Status::Blackout);
    assert_eq!(held.pts_us, None, "a frame was submitted through blackout");

    let released = monitor.apply(Event::Blackout { enabled: false });
    assert_eq!(released.status, Status::Waiting);
    let fresh = released.ticket;
    let next = monitor.apply(Event::Submitted {
        ticket: fresh,
        dropped: 0,
        pts_us: 2_000_000,
        sample: Sample::default(),
    });
    assert_eq!(next.status, Status::Active);
    assert_eq!(next.pts_us, Some(2_000_000));
}
