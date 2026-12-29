use framewell_core::render::software::plan::SourceNeed;
use framewell_core::render::sources::{Origin, Sources};
use std::cell::Cell;

struct CountingOrigin {
    decodes: Cell<usize>,
}

impl Origin for CountingOrigin {
    fn open(&self, _uri: &str) -> Result<(i32, i64, i64), String> {
        Err("no video in this test".into())
    }

    fn still(&self, _uri: &str, size: (usize, usize)) -> Result<Vec<i32>, String> {
        self.decodes.set(self.decodes.get() + 1);
        Ok(vec![0x00ff_00ff; size.0 * size.1])
    }
}

fn still(location: &str) -> SourceNeed {
    SourceNeed {
        media_id: location.into(),
        location: location.into(),
        source_us: 0,
        width: 4,
        height: 2,
        still: true,
        video_track_index: None,
        blend: None,
        reversed: false,
        hdr: None,
        signal: Default::default(),
        source_revision: None,
    }
}

#[test]
fn a_still_is_decoded_once_while_it_stays_in_use() {
    let origin = CountingOrigin {
        decodes: Cell::new(0),
    };
    let mut sources = Sources::default();
    let need = still("a.png");
    for _ in 0..3 {
        let pixels = sources.pixels(&origin, [&need]).unwrap();
        assert_eq!(pixels, vec![0x00ff_00ff; 8]);
    }
    assert_eq!(origin.decodes.get(), 1);
}

#[test]
fn a_still_left_out_of_a_frame_is_released() {
    let origin = CountingOrigin {
        decodes: Cell::new(0),
    };
    let mut sources = Sources::default();
    let (first, second) = (still("a.png"), still("b.png"));
    sources.pixels(&origin, [&first]).unwrap();
    sources.pixels(&origin, [&second]).unwrap();
    sources.pixels(&origin, [&first]).unwrap();
    assert_eq!(origin.decodes.get(), 3);
}
