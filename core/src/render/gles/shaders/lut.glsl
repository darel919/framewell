uniform float intensity;
uniform vec3 domainMin, domainMax;
uniform int lutSize;
#if defined(LOOK) || defined(CONVERSION)
uniform int lutSpace;
uniform float lookWhite;
#endif
#ifdef CONVERSION
#define SOURCE_CODE contributor
#else
#define SOURCE_CODE 0
#endif
vec3 corner(ivec3 p) {
    p = min(p, ivec3(lutSize - 1));
    return texelFetch(asset, p, 0).rgb;
}
#if defined(LOOK) || defined(CONVERSION)
vec3 encodeSrgb(vec3 c) {
    vec3 nonlinear = srgbScale * pow(max(c, vec3(0.0)), vec3(1.0 / srgbPower)) - srgbOffset;
    return mix(nonlinear, c * srgbSlope, lessThanEqual(c, vec3(0.0031308)));
}
vec3 declaredSignal(vec3 c) {
    vec3 nits;
    if (SOURCE_CODE == 1) {
        nits = pqNitsExtended(c);
    } else if (SOURCE_CODE == 2) {
        nits = hlgNitsExtended(c);
    } else if (SOURCE_CODE == 3) {
        nits = c * workingWhite;
    } else if (SOURCE_CODE == 4) {
        nits = to2020 * (p3To709 * decodeSrgb(c) * lookWhite);
    } else if (SOURCE_CODE == 5) {
        nits = to2020 * (decodeSrgb(c) * lookWhite);
    } else {
        nits = to2020 * (decode709(c) * lookWhite);
    }
    if (lutSpace == 0) return encode709(to709 * nits / lookWhite);
    return lutSpace == 1 ? pqCodeExtended(nits) : hlgCodeExtended(nits);
}
vec3 sourceCode(vec3 v) {
    if (lutSpace == 0) {
        vec3 nits = to2020 * (decode709(v) * lookWhite);
        if (SOURCE_CODE == 1) return pqCodeExtended(nits);
        if (SOURCE_CODE == 2) return hlgCodeExtended(nits);
        if (SOURCE_CODE == 3) return nits / workingWhite;
        if (SOURCE_CODE == 5) return encodeSrgb(decode709(v));
        return v;
    }
    vec3 nits = lutSpace == 1 ? pqNitsExtended(v) : hlgNitsExtended(v);
    if (SOURCE_CODE == 1) return pqCodeExtended(nits);
    if (SOURCE_CODE == 2) return hlgCodeExtended(nits);
    if (SOURCE_CODE == 3) return nits / workingWhite;
    if (SOURCE_CODE == 4) return v;
    if (SOURCE_CODE == 5) return encodeSrgb(to709 * nits / lookWhite);
    return encode709(to709 * nits / lookWhite);
}
#else
vec3 declaredSignal(vec3 c) { return c; }
vec3 sourceCode(vec3 v) { return v; }
#endif
vec4 renderPixel() {
    vec4 c = readPixel(previous);
    vec3 signal = declaredSignal(c.rgb);
    vec3 p = lutCoordinates(signal, domainMin, domainMax, float(lutSize - 1));
    ivec3 base = ivec3(floor(p));
    vec3 value = vec3(0.0);
    for (int i = 0; i < 8; i++) {
        ivec3 pick = ivec3(i, i >> 1, i >> 2) & ivec3(1);
        vec3 w = mix(1.0 - fract(p), fract(p), vec3(pick));
        value += w.x * w.y * w.z * corner(base + pick);
    }
#ifdef LOOK
    vec3 bounded = clamp(signal, domainMin, domainMax);
    if (lutSpace == 0) {
        value = c.rgb + (value - bounded);
    } else {
        vec3 delta = lutSpace == 1 ? pqNitsExtended(value) - pqNitsExtended(bounded) : hlgNitsExtended(value) - hlgNitsExtended(bounded);
        value = encode709(decode709(c.rgb) + (to709 * delta) / lookWhite);
    }
#else
    value = sourceCode(value);
#endif
    return vec4(mix(c.rgb, value, intensity), c.a);
}
