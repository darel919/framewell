use super::content_light::write;
use super::probe;
use super::tests::{SAMPLE, boxed, cat, moov};
use crate::export::light::ContentLight;
use std::path::PathBuf;

const LIGHT: ContentLight = ContentLight {
    max_cll: 1000,
    max_fall: 400,
};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        let mut temp = self.0.as_os_str().to_owned();
        temp.push(".clli.tmp");
        let _ = std::fs::remove_file(PathBuf::from(temp));
    }
}

fn scratch(name: &str) -> Scratch {
    Scratch(std::env::temp_dir().join(format!("framewell-clli-{}-{name}.mp4", std::process::id())))
}

fn ftyp() -> Vec<u8> {
    boxed(b"ftyp", &cat(&[b"isom", &[0u8; 4], b"isom"]))
}

fn chunk_offsets(bytes: &[u8]) -> Vec<u32> {
    bytes
        .windows(4)
        .enumerate()
        .filter(|(_, kind)| *kind == b"stco")
        .filter_map(|(at, _)| {
            let raw: [u8; 4] = bytes.get(at + 12..at + 16)?.try_into().ok()?;
            Some(u32::from_be_bytes(raw))
        })
        .collect()
}

fn sample_at(bytes: &[u8], offset: u32) -> bool {
    let start = offset as usize;
    bytes.get(start..start + SAMPLE.len()) == Some(&SAMPLE[..])
}

fn probed_light(path: &std::path::Path) -> Option<ContentLight> {
    probe(path, 0, None, Some(1), "video/avc").and_then(|sample| sample.content_light)
}

#[test]
fn light_box_is_written_and_read_back_when_the_movie_follows_the_media_data() {
    let scratch = scratch("movie-last");
    let head = ftyp();
    let chunk = u32::try_from(head.len() + 8).expect("chunk offset");
    let original = [head, boxed(b"mdat", &SAMPLE), moov(chunk)].concat();
    std::fs::write(&scratch.0, &original).expect("fixture");

    write(&scratch.0, LIGHT).expect("light box written");

    let written = std::fs::read(&scratch.0).expect("read back");
    assert_eq!(written.len(), original.len() + 12);
    assert_eq!(chunk_offsets(&written), vec![chunk, chunk]);
    assert!(sample_at(&written, chunk));
    assert_eq!(probed_light(&scratch.0), Some(LIGHT));
}

#[test]
fn a_movie_before_the_media_data_has_every_chunk_offset_moved_by_the_inserted_box() {
    let scratch = scratch("movie-first");
    let head = ftyp();
    let chunk = u32::try_from(head.len() + moov(0).len() + 8).expect("chunk offset");
    let original = [head, moov(chunk), boxed(b"mdat", &SAMPLE)].concat();
    std::fs::write(&scratch.0, &original).expect("fixture");

    write(&scratch.0, LIGHT).expect("light box written");

    let written = std::fs::read(&scratch.0).expect("read back");
    let shifted = chunk + 12;
    assert_eq!(chunk_offsets(&written), vec![shifted, shifted]);
    assert!(sample_at(&written, shifted));
    assert_eq!(probed_light(&scratch.0), Some(LIGHT));
}

#[test]
fn a_file_without_a_movie_box_is_left_untouched_and_leaves_no_temporary_file() {
    let scratch = scratch("no-movie");
    let original = [ftyp(), boxed(b"mdat", &SAMPLE)].concat();
    std::fs::write(&scratch.0, &original).expect("fixture");

    assert!(write(&scratch.0, LIGHT).is_err());

    assert_eq!(std::fs::read(&scratch.0).expect("read back"), original);
    let mut temp = scratch.0.as_os_str().to_owned();
    temp.push(".clli.tmp");
    assert!(!PathBuf::from(temp).exists());
}
