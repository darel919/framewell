use crate::color::hdr::Hdr;
use crate::color::transfer_constants::{DIFFUSE_WHITE_NITS, SDR_WHITE_NITS, WORKING_WHITE_NITS};
use crate::model::LutColourSpace;
use serde::Serialize;

const SDR: &str = "
const vec3 LUMA = vec3(0.2126, 0.7152, 0.0722);
vec3 toWorking(vec3 color) { return color; }
vec3 fromWorking(vec3 color) { return color; }
vec3 keyWorking(vec3 color) { return color; }
vec2 chromaOf(vec3 c) {
    float y = dot(c, vec3(0.2126, 0.7152, 0.0722));
    return vec2((c.b - y) / 1.8556, (c.r - y) / 1.5748);
}
vec3 hueRotate(vec3 c, float angle) {
    return hueRotateRec709V1(c, vec2(cos(angle), sin(angle)));
}

";

const HLG: &str = "
const vec3 LUMA = vec3(0.2627, 0.6780, 0.0593);
vec3 toWorking(vec3 c) { return hlgSignalExtended(c); }
vec3 fromWorking(vec3 c) { return hlgSceneExtended(c); }
vec3 displayLight(vec3 c) { return c * pow(dot(abs(c), LUMA), 0.2); }
vec3 sceneLight(vec3 c) { return c * pow(max(dot(abs(c), LUMA), 1e-10), -1.0 / 6.0); }
";

const PQ: &str = "
const vec3 LUMA = vec3(0.2627, 0.6780, 0.0593);
vec3 toWorking(vec3 c) { return pqCodeExtended(c * workingWhite); }
vec3 fromWorking(vec3 c) { return pqNitsExtended(c) / workingWhite; }
vec3 displayLight(vec3 c) { return c; }
vec3 sceneLight(vec3 c) { return c; }
";

const HDR_FUNCTIONS: &str = "
const mat3 TO_709 = mat3(1.660491, -0.124550, -0.018151, -0.587641, 1.132900, -0.100579, -0.072850, -0.008349, 1.118730);
const mat3 TO_2020 = mat3(0.627404, 0.069097, 0.016391, 0.329283, 0.919540, 0.088013, 0.043313, 0.011362, 0.895595);
vec3 decode709(vec3 c) {
    vec3 low = c / 4.5;
    vec3 high = pow(max((c + 0.099) / 1.099, vec3(0.0)), vec3(1.0 / 0.45));
    return mix(low, high, step(vec3(0.081), c));
}
vec3 encode709(vec3 c) {
    vec3 low = 4.5 * c;
    vec3 high = 1.099 * pow(max(c, vec3(0.0)), vec3(0.45)) - 0.099;
    return mix(low, high, step(vec3(0.018), c));
}
vec3 decodeSrgb(vec3 c) {
    return mix(c / 12.92, pow(max((c + 0.055) / 1.055, vec3(0.0)), vec3(2.4)), step(vec3(0.04045), c));
}
vec3 keyWorking(vec3 color) { return toWorking(sceneLight(TO_2020 * decodeSrgb(color) * workingDiffuseWhite)); }
vec2 chromaOf(vec3 c) {
    float y = dot(c, LUMA);
    return vec2((c.b - y) / 1.8814, (c.r - y) / 1.4746);
}
vec3 hueRotateBt2020V1(vec3 c, float angle) {
    float y = dot(c, LUMA);
    vec2 chroma = chromaOf(c);
    float cs = cos(angle);
    float sn = sin(angle);
    vec2 rotated = vec2(cs * chroma.x + sn * chroma.y, cs * chroma.y - sn * chroma.x);
    float r = y + 1.4746 * rotated.y;
    float b = y + 1.8814 * rotated.x;
    return vec3(r, (y - LUMA.r * r - LUMA.b * b) / LUMA.g, b);
}
vec3 hueRotate(vec3 c, float angle) { return hueRotateBt2020V1(c, angle); }
float lutHlgEncode(float v) { return hlgSignalExtended(vec3(v)).r; }
float lutHlgDecode(float v) { return hlgSceneExtended(vec3(v)).r; }
vec3 lutHlgScene(vec3 c) { return c * pow(max(dot(abs(c), LUMA), 1e-10), -1.0 / 6.0); }
vec3 lutHlgDisplay(vec3 c) { return c * pow(dot(abs(c), LUMA), 0.2); }
vec3 lutPqEncode(vec3 c) { return pqCodeExtended(c * workingWhite); }
vec3 lutPqDecode(vec3 c) { return pqNitsExtended(c) / workingWhite; }

";

const SDR_REC709_LUT: &str = "
vec3 lutDomain(vec3 c) { return c; }
vec3 lutResult(vec3 c, vec3 inputColor, vec3 outputColor) { return c + (outputColor - inputColor); }
vec3 lutConvert(vec3 outputColor) { return outputColor; }
";

const SDR_LUT_FUNCTIONS: &str = "
const mat3 TO_709 = mat3(1.660491, -0.124550, -0.018151, -0.587641, 1.132900, -0.100579, -0.072850, -0.008349, 1.118730);
const mat3 TO_2020 = mat3(0.627404, 0.069097, 0.016391, 0.329283, 0.919540, 0.088013, 0.043313, 0.011362, 0.895595);
vec3 decode709(vec3 c) {
    vec3 low = c / 4.5;
    vec3 high = pow(max((c + 0.099) / 1.099, vec3(0.0)), vec3(1.0 / 0.45));
    return mix(low, high, step(vec3(0.081), c));
}
vec3 encode709(vec3 c) {
    vec3 low = 4.5 * c;
    vec3 high = 1.099 * pow(max(c, vec3(0.0)), vec3(0.45)) - 0.099;
    return mix(low, high, step(vec3(0.018), c));
}
float lutHlgEncode(float v) { return hlgSignalExtended(vec3(v)).r; }
float lutHlgDecode(float v) { return hlgSceneExtended(vec3(v)).r; }
vec3 lutHlgScene(vec3 c) { return c * pow(max(dot(abs(c), vec3(0.2627, 0.6780, 0.0593)), 1e-10), -1.0 / 6.0); }
vec3 lutHlgDisplay(vec3 c) { return c * pow(dot(abs(c), vec3(0.2627, 0.6780, 0.0593)), 0.2); }
vec3 lutPqEncode(vec3 c) { return pqCodeExtended(c * workingWhite); }
vec3 lutPqDecode(vec3 c) { return pqNitsExtended(c) / workingWhite; }
vec3 sdrToLinear2020(vec3 c) { return TO_2020 * decode709(c) * workingSdrWhite; }
vec3 linear2020ToSdr(vec3 c) { return encode709(TO_709 * c / workingSdrWhite); }
";

const SDR_LUT_MAPPING: &str = "
vec3 lutDomain(vec3 c) { return lutEncode(sdrToLinear2020(c)); }
vec3 lutResult(vec3 c, vec3 inputColor, vec3 outputColor) {
    vec3 light = sdrToLinear2020(c);
    return linear2020ToSdr(light + (lutDecode(outputColor) - lutDecode(inputColor)));
}
vec3 lutConvert(vec3 outputColor) { return linear2020ToSdr(lutDecode(outputColor)); }
";

const HDR_LUT_MAPPING: &str = "
vec3 lutDomain(vec3 c) { return lutEncode(displayLight(fromWorking(c))); }
vec3 lutResult(vec3 c, vec3 inputColor, vec3 outputColor) {
    vec3 light = displayLight(fromWorking(c));
    return toWorking(sceneLight(light + (lutDecode(outputColor) - lutDecode(inputColor))));
}
vec3 lutConvert(vec3 outputColor) { return toWorking(sceneLight(lutDecode(outputColor))); }
";

#[derive(Debug, Serialize)]
pub struct WorkingSpaces {
    pub sdr: String,
    pub hdr: String,
}

fn hdr_lut_functions(space: LutColourSpace) -> &'static str {
    match space {
        LutColourSpace::Rec709 => {
            "vec3 lutEncode(vec3 c) { return encode709(TO_709 * c / workingDiffuseWhite); }\nvec3 lutDecode(vec3 c) { return TO_2020 * decode709(c) * workingDiffuseWhite; }\n"
        }
        LutColourSpace::Hlg => {
            "vec3 lutEncode(vec3 c) { vec3 s = lutHlgScene(c); return vec3(lutHlgEncode(s.r), lutHlgEncode(s.g), lutHlgEncode(s.b)); }\nvec3 lutDecode(vec3 c) { return lutHlgDisplay(vec3(lutHlgDecode(c.r), lutHlgDecode(c.g), lutHlgDecode(c.b))); }\n"
        }
        LutColourSpace::Pq => {
            "vec3 lutEncode(vec3 c) { return lutPqEncode(c); }\nvec3 lutDecode(vec3 c) { return lutPqDecode(c); }\n"
        }
    }
}

fn sdr_lut_functions(space: LutColourSpace) -> &'static str {
    match space {
        LutColourSpace::Rec709 => SDR_REC709_LUT,
        LutColourSpace::Hlg => {
            "vec3 lutEncode(vec3 c) { vec3 s = lutHlgScene(c); return vec3(lutHlgEncode(s.r), lutHlgEncode(s.g), lutHlgEncode(s.b)); }\nvec3 lutDecode(vec3 c) { return lutHlgDisplay(vec3(lutHlgDecode(c.r), lutHlgDecode(c.g), lutHlgDecode(c.b))); }\n"
        }
        LutColourSpace::Pq => {
            "vec3 lutEncode(vec3 c) { return lutPqEncode(c); }\nvec3 lutDecode(vec3 c) { return lutPqDecode(c); }\n"
        }
    }
}

fn sdr_space(lut_space: LutColourSpace) -> String {
    match lut_space {
        LutColourSpace::Rec709 => format!("{SDR}{SDR_REC709_LUT}"),
        LutColourSpace::Hlg | LutColourSpace::Pq => format!(
            "{SDR}{SDR_LUT_FUNCTIONS}{}{SDR_LUT_MAPPING}",
            sdr_lut_functions(lut_space)
        ),
    }
}

fn working_constants() -> String {
    format!(
        "{}const float workingDiffuseWhite = {:.16};\nconst float workingSdrWhite = {:.16};\n",
        include_str!(concat!(env!("OUT_DIR"), "/colour.glsl")),
        DIFFUSE_WHITE_NITS / WORKING_WHITE_NITS,
        SDR_WHITE_NITS / WORKING_WHITE_NITS,
    )
}

pub fn working_spaces(timeline: Option<Hdr>, lut_space: LutColourSpace) -> WorkingSpaces {
    let constants = working_constants();
    let lut_coordinates = include_str!("gles/shaders/lut_coordinates.glsl");
    let clip_transforms = include_str!("gles/shaders/media3_clip.glsl");
    let balance = include_str!("gles/shaders/grade_balance.glsl");
    let media3_grade = include_str!("gles/shaders/media3_grade.glsl");
    let rec709_grade = include_str!("gles/shaders/grade_rec709.glsl");
    let sdr = format!(
        "{constants}{lut_coordinates}{clip_transforms}{balance}{rec709_grade}{}{media3_grade}",
        sdr_space(lut_space)
    );
    let hdr = match timeline {
        Some(Hdr::Hlg) => format!(
            "{constants}{lut_coordinates}{clip_transforms}{balance}{HLG}{HDR_FUNCTIONS}{}{HDR_LUT_MAPPING}{media3_grade}",
            hdr_lut_functions(lut_space)
        ),
        Some(Hdr::Pq) => format!(
            "{constants}{lut_coordinates}{clip_transforms}{balance}{PQ}{HDR_FUNCTIONS}{}{HDR_LUT_MAPPING}{media3_grade}",
            hdr_lut_functions(lut_space)
        ),
        None => sdr.clone(),
    };
    WorkingSpaces { sdr, hdr }
}
