use super::boundary::{envelope, guarded, read_string};
use super::origin::FileOrigin;
use crate::export::native::{CANCELLED, Host, render};
use crate::media::ndk::mux;
use jni::JNIEnv;
use jni::objects::{JObject, JString, JValue};
use jni::sys::jstring;

impl Host for FileOrigin<'_, '_, '_> {
    fn text(
        &self,
        style: &crate::model::TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Vec<i32>, String> {
        FileOrigin::text(self, style, size, scale)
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
            Err(CANCELLED.into())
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
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let json = read_string(env, &request)?;
        let request = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        let outcome = {
            let host = FileOrigin::new(env, target);
            render(request, &host)
        };
        envelope(
            env,
            outcome.and_then(|outcome| serde_json::to_value(outcome).map_err(|e| e.to_string())),
        )
    })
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
