uniform float intensity;
uniform vec3 domainMin, domainMax;
uniform int lutSize;
uniform int lutColumns;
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
    ivec2 tile = ivec2(p.z % lutColumns, p.z / lutColumns);
    return texelFetch(asset, tile * lutSize + p.xy, 0).rgb;
}
#if defined(LOOK) || defined(CONVERSION)
vec3 declaredSignal(vec3 c) {
    if (lutSpace == 0 || SOURCE_CODE > 2) return c;
    vec3 nits;
    if (SOURCE_CODE == 1) {
        nits = pqNitsExtended(c);
    } else if (SOURCE_CODE == 2) {
        nits = hlgNitsExtended(c);
    } else {
        nits = to2020 * (decode709(c) * lookWhite);
    }
    return lutSpace == 1 ? pqCodeExtended(nits) : hlgCodeExtended(nits);
}
vec3 sourceCode(vec3 v) {
    if (lutSpace == 0 || SOURCE_CODE > 2) return v;
    vec3 nits = lutSpace == 1 ? pqNitsExtended(v) : hlgNitsExtended(v);
    if (SOURCE_CODE == 1) return pqCodeExtended(nits);
    if (SOURCE_CODE == 2) return hlgCodeExtended(nits);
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
