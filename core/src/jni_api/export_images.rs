use super::boundary::{envelope, guarded, read_string};
use super::origin::FileOrigin;
use crate::export::image_sequence::delivery::{Command, Storage};
use crate::export::native::images::{descriptor_digest, run};
use crate::render::sources::Origin;
use jni::JNIEnv;
use jni::objects::{JObject, JString, JValue};
use jni::sys::jstring;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(untagged)]
enum Reply {
    Failure { error: String },
    Success { data: Value },
}

impl Storage for FileOrigin<'_, '_, '_> {
    fn call(&self, command: Command<'_>) -> Result<Value, String> {
        let request = serde_json::to_string(&command).map_err(|error| error.to_string())?;
        let mut env = self.env.borrow_mut();
        let reply: String = env
            .with_local_frame(4, |env| -> jni::errors::Result<_> {
                let text = env.new_string(request)?;
                let result = env
                    .call_method(
                        &self.target,
                        "storage",
                        "(Ljava/lang/String;)Ljava/lang/String;",
                        &[JValue::Object(&text)],
                    )?
                    .l()?;
                let string = JString::from(result);
                let reply = env.get_string(&string)?;
                Ok(reply.into())
            })
            .map_err(|error| error.to_string())?;
        match serde_json::from_str(&reply).map_err(|error| error.to_string())? {
            Reply::Failure { error } => Err(error),
            Reply::Success { data } => Ok(data),
        }
    }

    fn digest(&self, uri: &str) -> Result<String, String> {
        descriptor_digest(self.open(uri)?)
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_export_ExportCore_imageSequence(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
    callbacks: JObject,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let request = serde_json::from_str(&read_string(env, &request)?)
            .map_err(|error| error.to_string())?;
        let result = {
            let host = FileOrigin::new(env, callbacks);
            run(request, &host, &host)
        };
        envelope(env, result)
    })
}
