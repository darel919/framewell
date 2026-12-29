use crate::model::Renderer;
use crate::registry::Registry;
use serde::{Deserialize, Serialize};
use serde_json::Value;

static POLICIES: Registry<ProgramPolicy> = Registry::new();

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    #[serde(rename = "programPolicyOpen")]
    Open,
    #[serde(rename = "programPolicyClose")]
    Close { handle: i64 },
    #[serde(rename = "programPolicySnapshot")]
    Snapshot { handle: i64 },
    #[serde(rename = "programPolicyUpdate")]
    Update {
        handle: i64,
        identity: Value,
        enabled: bool,
        supported: bool,
        reason: Option<String>,
        renderer: Renderer,
        renderer_reason: Option<String>,
        disable_effects: bool,
        time_us: i64,
    },
    #[serde(rename = "programPolicyPlay")]
    Play { handle: i64 },
    #[serde(rename = "programPolicyPause")]
    Pause { handle: i64 },
    #[serde(rename = "programPolicySeek")]
    Seek {
        handle: i64,
        identity: Value,
        time_us: i64,
        resume: bool,
    },
    #[serde(rename = "programPolicyFailure")]
    Failure { handle: i64 },
    #[serde(rename = "programPolicyClear")]
    Clear { handle: i64 },
    #[serde(rename = "programPolicyInvalidateFeed")]
    InvalidateFeed { handle: i64 },
    #[serde(rename = "programPolicyAdvanceGeneration")]
    AdvanceGeneration { handle: i64, source: FrameSource },
}

struct ProgramPolicyUpdate {
    identity: Value,
    enabled: bool,
    supported: bool,
    reason: Option<String>,
    renderer: Renderer,
    renderer_reason: Option<String>,
    disable_effects: bool,
    time_us: i64,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FrameSource {
    None,
    Local,
    External,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub active: bool,
    pub reason: Option<String>,
    pub frame_source: FrameSource,
    pub feed_generation: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub snapshot: Snapshot,
    pub clear_frame: bool,
    pub render_at_us: Option<i64>,
}

struct ProgramPolicy {
    identity: Option<Value>,
    rendered_identity: Option<Value>,
    failed_identity: Option<Value>,
    active: bool,
    reason: Option<String>,
    frame_source: FrameSource,
    following: bool,
    feed_generation: u64,
    local_generation: u64,
    external_generation: u64,
}

impl Default for ProgramPolicy {
    fn default() -> Self {
        Self {
            identity: None,
            rendered_identity: None,
            failed_identity: None,
            active: false,
            reason: None,
            frame_source: FrameSource::Local,
            following: false,
            feed_generation: 0,
            local_generation: 0,
            external_generation: 0,
        }
    }
}

pub fn call(request: Request) -> Result<Value, String> {
    match request {
        Request::Open => Ok(serde_json::json!(POLICIES.insert(ProgramPolicy::default()))),
        Request::Close { handle } => {
            POLICIES.remove(handle);
            Ok(Value::Null)
        }
        Request::Snapshot { handle } => with_policy(handle, |policy| policy.snapshot_value()),
        Request::Update {
            handle,
            identity,
            enabled,
            supported,
            reason,
            renderer,
            renderer_reason,
            disable_effects,
            time_us,
        } => with_policy(handle, |policy| {
            policy.update(ProgramPolicyUpdate {
                identity,
                enabled,
                supported,
                reason,
                renderer,
                renderer_reason,
                disable_effects,
                time_us,
            })
        }),
        Request::Play { handle } => {
            with_policy(handle, |policy| Ok(serde_json::json!(policy.play())))
        }
        Request::Pause { handle } => {
            with_policy(handle, |policy| Ok(serde_json::json!(policy.pause())))
        }
        Request::Seek {
            handle,
            identity,
            time_us,
            resume,
        } => with_policy(handle, |policy| policy.seek(identity, time_us, resume)),
        Request::Failure { handle } => with_policy(handle, ProgramPolicy::fail),
        Request::Clear { handle } => with_policy(handle, ProgramPolicy::clear),
        Request::InvalidateFeed { handle } => with_policy(handle, ProgramPolicy::invalidate_feed),
        Request::AdvanceGeneration { handle, source } => {
            with_policy(handle, |policy| policy.advance_generation(source))
        }
    }
}

fn with_policy(
    handle: i64,
    transition: impl FnOnce(&mut ProgramPolicy) -> Result<Value, String>,
) -> Result<Value, String> {
    POLICIES.with(handle, transition)?
}

impl ProgramPolicy {
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            active: self.active,
            reason: self.reason.clone(),
            frame_source: self.frame_source,
            feed_generation: self.feed_generation,
        }
    }

    fn update(&mut self, update: ProgramPolicyUpdate) -> Result<Value, String> {
        let ProgramPolicyUpdate {
            identity,
            enabled,
            supported,
            reason,
            renderer,
            renderer_reason,
            disable_effects,
            time_us,
        } = update;
        if self.identity.as_ref() != Some(&identity) {
            self.identity = Some(identity.clone());
            self.failed_identity = None;
        }
        let previous_source = self.frame_source;
        if !enabled {
            self.deactivate(None);
            return self.plan(previous_source == FrameSource::External, None);
        }
        if !supported || self.failed_identity.as_ref() == Some(&identity) {
            let reason = if self.failed_identity.as_ref() == Some(&identity) {
                Some("renderFailed".to_owned())
            } else {
                reason
            };
            self.deactivate(reason);
            return self.plan(previous_source == FrameSource::External, None);
        }
        self.active = true;
        self.reason = None;
        let use_local_route = !renderer.is_auto() && renderer_reason.is_none() && !disable_effects;
        if use_local_route {
            return self.use_local_route(identity, previous_source);
        }
        self.use_external(identity, previous_source, time_us)
    }

    fn use_local_route(
        &mut self,
        identity: Value,
        previous_source: FrameSource,
    ) -> Result<Value, String> {
        self.following = false;
        self.frame_source = FrameSource::Local;
        self.rendered_identity = Some(identity);
        self.plan(previous_source == FrameSource::External, None)
    }

    fn use_external(
        &mut self,
        identity: Value,
        previous_source: FrameSource,
        time_us: i64,
    ) -> Result<Value, String> {
        self.frame_source = FrameSource::External;
        let render_at_us = if previous_source != FrameSource::External
            || self.rendered_identity.as_ref() != Some(&identity)
        {
            self.rendered_identity = Some(identity);
            self.following = false;
            Some(time_us)
        } else {
            None
        };
        self.plan(false, render_at_us)
    }

    fn play(&mut self) -> bool {
        if !self.active || self.frame_source != FrameSource::External || self.following {
            return false;
        }
        self.following = true;
        true
    }

    fn pause(&mut self) -> bool {
        if !self.following {
            return false;
        }
        self.following = false;
        true
    }

    fn seek(&mut self, identity: Value, time_us: i64, resume: bool) -> Result<Value, String> {
        if self.identity.as_ref() != Some(&identity) {
            self.identity = Some(identity.clone());
            self.failed_identity = None;
        }
        self.following = false;
        if !self.active || self.frame_source != FrameSource::External {
            return self.plan(false, None);
        }
        self.rendered_identity = Some(identity);
        if resume {
            self.plan(false, None)
        } else {
            self.plan(false, Some(time_us))
        }
    }

    fn fail(&mut self) -> Result<Value, String> {
        self.failed_identity = self
            .rendered_identity
            .clone()
            .or_else(|| self.identity.clone());
        self.deactivate(Some("renderFailed".to_owned()));
        self.snapshot_value()
    }

    fn clear(&mut self) -> Result<Value, String> {
        self.deactivate(None);
        self.identity = None;
        self.rendered_identity = None;
        self.failed_identity = None;
        self.invalidate_feed()?;
        self.snapshot_value()
    }

    fn deactivate(&mut self, reason: Option<String>) {
        self.active = false;
        self.reason = reason;
        self.frame_source = if self.reason.is_none() {
            FrameSource::Local
        } else {
            FrameSource::None
        };
        self.rendered_identity = None;
        self.following = false;
    }

    fn invalidate_feed(&mut self) -> Result<Value, String> {
        self.feed_generation = self
            .feed_generation
            .checked_add(1)
            .ok_or_else(|| "Program feed generation overflow".to_owned())?;
        self.snapshot_value()
    }

    fn advance_generation(&mut self, source: FrameSource) -> Result<Value, String> {
        let generation = match source {
            FrameSource::Local => &mut self.local_generation,
            FrameSource::External => &mut self.external_generation,
            FrameSource::None => return Err("Cannot advance an empty frame source".to_owned()),
        };
        *generation = generation
            .checked_add(1)
            .ok_or_else(|| "Software frame generation overflow".to_owned())?;
        Ok(serde_json::json!(*generation))
    }

    fn plan(&self, clear_frame: bool, render_at_us: Option<i64>) -> Result<Value, String> {
        serde_json::to_value(Plan {
            snapshot: self.snapshot(),
            clear_frame,
            render_at_us,
        })
        .map_err(|error| error.to_string())
    }

    fn snapshot_value(&self) -> Result<Value, String> {
        serde_json::to_value(self.snapshot()).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(revision: u64) -> Value {
        serde_json::json!({"revision": revision})
    }

    fn external(policy: &mut ProgramPolicy, revision: u64, time_us: i64) -> Value {
        policy
            .update(ProgramPolicyUpdate {
                identity: identity(revision),
                enabled: true,
                supported: true,
                reason: None,
                renderer: Renderer::Vulkan,
                renderer_reason: None,
                disable_effects: true,
                time_us,
            })
            .expect("external Program policy update")
    }

    #[test]
    fn an_effects_enabled_program_uses_the_selected_renderer_path() {
        for renderer in [Renderer::Vulkan, Renderer::OpenGlEs, Renderer::Software] {
            let mut policy = ProgramPolicy::default();
            let result = policy
                .update(ProgramPolicyUpdate {
                    identity: identity(1),
                    enabled: true,
                    supported: true,
                    reason: None,
                    renderer,
                    renderer_reason: None,
                    disable_effects: false,
                    time_us: 900_000,
                })
                .expect("native Program policy update");

            assert_eq!(result["snapshot"]["frameSource"], "local");
            assert!(result["renderAtUs"].is_null());
        }
    }

    #[test]
    fn external_program_joins_at_the_current_frame_and_follows_one_clock() {
        let mut policy = ProgramPolicy::default();
        let first = external(&mut policy, 1, 900_000);
        assert_eq!(first["renderAtUs"], 900_000);
        assert_eq!(first["snapshot"]["frameSource"], "external");
        assert!(policy.play());

        let followed = external(&mut policy, 1, 933_333);
        assert!(followed["renderAtUs"].is_null());
        assert!(policy.pause());

        let seek = policy
            .seek(identity(1), 1_200_000, false)
            .expect("paused Program seek");
        assert_eq!(seek["renderAtUs"], 1_200_000);
    }

    #[test]
    fn an_external_render_failure_stays_unavailable_until_content_changes() {
        let mut policy = ProgramPolicy::default();
        external(&mut policy, 1, 0);
        let failed = policy.fail().expect("record render failure");
        assert_eq!(failed["reason"], "renderFailed");

        let same = external(&mut policy, 1, 500_000);
        assert_eq!(same["snapshot"]["reason"], "renderFailed");
        assert_eq!(same["snapshot"]["frameSource"], "none");

        let changed = external(&mut policy, 2, 500_000);
        assert_eq!(changed["snapshot"]["reason"], Value::Null);
        assert_eq!(changed["snapshot"]["frameSource"], "external");
    }

    #[test]
    fn request_wire_names_remain_program_policy_operations() {
        let requests = [
            serde_json::json!({"op": "programPolicyOpen"}),
            serde_json::json!({"op": "programPolicyClose", "handle": 1}),
            serde_json::json!({"op": "programPolicySnapshot", "handle": 1}),
            serde_json::json!({
                "op": "programPolicyUpdate",
                "handle": 1,
                "identity": {},
                "enabled": true,
                "supported": true,
                "reason": null,
                "renderer": "vulkan",
                "rendererReason": null,
                "disableEffects": true,
                "timeUs": 0
            }),
            serde_json::json!({"op": "programPolicyPlay", "handle": 1}),
            serde_json::json!({"op": "programPolicyPause", "handle": 1}),
            serde_json::json!({
                "op": "programPolicySeek",
                "handle": 1,
                "identity": {},
                "timeUs": 0,
                "resume": false
            }),
            serde_json::json!({"op": "programPolicyFailure", "handle": 1}),
            serde_json::json!({"op": "programPolicyClear", "handle": 1}),
            serde_json::json!({"op": "programPolicyInvalidateFeed", "handle": 1}),
            serde_json::json!({
                "op": "programPolicyAdvanceGeneration",
                "handle": 1,
                "source": "local"
            }),
        ];

        for request in requests {
            serde_json::from_value::<Request>(request).expect("program policy wire op parses");
        }
    }
}
