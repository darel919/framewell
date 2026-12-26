uniform float intensity;
uniform vec3 domainMin, domainMax;
#ifdef LOOK
uniform int lutSpace;
uniform bool hdrMaster;
#endif
vec3 corner(ivec3 p, int size) {
    p = min(p, ivec3(size - 1));
    return texelFetch(asset, ivec2(p.x, p.z * size + p.y), 0).rgb;
}
vec4 renderPixel() {
    vec4 c = readPixel(previous);
    int size = textureSize(asset, 0).x;
    vec3 signal = c.rgb;
#ifdef LOOK
    float white = hdrMaster ? diffuseWhite : sdrWhite;
    if (lutSpace != 0) {
        vec3 nits = decode709(signal) * white;
        signal = lutSpace == 1 ? pqCode(nits) : hlgCode(nits);
    }
#endif
    vec3 p = clamp((signal - domainMin) / max(domainMax - domainMin, vec3(1e-6)), 0.0, 1.0) * float(size - 1);
    ivec3 base = ivec3(floor(p));
    vec3 value = vec3(0.0);
    for (int i = 0; i < 8; i++) {
        ivec3 pick = ivec3(i, i >> 1, i >> 2) & ivec3(1);
        vec3 w = mix(1.0 - fract(p), fract(p), vec3(pick));
        value += w.x * w.y * w.z * corner(base + pick, size);
    }
#ifdef LOOK
    if (lutSpace != 0) {
        vec3 nits = lutSpace == 1 ? pqNits(value) : hlgNits(value);
        value = encode709(nits / white);
    }
#endif
    return vec4(mix(c.rgb, value, intensity), c.a);
}
