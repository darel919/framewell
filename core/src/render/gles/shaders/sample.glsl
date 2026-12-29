uniform vec4 crop;
uniform bool adjustment, nativeRgba;
uniform vec2 sourceSize;
vec4 sampleAt(ivec2 p) {
    p = clamp(p, ivec2(0), ivec2(sourceSize) - 1);
    vec4 c = adjustment ? previousAt(p) : texelFetch(asset, p, 0);
    if (!adjustment && !nativeRgba) c = c.bgra;
    return vec4(c.rgb * c.a, c.a);
}
vec4 renderPixel() {
    vec2 point = sourceUv();
    if (any(lessThan(point, crop.xy)) || any(greaterThan(point, crop.zw))) return vec4(0.0);
    if (!adjustment) point.y = 1.0 - point.y;
    vec2 p = point * sourceSize - 0.5;
    ivec2 base = ivec2(floor(p));
    vec2 f = fract(p);
    vec4 lo = mix(sampleAt(base), sampleAt(base + ivec2(1, 0)), f.x);
    vec4 hi = mix(sampleAt(base + ivec2(0, 1)), sampleAt(base + ivec2(1, 1)), f.x);
    vec4 c = mix(lo, hi, f.y);
    vec4 sampled = c.a > 0.0 ? vec4(c.rgb / c.a, c.a) : vec4(0.0);
    if (adjustment) sampled.a = 1.0;
    return sampled;
}
