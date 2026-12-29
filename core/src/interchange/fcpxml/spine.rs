use super::super::timeline::mean_speed;
use super::super::xml::escape;
use super::layout::{Connected, MediaClip, Slot};
use super::time::seconds;
use super::{asset_id, push_line};

const SPINE_INDENT: usize = 10;
const SLOT_INDENT: usize = 12;
const CONNECTED_INDENT: usize = 14;

pub fn push(out: &mut String, slots: &[Slot<'_>]) {
    push_line(out, SPINE_INDENT, "<spine>");
    for slot in slots {
        push_slot(out, slot);
    }
    push_line(out, SPINE_INDENT, "</spine>");
}

fn push_slot(out: &mut String, slot: &Slot<'_>) {
    let duration = slot.end_us - slot.start_us;
    let (tag, attributes, time_map) = match slot.item {
        Some(item) => (
            "asset-clip",
            clip_attributes(&item, slot.start_us, duration),
            time_map(&item, duration),
        ),
        None => (
            "gap",
            format!(
                "name=\"Gap\" offset=\"{}\" start=\"0s\" duration=\"{}\"",
                seconds(slot.start_us),
                seconds(duration)
            ),
            None,
        ),
    };
    if slot.connected.is_empty() && time_map.is_none() {
        push_line(out, SLOT_INDENT, &format!("<{tag} {attributes}/>"));
        return;
    }
    push_line(out, SLOT_INDENT, &format!("<{tag} {attributes}>"));
    if let Some(time_map) = time_map {
        push_line(out, CONNECTED_INDENT, &time_map);
    }
    push_connected(out, slot);
    push_line(out, SLOT_INDENT, &format!("</{tag}>"));
}

fn push_connected(out: &mut String, slot: &Slot<'_>) {
    let origin = slot.item.map_or(0, |item| local_start_us(&item));
    for connected in &slot.connected {
        push_connected_clip(
            out,
            connected,
            origin + (connected.item.clip.start_us - slot.start_us),
        );
    }
}

fn push_connected_clip(out: &mut String, connected: &Connected<'_>, offset_us: i64) {
    let item = connected.item;
    let attributes = clip_attributes(&item, offset_us, item.clip.duration_us);
    let open = format!("<asset-clip {attributes} lane=\"{}\"", connected.lane);
    match time_map(&item, item.clip.duration_us) {
        Some(time_map) => {
            push_line(out, CONNECTED_INDENT, &format!("{open}>"));
            push_line(out, CONNECTED_INDENT + 2, &time_map);
            push_line(out, CONNECTED_INDENT, "</asset-clip>");
        }
        None => push_line(out, CONNECTED_INDENT, &format!("{open}/>")),
    }
}

fn local_start_us(item: &MediaClip<'_>) -> i64 {
    (item.clip.source_in_us as f64 / f64::from(mean_speed(item.clip))).round() as i64
}

fn time_map(item: &MediaClip<'_>, duration_us: i64) -> Option<String> {
    let speed = f64::from(mean_speed(item.clip));
    if mean_speed(item.clip) == 1.0 {
        return None;
    }
    let end_us = local_start_us(item) + duration_us;
    Some(format!(
        "<timeMap preservesPitch=\"{}\"><timept time=\"0s\" value=\"0s\" interp=\"linear\"/><timept time=\"{}\" value=\"{}\" interp=\"linear\"/></timeMap>",
        u8::from(item.clip.preserve_pitch),
        seconds(end_us),
        seconds((end_us as f64 * speed).round() as i64),
    ))
}

fn clip_attributes(item: &MediaClip<'_>, offset_us: i64, duration_us: i64) -> String {
    format!(
        "ref=\"{}\" name=\"{}\" offset=\"{}\" start=\"{}\" duration=\"{}\"",
        asset_id(item.source.index),
        escape(item.name),
        seconds(offset_us),
        seconds(local_start_us(item)),
        seconds(duration_us),
    )
}
