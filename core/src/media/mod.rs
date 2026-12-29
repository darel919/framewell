pub mod decode;
pub mod decoder_support;
pub mod ndk;
pub mod proxy;
pub mod source;

use proxy::{identity, layout, manifest, parity, queue, reprobe, segments, status, verdict};
use serde::Deserialize;
use serde_json::{Value, json};
use source::{reachability, relink, track};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    PlanSegments {
        duration_us: i64,
    },
    ProxyNames,
    SegmentName {
        index: usize,
    },
    StaleNames {
        names: Vec<String>,
    },
    QueueHead {
        queue: String,
    },
    QueueFind {
        queue: String,
        media_id: String,
    },
    QueueAdd {
        queue: String,
        job: queue::Job,
    },
    QueueReplace {
        queue: String,
        job: queue::Job,
    },
    QueueRemove {
        queue: String,
        media_id: String,
    },
    OfflineSources {
        probes: Vec<reachability::Probe>,
    },
    RelinkNeedsContentHash(relink::Query),
    RelinkMatches(relink::Query),
    DescribeVideoTrack(track::TrackRequest),
    VideoTrackColour(track::TrackRequest),
    ProxyJudge(verdict::Query),
    ProxyBuild(manifest::Query),
    ProxyIdentity(identity::Query),
    ProxyFileRevision(identity::FileRevisionQuery),
    ProxyParity(parity::Query),
    ProxyWarnings(status::Query),
    ProxyReprobe(reprobe::Query),
    ProxyRequeue(status::RequeueQuery),
    ProxyTrackAvailable {
        selected_video_track_index: u32,
        first_video_track_index: u32,
    },
    DecoderSupport(decoder_support::Query),
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::PlanSegments { duration_us } => json!(segments::plan(duration_us)?),
        Request::ProxyNames => json!(layout::NAMES),
        Request::SegmentName { index } => json!(layout::segment_name(index)),
        Request::StaleNames { names } => json!(layout::stale_names(names)),
        Request::QueueHead { queue } => json!(queue::head(&queue)),
        Request::QueueFind { queue, media_id } => json!(queue::find(&queue, &media_id)),
        Request::QueueAdd { queue, job } => json!(queue::add(&queue, job)?),
        Request::QueueReplace { queue, job } => json!(queue::replace(&queue, job)?),
        Request::QueueRemove { queue, media_id } => json!(queue::remove(&queue, &media_id)?),
        Request::OfflineSources { probes } => json!(reachability::offline_keys(probes)),
        Request::RelinkNeedsContentHash(query) => json!(relink::needs_content_hash(&query)),
        Request::RelinkMatches(query) => json!(relink::matches(&query)),
        Request::DescribeVideoTrack(request) => json!(track::describe(request)),
        Request::VideoTrackColour(request) => json!(track::tags(&request)),
        Request::ProxyJudge(query) => json!(verdict::judge(&query)),
        Request::ProxyBuild(query) => json!(manifest::build(&query)?),
        Request::ProxyIdentity(query) => json!(identity::key(&query.fingerprint, query.source)),
        Request::ProxyFileRevision(query) => json!(identity::file_revision(&query.path)?),
        Request::ProxyParity(query) => json!(parity::check(&query)),
        Request::ProxyWarnings(query) => json!(status::warnings(&query)),
        Request::ProxyReprobe(query) => json!(reprobe::stale_ids(&query)),
        Request::ProxyRequeue(query) => json!(status::requeue_ids(&query)),
        Request::ProxyTrackAvailable {
            selected_video_track_index,
            first_video_track_index,
        } => json!(proxy::track::media3_source_track_available(
            selected_video_track_index,
            first_video_track_index,
        )),
        Request::DecoderSupport(query) => json!(decoder_support::verdict(&query)),
    })
}
