vec3 decodeLog(vec3 code) {
    vec3 curved = exp2((code - uLogCurve.y) / uLogCurve.x) - uLogCurve.z;
    vec3 toe = sqrt(max(code, vec3(0.0)) / uLogToe.x) + uLogToe.y;
    return mix(toe, curved, step(uLogCurve.w, code));
}

vec3 rollOff(vec3 linear) {
    float start = uLogToe.z;
    vec3 excess = max(linear - start, vec3(0.0)) / (1.0 - start);
    vec3 shoulder = start + (1.0 - start) * excess / (1.0 + excess);
    return mix(linear, shoulder, step(start, linear));
}

vec3 rec709Oetf(vec3 linear) {
    vec3 power = 1.099 * pow(linear, vec3(0.45)) - 0.099;
    return mix(4.5 * linear, power, step(0.018, linear));
}

vec3 logToRec709(vec3 code) {
    vec3 camera = decodeLog(code);
    vec3 linear = vec3(dot(uLogRed, camera), dot(uLogGreen, camera), dot(uLogBlue, camera));
    return rec709Oetf(rollOff(max(linear, vec3(0.0))));
}

vec3 suppressSpill(vec3 rgb, vec3 keyColor, float spill) {
    float peak = max(keyColor.r, max(keyColor.g, keyColor.b));
    vec3 mask = step(0.999 * peak, keyColor);
    vec3 others = 1.0 - mask;
    if (dot(others, vec3(1.0)) < 0.5) return rgb;
    float dominant = dot(rgb, mask) / max(dot(mask, vec3(1.0)), 1.0);
    float average = dot(rgb, others) / max(dot(others, vec3(1.0)), 1.0);
    float limited = min(dominant, mix(dominant, average, spill));
    return rgb + mask * (limited - dominant);
}

vec3 applyLut(vec3 c) {
    float top = uLutSize - 1.0;
    vec3 p = lutCoordinates(c, uLutDomainMin, uLutDomainMax, top);
    vec3 f = fract(p);
    vec3 lo = floor(p);
    vec3 hi = min(lo + 1.0, vec3(top));
    vec3 c00 = mix(lutFetch(lo.r, lo.g, lo.b), lutFetch(hi.r, lo.g, lo.b), f.r);
    vec3 c10 = mix(lutFetch(lo.r, hi.g, lo.b), lutFetch(hi.r, hi.g, lo.b), f.r);
    vec3 c01 = mix(lutFetch(lo.r, lo.g, hi.b), lutFetch(hi.r, lo.g, hi.b), f.r);
    vec3 c11 = mix(lutFetch(lo.r, hi.g, hi.b), lutFetch(hi.r, hi.g, hi.b), f.r);
    return mix(mix(c00, c10, f.g), mix(c01, c11, f.g), f.b);
}
