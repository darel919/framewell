use super::*;

const SRGB: [[f64; 3]; 3] = [
    [0.4361, 0.2225, 0.0139],
    [0.3851, 0.7169, 0.0971],
    [0.1431, 0.0606, 0.7141],
];
const P3: [[f64; 3]; 3] = [
    [0.5151, 0.2412, -0.0011],
    [0.2919, 0.6922, 0.0419],
    [0.1572, 0.0666, 0.7841],
];

fn fixed(value: f64) -> [u8; 4] {
    ((value * 65_536.0).round() as i32).to_be_bytes()
}

fn profile(colorants: [[f64; 3]; 3]) -> Vec<u8> {
    let mut data = vec![0u8; 128];
    data[12..16].copy_from_slice(b"mntr");
    data[16..24].copy_from_slice(b"RGB XYZ ");
    data.extend(3u32.to_be_bytes());
    let mut tags = Vec::new();
    for (index, (signature, xyz)) in [b"rXYZ", b"gXYZ", b"bXYZ"]
        .iter()
        .zip(colorants)
        .enumerate()
    {
        let offset = 128 + 4 + 3 * 12 + index * 20;
        data.extend(*signature);
        data.extend((offset as u32).to_be_bytes());
        data.extend(20u32.to_be_bytes());
        tags.extend(b"XYZ \0\0\0\0");
        for value in xyz {
            tags.extend(fixed(value));
        }
    }
    data.extend(tags);
    let size = data.len() as u32;
    data[0..4].copy_from_slice(&size.to_be_bytes());
    data
}

fn segment(marker: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0xFF, marker];
    out.extend(((payload.len() + 2) as u16).to_be_bytes());
    out.extend(payload);
    out
}

fn exif_orientation(value: u16) -> Vec<u8> {
    let mut tiff = b"MM\0*".to_vec();
    tiff.extend(8u32.to_be_bytes());
    tiff.extend(1u16.to_be_bytes());
    tiff.extend(0x0112u16.to_be_bytes());
    tiff.extend(3u16.to_be_bytes());
    tiff.extend(1u32.to_be_bytes());
    tiff.extend(value.to_be_bytes());
    tiff.extend([0, 0]);
    let mut payload = b"Exif\0\0".to_vec();
    payload.extend(tiff);
    segment(0xE1, &payload)
}

fn icc_segments(profile: &[u8]) -> Vec<u8> {
    let (first, second) = profile.split_at(profile.len() / 2);
    let mut out = Vec::new();
    for (sequence, part) in [(2u8, second), (1u8, first)] {
        let mut payload = b"ICC_PROFILE\0".to_vec();
        payload.extend([sequence, 2]);
        payload.extend(part);
        out.extend(segment(0xE2, &payload));
    }
    out
}

fn jpeg(segments: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8];
    segments.iter().for_each(|part| out.extend(part));
    out.extend([0xFF, 0xDA, 0x00, 0x02]);
    out
}

fn png(chunks: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut out = PNG_SIGNATURE_BYTES.to_vec();
    for (kind, data) in chunks {
        out.extend((data.len() as u32).to_be_bytes());
        out.extend(*kind);
        out.extend(data);
        out.extend([0; 4]);
    }
    out
}

const PNG_SIGNATURE_BYTES: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

fn ihdr(colour_type: u8) -> Vec<u8> {
    let mut data = vec![0, 0, 0, 2, 0, 0, 0, 2, 8, colour_type];
    data.extend([0, 0, 0]);
    data
}

#[test]
fn an_embedded_display_p3_profile_is_recognised_and_an_srgb_one_too() {
    assert_eq!(icc::identify(&profile(P3)), IccKind::DisplayP3);
    assert_eq!(icc::identify(&profile(SRGB)), IccKind::Srgb);
}

#[test]
fn a_profile_with_other_colorants_or_without_colorants_is_unsupported() {
    let wide = [[0.7, 0.3, 0.0], [0.2, 0.8, 0.0], [0.1, 0.05, 0.8]];
    assert!(matches!(
        icc::identify(&profile(wide)),
        IccKind::Unsupported(_)
    ));
    let mut lut_only = profile(P3);
    lut_only[12..16].copy_from_slice(b"scnr");
    assert!(matches!(icc::identify(&lut_only), IccKind::Unsupported(_)));
    assert!(matches!(
        icc::identify(&profile(P3)[..140]),
        IccKind::Unsupported(_)
    ));
}

#[test]
fn a_jpeg_reports_split_p3_profile_orientation_and_no_gain_map() {
    let head = jpeg(&[exif_orientation(6), icc_segments(&profile(P3))]);
    let report = inspect(&head);
    assert_eq!(report.format, Format::Jpeg);
    assert_eq!(report.icc, IccKind::DisplayP3);
    assert_eq!(report.orientation, 6);
    assert!(!report.gain_map && !report.dynamic_metadata && !report.alpha);
    let interpretation = interpret(&report);
    assert_eq!(interpretation.space, Some(StillSpace::DisplayP3));
    assert!(!interpretation.base_layer);
}

#[test]
fn an_ultra_hdr_gain_map_is_a_stated_base_layer_and_never_an_hdr_claim() {
    let xmp = b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta hdrgm:Version=\"1.0\"/>".to_vec();
    let head = jpeg(&[segment(0xE1, &xmp), icc_segments(&profile(SRGB))]);
    let interpretation = interpret(&inspect(&head));
    assert!(interpretation.base_layer);
    assert_eq!(interpretation.space, Some(StillSpace::Srgb));
    assert!(
        interpretation
            .notes
            .iter()
            .any(|note| note.contains("gain map"))
    );
}

#[test]
fn a_png_with_alpha_and_srgb_chunk_is_read_as_srgb_with_alpha() {
    let head = png(&[
        (b"IHDR", ihdr(6)),
        (b"sRGB", vec![0]),
        (b"IDAT", vec![]),
        (b"IEND", vec![]),
    ]);
    let report = inspect(&head);
    assert_eq!(report.format, Format::Png);
    assert!(report.alpha);
    assert_eq!(report.icc, IccKind::Srgb);
}

#[test]
fn a_damaged_compressed_png_profile_is_a_named_unsupported_base_layer() {
    let head = png(&[
        (b"IHDR", ihdr(2)),
        (b"iCCP", b"P3\0\0x".to_vec()),
        (b"IEND", vec![]),
    ]);
    let interpretation = interpret(&inspect(&head));
    assert!(interpretation.base_layer);
    assert!(
        interpretation
            .notes
            .iter()
            .any(|note| note.contains("compressed"))
    );
}

fn stored_zlib(data: &[u8]) -> Vec<u8> {
    let length = u16::try_from(data.len()).expect("small test profile");
    let (a, b) = data.iter().fold((1_u32, 0_u32), |(a, b), &byte| {
        let a = (a + u32::from(byte)) % 65521;
        (a, (b + a) % 65521)
    });
    let mut stream = vec![0x78, 0x01, 0x01];
    stream.extend_from_slice(&length.to_le_bytes());
    stream.extend_from_slice(&(!length).to_le_bytes());
    stream.extend_from_slice(data);
    stream.extend_from_slice(&((b << 16) | a).to_be_bytes());
    stream
}

#[test]
fn a_compressed_png_display_p3_profile_is_inflated_and_recognised() {
    let mut chunk = b"P3\0\0".to_vec();
    chunk.extend(stored_zlib(&profile(P3)));
    let head = png(&[(b"IHDR", ihdr(2)), (b"iCCP", chunk), (b"IEND", vec![])]);
    let report = inspect(&head);
    assert_eq!(report.icc, IccKind::DisplayP3);
    assert!(!interpret(&report).base_layer);
}

#[test]
fn absent_profiles_are_reported_only_after_the_metadata_boundary() {
    let jpeg_without_profile = jpeg(&[]);
    let png_without_profile = png(&[(b"IHDR", ihdr(2)), (b"IDAT", vec![]), (b"IEND", vec![])]);
    let png_with_a_large_idat = png(&[(b"IHDR", ihdr(2)), (b"IDAT", vec![0; HEAD_BYTES as usize])]);
    assert_eq!(inspect(&jpeg_without_profile).icc, IccKind::Missing);
    assert_eq!(inspect(&png_without_profile).icc, IccKind::Missing);
    assert_eq!(inspect(&png_with_a_large_idat).icc, IccKind::Missing);
}

#[test]
fn truncated_png_and_jpeg_metadata_are_unscanned_not_profile_absent() {
    let mut png_head = PNG_SIGNATURE_BYTES.to_vec();
    png_head.extend(64u32.to_be_bytes());
    png_head.extend(b"iCCP");
    png_head.extend([0; 8]);
    let jpeg_head = [0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x40, 0x45];

    for head in [&png_head[..], &jpeg_head[..]] {
        let report = inspect(head);
        assert_eq!(report.icc, IccKind::Unscanned);
        assert_eq!(interpret(&report).space, None);
        let evidence = StillEvidence::from(&report);
        assert_eq!(evidence.profile, StillProfile::Unscanned);
        assert_eq!(
            evidence.hdr_limitation(),
            Some("its colour profile metadata is incomplete")
        );
    }
}

#[test]
fn profiles_beyond_the_256_kibibyte_window_remain_unscanned() {
    let jpeg_padding = vec![0; 60_000];
    let mut jpeg_parts: Vec<Vec<u8>> = (0..5).map(|_| segment(0xE1, &jpeg_padding)).collect();
    jpeg_parts.push(icc_segments(&profile(P3)));
    let jpeg_head = jpeg(&jpeg_parts);

    let png_padding = vec![0; HEAD_BYTES as usize];
    let png_head = png(&[
        (b"IHDR", ihdr(2)),
        (b"tEXt", png_padding),
        (b"iCCP", b"P3\0\0x".to_vec()),
        (b"IDAT", vec![]),
    ]);

    assert_eq!(inspect(&jpeg_head).icc, IccKind::Unscanned);
    assert_eq!(inspect(&png_head).icc, IccKind::Unscanned);
}

#[test]
fn truncated_or_foreign_bytes_never_panic() {
    let cases: [&[u8]; 4] = [&[0xFF, 0xD8, 0xFF], &[0x89, b'P', b'N'], b"GIF89a", &[]];
    assert_eq!(inspect(cases[0]).icc, IccKind::Unscanned);
    assert_eq!(inspect(cases[1]).icc, IccKind::Unscanned);
    assert_eq!(inspect(cases[2]).icc, IccKind::Missing);
    assert_eq!(inspect(cases[3]).icc, IccKind::Unscanned);
}

fn bmff(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let size = u32::try_from(payload.len() + 8).expect("small test box");
    [size.to_be_bytes().as_slice(), kind.as_slice(), payload].concat()
}

fn nclx_colr(primaries: u16, transfer: u16, matrix: u16, full_range: bool) -> Vec<u8> {
    let mut colr = b"nclx".to_vec();
    colr.extend(primaries.to_be_bytes());
    colr.extend(transfer.to_be_bytes());
    colr.extend(matrix.to_be_bytes());
    colr.push(if full_range { 0x80 } else { 0 });
    bmff(b"colr", &colr)
}

fn icc_colr(profile: &[u8]) -> Vec<u8> {
    bmff(b"colr", &[b"prof".as_slice(), profile].concat())
}

fn gain_map_aux() -> Vec<u8> {
    let mut payload = vec![0u8; 4];
    payload.extend_from_slice(b"urn:com:apple:photo:2020:aux:hdrgainmap\0");
    bmff(b"auxC", &payload)
}

fn heif_file(properties: &[Vec<u8>], items: &[(u16, Vec<u8>)]) -> Vec<u8> {
    let ftyp = bmff(b"ftyp", b"heic\0\0\0\0mif1heic");
    let pitm = bmff(b"pitm", &[0, 0, 0, 0, 0, 1]);
    let ipco = bmff(b"ipco", &properties.concat());
    let mut ipma = vec![0u8; 4];
    ipma.extend(u32::try_from(items.len()).expect("few items").to_be_bytes());
    for (item, indices) in items {
        ipma.extend(item.to_be_bytes());
        ipma.push(u8::try_from(indices.len()).expect("few associations"));
        ipma.extend(indices);
    }
    let iprp = bmff(b"iprp", &[ipco, bmff(b"ipma", &ipma)].concat());
    let meta_body = [&[0u8; 4][..], &pitm[..], &iprp[..]].concat();
    [ftyp, bmff(b"meta", &meta_body)].concat()
}

#[test]
fn a_heif_primary_item_colr_box_is_read_as_nclx_or_icc() {
    let nclx = inspect(&heif_file(&[nclx_colr(12, 13, 6, true)], &[(1, vec![1])]));
    assert_eq!(nclx.format, Format::Heif);
    assert_eq!(
        nclx.signal,
        Some(ColourSignal {
            primaries: Some(12),
            transfer: Some(13),
            matrix: Some(6),
            full_range: Some(true),
        })
    );
    assert_eq!(interpret(&nclx).space, Some(StillSpace::DisplayP3));
    assert!(!interpret(&nclx).base_layer);
    let icc = inspect(&heif_file(&[icc_colr(&profile(P3))], &[(1, vec![1])]));
    assert_eq!(icc.icc, IccKind::DisplayP3);
    assert_eq!(interpret(&icc).space, Some(StillSpace::DisplayP3));
    assert!(!interpret(&icc).base_layer);
}

#[test]
fn a_heif_gain_map_auxiliary_item_is_a_stated_base_layer() {
    let head = heif_file(
        &[nclx_colr(1, 13, 6, true), gain_map_aux()],
        &[(1, vec![1]), (2, vec![2])],
    );
    let report = inspect(&head);
    assert!(report.gain_map);
    assert!(hdr_limitation(&report).is_some());
    let interpretation = interpret(&report);
    assert!(interpretation.base_layer);
    assert!(
        interpretation
            .notes
            .iter()
            .any(|note| note.contains("gain map"))
    );
}

fn dolby_vision_config() -> Vec<u8> {
    bmff(b"dvcC", &[0x01, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00])
}

#[test]
fn a_dolby_vision_config_on_the_heif_primary_item_is_held_as_dynamic_metadata() {
    let head = heif_file(
        &[nclx_colr(1, 13, 6, true), dolby_vision_config()],
        &[(1, vec![1, 2])],
    );
    let report = inspect(&head);
    assert!(report.dynamic_metadata);
    assert!(hdr_limitation(&report).is_some());
    let interpretation = interpret(&report);
    assert!(interpretation.base_layer);
    assert!(
        interpretation
            .notes
            .iter()
            .any(|note| note.contains("Dynamic HDR metadata"))
    );
}

#[test]
fn a_dolby_vision_config_on_another_heif_item_is_not_the_primary_colour() {
    let head = heif_file(
        &[nclx_colr(1, 13, 6, true), dolby_vision_config()],
        &[(1, vec![1]), (2, vec![2])],
    );
    let report = inspect(&head);
    assert!(!report.dynamic_metadata);
    assert!(hdr_limitation(&report).is_none());
}

#[test]
fn a_heif_hdr_transfer_is_held_and_never_read_as_hdr() {
    let report = inspect(&heif_file(&[nclx_colr(9, 16, 9, false)], &[(1, vec![1])]));
    assert_eq!(report.signal.and_then(|signal| signal.transfer), Some(16));
    assert!(hdr_limitation(&report).is_some());
    let interpretation = interpret(&report);
    assert!(interpretation.base_layer);
    assert!(
        interpretation
            .notes
            .iter()
            .any(|note| note.contains("not decoded as HDR"))
    );
}

#[test]
fn a_dangling_or_truncated_heif_never_panics_and_reports_no_colour_signal() {
    let dangling = heif_file(&[nclx_colr(12, 13, 6, true)], &[(1, vec![3])]);
    let report = inspect(&dangling);
    assert!(matches!(report.icc, IccKind::Unsupported(_)));
    assert!(interpret(&report).base_layer);
    let full = heif_file(&[nclx_colr(12, 13, 6, true)], &[(1, vec![1])]);
    assert!(inspect(&full).signal.is_some());
    for end in 0..full.len() {
        assert_eq!(inspect(&full[..end]).signal, None);
    }
}

#[test]
fn orientation_six_turns_the_picture_clockwise_and_eight_counter_clockwise() {
    let pixels = [0, 1, 2, 3, 4, 5];
    let (clockwise, width, height) = oriented(&pixels, 2, 3, 6).expect("valid orientation");
    assert_eq!((width, height, clockwise), (3, 2, vec![4, 2, 0, 5, 3, 1]));
    let (counter, _, _) = oriented(&pixels, 2, 3, 8).expect("valid orientation");
    assert_eq!(counter, vec![1, 3, 5, 0, 2, 4]);
    let (mirrored, _, _) = oriented(&pixels, 2, 3, 2).expect("valid orientation");
    assert_eq!(mirrored, vec![1, 0, 3, 2, 5, 4]);
    assert!(oriented(&pixels, 2, 3, 9).is_none());
}

const HDR10_PLUS_PAYLOAD: [u8; 8] = [0xB5, 0x00, 0x3C, 0x00, 0x01, 0x04, 0x01, 0x02];
const PREFIX_SEI_NAL: u8 = 39;

fn hevc_config() -> Vec<u8> {
    let mut config = vec![1u8];
    config.extend([0u8; 20]);
    config.extend([0xFF, 0]);
    bmff(b"hvcC", &config)
}

fn length_prefixed(nal: &[u8]) -> Vec<u8> {
    [
        u32::try_from(nal.len())
            .expect("small NAL")
            .to_be_bytes()
            .as_slice(),
        nal,
    ]
    .concat()
}

fn hevc_nal(kind: u8, body: &[u8]) -> Vec<u8> {
    length_prefixed(&[&[kind << 1, 1][..], body].concat())
}

fn sei_message(message: u8, payload: &[u8]) -> Vec<u8> {
    [
        &[message, u8::try_from(payload.len()).expect("short message")][..],
        payload,
        &[0x80][..],
    ]
    .concat()
}

fn heif_hevc_file(colr: Vec<u8>, lead: &[u8], item: &[u8]) -> Vec<u8> {
    let ftyp = bmff(b"ftyp", b"heic\0\0\0\0mif1heic");
    let build = |offset: u32| {
        let mut iloc = vec![0, 0, 0, 0, 0x44, 0x00, 0, 1, 0, 1, 0, 0, 0, 1];
        iloc.extend(offset.to_be_bytes());
        iloc.extend(u32::try_from(item.len()).expect("small item").to_be_bytes());
        let ipco = bmff(b"ipco", &[colr.clone(), hevc_config()].concat());
        let mut ipma = vec![0u8; 4];
        ipma.extend(1u32.to_be_bytes());
        ipma.extend(1u16.to_be_bytes());
        ipma.extend([2, 1, 2]);
        let iprp = bmff(b"iprp", &[ipco, bmff(b"ipma", &ipma)].concat());
        let pitm = bmff(b"pitm", &[0, 0, 0, 0, 0, 1]);
        bmff(
            b"meta",
            &[
                &[0u8; 4][..],
                &pitm[..],
                &bmff(b"iloc", &iloc)[..],
                &iprp[..],
            ]
            .concat(),
        )
    };
    let item_offset = ftyp.len() + build(0).len() + 8 + lead.len();
    let meta = build(u32::try_from(item_offset).expect("small file"));
    [ftyp, meta, bmff(b"mdat", &[lead, item].concat())].concat()
}

#[test]
fn an_hdr10_plus_sei_in_the_primary_item_bitstream_is_dynamic_metadata() {
    let item = hevc_nal(PREFIX_SEI_NAL, &sei_message(4, &HDR10_PLUS_PAYLOAD));
    let file = heif_hevc_file(nclx_colr(1, 13, 6, true), &[], &item);
    let report = inspect(&file);
    assert!(report.dynamic_metadata);
    assert!(hdr_limitation(&report).is_some());
    assert!(interpret(&report).base_layer);
}

#[test]
fn other_registrations_non_sei_nal_units_and_a_truncated_sei_are_not_hdr10_plus() {
    let other_provider = [0xB5, 0x00, 0x00, 0x01, 0x00, 0x01, 0x04, 0x01];
    let other = hevc_nal(PREFIX_SEI_NAL, &sei_message(4, &other_provider));
    let slice = hevc_nal(1, &sei_message(4, &HDR10_PLUS_PAYLOAD));
    for item in [other, slice] {
        let file = heif_hevc_file(nclx_colr(1, 13, 6, true), &[], &item);
        assert!(!inspect(&file).dynamic_metadata);
    }
    let full = hevc_nal(PREFIX_SEI_NAL, &sei_message(4, &HDR10_PLUS_PAYLOAD));
    let truncated = &full[..full.len() - 4];
    let file = heif_hevc_file(nclx_colr(1, 13, 6, true), &[], truncated);
    assert!(!inspect(&file).dynamic_metadata);
    for end in 0..file.len() {
        inspect(&file[..end]);
    }
}

fn inspect_written(name: &str, file: &[u8]) -> StillReport {
    let path = std::env::temp_dir().join(format!(
        "framewell-still-{}-{name}.heic",
        std::process::id()
    ));
    std::fs::write(&path, file).expect("write test still");
    let report = inspect_path(path.to_str().expect("utf-8 temp path"));
    std::fs::remove_file(&path).expect("remove test still");
    report.expect("readable still")
}

#[test]
fn an_hdr10_plus_sei_past_the_old_64_kib_window_is_found_from_the_file() {
    let filler = hevc_nal(1, &vec![0u8; 1024 * 1024]);
    let sei = hevc_nal(PREFIX_SEI_NAL, &sei_message(4, &HDR10_PLUS_PAYLOAD));
    let file = heif_hevc_file(nclx_colr(1, 13, 6, true), &[], &[filler, sei].concat());
    assert!(inspect_written("sei-past-64k", &file).dynamic_metadata);
}

#[test]
fn an_hdr10_plus_sei_beyond_the_bounded_window_is_not_claimed() {
    let filler = hevc_nal(1, &vec![0u8; 4 * 1024 * 1024]);
    let sei = hevc_nal(PREFIX_SEI_NAL, &sei_message(4, &HDR10_PLUS_PAYLOAD));
    let file = heif_hevc_file(nclx_colr(1, 13, 6, true), &[], &[filler, sei].concat());
    assert!(!inspect_written("sei-beyond-window", &file).dynamic_metadata);
}

#[test]
fn an_hdr10_plus_item_beyond_the_header_is_found_from_the_file_but_not_from_the_head() {
    let lead = [0u8; HEAD_BYTES as usize];
    let item = hevc_nal(PREFIX_SEI_NAL, &sei_message(4, &HDR10_PLUS_PAYLOAD));
    let file = heif_hevc_file(nclx_colr(1, 13, 6, true), &lead, &item);
    assert!(!inspect(&file[..HEAD_BYTES as usize]).dynamic_metadata);
    let path = std::env::temp_dir().join(format!("framewell-still-{}.heic", std::process::id()));
    std::fs::write(&path, &file).expect("write test still");
    let report = inspect_path(path.to_str().expect("utf-8 temp path"));
    std::fs::remove_file(&path).expect("remove test still");
    assert!(report.expect("readable still").dynamic_metadata);
}

#[test]
fn an_hdr_still_whose_hevc_item_runs_past_the_scan_window_is_a_labelled_base_layer() {
    let item = hevc_nal(1, &vec![0u8; 4 * 1024 * 1024 + 1]);
    let file = heif_hevc_file(nclx_colr(1, 16, 9, true), &[], &item);
    let report = inspect_written("hdr-beyond-window", &file);
    assert!(report.hdr_unscanned);
    assert!(!report.dynamic_metadata);
    assert!(hdr_limitation(&report).is_some());
    let interpretation = interpret(&report);
    assert!(interpretation.base_layer);
    assert!(
        interpretation
            .notes
            .iter()
            .any(|note| note.contains("beyond the scanned part"))
    );
}

#[test]
fn an_sdr_still_beyond_the_scan_window_is_not_reported_as_unscanned_hdr() {
    let item = hevc_nal(1, &vec![0u8; 4 * 1024 * 1024 + 1]);
    let file = heif_hevc_file(nclx_colr(1, 13, 6, true), &[], &item);
    let report = inspect_written("sdr-beyond-window", &file);
    assert!(!report.hdr_unscanned);
    assert!(hdr_limitation(&report).is_none());
}
