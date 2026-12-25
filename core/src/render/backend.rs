//! Rendering backend choice. The user picks Auto, Vulkan, OpenGL ES or Software. The engine
//! resolves the choice against what the device can run, and reports the active backend and
//! the reason for any fallback. Every backend runs the same blend equations, so they can be
//! tested against one reference.

use super::composite::{CompositeError, Layer, composite_stack};
use super::gpu::{GpuCompositor, GpuError};
use serde::{Deserialize, Serialize};
use std::fmt;

pub use crate::model::Requested;

/// What the engine runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Active {
    Vulkan,
    Gles,
    Software,
}

/// The result of resolving a request against the device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub requested: Requested,
    pub active: Active,
    /// Why the requested backend was not used. Empty when the choice held.
    pub fallback_reason: Option<String>,
}

/// Whether each backend can run here. `Err` carries the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub vulkan: Result<(), String>,
    pub gles: Result<(), String>,
}

impl Probe {
    /// Probes this device. Vulkan is not built yet, so it always reports why.
    pub fn for_this_device() -> Self {
        Self {
            vulkan: Err("the Vulkan backend is not built yet".to_owned()),
            gles: GpuCompositor::new(1, 1)
                .map(drop)
                .map_err(|e| e.to_string()),
        }
    }
}

/// Resolves a request against a probe. Pure, so every combination is testable.
///
/// Auto tries Vulkan, then GLES, then Software. A named backend that cannot run falls back
/// to GLES, then Software, and the reason is kept. Software always runs.
pub fn resolve(requested: Requested, probe: &Probe) -> Selection {
    let ladder: &[Active] = match requested {
        Requested::Auto | Requested::Vulkan => &[Active::Vulkan, Active::Gles, Active::Software],
        Requested::Gles => &[Active::Gles, Active::Software],
        Requested::Software => &[Active::Software],
    };
    let mut skipped = Vec::new();
    for &candidate in ladder {
        match available(candidate, probe) {
            Ok(()) => {
                let fallback_reason = (!skipped.is_empty()).then(|| skipped.join("; "));
                return Selection {
                    requested,
                    active: candidate,
                    fallback_reason,
                };
            }
            Err(reason) => skipped.push(format!("{}: {reason}", name(candidate))),
        }
    }
    unreachable!("the ladder always ends in Software, which is always available")
}

fn available(active: Active, probe: &Probe) -> Result<(), String> {
    match active {
        Active::Vulkan => probe.vulkan.clone(),
        Active::Gles => probe.gles.clone(),
        Active::Software => Ok(()),
    }
}

fn name(active: Active) -> &'static str {
    match active {
        Active::Vulkan => "Vulkan",
        Active::Gles => "OpenGL ES",
        Active::Software => "Software",
    }
}

/// Errors from a backend. The GLES and software paths report through these.
#[derive(Debug)]
pub enum BackendError {
    Gpu(GpuError),
    Composite(CompositeError),
}

impl fmt::Display for BackendError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gpu(error) => write!(formatter, "{error}"),
            Self::Composite(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for BackendError {}

/// One rendering backend. Output is straight RGBA8, row-major.
pub trait Compositor {
    fn active(&self) -> Active;
    fn composite(
        &mut self,
        width: usize,
        height: usize,
        layers: &[Layer<'_>],
    ) -> Result<Vec<[u8; 4]>, BackendError>;
}

/// The CPU reference. Used as the Software backend and as the test oracle.
pub struct SoftwareCompositor;

impl Compositor for SoftwareCompositor {
    fn active(&self) -> Active {
        Active::Software
    }

    fn composite(
        &mut self,
        width: usize,
        height: usize,
        layers: &[Layer<'_>],
    ) -> Result<Vec<[u8; 4]>, BackendError> {
        let out = composite_stack(width, height, layers).map_err(BackendError::Composite)?;
        Ok(out
            .into_iter()
            .map(|p| p.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8))
            .collect())
    }
}

/// The GLES 2 backend. It recreates its offscreen context when the frame size changes.
pub struct GlesCompositor {
    size: Option<(usize, usize)>,
    gpu: Option<GpuCompositor>,
}

impl GlesCompositor {
    pub fn new() -> Self {
        Self {
            size: None,
            gpu: None,
        }
    }
}

impl Default for GlesCompositor {
    fn default() -> Self {
        Self::new()
    }
}

impl Compositor for GlesCompositor {
    fn active(&self) -> Active {
        Active::Gles
    }

    fn composite(
        &mut self,
        width: usize,
        height: usize,
        layers: &[Layer<'_>],
    ) -> Result<Vec<[u8; 4]>, BackendError> {
        if self.size != Some((width, height)) {
            self.gpu = Some(GpuCompositor::new(width, height).map_err(BackendError::Gpu)?);
            self.size = Some((width, height));
        }
        let gpu = self.gpu.as_ref().expect("created above");
        gpu.composite(layers).map_err(BackendError::Gpu)
    }
}

/// Builds the backend for an active choice. A GLES failure here is returned, not hidden.
pub fn create(active: Active) -> Result<Box<dyn Compositor>, BackendError> {
    match active {
        Active::Software => Ok(Box::new(SoftwareCompositor)),
        Active::Gles => Ok(Box::new(GlesCompositor::new())),
        Active::Vulkan => Err(BackendError::Gpu(GpuError::Gl(
            "the Vulkan backend is not built yet".to_owned(),
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requested_names_match_the_jni_strings() {
        assert_eq!(
            serde_json::to_value(Requested::Gles).unwrap(),
            serde_json::json!("gles")
        );
    }
}

/// A render failure that stops the engine. It is returned to the UI, not handled by switching
/// backend. The UI chooses Retry or Switch to Software.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderFailure {
    pub active: Active,
    pub reason: String,
}

/// Owns the active backend and the state that must survive a failure: the playhead and the
/// export checkpoint. Failure is sticky until the UI calls `retry` or `switch_to_software`.
pub struct BackendSession {
    requested: Requested,
    selection: Option<Selection>,
    active: Active,
    compositor: Option<Box<dyn Compositor>>,
    failure: Option<String>,
    playhead_us: i64,
    checkpoint_frame: u64,
}

impl BackendSession {
    /// Opens the renderer a project asks for. Auto is resolved here, once, and the choice is
    /// kept for reporting. A named renderer is used as asked. If it cannot run, the session
    /// starts in failure with the reason. It does not fall back.
    pub fn open(requested: Requested, probe: &Probe) -> Self {
        let (active, selection) = match requested {
            Requested::Auto => {
                let selection = resolve(Requested::Auto, probe);
                (selection.active, Some(selection))
            }
            Requested::Vulkan => (Active::Vulkan, None),
            Requested::Gles => (Active::Gles, None),
            Requested::Software => (Active::Software, None),
        };
        let mut session = Self {
            requested,
            selection,
            active,
            compositor: None,
            failure: None,
            playhead_us: 0,
            checkpoint_frame: 0,
        };
        match available(active, probe) {
            Ok(()) => session.build(),
            Err(reason) => session.failure = Some(format!("{}: {reason}", name(active))),
        }
        session
    }

    pub fn requested(&self) -> Requested {
        self.requested
    }

    /// The launch-time resolution when the project asked for Auto. `None` for a named renderer.
    pub fn selection(&self) -> Option<&Selection> {
        self.selection.as_ref()
    }

    pub fn active(&self) -> Active {
        self.active
    }

    pub fn playhead_us(&self) -> i64 {
        self.playhead_us
    }

    pub fn set_playhead_us(&mut self, playhead_us: i64) {
        self.playhead_us = playhead_us;
    }

    pub fn checkpoint_frame(&self) -> u64 {
        self.checkpoint_frame
    }

    pub fn set_checkpoint_frame(&mut self, frame: u64) {
        self.checkpoint_frame = frame;
    }

    /// Composites one frame. On failure the engine stops, keeps its state, and returns the
    /// failure. It does not switch backend.
    pub fn composite(
        &mut self,
        width: usize,
        height: usize,
        layers: &[Layer<'_>],
    ) -> Result<Vec<[u8; 4]>, RenderFailure> {
        if let Some(reason) = &self.failure {
            return Err(self.failure_value(reason.clone()));
        }
        let outcome = match self.compositor.as_mut() {
            Some(compositor) => compositor
                .composite(width, height, layers)
                .map_err(|error| error.to_string()),
            None => Err("no compositor is running".to_owned()),
        };
        match outcome {
            Ok(pixels) => Ok(pixels),
            Err(reason) => {
                self.failure = Some(reason.clone());
                Err(self.failure_value(reason))
            }
        }
    }

    /// Recreates the same backend and clears the failure. Playhead and checkpoint are kept.
    pub fn retry(&mut self) -> Result<(), RenderFailure> {
        self.compositor = None;
        self.failure = None;
        self.build();
        self.check()
    }

    /// Switches to Software and clears the failure. Playhead and checkpoint are kept.
    pub fn switch_to_software(&mut self) -> Result<(), RenderFailure> {
        self.active = Active::Software;
        self.compositor = None;
        self.failure = None;
        self.build();
        self.check()
    }

    fn build(&mut self) {
        match create(self.active) {
            Ok(compositor) => self.compositor = Some(compositor),
            Err(error) => self.failure = Some(error.to_string()),
        }
    }

    fn check(&self) -> Result<(), RenderFailure> {
        match &self.failure {
            Some(reason) => Err(self.failure_value(reason.clone())),
            None => Ok(()),
        }
    }

    fn failure_value(&self, reason: String) -> RenderFailure {
        RenderFailure {
            active: self.active,
            reason,
        }
    }
}
