pub const YUV420_8_PLANAR: u32 = 1_000_156_002;
pub const YUV420_8_SEMIPLANAR: u32 = 1_000_156_003;
pub const YUV420_10_SEMIPLANAR: u32 = 1_000_156_013;

pub fn matches_depth(format: u32, depth: u8) -> bool {
    matches!(
        (format, depth),
        (YUV420_8_PLANAR | YUV420_8_SEMIPLANAR, 8) | (YUV420_10_SEMIPLANAR, 10)
    )
}

pub fn external_depth(format: u32, depth: u8) -> bool {
    matches!((format, depth), (0x23, 8) | (0x36, 10))
}

pub fn use_surface(
    explicit: bool,
    managed: bool,
    still: bool,
    reversed: bool,
    blended: bool,
) -> bool {
    explicit && managed && !still && !reversed && !blended
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_managed_video_without_temporal_effects_uses_surface() {
        assert!(use_surface(true, true, false, false, false));
        assert!(!use_surface(false, true, false, false, false));
        assert!(!use_surface(true, false, false, false, false));
        assert!(!use_surface(true, true, true, false, false));
        assert!(!use_surface(true, true, false, true, false));
        assert!(!use_surface(true, true, false, false, true));
    }

    #[test]
    fn opaque_and_wrong_precision_buffers_fall_back() {
        assert!(matches_depth(YUV420_8_PLANAR, 8));
        assert!(matches_depth(YUV420_8_SEMIPLANAR, 8));
        assert!(matches_depth(YUV420_10_SEMIPLANAR, 10));
        assert!(!matches_depth(YUV420_8_SEMIPLANAR, 10));
        assert!(!matches_depth(0, 10));
        assert!(external_depth(0x36, 10));
        assert!(!external_depth(0x22, 10));
        assert!(!external_depth(0x23, 10));
    }
}
