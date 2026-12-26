use crate::color::hdr::Hdr;
use serde::Serialize;

const SDR: &str = "
const vec3 LUMA = vec3(0.299, 0.587, 0.114);
vec3 toWorking(vec3 color) { return color; }
vec3 fromWorking(vec3 color) { return color; }
";

const HLG: &str = "
const vec3 LUMA = vec3(0.2627, 0.6780, 0.0593);
float hlgSignal(float light) {
    float v = max(light, 0.0);
    return v <= 1.0 / 12.0 ? sqrt(3.0 * v) : 0.17883277 * log(12.0 * v - 0.28466892) + 0.55991073;
}
float hlgLight(float signal) {
    return signal <= 0.5 ? signal * signal / 3.0 : (0.28466892 + exp((signal - 0.55991073) / 0.17883277)) / 12.0;
}
vec3 toWorking(vec3 c) { return vec3(hlgSignal(c.r), hlgSignal(c.g), hlgSignal(c.b)); }
vec3 fromWorking(vec3 c) { return vec3(hlgLight(c.r), hlgLight(c.g), hlgLight(c.b)); }
";

const PQ: &str = "
const vec3 LUMA = vec3(0.2627, 0.6780, 0.0593);
const float PQ_M1 = 0.1593017578125;
const float PQ_M2 = 78.84375;
const float PQ_C1 = 0.8359375;
const float PQ_C2 = 18.8515625;
const float PQ_C3 = 18.6875;
const float PQ_HEADROOM = 10.0;
vec3 toWorking(vec3 c) {
    vec3 p = pow(clamp(c / PQ_HEADROOM, 0.0, 1.0), vec3(PQ_M1));
    return pow((PQ_C1 + PQ_C2 * p) / (1.0 + PQ_C3 * p), vec3(PQ_M2));
}
vec3 fromWorking(vec3 c) {
    vec3 p = pow(clamp(c, 0.0, 1.0), vec3(1.0 / PQ_M2));
    vec3 light = max(p - PQ_C1, 0.0) / (PQ_C2 - PQ_C3 * p);
    return pow(light, vec3(1.0 / PQ_M1)) * PQ_HEADROOM;
}
";

#[derive(Debug, Serialize)]
pub struct WorkingSpaces {
    pub sdr: &'static str,
    pub hdr: &'static str,
}

pub fn working_spaces(timeline: Option<Hdr>) -> WorkingSpaces {
    let hdr = match timeline {
        Some(Hdr::Hlg) => HLG,
        Some(Hdr::Pq) => PQ,
        None => SDR,
    };
    WorkingSpaces { sdr: SDR, hdr }
}
