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
    assert_eq!(interpretation.space, StillSpace::DisplayP3);
    assert!(!interpretation.base_layer);
}

#[test]
fn an_ultra_hdr_gain_map_is_a_stated_base_layer_and_never_an_hdr_claim() {
    let xmp = b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta hdrgm:Version=\"1.0\"/>".to_vec();
    let head = jpeg(&[segment(0xE1, &xmp), icc_segments(&profile(SRGB))]);
    let interpretation = interpret(&inspect(&head));
    assert!(interpretation.base_layer);
    assert_eq!(interpretation.space, StillSpace::Srgb);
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
fn truncated_or_foreign_bytes_never_panic_and_report_no_profile() {
    let cases: [&[u8]; 4] = [&[0xFF, 0xD8, 0xFF], &[0x89, b'P', b'N'], b"GIF89a", &[]];
    for head in cases {
        assert_eq!(inspect(head).icc, IccKind::Missing);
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
