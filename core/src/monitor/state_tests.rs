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
    });
    assert_eq!(old.status, Status::Opening);
    monitor.apply(Event::Ready {
        ticket: current,
        width: 1920,
        height: 1080,
        replaced: false,
    });
    let duplicate_dismissal = monitor.apply(Event::Failed { ticket: obsolete });
    assert_eq!(duplicate_dismissal.status, Status::Waiting);
    let first = monitor.apply(Event::Submitted {
        ticket: current,
        dropped: 0,
        pts_us: 2_000_000,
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
    });
    let resized = monitor.apply(Event::Ready {
        ticket,
        width: 1920,
        height: 1080,
        replaced: true,
    });
    let fresh = resized.ticket;
    assert_ne!(fresh, ticket);
    assert_eq!(
        monitor
            .apply(Event::Submitted {
                ticket,
                dropped: 0,
                pts_us: 100,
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
            })
            .status,
        Status::Active
    );
}
