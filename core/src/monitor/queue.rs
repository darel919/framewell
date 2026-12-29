use super::identity::FrameId;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stamp {
    pub generation: u64,
    pub serial: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    pub stamp: Stamp,
    pub id: FrameId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum Admission {
    Present { frame: Frame },
    Queued,
    Superseded,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub accepted: bool,
    pub next: Option<Frame>,
    pub dropped: u64,
}

#[derive(Debug, Default)]
pub struct Queue {
    generation: u64,
    serial: u64,
    in_flight: Option<Frame>,
    pending: Option<Frame>,
    dropped: u64,
}

impl Queue {
    pub fn submit(&mut self, id: FrameId) -> Admission {
        self.serial = self.serial.wrapping_add(1);
        let frame = Frame {
            stamp: Stamp {
                generation: self.generation,
                serial: self.serial,
            },
            id,
        };
        if self.in_flight.is_none() {
            self.in_flight = Some(frame);
            return Admission::Present { frame };
        }
        if self.pending.replace(frame).is_some() {
            self.count_dropped();
            Admission::Superseded
        } else {
            Admission::Queued
        }
    }

    pub fn acknowledge(&mut self, stamp: Stamp, delivered: bool) -> Release {
        if !self.in_flight.is_some_and(|frame| frame.stamp == stamp) {
            return Release {
                accepted: false,
                next: None,
                dropped: self.dropped,
            };
        }
        if !delivered {
            self.count_dropped();
        }
        self.in_flight = self.pending.take();
        Release {
            accepted: true,
            next: self.in_flight,
            dropped: self.dropped,
        }
    }

    pub fn reset(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.in_flight = None;
        self.pending = None;
        self.dropped = 0;
    }

    pub fn count_dropped(&mut self) {
        self.dropped = self.dropped.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame_id(pts_us: i64) -> FrameId {
        FrameId {
            revision: 1,
            pts_us,
            render: 0,
            plan_hash: 0,
        }
    }

    fn presented(admission: Admission) -> Frame {
        match admission {
            Admission::Present { frame } => frame,
            other => panic!("expected the free slot, got {other:?}"),
        }
    }

    #[test]
    fn stalled_sink_holds_one_pending_frame_and_delivers_the_newest() {
        let mut queue = Queue::default();
        let first = presented(queue.submit(frame_id(1)));
        for pts_us in 2..=100 {
            queue.submit(frame_id(pts_us));
        }
        let release = queue.acknowledge(first.stamp, true);
        assert!(release.accepted);
        assert_eq!(release.dropped, 98);
        let next = release
            .next
            .expect("the newest frame waits in the pending slot");
        assert_eq!(next.id.pts_us, 100);
        assert_eq!(queue.acknowledge(next.stamp, true).next, None);
    }

    #[test]
    fn acknowledgement_from_before_a_reset_cannot_release_the_current_slot() {
        let mut queue = Queue::default();
        let before = presented(queue.submit(frame_id(1)));
        queue.reset();
        let current = presented(queue.submit(frame_id(1)));
        let stale = queue.acknowledge(before.stamp, true);
        assert!(!stale.accepted);
        assert_eq!(stale.next, None);
        assert_eq!(queue.submit(frame_id(2)), Admission::Queued);
        let release = queue.acknowledge(current.stamp, true);
        assert!(release.accepted);
        assert_eq!(release.next.map(|frame| frame.id.pts_us), Some(2));
    }
}
