vec3 decode709(vec3 c) {
    vec3 nonlinear = pow(max((c + rec709Offset) / rec709Scale, vec3(0.0)), vec3(1.0 / rec709Power));
    return mix(nonlinear, c / rec709Slope, lessThan(c, vec3(rec709Slope * rec709Threshold)));
}
vec3 encode709(vec3 c) {
    c = clamp(c, 0.0, 1.0);
    vec3 nonlinear = rec709Scale * pow(c, vec3(rec709Power)) - rec709Offset;
    return mix(nonlinear, c * rec709Slope, lessThan(c, vec3(rec709Threshold)));
}
vec3 decodeP3(vec3 c) {
    vec3 nonlinear = pow(max((c + srgbOffset) / srgbScale, vec3(0.0)), vec3(srgbPower));
    return p3To709 * mix(nonlinear, c / srgbSlope, lessThanEqual(c, vec3(srgbThreshold)));
}
vec3 pqNits(vec3 c) {
    vec3 p = pow(clamp(c, 0.0, 1.0), vec3(1.0 / pqM2));
    return pqPeak * pow(max(p - pqC1, 0.0) / (pqC2 - pqC3 * p), vec3(1.0 / pqM1));
}
vec3 pqCode(vec3 nits) {
    vec3 p = pow(clamp(nits / pqPeak, 0.0, 1.0), vec3(pqM1));
    return pow((pqC1 + pqC2 * p) / (1.0 + pqC3 * p), vec3(pqM2));
}
vec3 hlgNits(vec3 c) {
    c = clamp(c, 0.0, 1.0);
    vec3 scene = mix((exp((c - hlgC) / hlgA) + hlgB) / 12.0, c * c / 3.0, lessThanEqual(c, vec3(0.5)));
    return scene * (masterPeak * pow(dot(luma2020, scene), hlgGamma - 1.0));
}
vec3 hlgCode(vec3 nits) {
    nits = max(nits, 0.0);
    float luma = dot(luma2020, nits);
    if (luma <= 0.0) return vec3(0.0);
    float sceneLuma = pow(luma / masterPeak, 1.0 / hlgGamma);
    vec3 scene = nits / (masterPeak * pow(sceneLuma, hlgGamma - 1.0));
    vec3 nonlinear = hlgA * log(max(12.0 * scene - hlgB, vec3(0.000001))) + hlgC;
    return mix(nonlinear, sqrt(3.0 * scene), lessThanEqual(scene, vec3(1.0 / 12.0)));
}
float shoulder(float x, float knee, float limit) {
    if (x <= knee) return x;
    float span = limit - knee;
    return limit - span * exp(-(x - knee) / span);
}
float sdrShoulder(float x, float knee) {
    if (x <= knee) return x;
    float headroom = 1.0 - knee;
    return 1.0 - headroom * inversesqrt(1.0 + 2.0 * (x - knee) / headroom);
}
float fitFactor(float channel, float pivot, float limit) {
    if (channel > limit) return (limit - pivot) / (channel - pivot);
    if (channel < 0.0) return pivot / (pivot - channel);
    return 1.0;
}
vec3 fitGamut(vec3 rgb, float pivot, float limit) {
    float scale = min(fitFactor(rgb.r, pivot, limit),
                      min(fitFactor(rgb.g, pivot, limit), fitFactor(rgb.b, pivot, limit)));
    return clamp(vec3(pivot) + scale * (rgb - pivot), 0.0, limit);
}
vec3 hdrToLinear709(vec3 nits, float knee) {
    nits = max(nits, 0.0);
    float luma = dot(luma2020, nits);
    if (luma <= 0.0) return vec3(0.0);
    float pivot = sdrShoulder(luma / diffuseWhite, knee);
    return fitGamut(to709 * (nits * (pivot / luma)), pivot, 1.0);
}
vec3 boundHdrMaster(vec3 nits, float knee, float limit) {
    nits = max(nits, 0.0);
    float luma = dot(luma2020, nits);
    if (luma <= 0.0) return vec3(0.0);
    float pivot = shoulder(luma, knee, limit);
    return fitGamut(nits * (pivot / luma), pivot, limit);
}
