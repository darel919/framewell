uniform vec3 autoLift, autoGamma, autoGain;
uniform vec3 lift, gammaValue, gain;
uniform vec2 hue;
uniform float saturation, lightness;
vec3 balance(vec3 c, vec3 l, vec3 g, vec3 a) {
    vec3 lifted = a * (c + l * (1.0 - c));
    return pow(max(lifted, vec3(0.0)), 1.0 / max(g, vec3(0.01)));
}
const vec3 CREATIVE_LUMA_709 = vec3(0.2126, 0.7152, 0.0722);
vec3 saturateRec709V1(vec3 c, float amount) {
    float luma = dot(c, CREATIVE_LUMA_709);
    return luma + (c - luma) * amount;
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
vec4 renderPixel() {
    vec4 pixel = readPixel(previous);
    vec3 c = balance(clamp(pixel.rgb, 0.0, 1.0), autoLift, autoGamma, autoGain);
    c = balance(c, lift, gammaValue, gain);
    c = saturateRec709V1(c, saturation);
    vec3 turned = hueRotateRec709V1(c, hue);
    return vec4(clamp(turned + lightness, 0.0, 1.0), pixel.a);
}
