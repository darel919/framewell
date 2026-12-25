use super::log2::decode_to_ap0;
use super::rec709::working_to_rec709;
use crate::model::SourceProfile;

pub fn to_rec709(profile: SourceProfile, texel: [f32; 4]) -> [f32; 4] {
    match profile {
        SourceProfile::AppleLog2 => apple_log2_to_rec709(texel),
        _ => texel,
    }
}

fn apple_log2_to_rec709([red, green, blue, alpha]: [f32; 4]) -> [f32; 4] {
    let code = [red, green, blue].map(f64::from);
    let [r, g, b] = working_to_rec709(decode_to_ap0(code));
    [r as f32, g as f32, b as f32, alpha]
}
