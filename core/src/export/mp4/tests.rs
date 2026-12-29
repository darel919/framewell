use super::track::display_rotation;
use super::{inspect, probe};
use crate::export::bitstream::Signal;
use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const JUNK: usize = 4096;
const MDAT_SIZE: u32 = 40 * 1024 * 1024 + 8;
pub(super) const SAMPLE: [u8; 6] = [0, 0, 0, 2, 0x41, 0x9a];

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn fixture(name: &str) -> Fixture {
    Fixture(std::env::temp_dir().join(format!("framewell-mp4-{}-{name}.mp4", std::process::id())))
}

fn write_movie(path: &Path, junk_then_movie: bool) -> std::io::Result<()> {
    let ftyp = boxed(b"ftyp", &cat(&[b"isom", &[0u8; 4], b"isom"]));
    let chunk = u32::try_from(ftyp.len() + 8).expect("chunk offset fits");
    let moov = moov(chunk);
    let window_length = ftyp.len() as u64 + 8 + u64::from(MDAT_SIZE - 8);
    let mut file = File::create(path)?;
    if junk_then_movie {
        file.write_all(&[0xEE; JUNK])?;
    }
    file.write_all(&ftyp)?;
    file.write_all(&MDAT_SIZE.to_be_bytes())?;
    file.write_all(b"mdat")?;
    file.write_all(&SAMPLE)?;
    let base = if junk_then_movie { JUNK as u64 } else { 0 };
    file.set_len(base + window_length)?;
    file.seek(SeekFrom::End(0))?;
    file.write_all(&moov)
}

pub(super) fn moov(chunk: u32) -> Vec<u8> {
    let icc = boxed(b"colr", &cat(&[b"prof", &[0u8; 4]]));
    let nclx = boxed(b"colr", &nclx());
    boxed(
        b"moov",
        &[track(1, &icc, chunk), track(2, &nclx, chunk)].concat(),
    )
}

fn nclx() -> Vec<u8> {
    let mut colr = b"nclx".to_vec();
    colr.extend(9u16.to_be_bytes());
    colr.extend(16u16.to_be_bytes());
    colr.extend(9u16.to_be_bytes());
    colr.push(0);
    colr
}

fn track(id: u32, colour: &[u8], chunk: u32) -> Vec<u8> {
    track_with_config(id, colour, chunk, &avcc())
}

fn track_with_config(id: u32, colour: &[u8], chunk: u32, configuration: &[u8]) -> Vec<u8> {
    let mut entry = vec![0; 78];
    entry.extend_from_slice(colour);
    entry.extend(boxed(b"avcC", configuration));
    let stsd = boxed(b"stsd", &[words(&[0, 1]), boxed(b"avc1", &entry)].concat());
    let stsz = boxed(b"stsz", &words(&[0, 0, 1, SAMPLE.len() as u32]));
    let stsc = boxed(b"stsc", &words(&[0, 1, 1, 1, 1]));
    let stco = boxed(b"stco", &words(&[0, 1, chunk]));
    let stbl = boxed(b"stbl", &[stsd, stsz, stsc, stco].concat());
    let minf = boxed(b"minf", &stbl);
    let hdlr = boxed(
        b"hdlr",
        &[words(&[0, 0]), b"vide".to_vec(), vec![0; 12]].concat(),
    );
    let mdia = boxed(b"mdia", &[hdlr, minf].concat());
    let tkhd = boxed(b"tkhd", &words(&[0, 0, 0, id]));
    boxed(b"trak", &[tkhd, mdia].concat())
}

fn avcc() -> Vec<u8> {
    let sps = sps();
    let length = u16::try_from(sps.len()).expect("SPS length fits");
    let mut payload = vec![1, 66, 0, 30, 0xFF, 0xE1];
    payload.extend(length.to_be_bytes());
    payload.extend(sps);
    payload
}

fn sps() -> Vec<u8> {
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
    for code in [9, 16, 9] {
        bits.put(code, 8);
    }
    bits.put(1, 1);
    bits.ue(0);
    bits.ue(0);
    let mut sps = vec![0x67, 66, 0, 30];
    sps.extend(bits.finish());
    sps
}

pub(super) fn cat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

pub(super) fn boxed(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let size = u32::try_from(payload.len() + 8).expect("box size fits");
    [size.to_be_bytes().as_slice(), kind.as_slice(), payload].concat()
}

fn words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_be_bytes())
        .collect()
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

#[test]
fn probe_reads_the_declared_track_at_a_window_offset_in_a_large_file() {
    let fixture = fixture("select");
    write_movie(&fixture.0, true).expect("write synthetic movie");
    let start = JUNK as u64;
    let icc = probe(&fixture.0, start, None, Some(1), "video/avc").expect("ICC track");
    assert!(icc.icc);
    assert!(icc.container_colour.is_empty());
    let pq = probe(&fixture.0, start, None, Some(2), "video/avc").expect("nclx track");
    assert!(!pq.icc);
    let colour = Signal {
        primaries: Some(9),
        transfer: Some(16),
        matrix: Some(9),
        full_range: Some(false),
    };
    assert_eq!(pq.container_colour, vec![colour]);
    assert_eq!(pq.headers.len(), 1);
    assert_eq!(pq.headers[0].signal, colour);
    assert_eq!(pq.headers[0].chroma_siting.as_deref(), Some("left"));
}

fn write_fragmented(
    path: &Path,
    first_sample: &[u8],
    first_size: u32,
    second_sample: &[u8],
    second_size: u32,
) -> std::io::Result<()> {
    let ftyp = boxed(b"ftyp", &cat(&[b"isom", &[0u8; 4], b"isom"]));
    let empty_configuration = [1, 66, 0, 30, 0xFF, 0xE0];
    let icc = boxed(b"colr", &cat(&[b"prof", &[0u8; 4]]));
    let nclx = boxed(b"colr", &nclx());
    let defaults = boxed(
        b"mvex",
        &[trex(1, first_size), trex(2, second_size)].concat(),
    );
    let moov = boxed(
        b"moov",
        &[
            track_with_config(1, &icc, 0, &empty_configuration),
            track_with_config(2, &nclx, 0, &empty_configuration),
            defaults,
        ]
        .concat(),
    );
    let placeholder = boxed(b"moof", &[explicit_traf(1, 0), default_traf(2, 0)].concat());
    let moof_start = ftyp.len() + moov.len();
    let first_offset = (moof_start + placeholder.len() + 8) as u64;
    let second_offset =
        i32::try_from(placeholder.len() + 8 + first_sample.len()).expect("fragment offset fits");
    let moof = boxed(
        b"moof",
        &[
            explicit_traf(1, first_offset),
            default_traf(2, second_offset),
        ]
        .concat(),
    );
    let mdat = boxed(b"mdat", &cat(&[first_sample, second_sample]));
    let mut bytes = vec![0xEE; JUNK];
    bytes.extend([ftyp, moov, moof, mdat].concat());
    std::fs::write(path, bytes)
}

fn trex(track_id: u32, sample_size: u32) -> Vec<u8> {
    boxed(b"trex", &words(&[0, track_id, 1, 0, sample_size, 0]))
}

fn explicit_traf(track_id: u32, base_data_offset: u64) -> Vec<u8> {
    let mut header = vec![0, 0, 0, 1];
    header.extend(track_id.to_be_bytes());
    header.extend(base_data_offset.to_be_bytes());
    boxed(
        b"traf",
        &[boxed(b"tfhd", &header), boxed(b"trun", &words(&[0, 1]))].concat(),
    )
}

fn default_traf(track_id: u32, data_offset: i32) -> Vec<u8> {
    let mut header = vec![0, 0x02, 0, 0];
    header.extend(track_id.to_be_bytes());
    let mut run = vec![0, 0, 0, 1];
    run.extend(1u32.to_be_bytes());
    run.extend(data_offset.to_be_bytes());
    boxed(
        b"traf",
        &[boxed(b"tfhd", &header), boxed(b"trun", &run)].concat(),
    )
}

fn sps_sample() -> Vec<u8> {
    let parameter_set = sps();
    let mut sample = (parameter_set.len() as u32).to_be_bytes().to_vec();
    sample.extend(parameter_set);
    sample
}

mod fragments;

#[test]
fn fragmented_probe_reads_sample_headers_from_the_selected_track() {
    let fixture = fixture("fragmented");
    let unselected_sample = [0, 0, 0, 32, 0x67];
    let selected_sample = sps_sample();
    write_fragmented(
        &fixture.0,
        &unselected_sample,
        unselected_sample.len() as u32,
        &selected_sample,
        selected_sample.len() as u32,
    )
    .expect("write synthetic fragmented movie");
    let description = probe(&fixture.0, JUNK as u64, None, Some(2), "video/avc")
        .expect("selected track sample evidence");
    let colour = Signal {
        primaries: Some(9),
        transfer: Some(16),
        matrix: Some(9),
        full_range: Some(false),
    };
    assert_eq!(description.container_colour, vec![colour]);
    assert!(!description.icc);
    assert_eq!(description.headers.len(), 1);
    assert_eq!(description.headers[0].signal, colour);
}

#[test]
fn fragmented_probe_refuses_out_of_bounds_and_malformed_samples() {
    let out_of_bounds = sps_sample();
    let unselected_sample = [0, 0, 0, 32, 0x67];
    for (name, selected_sample, selected_size) in [
        (
            "fragmented-bounds",
            out_of_bounds.as_slice(),
            out_of_bounds.len() as u32 + 1,
        ),
        (
            "fragmented-malformed",
            unselected_sample.as_slice(),
            unselected_sample.len() as u32,
        ),
    ] {
        let fixture = fixture(name);
        write_fragmented(
            &fixture.0,
            &unselected_sample,
            unselected_sample.len() as u32,
            selected_sample,
            selected_size,
        )
        .expect("write malformed fragmented movie");
        assert!(probe(&fixture.0, JUNK as u64, None, Some(2), "video/avc",).is_none());
    }
}

#[test]
fn probe_refuses_ambiguous_wrong_or_truncated_tracks() {
    let fixture = fixture("refuse");
    write_movie(&fixture.0, false).expect("write synthetic movie");
    assert!(inspect(&fixture.0).is_none());
    assert!(probe(&fixture.0, 0, None, None, "video/avc").is_none());
    assert!(probe(&fixture.0, 0, None, Some(3), "video/avc").is_none());
    assert!(probe(&fixture.0, 0, None, Some(2), "video/hevc").is_none());
    assert!(probe(&fixture.0, 0, Some(1024), Some(2), "video/avc").is_none());
}

fn tkhd(version: u8, [a, b, c, d]: [i32; 4]) -> Vec<u8> {
    let prefix = if version == 1 { 52 } else { 40 };
    let mut header = vec![0u8; prefix];
    header[0] = version;
    for value in [a, b, 0, c, d, 0, 0, 0, 0x4000_0000] {
        header.extend(value.to_be_bytes());
    }
    header
}

#[test]
fn the_track_matrix_gives_the_upright_rotation_for_each_quarter_turn() {
    let unit = 0x0001_0000;
    for version in [0, 1] {
        assert_eq!(
            display_rotation(&tkhd(version, [unit, 0, 0, unit])),
            Some(0)
        );
        assert_eq!(
            display_rotation(&tkhd(version, [0, unit, -unit, 0])),
            Some(90)
        );
        assert_eq!(
            display_rotation(&tkhd(version, [-unit, 0, 0, -unit])),
            Some(180)
        );
        assert_eq!(
            display_rotation(&tkhd(version, [0, -unit, unit, 0])),
            Some(270)
        );
    }
    assert_eq!(display_rotation(&tkhd(0, [-unit, 0, 0, unit])), None);
    assert_eq!(display_rotation(&tkhd(0, [unit / 2, 0, 0, unit / 2])), None);
    assert_eq!(display_rotation(&tkhd(2, [unit, 0, 0, unit])), None);
}
