uniform int mode;
uniform float blendWhite;
uniform bool adjustment;
vec3 blend(vec3 b, vec3 s) {
    if (mode == 1) return min(b + s, vec3(blendWhite));
    if (mode == 2) return b * s / blendWhite;
    if (mode == 3) return b + s - b * s / blendWhite;
    if (mode == 4) {
        vec3 lifted = 2.0 * b - blendWhite;
        return mix(2.0 * b * s / blendWhite, s + lifted - s * lifted / blendWhite,
            greaterThan(b, vec3(0.5 * blendWhite)));
    }
    return s;
}
vec4 renderPixel() {
    vec4 b = readPixel(referenceImage);
    vec4 s = readPixel(previous);
    if (adjustment) {
        if (b.a <= 0.0) return vec4(0.0);
        return vec4(mix(b.rgb, s.rgb, clamp(s.a, 0.0, 1.0)), b.a);
    }
    float kept = b.a * (1.0 - s.a);
    float alpha = s.a + kept;
    if (alpha <= 0.0) return vec4(0.0);
    vec3 mixed = mix(s.rgb, blend(b.rgb, s.rgb), b.a);
    return vec4((s.a * mixed + kept * b.rgb) / alpha, alpha);
}
