use super::Luminance;
use crate::color::hdr::pq_eotf;
use crate::compositor::Frame;
use crate::model::ColourTransfer;

pub struct Meter {
    active: bool,
    complete: bool,
    frames: u64,
    max_cll: f64,
    max_fall: f64,
}

impl Meter {
    pub fn for_transfer(transfer: ColourTransfer) -> Self {
        Self {
            active: transfer == ColourTransfer::Pq,
            complete: true,
            frames: 0,
            max_cll: 0.0,
            max_fall: 0.0,
        }
    }

    pub fn observe(&mut self, frame: &Frame) {
        if !self.active {
            return;
        }
        let (peak, average) = levels(frame);
        self.frames += 1;
        self.max_cll = self.max_cll.max(peak);
        self.max_fall = self.max_fall.max(average);
    }

    pub fn unmeasured(&mut self) {
        self.complete = false;
    }

    pub fn finish(self) -> Option<Luminance> {
        (self.active && self.complete && self.frames > 0).then_some(Luminance {
            max_cll: self.max_cll,
            max_fall: self.max_fall,
        })
    }
}

fn levels(frame: &Frame) -> (f64, f64) {
    let mut peak = 0.0_f64;
    let mut total = 0.0_f64;
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            let [red, green, blue, _] = frame.pixel(x, y);
            let nits = pq_eotf(f64::from(red.max(green).max(blue)));
            peak = peak.max(nits);
            total += nits;
        }
    }
    let count = (frame.width() * frame.height()) as f64;
    (peak, total / count)
}
