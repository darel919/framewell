const vec3 CREATIVE_LUMA_709 = vec3(0.2126, 0.7152, 0.0722);
vec3 saturateRec709V1(vec3 c, float amount) {
    return gradeSaturation(c, CREATIVE_LUMA_709, amount);
}
vec3 hueRotateRec709V1(vec3 c, vec2 hueValue) {
    if (hueValue == vec2(1.0, 0.0)) return c;
    float luma = dot(c, CREATIVE_LUMA_709);
    float pb = (c.b - luma) / 1.8556;
    float pr = (c.r - luma) / 1.5748;
    float turnedPb = hueValue.x * pb + hueValue.y * pr;
    float turnedPr = hueValue.x * pr - hueValue.y * pb;
    return vec3(luma + 1.5748 * turnedPr, luma - 0.18732427 * turnedPb - 0.46812427 * turnedPr,
        luma + 1.8556 * turnedPb);
}
