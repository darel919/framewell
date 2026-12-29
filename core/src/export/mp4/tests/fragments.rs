use super::super::{MAX_RETAINED_RANGES, MAX_TOP_LEVEL_BOXES};
use super::*;
use crate::export::colour::Reason;
use crate::export::delivery::{Container, DeliveryTarget, MetadataPolicy, RenderIntent};
use std::path::Path;

fn nclx_values(primaries: u16, transfer: u16, matrix: u16) -> Vec<u8> {
    let mut colr = b"nclx".to_vec();
    colr.extend(primaries.to_be_bytes());
    colr.extend(transfer.to_be_bytes());
    colr.extend(matrix.to_be_bytes());
    colr.push(0);
    colr
}

fn avc_description(colour: &[u8], configuration: &[u8]) -> Vec<u8> {
    let mut entry = vec![0; 78];
    entry.extend_from_slice(colour);
    entry.extend(boxed(b"avcC", configuration));
    boxed(b"avc1", &entry)
}

fn track_with_descriptions(id: u32, descriptions: &[Vec<u8>]) -> Vec<u8> {
    let mut stsd = words(&[0, descriptions.len() as u32]);
    stsd.extend(descriptions.concat());
    let stsd = boxed(b"stsd", &stsd);
    let stsz = boxed(b"stsz", &words(&[0, 0, 0]));
    let stsc = boxed(b"stsc", &words(&[0, 0]));
    let stco = boxed(b"stco", &words(&[0, 0]));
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

fn avcc_with_sps(sps: &[u8]) -> Vec<u8> {
    let length = u16::try_from(sps.len()).expect("SPS length fits");
    let mut payload = vec![1, 66, 0, 30, 0xFF, 0xE1];
    payload.extend(length.to_be_bytes());
    payload.extend(sps);
    payload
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

fn sample_with_sps(sps: &[u8]) -> Vec<u8> {
    let mut sample = u32::try_from(sps.len())
        .expect("SPS length fits")
        .to_be_bytes()
        .to_vec();
    sample.extend(sps);
    sample
}

fn trex_with_description(track_id: u32, description: u32, sample_size: u32) -> Vec<u8> {
    boxed(
        b"trex",
        &words(&[0, track_id, description, 0, sample_size, 0]),
    )
}

fn tfhd(track_id: u32, flags: u32, base: Option<u64>, description: Option<u32>) -> Vec<u8> {
    let mut header = vec![0, (flags >> 16) as u8, (flags >> 8) as u8, flags as u8];
    header.extend(track_id.to_be_bytes());
    if flags & 1 != 0 {
        header.extend(base.unwrap_or_default().to_be_bytes());
    }
    if flags & 2 != 0 {
        header.extend(description.unwrap_or_default().to_be_bytes());
    }
    boxed(b"tfhd", &header)
}

fn trun(count: u32, data_offset: Option<i32>, sample_sizes: Option<&[u32]>) -> Vec<u8> {
    let mut flags = 0;
    if data_offset.is_some() {
        flags |= 1;
    }
    if sample_sizes.is_some() {
        flags |= 0x000200;
    }
    let mut run = vec![0, (flags >> 16) as u8, (flags >> 8) as u8, flags as u8];
    run.extend(count.to_be_bytes());
    if let Some(offset) = data_offset {
        run.extend(offset.to_be_bytes());
    }
    if let Some(sizes) = sample_sizes {
        run.extend(words(sizes));
    }
    boxed(b"trun", &run)
}

fn traf(header: Vec<u8>, runs: &[Vec<u8>]) -> Vec<u8> {
    boxed(b"traf", &[header, runs.concat()].concat())
}

fn write_fragmented_case(
    path: &Path,
    tracks: &[Vec<u8>],
    defaults: &[Vec<u8>],
    media: &[u8],
    make_fragment: impl Fn(u64, u64) -> Vec<u8>,
) -> std::io::Result<()> {
    write_fragmented_case_with_prefix(path, JUNK, tracks, defaults, media, make_fragment)
}

fn write_inspectable_fragmented_case(
    path: &Path,
    tracks: &[Vec<u8>],
    defaults: &[Vec<u8>],
    media: &[u8],
    make_fragment: impl Fn(u64, u64) -> Vec<u8>,
) -> std::io::Result<()> {
    write_fragmented_case_with_prefix(path, 0, tracks, defaults, media, make_fragment)
}

fn write_fragmented_case_with_prefix(
    path: &Path,
    prefix: usize,
    tracks: &[Vec<u8>],
    defaults: &[Vec<u8>],
    media: &[u8],
    make_fragment: impl Fn(u64, u64) -> Vec<u8>,
) -> std::io::Result<()> {
    let ftyp = boxed(b"ftyp", &cat(&[b"isom", &[0u8; 4], b"isom"]));
    let movie_extends = boxed(b"mvex", &defaults.concat());
    let moov = boxed(b"moov", &[tracks.concat(), movie_extends].concat());
    let moof_start = (ftyp.len() + moov.len()) as u64;
    let placeholder = make_fragment(moof_start, moof_start);
    let media_start = moof_start + placeholder.len() as u64 + 8;
    let moof = make_fragment(moof_start, media_start);
    if moof.len() != placeholder.len() {
        return Err(std::io::Error::other(
            "fragment size changed after offset resolution",
        ));
    }
    let mdat = boxed(b"mdat", media);
    let mut bytes = vec![0xEE; prefix];
    bytes.extend([ftyp, moov, moof, mdat].concat());
    std::fs::write(path, bytes)
}

#[test]
fn explicit_tfhd_base_takes_precedence_over_default_base_is_moof() {
    let fixture = fixture("explicit-base-precedence");
    let sample = sps_sample();
    let track = track_with_config(2, &boxed(b"colr", &nclx()), 0, &avcc());
    write_fragmented_case(
        &fixture.0,
        &[track],
        &[trex(2, sample.len() as u32)],
        &sample,
        |_, media_start| {
            let header = tfhd(2, 0x020001, Some(media_start), None);
            boxed(b"moof", &traf(header, &[trun(1, None, None)]))
        },
    )
    .expect("write explicit-base fragment");
    let description = probe(&fixture.0, JUNK as u64, None, Some(2), "video/avc")
        .expect("explicit tfhd base is honored");
    assert_eq!(description.headers[0].signal.primaries, Some(9));
}

#[test]
fn implicit_fragment_bases_use_moof_then_the_previous_traf_data_end() {
    let fixture = fixture("implicit-traf-bases");
    let first_sample = SAMPLE;
    let selected_sample = sps_sample();
    let first_track = track_with_config(1, &[], 0, &avcc());
    let selected_track = track_with_config(2, &boxed(b"colr", &nclx()), 0, &avcc());
    write_fragmented_case(
        &fixture.0,
        &[first_track, selected_track],
        &[
            trex(1, first_sample.len() as u32),
            trex(2, selected_sample.len() as u32),
        ],
        &[first_sample.as_slice(), selected_sample.as_slice()].concat(),
        |moof_start, media_start| {
            let first_offset = i32::try_from(media_start - moof_start).expect("offset fits");
            let first = traf(tfhd(1, 0, None, None), &[trun(1, Some(first_offset), None)]);
            let second = traf(tfhd(2, 0, None, None), &[trun(1, None, None)]);
            boxed(b"moof", &[first, second].concat())
        },
    )
    .expect("write implicit-base fragment");
    let description = probe(&fixture.0, JUNK as u64, None, Some(2), "video/avc")
        .expect("later traf begins at the previous traf data end");
    assert_eq!(description.headers.len(), 1);
}

#[test]
fn repeated_traf_boxes_for_the_selected_track_are_probed() {
    let fixture = fixture("repeated-selected-traf");
    let second_sample = sps_sample();
    let media = [SAMPLE.as_slice(), second_sample.as_slice()].concat();
    let track = track_with_config(2, &boxed(b"colr", &nclx()), 0, &avcc());
    write_fragmented_case(
        &fixture.0,
        &[track],
        &[trex(2, SAMPLE.len() as u32)],
        &media,
        |moof_start, media_start| {
            let first_offset = i32::try_from(media_start - moof_start).expect("offset fits");
            let first = traf(
                tfhd(2, 0, None, None),
                &[trun(1, Some(first_offset), Some(&[SAMPLE.len() as u32]))],
            );
            let second = traf(
                tfhd(2, 0, None, None),
                &[trun(1, None, Some(&[second_sample.len() as u32]))],
            );
            boxed(b"moof", &[first, second].concat())
        },
    )
    .expect("write repeated-track fragment");
    let description = probe(&fixture.0, JUNK as u64, None, Some(2), "video/avc")
        .expect("both traf boxes for the selected track are accepted");
    assert_eq!(description.headers.len(), 1);
}

#[test]
fn fragmented_probe_preserves_evidence_across_valid_sample_description_switches() {
    let fixture = fixture("description-switch");
    let first_colour = nclx_values(9, 16, 9);
    let second_colour = nclx_values(1, 1, 1);
    let first_config = avcc_with_sps(&sps_with_colour(9, 16, 9));
    let second_config = avcc_with_sps(&sps_with_colour(1, 1, 1));
    let descriptions = [
        avc_description(&boxed(b"colr", &first_colour), &first_config),
        avc_description(&boxed(b"colr", &second_colour), &second_config),
    ];
    let track = track_with_descriptions(2, &descriptions);
    let media = [SAMPLE.as_slice(), SAMPLE.as_slice()].concat();
    write_fragmented_case(
        &fixture.0,
        &[track],
        &[trex(2, SAMPLE.len() as u32)],
        &media,
        |moof_start, media_start| {
            let first_offset = i32::try_from(media_start - moof_start).expect("offset fits");
            let first = traf(tfhd(2, 0, None, None), &[trun(1, Some(first_offset), None)]);
            let second = traf(tfhd(2, 2, None, Some(2)), &[trun(1, None, None)]);
            boxed(b"moof", &[first, second].concat())
        },
    )
    .expect("write sample-description switch");
    let description = probe(&fixture.0, JUNK as u64, None, Some(2), "video/avc")
        .expect("valid same-codec sample-description switch");
    assert_eq!(description.container_colour.len(), 2);
    assert!(description.headers.iter().any(|header| {
        header.signal.primaries == Some(9)
            && header.signal.transfer == Some(16)
            && header.signal.matrix == Some(9)
    }));
    assert!(description.headers.iter().any(|header| {
        header.signal.primaries == Some(1)
            && header.signal.transfer == Some(1)
            && header.signal.matrix == Some(1)
    }));
    assert!(super::super::colour_matrix(&fixture.0, JUNK as u64, None, "video/avc").is_none());
}

#[test]
fn fragmented_probe_refuses_sample_description_indices_outside_stsd() {
    let fixture = fixture("description-index-out-of-range");
    let track = track_with_config(2, &boxed(b"colr", &nclx()), 0, &avcc());
    write_fragmented_case(
        &fixture.0,
        &[track],
        &[trex_with_description(2, 2, SAMPLE.len() as u32)],
        &SAMPLE,
        |moof_start, media_start| {
            let offset = i32::try_from(media_start - moof_start).expect("offset fits");
            boxed(
                b"moof",
                &traf(tfhd(2, 0, None, None), &[trun(1, Some(offset), None)]),
            )
        },
    )
    .expect("write invalid sample-description index");
    assert!(probe(&fixture.0, JUNK as u64, None, Some(2), "video/avc").is_none());
}

#[test]
fn fragmented_final_inspection_checks_description_boundaries_and_the_last_sample() {
    let fixture = fixture("final-description-boundary");
    let first_sample = sample_with_sps(&sps_with_colour(9, 16, 9));
    let final_sample = sample_with_sps(&sps_with_colour(1, 1, 1));
    let first_colour = nclx_values(9, 16, 9);
    let final_colour = nclx_values(1, 1, 1);
    let empty_configuration = [1, 66, 0, 30, 0xFF, 0xE0];
    let descriptions = [
        avc_description(&boxed(b"colr", &first_colour), &empty_configuration),
        avc_description(&boxed(b"colr", &final_colour), &empty_configuration),
    ];
    let track = track_with_descriptions(2, &descriptions);
    let media = [
        first_sample.as_slice(),
        first_sample.as_slice(),
        first_sample.as_slice(),
        first_sample.as_slice(),
        first_sample.as_slice(),
        final_sample.as_slice(),
    ]
    .concat();
    let first_sizes = [first_sample.len() as u32; 5];
    let final_size = [final_sample.len() as u32];
    write_inspectable_fragmented_case(
        &fixture.0,
        &[track],
        &[trex_with_description(2, 1, first_sample.len() as u32)],
        &media,
        |moof_start, media_start| {
            let offset = i32::try_from(media_start - moof_start).expect("offset fits");
            let first = traf(
                tfhd(2, 2, None, Some(1)),
                &[trun(5, Some(offset), Some(&first_sizes))],
            );
            let final_traf = traf(
                tfhd(2, 2, None, Some(2)),
                &[trun(1, None, Some(&final_size))],
            );
            boxed(b"moof", &[first, final_traf].concat())
        },
    )
    .expect("write fragmented final-output fixture");

    let inspection = super::super::inspect(&fixture.0)
        .expect("fragment samples are included in final inspection");
    assert_eq!(inspection.samples, 6);
    assert_eq!(inspection.tracks.len(), 2);
    assert!(inspection.tracks[0].headers.iter().any(|header| {
        header.signal.primaries == Some(9)
            && header.signal.transfer == Some(16)
            && header.signal.matrix == Some(9)
    }));
    assert!(inspection.tracks[1].headers.iter().any(|header| {
        header.signal.primaries == Some(1)
            && header.signal.transfer == Some(1)
            && header.signal.matrix == Some(1)
    }));
}

#[test]
fn fragmented_final_inspection_rejects_a_malformed_last_sample() {
    let fixture = fixture("final-malformed-sample");
    let valid_sample = sample_with_sps(&sps_with_colour(9, 16, 9));
    let malformed_sample = [0, 0, 0, 64, 0x67];
    let colour = boxed(b"colr", &nclx_values(9, 16, 9));
    let empty_configuration = [1, 66, 0, 30, 0xFF, 0xE0];
    let description = avc_description(&colour, &empty_configuration);
    let track = track_with_descriptions(2, &[description]);
    let media = [
        valid_sample.as_slice(),
        valid_sample.as_slice(),
        valid_sample.as_slice(),
        valid_sample.as_slice(),
        valid_sample.as_slice(),
        malformed_sample.as_slice(),
    ]
    .concat();
    let sizes = [
        valid_sample.len() as u32,
        valid_sample.len() as u32,
        valid_sample.len() as u32,
        valid_sample.len() as u32,
        valid_sample.len() as u32,
        malformed_sample.len() as u32,
    ];
    write_inspectable_fragmented_case(
        &fixture.0,
        &[track],
        &[trex_with_description(2, 1, valid_sample.len() as u32)],
        &media,
        |moof_start, media_start| {
            let offset = i32::try_from(media_start - moof_start).expect("offset fits");
            let header = tfhd(2, 2, None, Some(1));
            let run = trun(6, Some(offset), Some(&sizes));
            boxed(b"moof", &traf(header, &[run]))
        },
    )
    .expect("write malformed final-sample fixture");

    assert!(super::super::inspect(&fixture.0).is_none());
}

#[test]
fn contradictory_evidence_in_the_last_sample_holds_final_verification() {
    let fixture = fixture("final-contradictory-sample");
    let first_sample = sample_with_sps(&sps_with_colour(9, 16, 9));
    let final_sample = sample_with_sps(&sps_with_colour(9, 18, 9));
    let colour = boxed(b"colr", &nclx_values(9, 16, 9));
    let empty_configuration = [1, 66, 0, 30, 0xFF, 0xE0];
    let description = avc_description(&colour, &empty_configuration);
    let track = track_with_descriptions(2, &[description]);
    let media = [
        first_sample.as_slice(),
        first_sample.as_slice(),
        first_sample.as_slice(),
        first_sample.as_slice(),
        first_sample.as_slice(),
        final_sample.as_slice(),
    ]
    .concat();
    let sizes = [first_sample.len() as u32; 5]
        .into_iter()
        .chain([final_sample.len() as u32])
        .collect::<Vec<_>>();
    write_inspectable_fragmented_case(
        &fixture.0,
        &[track],
        &[trex_with_description(2, 1, first_sample.len() as u32)],
        &media,
        |moof_start, media_start| {
            let offset = i32::try_from(media_start - moof_start).expect("offset fits");
            let header = tfhd(2, 2, None, Some(1));
            let run = trun(6, Some(offset), Some(&sizes));
            boxed(b"moof", &traf(header, &[run]))
        },
    )
    .expect("write contradictory final-sample fixture");
    let inspection = super::super::inspect(&fixture.0).expect("inspect final fragmented sample");
    let target = DeliveryTarget {
        mime: "video/avc".to_owned(),
        container: Container::Mp4,
        primaries: 9,
        transfer: 16,
        matrix: 9,
        full_range: false,
        depth: 8,
        subsampling: 1,
        profile: 100,
        android_profile: 8,
        require_container_colour: true,
        metadata_policy: MetadataPolicy::OmitUnverified,
        peak_nits: 1000,
        intent: RenderIntent::FinalExport,
        output_transform: None,
    };
    let track = inspection
        .tracks
        .first()
        .expect("final inspection contains its video description");
    let issue = crate::export::signal::colour_issue(&target, track, None)
        .expect("contradictory sample evidence holds output");
    assert_eq!(issue.field, "transfer");
    assert_eq!(issue.reason, Reason::Contradictory);
}

#[test]
fn top_level_scan_stops_at_its_box_limit() {
    let fixture = fixture("top-level-scan-limit");
    let mut bytes = boxed(b"ftyp", &cat(&[b"isom", &[0u8; 4], b"isom"]));
    bytes.extend((0..MAX_TOP_LEVEL_BOXES).flat_map(|_| boxed(b"free", &[])));
    std::fs::write(&fixture.0, bytes).expect("write over-limit top-level boxes");
    let mut window = super::super::window::Window::open(&fixture.0, 0, None)
        .expect("open bounded-layout fixture");
    assert!(super::super::layout(&mut window).is_none());
}

#[test]
fn retained_fragment_ranges_stop_at_their_metadata_limit() {
    let fixture = fixture("fragment-range-limit");
    let mut bytes = boxed(b"ftyp", &cat(&[b"isom", &[0u8; 4], b"isom"]));
    bytes.extend((0..MAX_RETAINED_RANGES + 1).flat_map(|_| boxed(b"moof", &[])));
    std::fs::write(&fixture.0, bytes).expect("write over-limit fragment ranges");
    let mut window = super::super::window::Window::open(&fixture.0, 0, None)
        .expect("open bounded-layout fixture");
    assert!(super::super::layout(&mut window).is_none());
}
