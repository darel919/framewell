uniform int contributor;
uniform bool hdrMaster;
uniform vec2 preMapping;
uniform float graphicsWhiteScale;
vec3 creativeLight(vec3 c) {
    if (contributor == 3) return to709 * c / graphicsWhiteScale;
    if (contributor == 4) return p3To709 * decodeSrgb(c);
    if (contributor == 5) return decodeSrgb(c);
    if (contributor == 0) return decode709(clamp(c, 0.0, 1.0));
    vec3 nits = (contributor == 1 ? pqNits(c) : hlgNits(c)) * preMapping.x;
    if (hdrMaster) return to709 * (nits / diffuseWhite);
    return hdrToLinear709(nits, preMapping.y);
}
