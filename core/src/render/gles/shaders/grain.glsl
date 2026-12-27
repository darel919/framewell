uniform vec3 offsets[3], params;
float band(ivec2 p, int level, int dye, int tile) {
    return (texelFetch(asset, p + ivec2(0, level * tile), 0)[dye] * 255.0 - 128.0) / 127.0;
}
float field(float density, int dye) {
    ivec2 size = textureSize(asset, 0);
    int steps = size.y / size.x - 1;
    vec3 shift = offsets[dye];
    vec2 point = coordinate().xy / params.y * (1.0 - 2.0 * shift.z) + shift.xy;
    ivec2 p = min(ivec2(mod(point, float(size.x))), ivec2(size.x - 1));
    float pos = clamp(density, 0.0, 1.0) * float(steps);
    int low = min(int(pos), steps - 1);
    return mix(band(p, low, dye, size.x), band(p, low + 1, dye, size.x), pos - float(low));
}
vec4 renderPixel() {
    vec4 c = readPixel(previous);
    vec3 fields = vec3(field(c.r, 0), field(c.g, 1), field(c.b, 2));
    float mono = dot(fields, vec3(1.0)) / sqrt(3.0);
    vec3 noise = mix(vec3(mono), fields, params.z) / length(vec2(1.0 - params.z, params.z));
    vec3 bounded = clamp(c.rgb, 0.0, 1.0);
    vec3 grained = clamp(bounded + params.x * 4.0 * bounded * (1.0 - bounded) * noise, 0.0, 1.0);
    return vec4(grained + (c.rgb - bounded), c.a);
}
