use super::*;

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
        reported_displays: vec![tv(8)],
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
        reported_displays: vec![tv(8)],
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

fn program_on<'a>(
    monitor: &'a mut Monitor,
    key: &str,
    master: Master,
    signal: Signal,
    hdr_route: bool,
) -> Snapshot<'a> {
    monitor.apply(Event::Program {
        key: Some(key.into()),
        picture: None,
        master,
        signal,
        hdr_route,
        rate: None,
        source: MonitorSource::Software,
        identity: None,
    })
}

#[test]
fn a_tv_attached_before_launch_shows_the_paused_frame_without_play() {
    let mut monitor = Monitor::new(false);
    assert_eq!(
        discover(&mut monitor, vec![tv(8)]).status,
        Status::Suspended
    );
    let opening = project(&mut monitor, "a");
    assert_eq!(opening.display.map(|display| display.id), Some(8));
    assert_eq!(opening.status, Status::Opening);
    let ticket = opening.ticket;
    let waiting = monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    assert_eq!(waiting.status, Status::Waiting);
    assert!(waiting.feed);
    let paused = submit(&mut monitor, ticket, 4_500_000);
    assert_eq!(paused.status, Status::Active);
    assert_eq!(paused.pts_us, Some(4_500_000));
}

#[test]
fn grade_trim_and_undo_keep_the_program_surface_and_a_sequence_switch_drops_stale_frames() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let opening = discover(&mut monitor, vec![tv(8)]);
    let surface = opening.ticket;
    let generation = opening.window_generation;
    monitor.apply(Event::Ready {
        ticket: surface,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 0,
    });
    submit(&mut monitor, surface, 1_000_000);
    let graded = program_on(&mut monitor, "a", Master::Sdr, Signal::Sdr8, false);
    assert_eq!(graded.ticket, surface);
    assert_eq!(graded.window_generation, generation);
    assert_eq!(graded.status, Status::Active);
    let stepped = submit(&mut monitor, surface, 1_040_000);
    assert_eq!(stepped.pts_us, Some(1_040_000));
    let switched = program_on(&mut monitor, "b", Master::Sdr, Signal::Sdr8, false);
    let current = switched.ticket;
    assert_ne!(current.project, surface.project);
    assert_eq!(switched.window_generation, generation);
    assert_eq!(switched.status, Status::Waiting);
    let stale = submit(&mut monitor, surface, 2_000_000);
    assert_eq!(stale.pts_us, None);
    assert_eq!(stale.status, Status::Waiting);
    let fresh = submit(&mut monitor, current, 2_100_000);
    assert_eq!(fresh.status, Status::Active);
    assert_eq!(fresh.pts_us, Some(2_100_000));
}

#[test]
fn external_output_changes_leave_the_local_program_identity_and_path_unchanged() {
    let mut monitor = Monitor::new(false);
    discover(&mut monitor, vec![tv(8)]);
    let local = program_on(&mut monitor, "a", Master::Pq, Signal::SdrSimulation8, true);
    let (identity, local_path) = (local.ticket.project, local.path);
    assert_eq!(local_path, OutputPath::PqInSdr);
    let changes = [
        Event::Off { off: true },
        Event::Off { off: false },
        Event::Select { id: 8 },
        Event::Blackout { enabled: true },
        Event::Blackout { enabled: false },
        Event::Pattern { enabled: true },
        Event::Pattern { enabled: false },
        Event::Viewing {
            viewing: SdrViewing::Srgb,
        },
    ];
    for change in changes {
        let after = monitor.apply(change);
        assert_eq!((after.ticket.project, after.path), (identity, local_path));
    }
}

#[test]
fn removing_an_hdr_tv_keeps_the_pq_master_and_returns_the_local_view_exactly() {
    let mut reference = Monitor::new(false);
    let local_only = program_on(
        &mut reference,
        "a",
        Master::Pq,
        Signal::SdrSimulation8,
        true,
    )
    .path;
    let mut monitor = Monitor::new(false);
    discover(
        &mut monitor,
        vec![Display {
            hdr_types: vec![2],
            ..tv(8)
        }],
    );
    let connected = program_on(&mut monitor, "a", Master::Pq, Signal::SdrSimulation8, true);
    let (identity, ticket) = (connected.ticket.project, connected.ticket);
    assert_eq!(connected.path, OutputPath::Unavailable);
    monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: false,
        hdr: 1,
    });
    assert_eq!(monitor.master, Master::Pq);
    assert_eq!(monitor.snapshot().path, OutputPath::Pq);
    let viewing = monitor.apply(Event::Viewing {
        viewing: SdrViewing::Srgb,
    });
    assert_eq!(viewing.viewing, SdrViewing::Reference);
    assert_eq!(viewing.path, OutputPath::Pq);
    submit(&mut monitor, ticket, 3_000_000);
    let removed = monitor.apply(Event::Discover {
        host: 7,
        active: true,
        displays: vec![],
        reported_displays: vec![],
        connection_changed: Some(8),
    });
    assert_eq!(removed.status, Status::NoDisplay);
    assert_eq!(removed.path, local_only);
    assert_eq!(removed.ticket.project, identity);
    assert_eq!(monitor.master, Master::Pq);
}

#[test]
fn a_reported_external_display_without_a_presentation_target_has_an_accurate_status() {
    let mut monitor = Monitor::new(false);
    project(&mut monitor, "a");
    let mut external = tv(8);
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
    assert!(!unavailable.show);
}

#[test]
fn e11_slow_sink_backpressure_keeps_the_program_clock_live_during_route_and_thermal_stress() {
    use crate::monitor::identity::FrameId;
    use crate::monitor::queue::{Admission, Queue};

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
    let active = submit(&mut monitor, ticket, 1_000_000);
    assert_eq!(active.status, Status::Active);
    let mut queue = Queue::default();
    let frame = |pts_us| FrameId {
        revision: 1,
        pts_us,
        render: 0,
        plan_hash: 0,
    };
    let first = match queue.submit(frame(1_000_000)) {
        Admission::Present { frame } => frame,
        other => panic!("expected the sink's in-flight frame, got {other:?}"),
    };

    let mut last_pts_us = 1_000_000;
    for (route_offset_us, thermal_burst) in [(0, 16), (12_000, 32), (7_000, 64)] {
        for _ in 0..thermal_burst {
            last_pts_us += 33_333;
            let admission = queue.submit(frame(last_pts_us));
            assert!(!matches!(admission, Admission::Present { .. }));
            let progress = monitor.apply(Event::Playhead {
                ticket,
                clock_us: last_pts_us + route_offset_us,
            });
            assert_eq!(progress.status, Status::Active);
            assert_eq!(progress.ticket, ticket);
            assert_eq!(progress.pts_us, Some(1_000_000));
        }
    }

    let released = queue.acknowledge(first.stamp, true);
    assert!(released.accepted);
    assert_eq!(released.dropped, 111);
    assert_eq!(released.next.map(|next| next.id.pts_us), Some(last_pts_us));
    let resumed = monitor.apply(Event::Submitted {
        ticket,
        dropped: released.dropped,
        pts_us: last_pts_us,
        sample: Sample::default(),
    });
    assert_eq!(resumed.status, Status::Active);
    assert_eq!(resumed.pts_us, Some(last_pts_us));
    assert_eq!(resumed.ticket, ticket);
}
