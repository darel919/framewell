vec3 pqNitsExtended(vec3 code) {
    vec3 magnitude = abs(code);
    vec3 p = pow(min(magnitude, 1.0), vec3(1.0 / pqM2));
    vec3 base = pqPeak * pow(max(p - pqC1, 0.0) / (pqC2 - pqC3 * p), vec3(1.0 / pqM1));
    vec3 nits = mix(base, pqPeak + (magnitude - 1.0) * pqExtensionSlope, vec3(greaterThan(magnitude, vec3(1.0))));
    return sign(code) * nits;
}
vec3 pqCodeExtended(vec3 nits) {
    vec3 magnitude = abs(nits);
    vec3 p = pow(min(magnitude / pqPeak, 1.0), vec3(pqM1));
    vec3 base = pow((pqC1 + pqC2 * p) / (1.0 + pqC3 * p), vec3(pqM2));
    vec3 code = mix(base, 1.0 + (magnitude - pqPeak) / pqExtensionSlope, vec3(greaterThan(magnitude, vec3(pqPeak))));
    return mix(sign(nits) * code, vec3(pow(pqC1, pqM2)), vec3(equal(nits, vec3(0.0))));
}
vec3 hlgSceneExtended(vec3 code) {
    vec3 v = min(abs(code), 1.0);
    vec3 scene = mix((exp((v - hlgC) / hlgA) + hlgB) / 12.0, v * v / 3.0, vec3(lessThanEqual(v, vec3(0.5))));
    return sign(code) * mix(scene, 1.0 + (abs(code) - 1.0) * hlgExtensionSlope, vec3(greaterThan(abs(code), vec3(1.0))));
}
vec3 hlgSignalExtended(vec3 scene) {
    vec3 v = min(abs(scene), 1.0);
    vec3 nonlinear = hlgA * log(max(12.0 * v - hlgB, vec3(0.000001))) + hlgC;
    vec3 code = mix(nonlinear, sqrt(3.0 * v), vec3(lessThanEqual(v, vec3(1.0 / 12.0))));
    return sign(scene) * mix(code, 1.0 + (abs(scene) - 1.0) / hlgExtensionSlope, vec3(greaterThan(abs(scene), vec3(1.0))));
}
vec3 hlgNitsExtended(vec3 code) {
    vec3 scene = hlgSceneExtended(code);
    return scene * (masterPeak * pow(dot(luma2020, abs(scene)), hlgGamma - 1.0));
}
vec3 hlgCodeExtended(vec3 nits) {
    float luma = dot(luma2020, abs(nits));
    if (luma <= 0.0) return vec3(0.0);
    float sceneLuma = pow(luma / masterPeak, 1.0 / hlgGamma);
    return hlgSignalExtended(nits / (masterPeak * pow(sceneLuma, hlgGamma - 1.0)));
}
