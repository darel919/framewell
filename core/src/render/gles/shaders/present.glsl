uniform int masterDomain;
vec4 presentPixel(vec4 c) {
    vec3 rgb = c.rgb * c.a;
    if (masterDomain == 0) return vec4(rgb, 1.0);
    if (masterDomain == 1) return vec4(encode709(to709 * rgb * (workingWhite / sdrWhite)), 1.0);
    vec3 nits = rgb * workingWhite;
    if (masterDomain == 2) nits = pqNits(pqCode(boundHdrMaster(nits, masterPeak, pqPeak)));
    if (masterDomain == 3) nits = hlgNits(hlgCode(boundHdrMaster(nits, hlgKnee, masterPeak)));
    return vec4(encode709(hdrToLinear709(nits, v2Knee)), 1.0);
}
