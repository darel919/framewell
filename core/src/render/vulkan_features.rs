pub const API_VERSION: u32 = (1 << 22) | (1 << 12);
pub const FEATURES: [u32; 55] = [0; 55];

#[cfg(test)]
#[test]
fn compositor_uses_vulkan_1_1_without_optional_device_features() {
    let enabled: Vec<_> = FEATURES
        .iter()
        .enumerate()
        .filter_map(|(i, &flag)| (flag != 0).then_some(i))
        .collect();
    assert_eq!(API_VERSION, 0x0040_1000);
    assert!(
        enabled.is_empty(),
        "Enabled VkPhysicalDeviceFeatures indices: {enabled:?}"
    );
}
