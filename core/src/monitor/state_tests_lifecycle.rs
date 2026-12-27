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
