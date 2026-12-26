uniform int mode;
vec3 blend(vec3 b, vec3 s) {
    if (mode == 1) return min(b + s, vec3(1.0));
    if (mode == 2) return b * s;
    if (mode == 3) return b + s - b * s;
    if (mode == 4) {
        vec3 lifted = 2.0 * b - 1.0;
        return mix(2.0 * b * s, s + lifted - s * lifted, greaterThan(b, vec3(0.5)));
    }
    return s;
}
vec4 renderPixel() {
    vec4 b = readPixel(referenceImage);
    vec4 s = readPixel(previous);
    float kept = b.a * (1.0 - s.a);
    float alpha = s.a + kept;
    if (alpha <= 0.0) return vec4(0.0);
    vec3 mixed = mix(s.rgb, blend(b.rgb, s.rgb), b.a);
    return vec4((s.a * mixed + kept * b.rgb) / alpha, alpha);
}
