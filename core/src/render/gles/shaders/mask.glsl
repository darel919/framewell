uniform vec2 center, maskSize, turn;
uniform float aspect, feather;
uniform bool ellipse, inverted;
vec4 renderPixel() {
    vec2 p = (sourceUv() - center) * vec2(aspect, 1.0);
    vec2 local = vec2(dot(p, turn), dot(p, vec2(-turn.y, turn.x)));
    vec2 d = abs(local) / (maskSize * 0.5 * vec2(aspect, 1.0));
    float shape = ellipse ? length(d) : max(d.x, d.y);
    float band = max(feather, 0.0001) * 0.5;
    float outside = smoothstep(1.0 - band, 1.0 + band, shape);
    vec4 c = readPixel(previous);
    vec3 raw = clamp(readPixel(referenceImage).rgb, 0.0, 1.0);
    return vec4(mix(raw, c.rgb, inverted ? outside : 1.0 - outside), c.a);
}
