pub(crate) mod checks;
#[cfg(target_os = "android")]
mod exercise;

use crate::model::Renderer;
use checks::Check;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Identify,
    Vulkan,
    OpenGlEs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Build {
    version_code: i64,
    fingerprint: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Report {
    gpu: Option<[u32; 4]>,
    failure: Option<String>,
    detail: Option<String>,
    elapsed_us: Option<u64>,
    checks: Vec<Check>,
    fill_rate_mpx_per_sec: Option<f32>,
    hdr_window: bool,
}

impl Report {
    fn failed(reason: &str) -> Self {
        Self {
            failure: Some(reason.into()),
            ..Self::default()
        }
    }

    fn reason(&self) -> Option<&'static str> {
        Some(match self.failure.as_deref()? {
            "crashed" => "probeCrash",
            "device" => "probeDevice",
            "pipelines" => "probePipeline",
            "lutAtlas" => "probeLutAtlas",
            "decode" | "decodeImage" => "probeDecode",
            "compare" => "probeMismatch",
            _ => "probeFailed",
        })
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Cache {
    build: Option<Build>,
    gpu: Option<[u32; 4]>,
    started: Option<Step>,
    discovery_crashed: bool,
    vulkan: Option<Report>,
    gles: Option<Report>,
}

static RESULTS: OnceLock<Cache> = OnceLock::new();

impl Cache {
    fn start(&mut self, build: Build) -> Option<Step> {
        if self.build.as_ref() != Some(&build) {
            *self = Self {
                build: Some(build),
                ..Self::default()
            };
        }
        if let Some(step) = self.started.take() {
            self.finish(step, Report::failed("crashed"));
        }
        if self.discovery_crashed {
            self.next()
        } else {
            Some(Step::Identify)
        }
    }

    fn finish(&mut self, step: Step, result: Report) {
        match step {
            Step::Identify => {
                self.discovery_crashed = result.failure.as_deref() == Some("crashed");
                if self.discovery_crashed {
                    self.vulkan = Some(result);
                    return;
                }
                if self.gpu != result.gpu {
                    self.gpu = result.gpu;
                    self.vulkan = None;
                    self.gles = None;
                }
                if result.gpu.is_none() {
                    self.vulkan = Some(result);
                }
            }
            Step::Vulkan => self.vulkan = Some(result),
            Step::OpenGlEs => self.gles = Some(result),
        }
    }

    fn next(&self) -> Option<Step> {
        if self.vulkan.is_none() {
            Some(Step::Vulkan)
        } else if self.gles.is_none() {
            Some(Step::OpenGlEs)
        } else {
            None
        }
    }

    fn save(&self, path: &Path) -> Result<(), String> {
        let temp = path.with_extension("tmp");
        let mut file = fs::File::create(&temp).map_err(|e| e.to_string())?;
        serde_json::to_writer(&file, self).map_err(|e| e.to_string())?;
        file.flush()
            .and_then(|_| file.sync_all())
            .and_then(|_| fs::rename(temp, path))
            .map_err(|e| e.to_string())
    }

    pub(super) fn reason(&self, renderer: Renderer) -> Option<&'static str> {
        let record = match renderer {
            Renderer::Vulkan => &self.vulkan,
            Renderer::OpenGlEs => &self.gles,
            _ => return None,
        };
        match record {
            Some(report) => report.reason(),
            None => Some("probeFailed"),
        }
    }
}

pub fn reason(renderer: Renderer) -> Option<&'static str> {
    RESULTS.get().unwrap_or(&Cache::default()).reason(renderer)
}

#[derive(Deserialize)]
pub struct Advance {
    path: PathBuf,
    build: Build,
    reply: Option<Report>,
}

pub fn advance(input: Advance) -> Result<Value, String> {
    let mut cache: Cache = fs::read(&input.path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    cache.started = match input.reply {
        None => cache.start(input.build),
        Some(reply) => {
            let step = cache
                .started
                .take()
                .ok_or("Missing renderer probe marker")?;
            cache.finish(step, reply);
            cache.next()
        }
    };
    cache.save(&input.path)?;
    let next = cache.started;
    if next.is_none() {
        let _ = RESULTS.set(cache);
    }
    Ok(json!(next))
}

pub fn fill_rate() -> Option<f32> {
    let report = RESULTS.get()?.gles.as_ref()?;
    report
        .fill_rate_mpx_per_sec
        .filter(|n| n.is_finite() && *n > 0.0)
}

pub fn vulkan_hdr_window() -> bool {
    RESULTS
        .get()
        .and_then(|cache| cache.vulkan.as_ref())
        .is_some_and(|report| report.hdr_window && report.reason().is_none())
}

pub fn timings() -> Value {
    let Some(cache) = RESULTS.get() else {
        return json!({});
    };
    json!({
        "vulkan": cache.vulkan.as_ref().and_then(|r| r.elapsed_us),
        "openGlEs": cache.gles.as_ref().and_then(|r| r.elapsed_us)
    })
}

#[cfg(target_os = "android")]
pub use exercise::{Run, run};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_probe_blocks_only_its_gpu_until_identity_changes() {
        let build = Build {
            version_code: 1,
            fingerprint: "build".into(),
        };
        let mut cache = Cache::default();
        assert_eq!(cache.start(build.clone()), Some(Step::Identify));
        let identity = Report {
            gpu: Some([1, 2, 3, 4]),
            ..Report::default()
        };
        cache.finish(Step::Identify, identity.clone());
        cache.started = cache.next();
        let mut cache: Cache = serde_json::from_value(json!(cache)).unwrap();
        assert_eq!(cache.start(build.clone()), Some(Step::Identify));
        cache.finish(Step::Identify, identity);
        assert_eq!(cache.reason(Renderer::Vulkan), Some("probeCrash"));
        assert_eq!(cache.next(), Some(Step::OpenGlEs));
        cache.finish(Step::OpenGlEs, Report::default());
        assert_eq!(cache.next(), None);
        cache.finish(
            Step::Identify,
            Report {
                gpu: Some([1, 2, 9, 4]),
                ..Report::default()
            },
        );
        assert_eq!(cache.next(), Some(Step::Vulkan));
        cache.finish(Step::Vulkan, Report::default());
        cache.start(Build {
            version_code: 2,
            ..build
        });
        assert_eq!(cache.next(), Some(Step::Vulkan));
    }
}
