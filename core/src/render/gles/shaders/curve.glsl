float curve(float x) {
    float position = clamp(x, 0.0, 1.0) * 255.0;
    int lower = int(position);
    float a = texelFetch(asset, ivec2(lower, 0), 0).r;
    float b = texelFetch(asset, ivec2(min(lower + 1, 255), 0), 0).r;
    return mix(a, b, fract(position)) + (x - clamp(x, 0.0, 1.0));
}
vec4 renderPixel() {
    vec4 c = readPixel(previous);
    return vec4(curve(c.r), curve(c.g), curve(c.b), c.a);
}
