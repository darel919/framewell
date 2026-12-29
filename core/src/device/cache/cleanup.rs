use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupInput {
    pub unused_days: u32,
    pub now_ms: i64,
    pub cache_limit_bytes: i64,
    pub usages: Vec<Usage>,
    pub regenerable: Vec<Entry>,
    pub proxies: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub last_used_ms: i64,
    pub media_ids: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub media_id: String,
    pub bytes: i64,
    pub last_modified_ms: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPlan {
    pub delete_regenerable: Vec<usize>,
    pub proxy_candidates: Vec<ProxyCandidate>,
    pub unreadable_projects: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyCandidate {
    pub media_id: String,
    pub bytes: i64,
}

pub fn plan_cleanup(input: CleanupInput) -> CleanupPlan {
    let unreadable_projects = input
        .usages
        .iter()
        .filter(|usage| usage.media_ids.is_none())
        .count();
    let cutoff_ms = input.now_ms - i64::from(input.unused_days) * DAY_MS;
    let expired = if unreadable_projects == 0 {
        expired_media_ids(&input.usages, cutoff_ms)
    } else {
        HashSet::new()
    };
    let limit = input.cache_limit_bytes;
    let (expired_regenerable, live_regenerable) = split(&input.regenerable, &expired);
    let (expired_proxies, live_proxies) = split(&input.proxies, &expired);
    let projected = total_bytes(&input.regenerable, &live_regenerable)
        + total_bytes(&input.proxies, &live_proxies);
    let (lru_regenerable, projected) =
        evict_lru(&input.regenerable, &live_regenerable, projected, limit);
    let (lru_proxies, _) = evict_lru(&input.proxies, &live_proxies, projected, limit);
    let delete_regenerable = expired_regenerable
        .into_iter()
        .chain(lru_regenerable)
        .collect();
    let proxy_candidates = expired_proxies
        .into_iter()
        .chain(lru_proxies)
        .map(|index| candidate(&input.proxies[index]))
        .collect();
    CleanupPlan {
        delete_regenerable,
        proxy_candidates,
        unreadable_projects,
    }
}

fn expired_media_ids(usages: &[Usage], cutoff_ms: i64) -> HashSet<String> {
    let live: HashSet<&str> = usages
        .iter()
        .filter(|usage| usage.last_used_ms >= cutoff_ms)
        .flat_map(media_ids)
        .collect();
    usages
        .iter()
        .filter(|usage| usage.last_used_ms < cutoff_ms)
        .flat_map(media_ids)
        .filter(|media_id| !live.contains(media_id))
        .map(str::to_owned)
        .collect()
}

fn media_ids(usage: &Usage) -> impl Iterator<Item = &str> {
    usage.media_ids.iter().flatten().map(String::as_str)
}

fn split(entries: &[Entry], expired: &HashSet<String>) -> (Vec<usize>, Vec<usize>) {
    (0..entries.len()).partition(|&index| expired.contains(&entries[index].media_id))
}

fn total_bytes(entries: &[Entry], indices: &[usize]) -> i64 {
    indices.iter().map(|&index| entries[index].bytes).sum()
}

fn evict_lru(
    entries: &[Entry],
    live: &[usize],
    mut projected: i64,
    limit: i64,
) -> (Vec<usize>, i64) {
    let mut order = live.to_vec();
    order.sort_by_key(|&index| entries[index].last_modified_ms);
    let mut victims = Vec::new();
    for index in order {
        if projected <= limit {
            break;
        }
        victims.push(index);
        projected -= entries[index].bytes;
    }
    (victims, projected)
}

fn candidate(entry: &Entry) -> ProxyCandidate {
    ProxyCandidate {
        media_id: entry.media_id.clone(),
        bytes: entry.bytes,
    }
}
