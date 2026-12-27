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
    let mut entry = vec![
        element(&[0xD7], &[1]),
        element(&[0x83], &[1]),
        element(&[0x86], codec_id.as_bytes()),
    ];
    if !video.is_empty() {
        entry.push(element(&[0xE0], video));
    }
    let tracks = element(
        &[0x16, 0x54, 0xAE, 0x6B],
        &element(&[0xAE], &entry.concat()),
    );
    let header = element(&[0x1A, 0x45, 0xDF, 0xA3], &element(&[0x42, 0x82], b"webm"));
    let segment = element(&[0x18, 0x53, 0x80, 0x67], &tracks);
    [header, segment].concat()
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
fn a_rectangular_pose_roll_on_a_quarter_turn_reports_the_display_rotation() {
    let cases = [
        (0.0_f32, 0),
        (90.0, 90),
        (180.0, 180),
        (-90.0, 270),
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
