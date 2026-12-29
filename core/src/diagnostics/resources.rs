use serde_json::{Value, json};
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const PROC_STATUS: &str = "/proc/self/status";
const KIB: u64 = 1024;

pub static SURFACES: Gauge = Gauge::empty();
pub static STAGING: Gauge = Gauge::empty();

pub struct Gauge {
    current: AtomicU64,
    peak: AtomicU64,
    used: AtomicBool,
}

pub struct Lease {
    gauge: &'static Gauge,
    amount: u64,
}

impl Gauge {
    pub const fn empty() -> Self {
        Self {
            current: AtomicU64::new(0),
            peak: AtomicU64::new(0),
            used: AtomicBool::new(false),
        }
    }

    pub fn acquire(&'static self, amount: u64) -> Lease {
        self.used.store(true, Ordering::Relaxed);
        let before = self.current.fetch_add(amount, Ordering::Relaxed);
        self.peak
            .fetch_max(before.saturating_add(amount), Ordering::Relaxed);
        Lease {
            gauge: self,
            amount,
        }
    }

    pub fn measured(&self) -> Option<Value> {
        self.used.load(Ordering::Relaxed).then(|| {
            json!({
                "current": self.current.load(Ordering::Relaxed),
                "peak": self.peak.load(Ordering::Relaxed),
            })
        })
    }

    fn release(&self, amount: u64) {
        self.current.fetch_sub(amount, Ordering::Relaxed);
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        self.gauge.release(self.amount);
    }
}

pub fn report() -> Value {
    json!({
        "peakResidentBytes": peak_resident_bytes(),
        "concurrentSurfaces": SURFACES.measured(),
        "stagingBytes": STAGING.measured(),
    })
}

pub fn peak_resident_bytes() -> Option<u64> {
    parse_peak(&fs::read_to_string(PROC_STATUS).ok()?)
}

fn parse_peak(status: &str) -> Option<u64> {
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    let kib = line.split_whitespace().nth(1)?.parse::<u64>().ok()?;
    kib.checked_mul(KIB)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gauge_is_unmeasured_until_acquired_and_keeps_its_peak() {
        static GAUGE: Gauge = Gauge::empty();
        assert_eq!(GAUGE.measured(), None);
        let first = GAUGE.acquire(1);
        let second = GAUGE.acquire(1);
        drop(first);
        let third = GAUGE.acquire(1);
        assert_eq!(GAUGE.measured(), Some(json!({"current": 2, "peak": 2})));
        drop(second);
        drop(third);
        assert_eq!(GAUGE.measured(), Some(json!({"current": 0, "peak": 2})));
    }

    #[test]
    fn a_status_line_gives_the_peak_resident_size_in_bytes() {
        let status = "Name:\tframewell\nVmHWM:\t    2048 kB\nVmRSS:\t    1024 kB\n";
        assert_eq!(parse_peak(status), Some(2048 * 1024));
    }

    #[test]
    fn a_status_without_a_readable_peak_is_unavailable() {
        assert_eq!(parse_peak("Name:\tframewell\nVmRSS:\t1 kB\n"), None);
        assert_eq!(parse_peak("VmHWM:\tunknown kB\n"), None);
    }

    #[test]
    fn quantities_nothing_measures_are_reported_as_null() {
        let report = report();
        assert_eq!(report["stagingBytes"], Value::Null);
        assert_eq!(report["concurrentSurfaces"], Value::Null);
    }
}
