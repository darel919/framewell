use framewell_core::media::decode::downmix::Downmix;
use framewell_core::media::decode::format::{Layout, PCM_16BIT, PCM_FLOAT, samples_from_bytes};
use framewell_core::media::decode::request::Request;
use framewell_core::media::decode::resample::Resampler;
use framewell_core::media::decode::sink::{
    Flow, FrameWindow, Measure, MeterSink, SampleSink, Sink,
};
use framewell_core::media::decode::stream::{Event, Source, Stream};
use framewell_core::media::source::frame_rate::snap_frame_rate;
use framewell_core::media::source::probe::{Kind, Timing, Track, interpret};
use std::collections::VecDeque;

const TOLERANCE: f32 = 1e-6;

fn assert_close(actual: &[f32], expected: &[f32]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?} vs {expected:?}");
    for (value, want) in actual.iter().zip(expected) {
        assert!(
            (value - want).abs() < TOLERANCE,
            "{actual:?} vs {expected:?}"
        );
    }
}

fn float_bytes(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect()
}

#[test]
fn downmix_places_centre_and_surrounds_by_speaker_and_drops_lfe() {
    let six = Downmix::for_channels(6).expect("six channels");
    let mix = |frame: [f32; 6]| six.to_stereo(&frame);

    let centre = mix([0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
    assert!(centre[0] > 0.0);
    assert!((centre[0] - centre[1]).abs() < TOLERANCE);
    assert_eq!(mix([0.0, 0.0, 0.0, 1.0, 0.0, 0.0]), [0.0, 0.0]);
    let back_left = mix([0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
    assert!(back_left[0] > 0.0);
    assert_eq!(back_left[1], 0.0);
    assert_close(&mix([1.0; 6]), &[1.0, 1.0]);
    assert_close(&mix([-1.0; 6]), &[-1.0, -1.0]);

    let mono = Downmix::for_channels(1).expect("mono");
    assert_close(&mono.to_stereo(&[0.5]), &[0.5, 0.5]);
    let stereo = Downmix::for_channels(2).expect("stereo");
    assert_close(&stereo.to_stereo(&[0.25, -0.5]), &[0.25, -0.5]);
}

#[test]
fn resampler_keeps_output_continuous_across_chunks_and_passes_matching_rates_through() {
    let mut resampler = Resampler::new(4, 2);
    let first: Vec<f32> = (0..8)
        .flat_map(|frame| [frame as f32, -(frame as f32)])
        .collect();
    let second: Vec<f32> = (8..12)
        .flat_map(|frame| [frame as f32, -(frame as f32)])
        .collect();
    let left = |stereo: Vec<f32>| {
        stereo
            .as_chunks::<2>()
            .0
            .iter()
            .map(|frame| frame[0])
            .collect::<Vec<f32>>()
    };

    assert_close(&left(resampler.process(first)), &[0.0, 2.0, 4.0, 6.0]);
    assert_close(&left(resampler.process(second)), &[8.0, 10.0]);

    let mut passthrough = Resampler::new(8_000, 8_000);
    assert_close(&passthrough.process(vec![0.1, 0.2]), &[0.1, 0.2]);
}

#[test]
fn meter_sink_reports_block_peaks_across_chunk_boundaries() {
    let values = [0.1, -0.5, 0.2, 0.3, 0.9, 0.0, 0.0, 0.4, 0.2, -0.1];
    let mut sink = MeterSink::new(FrameWindow::ALL, 0, 4, Measure::Peaks);
    for chunk in [&values[..3], &values[3..6], &values[6..]] {
        let stereo: Vec<f32> = chunk.iter().flat_map(|&value| [value, value]).collect();
        assert_eq!(sink.accept(&stereo), Flow::Continue);
    }
    assert_close(&sink.finish(), &[0.5, 0.9, 0.2]);
}

#[test]
fn meter_sink_measures_only_the_requested_peaks_and_stops_after_them() {
    let mut sink = MeterSink::new(FrameWindow { first: 8, end: 16 }, 4, 4, Measure::Peaks);
    let chunk = |first: i64| -> Vec<f32> {
        (first..first + 4)
            .flat_map(|frame| [frame as f32 / 100.0; 2])
            .collect()
    };
    assert_eq!(sink.accept(&chunk(4)), Flow::Continue);
    assert_eq!(sink.accept(&chunk(8)), Flow::Continue);
    assert_eq!(sink.accept(&chunk(12)), Flow::Done);
    assert_close(&sink.finish(), &[0.11, 0.15]);
}

#[test]
fn sample_window_keeps_frames_inside_the_range_and_mixes_to_mono_on_request() {
    let stereo: Vec<f32> = (0..4)
        .flat_map(|frame| [frame as f32, -(frame as f32)])
        .collect();
    let mut sink = SampleSink::new(1, 3, false);
    assert_eq!(sink.accept(&stereo), Flow::Done);
    assert_close(&sink.finish(), &[1.0, -1.0, 2.0, -2.0]);

    let mut mono = SampleSink::new(0, 2, true);
    assert_eq!(mono.accept(&[1.0, 3.0, 5.0, 7.0]), Flow::Done);
    assert_close(&mono.finish(), &[2.0, 6.0]);
}

#[test]
fn pcm_samples_convert_by_encoding_and_reject_an_unknown_encoding() {
    let pcm16: Vec<u8> = [16_384_i16, -32_768]
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect();
    assert_close(
        &samples_from_bytes(&pcm16, PCM_16BIT).expect("pcm16"),
        &[0.5, -1.0],
    );
    assert_close(
        &samples_from_bytes(&float_bytes(&[0.25]), PCM_FLOAT).expect("float"),
        &[0.25],
    );
    assert!(samples_from_bytes(&[0, 0, 0], 3).is_err());
}

struct ScriptedSource {
    events: VecDeque<Event>,
}

impl Source for ScriptedSource {
    fn origin_us(&self) -> i64 {
        0
    }

    fn next_event(&mut self) -> Result<Event, String> {
        Ok(self.events.pop_front().unwrap_or(Event::End))
    }
}

#[test]
fn stream_turns_decoded_mono_frames_into_stereo_at_the_target_rate() {
    let layout = Layout {
        channels: 1,
        rate: 48_000,
        encoding: PCM_FLOAT,
    };
    let source = ScriptedSource {
        events: VecDeque::from([
            Event::Format(layout),
            Event::Frames(float_bytes(&[0.5, -0.5])),
            Event::End,
        ]),
    };
    let mut stream = Stream::new(source, 48_000);
    assert_eq!(stream.next_chunk(), Ok(Some(Vec::new())));
    assert_eq!(
        stream.next_chunk().map(|chunk| chunk.unwrap_or_default()),
        Ok(vec![0.5, 0.5, -0.5, -0.5])
    );
    assert_eq!(stream.next_chunk(), Ok(None));
}

#[test]
fn stream_rejects_decoded_frames_that_arrive_before_their_format() {
    let source = ScriptedSource {
        events: VecDeque::from([Event::Frames(float_bytes(&[0.5]))]),
    };
    let mut stream = Stream::new(source, 48_000);
    assert!(stream.next_chunk().is_err());
}

#[test]
fn probe_orients_the_video_track_and_reports_no_frame_rate_without_video() {
    let video = Track {
        mime: "video/hevc".to_owned(),
        width: 1920,
        height: 1080,
        rotation: 90,
        duration_us: 5_000_000,
        ..Track::default()
    };
    let audio = Track {
        mime: "audio/mp4a-latm".to_owned(),
        duration_us: 5_100_000,
        ..Track::default()
    };
    let timing = Timing {
        frame_rate: snap_frame_rate(300, 10_010_000),
        first_us: Some(0),
    };
    let probe = interpret(&[video, audio.clone()], timing, Some(0)).expect("video probe");
    assert_eq!(
        (probe.kind, probe.width, probe.height),
        (Kind::Video, 1080, 1920)
    );
    assert_eq!(probe.duration_us, 5_100_000);
    assert!(probe.has_audio);
    assert_eq!(
        probe.frame_rate.map(|rate| rate.parts()),
        Some((30_000, 1_001))
    );

    let audio_only = interpret(&[audio], timing, None).expect("audio probe");
    assert_eq!((audio_only.kind, audio_only.width), (Kind::Audio, 0));
    assert_eq!(audio_only.frame_rate, None);
    assert!(interpret(&[], timing, None).is_none());
}

#[test]
fn frame_rate_snaps_only_to_common_rates() {
    assert_eq!(
        snap_frame_rate(250, 10_000_000).map(|rate| rate.parts()),
        Some((25, 1))
    );
    assert_eq!(snap_frame_rate(10, 1_000_000), None);
}

#[test]
fn request_parses_known_products_and_rejects_unknown_ones() {
    let peaks = Request::parse(
        r#"{"product":"peaks","rateHz":48000,"framesPerPeak":960,"firstPeak":1,"lastPeak":2}"#,
    )
    .expect("peaks request");
    assert_eq!(peaks.start_us(), 20_000);
    assert!(Request::parse(r#"{"product":"unknown"}"#).is_err());
}
