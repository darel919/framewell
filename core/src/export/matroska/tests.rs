use super::probe;
use crate::export::bitstream::Signal;
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn write(name: &str, bytes: &[u8]) -> Fixture {
    let path = std::env::temp_dir().join(format!(
        "framewell-matroska-{}-{name}.mkv",
        std::process::id()
    ));
    std::fs::write(&path, bytes).expect("write synthetic matroska");
    Fixture(path)
}

fn element(id: &[u8], body: &[u8]) -> Vec<u8> {
    let size = (body.len() as u64 | (1 << 56)).to_be_bytes();
    [id, &size[..], body].concat()
}

fn colour(matrix: u8, range: u8) -> Vec<u8> {
    [
        element(&[0x55, 0xB1], &[matrix]),
        element(&[0x55, 0xB9], &[range]),
        element(&[0x55, 0xBA], &[16]),
        element(&[0x55, 0xBB], &[9]),
    ]
    .concat()
}

fn projection(kind: u8, yaw: f32, pitch: f32, roll: f32) -> Vec<u8> {
    element(
        &[0x76, 0x70],
        &[
            element(&[0x76, 0x71], &[kind]),
            element(&[0x76, 0x73], &yaw.to_be_bytes()),
            element(&[0x76, 0x74], &pitch.to_be_bytes()),
            element(&[0x76, 0x75], &roll.to_be_bytes()),
        ]
        .concat(),
    )
}

fn matroska_file(codec_id: &str, colour: Option<Vec<u8>>) -> Vec<u8> {
    let video = colour.map_or_else(Vec::new, |colour| element(&[0x55, 0xB0], &colour));
    matroska_video(codec_id, &video)
}

fn matroska_video(codec_id: &str, video: &[u8]) -> Vec<u8> {
    matroska_with_tracks(&[video_track(1, codec_id, video, None)], &[])
}

fn matroska_with_tracks(tracks: &[Vec<u8>], blocks: &[Vec<u8>]) -> Vec<u8> {
    let tracks = element(&[0x16, 0x54, 0xAE, 0x6B], &tracks.concat());
    let cluster = if blocks.is_empty() {
        Vec::new()
    } else {
        element(&[0x1F, 0x43, 0xB6, 0x75], &blocks.concat())
    };
    let header = element(&[0x1A, 0x45, 0xDF, 0xA3], &element(&[0x42, 0x82], b"webm"));
    let segment = element(&[0x18, 0x53, 0x80, 0x67], &[tracks, cluster].concat());
    [header, segment].concat()
}

fn video_track(number: u8, codec_id: &str, video: &[u8], private: Option<&[u8]>) -> Vec<u8> {
    let mut entry = vec![
        element(&[0xD7], &[number]),
        element(&[0x83], &[1]),
        element(&[0x86], codec_id.as_bytes()),
    ];
    if let Some(private) = private {
        entry.push(element(&[0x63, 0xA2], private));
    }
    if !video.is_empty() {
        entry.push(element(&[0xE0], video));
    }
    element(&[0xAE], &entry.concat())
}

fn simple_block(number: u8, sample: &[u8]) -> Vec<u8> {
    let body = [number | 0x80, 0, 0, 0]
        .into_iter()
        .chain(sample.iter().copied())
        .collect::<Vec<_>>();
    element(&[0xA3], &body)
}

fn fixed_laced_block(number: u8, first: &[u8], second: &[u8]) -> Vec<u8> {
    assert_eq!(first.len(), second.len());
    let body = [number | 0x80, 0, 0, 0x04, 1]
        .into_iter()
        .chain(first.iter().copied())
        .chain(second.iter().copied())
        .collect::<Vec<_>>();
    element(&[0xA3], &body)
}

fn xiph_laced_block(number: u8, first: &[u8], second: &[u8]) -> Vec<u8> {
    assert!(first.len() < 255);
    let body = [number | 0x80, 0, 0, 0x02, 1, first.len() as u8]
        .into_iter()
        .chain(first.iter().copied())
        .chain(second.iter().copied())
        .collect::<Vec<_>>();
    element(&[0xA3], &body)
}

fn ebml_laced_block(number: u8, first: &[u8], second: &[u8]) -> Vec<u8> {
    assert!(first.len() < 127);
    let body = [number | 0x80, 0, 0, 0x06, 1, 0x80 | first.len() as u8, 0xBF]
        .into_iter()
        .chain(first.iter().copied())
        .chain(second.iter().copied())
        .collect::<Vec<_>>();
    element(&[0xA3], &body)
}

#[derive(Default)]
struct Bits(Vec<bool>);

impl Bits {
    fn put(&mut self, value: u32, count: u32) {
        self.0
            .extend((0..count).rev().map(|bit| (value >> bit) & 1 == 1));
    }

    fn ue(&mut self, value: u32) {
        let code = value + 1;
        let width = 32 - code.leading_zeros();
        self.put(0, width - 1);
        self.put(code, width);
    }

    fn finish(mut self) -> Vec<u8> {
        self.0.push(true);
        let aligned = self.0.len().next_multiple_of(8);
        self.0.resize(aligned, false);
        self.0
            .chunks(8)
            .map(|byte| {
                byte.iter()
                    .fold(0u8, |acc, &bit| (acc << 1) | u8::from(bit))
            })
            .collect()
    }
}

fn sps_with_colour(primaries: u8, transfer: u8, matrix: u8) -> Vec<u8> {
    let mut bits = Bits::default();
    for value in [0, 0, 2, 1] {
        bits.ue(value);
    }
    bits.put(0, 1);
    bits.ue(3);
    bits.ue(3);
    for flag in [1, 1, 0, 1, 0, 0, 1] {
        bits.put(flag, 1);
    }
    bits.put(5, 3);
    bits.put(0, 1);
    bits.put(1, 1);
    for code in [primaries, transfer, matrix] {
        bits.put(u32::from(code), 8);
    }
    bits.put(1, 1);
    bits.ue(0);
    bits.ue(0);
    let mut sps = vec![0x67, 66, 0, 30];
    sps.extend(bits.finish());
    sps
}

fn annex_b_sps(sps: &[u8]) -> Vec<u8> {
    [vec![0, 0, 0, 1], sps.to_vec()].concat()
}

#[test]
fn a_matroska_video_track_reports_its_container_colour() {
    let file = matroska_file("V_MPEG4/ISO/AVC", Some(colour(9, 1)));
    let fixture = write("colour", &file);
    let sample = probe(&fixture.0, 0, None, None, "video/avc").expect("matroska video track");
    assert_eq!(
        sample.container_colour,
        vec![Signal {
            primaries: Some(9),
            transfer: Some(16),
            matrix: Some(9),
            full_range: Some(false),
        }]
    );
    assert!(!sample.hdr_metadata);
    assert!(sample.headers.is_empty());
}

#[test]
fn matroska_probe_refuses_other_files_and_codecs_it_does_not_match() {
    let vp9 = write("vp9", &matroska_file("V_VP9", None));
    assert!(probe(&vp9.0, 0, None, None, "video/avc").is_none());
    let sample = probe(&vp9.0, 0, None, None, "video/x-vnd.on2.vp9").expect("vp9 track");
    assert!(sample.container_colour.is_empty());
    let mp4 = write("not-matroska", &[0, 0, 0, 8, b'f', b't', b'y', b'p']);
    assert!(probe(&mp4.0, 0, None, None, "video/avc").is_none());
}

#[test]
fn an_in_band_avc_header_is_read_from_the_selected_matroska_track() {
    let first = annex_b_sps(&sps_with_colour(1, 1, 1));
    let selected = annex_b_sps(&sps_with_colour(9, 16, 9));
    let first_colour = element(&[0x55, 0xB0], &colour(1, 2));
    let selected_colour = element(&[0x55, 0xB0], &colour(9, 1));
    let tracks = [
        video_track(1, "V_MPEG4/ISO/AVC", &first_colour, None),
        video_track(2, "V_MPEG4/ISO/AVC", &selected_colour, None),
    ];
    let file = matroska_with_tracks(
        &tracks,
        &[simple_block(1, &first), simple_block(2, &selected)],
    );
    let fixture = write("selected-in-band", &file);
    let description =
        probe(&fixture.0, 0, None, Some(2), "video/avc").expect("selected Matroska AVC track");
    assert_eq!(
        description.container_colour,
        vec![Signal {
            primaries: Some(9),
            transfer: Some(16),
            matrix: Some(9),
            full_range: Some(false),
        }]
    );
    assert_eq!(description.headers.len(), 1);
    assert_eq!(
        description.headers[0].signal,
        Signal {
            primaries: Some(9),
            transfer: Some(16),
            matrix: Some(9),
            full_range: Some(false),
        }
    );
    assert!(probe(&fixture.0, 0, None, None, "video/avc").is_none());
    assert!(probe(&fixture.0, 0, None, Some(3), "video/avc").is_none());
}

#[test]
fn fixed_laced_matroska_blocks_contribute_bounded_in_band_headers() {
    let sample = annex_b_sps(&sps_with_colour(9, 16, 9));
    let track = video_track(1, "V_MPEG4/ISO/AVC", &[], None);
    let file = matroska_with_tracks(&[track], &[fixed_laced_block(1, &sample, &sample)]);
    let fixture = write("fixed-laced", &file);
    let description =
        probe(&fixture.0, 0, None, Some(1), "video/avc").expect("laced Matroska AVC track");
    assert_eq!(description.headers.len(), 1);
    assert_eq!(description.headers[0].signal.transfer, Some(16));
}

#[test]
fn xiph_and_ebml_laced_matroska_blocks_contribute_in_band_headers() {
    let sample = annex_b_sps(&sps_with_colour(9, 16, 9));
    let track = video_track(1, "V_MPEG4/ISO/AVC", &[], None);
    let blocks = [
        xiph_laced_block(1, &sample, &sample),
        ebml_laced_block(1, &sample, &sample),
    ];
    for (name, block) in [("xiph-laced", &blocks[0]), ("ebml-laced", &blocks[1])] {
        let file = matroska_with_tracks(std::slice::from_ref(&track), std::slice::from_ref(block));
        let fixture = write(name, &file);
        let description =
            probe(&fixture.0, 0, None, Some(1), "video/avc").expect("laced Matroska AVC track");
        assert_eq!(description.headers.len(), 1, "{name}");
        assert_eq!(description.headers[0].signal.transfer, Some(16), "{name}");
    }
}

#[test]
fn duplicate_matroska_track_numbers_refuse_container_and_sample_evidence() {
    let first = video_track(1, "V_MPEG4/ISO/AVC", &[], None);
    let second = video_track(1, "V_MPEG4/ISO/AVC", &[], None);
    let file = matroska_with_tracks(&[first, second], &[]);
    let fixture = write("duplicate-track-number", &file);
    assert!(probe(&fixture.0, 0, None, Some(1), "video/avc").is_none());
}

#[test]
fn a_tracks_element_that_exceeds_the_segment_boundary_is_refused() {
    let track = video_track(1, "V_MPEG4/ISO/AVC", &[], None);
    let tracks = element(&[0x16, 0x54, 0xAE, 0x6B], &track);
    let header = element(&[0x1A, 0x45, 0xDF, 0xA3], &element(&[0x42, 0x82], b"webm"));
    let mut segment = element(&[0x18, 0x53, 0x80, 0x67], &tracks);
    segment[4..12].copy_from_slice(&[0x01, 0, 0, 0, 0, 0, 0, 1]);
    let fixture = write("tracks-outside-segment", &[header, segment].concat());
    assert!(probe(&fixture.0, 0, None, None, "video/avc").is_none());
}

#[test]
fn an_unknown_size_segment_is_read_to_the_end_of_the_file() {
    let tracks = element(
        &[0x16, 0x54, 0xAE, 0x6B],
        &element(
            &[0xAE],
            &[
                element(&[0xD7], &[1]),
                element(&[0x83], &[1]),
                element(&[0x86], b"V_AV1"),
            ]
            .concat(),
        ),
    );
    let file = [
        element(&[0x1A, 0x45, 0xDF, 0xA3], &[]),
        vec![
            0x18, 0x53, 0x80, 0x67, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        ],
        tracks,
    ]
    .concat();
    let fixture = write("unknown-size", &file);
    let sample = probe(&fixture.0, 0, None, None, "video/av01").expect("av1 track");
    assert_eq!(sample.mime, "video/av01");
}

#[test]
fn a_counter_clockwise_pose_roll_reports_the_clockwise_display_rotation() {
    let cases = [
        (0.0_f32, 0),
        (90.0, 270),
        (180.0, 180),
        (-90.0, 90),
        (360.0, 0),
    ];
    for (roll, expected) in cases {
        let file = matroska_video("V_MPEG4/ISO/AVC", &projection(0, 0.0, 0.0, roll));
        let fixture = write(&format!("roll-{roll}"), &file);
        let sample = probe(&fixture.0, 0, None, None, "video/avc").expect("matroska video track");
        assert_eq!(sample.display_rotation, Some(expected), "roll {roll}");
    }
}

#[test]
fn a_video_track_without_a_projection_reports_no_rotation() {
    let file = matroska_file("V_MPEG4/ISO/AVC", Some(colour(9, 1)));
    let fixture = write("no-projection", &file);
    let sample = probe(&fixture.0, 0, None, None, "video/avc").expect("matroska video track");
    assert_eq!(sample.display_rotation, Some(0));
}

#[test]
fn a_projection_that_is_not_a_plain_quarter_turn_reports_no_rotation() {
    let cases = [
        projection(0, 0.0, 0.0, 45.0),
        projection(1, 0.0, 0.0, 90.0),
        projection(0, 180.0, 0.0, 0.0),
        projection(0, 0.0, 90.0, 0.0),
        projection(0, 0.0, 0.0, f32::NAN),
    ];
    for (index, video) in cases.iter().enumerate() {
        let file = matroska_video("V_MPEG4/ISO/AVC", video);
        let fixture = write(&format!("not-quarter-{index}"), &file);
        let sample = probe(&fixture.0, 0, None, None, "video/avc").expect("matroska video track");
        assert_eq!(sample.display_rotation, None, "case {index}");
    }
}
