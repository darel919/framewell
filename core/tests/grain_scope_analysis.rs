use framewell_core::render::scope::analyze_argb;

const RED_ARGB: i32 = 0xFFFF_0000_u32 as i32;
const WHITE_ARGB: i32 = -1;
const RED_LUMA: usize = 76;
const WHITE_LUMA: usize = 255;

#[test]
fn analysis_reads_only_the_strided_pixels_of_each_row() {
    let row: Vec<i32> = (0..512)
        .map(|x| if x % 2 == 0 { RED_ARGB } else { WHITE_ARGB })
        .collect();
    let scopes = analyze_argb(512, 1, &row).expect("row matches its size");
    assert_eq!(scopes.histogram[RED_LUMA], 256);
    assert_eq!(scopes.histogram[WHITE_LUMA], 0);
}

#[test]
fn pixel_buffers_that_do_not_match_the_frame_size_produce_no_scopes() {
    assert!(analyze_argb(2, 2, &[0; 3]).is_none());
    assert!(analyze_argb(0, 2, &[]).is_none());
}
