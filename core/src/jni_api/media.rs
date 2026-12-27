use super::boundary::{envelope, guarded, new_floats, read_string};
use crate::media::decode::job::Job;
use crate::media::decode::request::Request;
use crate::media::ndk;
use crate::media::source::probe::{Kind, Probe, VideoFacts};
use crate::registry::Registry;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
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
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let probe = ndk::probe(fd, offset, length)?;
        envelope(env, Ok(probe_json(probe.as_ref())))
    })
}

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
