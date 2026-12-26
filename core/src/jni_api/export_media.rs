use super::boundary::{guarded, read_string};
use crate::export::native::{Host, render};
use crate::media::ndk::mux;
use jni::JNIEnv;
use jni::objects::{JLongArray, JObject, JString, JValue};
use std::cell::RefCell;

struct Callbacks<'a, 'env, 'object> {
    env: RefCell<&'a mut JNIEnv<'env>>,
    target: JObject<'object>,
}

impl Host for Callbacks<'_, '_, '_> {
    fn open(&self, uri: &str) -> Result<(i32, i64, i64), String> {
        let mut env = self.env.borrow_mut();
        let file = env
            .with_local_frame(4, |env| -> jni::errors::Result<_> {
                let uri = env.new_string(uri)?;
                let result = env
                    .call_method(
                        &self.target,
                        "open",
                        "(Ljava/lang/String;)[J",
                        &[JValue::Object(&uri)],
                    )?
                    .l()?;
                let mut values = [0; 3];
                env.get_long_array_region(JLongArray::from(result), 0, &mut values)?;
                Ok(values)
            })
            .map_err(|e| e.to_string())?;
        let [fd, offset, length] = file;
        if fd < 0 {
            return Err("Cannot open the original media".into());
        }
        Ok((
            fd as i32,
            offset,
            if length < 0 {
                i64::MAX - offset
            } else {
                length
            },
        ))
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
