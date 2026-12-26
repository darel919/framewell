use std::path::{Path, PathBuf};

use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jlong, jstring};
use serde_json::Value;

use crate::store::{list_backups, restore_backup};

use super::boundary::{envelope, guarded, read_string};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_listBackups(
    mut env: JNIEnv,
    _this: JObject,
    directory: JString,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let directory = PathBuf::from(read_string(env, &directory)?);
        envelope(env, list(&directory))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_restoreBackup(
    mut env: JNIEnv,
    _this: JObject,
    directory: JString,
    id: jlong,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let directory = PathBuf::from(read_string(env, &directory)?);
        envelope(env, restore(&directory, id))
    })
}

fn list(directory: &Path) -> Result<Value, String> {
    let backups = list_backups(directory).map_err(|error| error.to_string())?;
    serde_json::to_value(backups).map_err(|error| error.to_string())
}

fn restore(directory: &Path, id: jlong) -> Result<Value, String> {
    let id = u64::try_from(id).map_err(|_| "The selected backup does not exist".to_owned())?;
    restore_backup(directory, id).map_err(|error| error.to_string())?;
    Ok(Value::Null)
}
