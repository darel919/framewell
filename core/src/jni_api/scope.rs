#![cfg(target_os = "android")]

use super::boundary::{guarded, new_ints, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::color::hdr::Hdr;
use crate::media::ndk::video::Decoder;
use crate::model::{Project, TextStyle, Us};
use crate::render::scopes::capture::capture;
use crate::render::scopes::layout::flatten;
use crate::render::scopes::measurement::{Measurement, Sampling, measure_iter_with_sampling};
use crate::render::scopes::replay::{Titles, frame_rgb};
use crate::render::scopes::signal::{Depth, Signal};
use crate::render::scopes::tap::Tap;
use crate::render::software::plan::PREVIEW_HEIGHT;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jint, jintArray, jlong};

impl Titles for FileOrigin<'_, '_, '_> {
    fn title(
        &self,
        style: &TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Vec<i32>, String> {
        self.text(style, size, scale)
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_render_scopes_ScopeNative_analyzeTap(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    tap_name: JString,
    clip_id: JString,
    sources: jlong,
    origin: JObject,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project: Project =
            serde_json::from_str(&read_string(env, &project_json)?).map_err(|e| e.to_string())?;
        let tap_name = read_string(env, &tap_name)?;
        let tap = Tap::parse(&tap_name).ok_or_else(|| format!("unknown scope tap {tap_name}"))?;
        let clip_id = Some(read_string(env, &clip_id)?).filter(|id| !id.is_empty());
        let measured = SOURCES.with(sources, |held| {
            let files = FileOrigin::new(&mut *env, origin);
            capture(
                &project,
                tap,
                clip_id.as_deref(),
                time_us,
                held,
                &files,
                &files,
            )
        })??;
        new_ints(env, &flatten(&measured))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_render_scopes_ScopeNative_analyzeHdrSource(
    mut env: JNIEnv,
    _this: JObject,
    fd: jint,
    offset: jlong,
    length: jlong,
    time_us: jlong,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let measured = hdr_source((fd, offset, length), time_us)?;
        new_ints(env, &flatten(&measured))
    })
}

fn hdr_source(file: (i32, i64, i64), time_us: Us) -> Result<Measurement, String> {
    let Some((mut decoder, hdr)) = Decoder::open_hdr_scope(file, time_us)? else {
        return Err("the source has no 10-bit HDR picture".to_owned());
    };
    let frame = decoder.scope_picture(time_us, PREVIEW_HEIGHT)?;
    let signal = match hdr {
        Hdr::Hlg => Signal::Hlg,
        Hdr::Pq => Signal::Pq,
    };
    measure_iter_with_sampling(
        frame.width(),
        frame.height(),
        signal,
        Depth::Ten,
        Sampling::SourceDecode,
        frame_rgb(&frame),
    )
    .ok_or_else(|| "the HDR scope frame has no pixels".to_owned())
}
