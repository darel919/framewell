#[cfg(target_os = "android")]
use super::boundary::new_ints;
use super::boundary::{envelope, guarded, new_floats, read_string};
use crate::media::decode::job::Job;
use crate::media::decode::request::Request;
use crate::media::ndk;
use crate::media::source::probe::{Kind, Probe, VideoFacts};
use crate::registry::Registry;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
#[cfg(target_os = "android")]
use jni::sys::jintArray;
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jfloatArray, jint, jlong, jstring};
use serde_json::{Value, json};

static JOBS: Registry<Job> = Registry::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_NativeMedia_probe(
    mut env: JNIEnv,
    _this: JObject,
    fd: jint,
    offset: jlong,
    length: jlong,
    selected_video_track: jint,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let selected_video_track = if selected_video_track < 0 {
            None
        } else {
            Some(selected_video_track as usize)
        };
        let probe = ndk::probe(fd, offset, length, selected_video_track)?;
        envelope(env, Ok(probe_json(probe.as_ref())))
    })
}

#[unsafe(no_mangle)]
#[cfg(target_os = "android")]
pub extern "system" fn Java_app_framewell_media_NativeMedia_frame(
    mut env: JNIEnv,
    _this: JObject,
    fd: jint,
    offset: jlong,
    length: jlong,
    selected_video_track: jint,
    time_us: jlong,
    width: jint,
    height: jint,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let track_index = usize::try_from(selected_video_track)
            .map_err(|_| "No source video track is selected")?;
        let width = usize::try_from(width).map_err(|error| error.to_string())?;
        let height = usize::try_from(height).map_err(|error| error.to_string())?;
        let pixels = width.checked_mul(height);
        if width == 0 || height == 0 || pixels.is_none_or(|pixels| pixels > MAX_THUMBNAIL_PIXELS) {
            return Err("Invalid thumbnail dimensions".to_owned());
        }
        if time_us < 0 {
            return Err("Invalid thumbnail timestamp".to_owned());
        }
        let mut decoder = crate::media::ndk::video::Decoder::open(
            (fd, offset, length),
            track_index,
            time_us,
            false,
        )?;
        let frame = decoder.picture(time_us, Some((width, height)))?;
        let pixels = crate::render::software::argb_from_frame(&frame);
        new_ints(env, &pixels)
    })
}

#[cfg(target_os = "android")]
const MAX_THUMBNAIL_PIXELS: usize = 16 * 1024 * 1024;

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_NativeMedia_open(
    mut env: JNIEnv,
    _this: JObject,
    fd: jint,
    offset: jlong,
    length: jlong,
    request: JString,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let text = read_string(env, &request)?;
        let request = Request::parse(&text)?;
        let job = Job::open(fd, offset, length, &request)?;
        Ok(JOBS.insert(job))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_NativeMedia_origin(
    mut env: JNIEnv,
    _this: JObject,
    job: jlong,
) -> jlong {
    guarded(&mut env, 0, |_| JOBS.with(job, |job| job.origin_us()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_NativeMedia_step(
    mut env: JNIEnv,
    _this: JObject,
    job: jlong,
) -> jboolean {
    guarded(&mut env, JNI_FALSE, |_| {
        let done = JOBS.with(job, Job::step)??;
        Ok(if done { JNI_TRUE } else { JNI_FALSE })
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_NativeMedia_take(
    mut env: JNIEnv,
    _this: JObject,
    job: jlong,
) -> jfloatArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let values = JOBS.with(job, Job::take)?;
        new_floats(env, &values)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_NativeMedia_finish(
    mut env: JNIEnv,
    _this: JObject,
    job: jlong,
) -> jfloatArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let values = JOBS.with(job, Job::finish)?;
        new_floats(env, &values)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_media_NativeMedia_close(
    _env: JNIEnv,
    _this: JObject,
    job: jlong,
) {
    JOBS.remove(job);
}

fn probe_json(probe: Option<&Probe>) -> Value {
    let Some(probe) = probe else {
        return Value::Null;
    };
    json!({
        "kind": kind_name(probe.kind),
        "durationUs": probe.duration_us,
        "width": probe.width,
        "height": probe.height,
        "hasAudio": probe.has_audio,
        "audioMime": probe.audio_mime,
        "frameRate": probe.frame_rate,
        "selectedVideoTrackIndex": probe.selected_video_track_index,
        "video": probe.video.as_ref().map(video_json),
    })
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Video => "video",
        Kind::Audio => "audio",
    }
}

fn video_json(video: &VideoFacts) -> Value {
    json!({
        "mime": video.mime,
        "profile": video.profile,
        "colourStandard": video.colour.standard,
        "colourTransfer": video.colour.transfer,
        "colourRange": video.colour.range,
        "colourMatrix": video.colour.matrix,
        "colourConflict": video.colour_conflict,
        "bitstreamComplete": video.bitstream_complete,
        "rotation": video.rotation,
        "firstUs": video.first_us,
    })
}
