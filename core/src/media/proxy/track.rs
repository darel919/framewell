pub const fn media3_source_track_available(
    selected_video_track_index: u32,
    first_video_track_index: u32,
) -> bool {
    selected_video_track_index == first_video_track_index
}

#[cfg(test)]
#[test]
fn media3_is_available_only_for_the_first_video_track() {
    assert!(media3_source_track_available(2, 2));
    assert!(!media3_source_track_available(3, 2));
}
