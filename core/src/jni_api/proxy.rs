use super::boundary::{guarded, read_string};
use crate::media::ndk::proxy::{self, ConcatRequest, Host, Outcome, Request};
use jni::JNIEnv;
use jni::objects::{JObject, JString, JValue};
use serde_json::{Value, json};
use std::cell::RefCell;

struct Callbacks<'a, 'env, 'object> {
    env: RefCell<&'a mut JNIEnv<'env>>,
    target: JObject<'object>,
}

impl Host for Callbacks<'_, '_, '_> {
    fn progress(&self, fraction: f32) -> Result<bool, String> {
        self.env
            .borrow_mut()
            .call_method(&self.target, "progress", "(F)Z", &[JValue::Float(fraction)])
            .and_then(|value| value.z())
            .map_err(|e| e.to_string())
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_proxy_NativeProxy_encodeSegment(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
    host: JObject,
) -> jni::sys::jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let text = read_string(env, &request)?;
        let request: Request = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let outcome = {
            let callbacks = Callbacks {
                env: RefCell::new(&mut *env),
                target: host,
            };
            proxy::encode(&request, &callbacks)
        };
        env.new_string(outcome_json(&outcome).to_string())
            .map(|reply| reply.into_raw())
            .map_err(|e| e.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_proxy_NativeProxy_concat(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
) {
    guarded(&mut env, (), |env| {
        let text = read_string(env, &request)?;
        let request: ConcatRequest = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        proxy::concat(&request)
    });
}

fn outcome_json(outcome: &Outcome) -> Value {
    match outcome {
        Outcome::Done => json!({ "status": "done" }),
        Outcome::Cancelled => json!({ "status": "cancelled" }),
        Outcome::Fallback(reason) => json!({ "status": "fallback", "reason": reason }),
    }
}
