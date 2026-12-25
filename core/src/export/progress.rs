use serde::Serialize;

const MIN_FRACTION_FOR_ETA: f32 = 0.02;
const PROGRESS_MAX: f32 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub progress: f32,
    pub eta_seconds: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub percent: i64,
    pub text: String,
}

pub fn estimate(units: i64, completed: i64, unit_fraction: f32, active_millis: i64) -> Progress {
    let progress = ((completed as f32 + unit_fraction) / units as f32).clamp(0.0, 1.0);
    Progress {
        progress,
        eta_seconds: eta_seconds(active_millis, progress),
    }
}

pub fn notice(
    progress: f32,
    eta_seconds: Option<i64>,
    note: Option<&str>,
    last_percent: Option<i64>,
) -> Option<Notice> {
    let percent = (progress * PROGRESS_MAX).round() as i64;
    if last_percent == Some(percent) {
        return None;
    }
    Some(Notice {
        percent,
        text: notice_text(percent, eta_seconds, note),
    })
}

fn eta_seconds(active_millis: i64, fraction: f32) -> Option<i64> {
    if fraction < MIN_FRACTION_FOR_ETA {
        return None;
    }
    let remaining_millis = active_millis as f32 * (1.0 - fraction) / fraction;
    Some((remaining_millis / 1000.0) as i64)
}

fn notice_text(percent: i64, eta_seconds: Option<i64>, note: Option<&str>) -> String {
    let eta = eta_seconds
        .map(|seconds| format!(" · {} left", eta_label(seconds)))
        .unwrap_or_default();
    let note = note.map(|text| format!(" · {text}")).unwrap_or_default();
    format!("{percent}%{eta}{note}")
}

fn eta_label(seconds: i64) -> String {
    if seconds >= 60 {
        format!("{} min", seconds / 60)
    } else {
        format!("{seconds} s")
    }
}
