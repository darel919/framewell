uniform vec3 keyColor, keyParams;
vec2 chroma(vec3 c) {
    return vec2(dot(c, vec3(-0.169, -0.331, 0.5)), dot(c, vec3(0.5, -0.419, -0.081)));
}
vec4 renderPixel() {
    vec4 c = readPixel(previous);
    float d = distance(chroma(c.rgb), chroma(keyColor));
    c.a *= clamp((d - keyParams.x) / max(keyParams.y, 0.0001), 0.0, 1.0);
    float peak = max(keyColor.r, max(keyColor.g, keyColor.b));
    vec3 mask = step(vec3(0.999 * peak), keyColor);
    float count = dot(mask, vec3(1.0));
    if (count < 3.0) {
        float dominant = dot(c.rgb, mask) / max(count, 1.0);
        float average = dot(c.rgb, 1.0 - mask) / (3.0 - count);
        c.rgb += mask * min(0.0, keyParams.z * (average - dominant));
    }
    return c;
}
