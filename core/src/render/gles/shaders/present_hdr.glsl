uniform int hdrTransfer;
vec3 hdrCode(vec4 c) {
    vec3 nits = c.rgb * c.a * workingWhite;
    return hdrTransfer == 1
        ? pqCode(boundHdrMaster(nits, masterPeak, pqPeak))
        : hlgCode(boundHdrMaster(nits, hlgKnee, masterPeak));
}
uint hdrWord(vec4 c) {
    uvec3 rgb = uvec3(round(clamp(hdrCode(c), 0.0, 1.0) * 1023.0));
    return rgb.r | (rgb.g << 10u) | (rgb.b << 20u) | (3u << 30u);
}
vec4 renderPixel() {
    return vec4(hdrCode(readPixel(previous)), 1.0);
}
