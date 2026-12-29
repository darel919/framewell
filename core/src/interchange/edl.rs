use crate::model::{Project, Rate, Sequence, TrackKind};

use super::timeline::{ClipView, Source, Timeline};

pub fn to_edl(project: &Project, sequence: &Sequence) -> String {
    let timeline = Timeline::new(project, sequence);
    let mut out = format!(
        "TITLE: {}\nFCM: NON-DROP FRAME\n\n",
        printable(&project.name)
    );
    let events = timeline
        .tracks
        .iter()
        .flat_map(|view| view.clips.iter().map(move |clip| (view.track.kind, *clip)));
    for (number, (kind, view)) in events.enumerate() {
        push_event(&mut out, number + 1, kind, view, timeline.rate);
    }
    out
}

fn push_event(out: &mut String, number: usize, kind: TrackKind, view: ClipView<'_>, rate: Rate) {
    let clip = view.clip;
    let timebase = rate.timebase();
    let track = match kind {
        TrackKind::Video => "V",
        TrackKind::Audio => "A",
    };
    let line = format!(
        "{number:03}  {reel:<8} {track:<5} C        {src_in} {src_out} {rec_in} {rec_out}\n",
        reel = reel(view.source),
        src_in = timecode(rate.frames(clip.source_in_us), timebase),
        src_out = timecode(rate.frames(view.source_out_us()), timebase),
        rec_in = timecode(rate.frames(clip.start_us), timebase),
        rec_out = timecode(rate.frames(clip.end_us()), timebase),
    );
    out.push_str(&line);
    let name = view.name();
    if !name.is_empty() {
        out.push_str(&format!("* FROM CLIP NAME: {}\n", printable(name)));
    }
}

fn reel(source: Option<Source<'_>>) -> String {
    match source {
        Some(source) => format!("M{:03}", source.index + 1),
        None => "BL".to_owned(),
    }
}

fn timecode(frames: i64, timebase: i64) -> String {
    let frames = frames.max(0);
    let seconds = frames / timebase;
    format!(
        "{:02}:{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60,
        frames % timebase
    )
}

fn printable(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect()
}
