use super::boundary::{guarded, read_string};
use super::origin::open_file;
use crate::export::native::{Host, render};
use crate::media::ndk::mux;
use jni::JNIEnv;
use jni::objects::{JObject, JString, JValue};
use std::cell::RefCell;

struct Callbacks<'a, 'env, 'object> {
    env: RefCell<&'a mut JNIEnv<'env>>,
    target: JObject<'object>,
}

impl Host for Callbacks<'_, '_, '_> {
    fn open(&self, uri: &str) -> Result<(i32, i64, i64), String> {
        let mut env = self.env.borrow_mut();
        open_file(&mut env, &self.target, uri)
    }

    fn progress(&self, fraction: f32) -> Result<(), String> {
        let active = self
            .env
            .borrow_mut()
            .call_method(&self.target, "progress", "(F)Z", &[JValue::Float(fraction)])
            .and_then(|value| value.z())
            .map_err(|e| e.to_string())?;
        if active {
            Ok(())
        } else {
            Err("Export cancelled".into())
        }
    }

    fn log_encoder(&self, name: &str) -> Result<(), String> {
        let mut env = self.env.borrow_mut();
        let name = env.new_string(name).map_err(|e| e.to_string())?;
        env.call_method(
            &self.target,
            "encoder",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&name)],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_export_ExportCore_renderPart(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
    target: JObject,
) {
    guarded(&mut env, (), |env| {
        let json = read_string(env, &request)?;
        let request = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        let host = Callbacks {
            env: RefCell::new(env),
            target,
        };
        render(request, &host)
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_export_ExportCore_assemble(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
) {
    guarded(&mut env, (), |env| {
        let json = read_string(env, &request)?;
        mux::assemble(serde_json::from_str(&json).map_err(|e| e.to_string())?)
    });
}
