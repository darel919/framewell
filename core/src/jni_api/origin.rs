#[cfg(target_os = "android")]
use crate::model::TextStyle;
#[cfg(target_os = "android")]
use crate::render::sources::Origin;
use jni::JNIEnv;
#[cfg(target_os = "android")]
use jni::objects::{JByteArray, JIntArray, JShortArray};
use jni::objects::{JLongArray, JObject, JValue};
#[cfg(target_os = "android")]
use std::cell::RefCell;

#[cfg(target_os = "android")]
pub struct FileOrigin<'a, 'env, 'object> {
    pub(super) env: RefCell<&'a mut JNIEnv<'env>>,
    pub(super) target: JObject<'object>,
}

#[cfg(target_os = "android")]
impl<'a, 'env, 'object> FileOrigin<'a, 'env, 'object> {
    #[cfg(target_os = "android")]
    pub fn text(
        &self,
        style: &TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Vec<i32>, String> {
        text_pixels(&mut self.env.borrow_mut(), style, size, scale)
    }

    pub fn new(env: &'a mut JNIEnv<'env>, target: JObject<'object>) -> Self {
        Self {
            env: RefCell::new(env),
            target,
        }
    }
}

#[cfg(target_os = "android")]
impl Origin for FileOrigin<'_, '_, '_> {
    fn still_head(&self, uri: &str) -> Result<Vec<u8>, String> {
        self.still_head_bytes(uri)
    }

    fn open(&self, uri: &str) -> Result<(i32, i64, i64), String> {
        let mut env = self.env.borrow_mut();
        open_file(&mut env, &self.target, uri)
    }

    fn still_rgba_f16(
        &self,
        uri: &str,
        size: (usize, usize),
        space: crate::color::still::StillSpace,
        base_layer: bool,
    ) -> Result<Vec<i16>, String> {
        let width = i32::try_from(size.0).map_err(|e| e.to_string())?;
        let height = i32::try_from(size.1).map_err(|e| e.to_string())?;
        let display_p3 = u8::from(space == crate::color::still::StillSpace::DisplayP3);
        let base_layer = u8::from(base_layer);
        let mut env = self.env.borrow_mut();
        env.with_local_frame(4, |env| -> jni::errors::Result<_> {
            let uri = env.new_string(uri)?;
            let result = env
                .call_method(
                    &self.target,
                    "still",
                    "(Ljava/lang/String;IIZZ)[S",
                    &[
                        JValue::Object(&uri),
                        JValue::Int(width),
                        JValue::Int(height),
                        JValue::Bool(display_p3),
                        JValue::Bool(base_layer),
                    ],
                )?
                .l()?;
            let array = JShortArray::from(result);
            let length = env.get_array_length(&array)?;
            let mut pixels = vec![0; length as usize];
            env.get_short_array_region(&array, 0, &mut pixels)?;
            Ok(pixels)
        })
        .map_err(|e| e.to_string())
    }
}

#[cfg(target_os = "android")]
impl FileOrigin<'_, '_, '_> {
    pub fn still_head_bytes(&self, uri: &str) -> Result<Vec<u8>, String> {
        let mut env = self.env.borrow_mut();
        env.with_local_frame(4, |env| -> jni::errors::Result<_> {
            let uri = env.new_string(uri)?;
            let result = env
                .call_method(
                    &self.target,
                    "stillHead",
                    "(Ljava/lang/String;)[B",
                    &[JValue::Object(&uri)],
                )?
                .l()?;
            let array = JByteArray::from(result);
            env.convert_byte_array(&array)
        })
        .map_err(|e| e.to_string())
    }
}

pub fn open_file(env: &mut JNIEnv, target: &JObject, uri: &str) -> Result<(i32, i64, i64), String> {
    let file = env
        .with_local_frame(4, |env| -> jni::errors::Result<_> {
            let uri = env.new_string(uri)?;
            let result = env
                .call_method(
                    target,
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
        return Err("origin.unavailable".into());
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

#[cfg(target_os = "android")]
pub fn text_pixels(
    env: &mut JNIEnv,
    style: &TextStyle,
    size: (usize, usize),
    scale: f32,
) -> Result<Vec<i32>, String> {
    let json = serde_json::to_string(style).map_err(|e| e.to_string())?;
    env.with_local_frame(6, |env| -> jni::errors::Result<_> {
        let style = env.new_string(json)?;
        let result = env
            .call_static_method(
                "app/framewell/render/visual/TextBitmapRenderer",
                "pixels",
                "(Ljava/lang/String;IIF)[I",
                &[
                    JValue::Object(&style),
                    JValue::Int(size.0 as i32),
                    JValue::Int(size.1 as i32),
                    JValue::Float(scale),
                ],
            )?
            .l()?;
        let array = JIntArray::from(result);
        let mut pixels = vec![0; env.get_array_length(&array)? as usize];
        env.get_int_array_region(&array, 0, &mut pixels)?;
        Ok(pixels)
    })
    .map_err(|e| e.to_string())
}
