uniform vec3 autoLift, autoGamma, autoGain;
uniform vec3 lift, gammaValue, gain;
uniform vec2 hue;
uniform float saturation, lightness;
vec3 balance(vec3 c, vec3 l, vec3 g, vec3 a) {
    vec3 lifted = a * (c + l * (1.0 - c));
    return pow(max(lifted, vec3(0.0)), 1.0 / max(g, vec3(0.01)));
}
vec3 saturateRec601V1(vec3 c, float amount) {
    vec3 lumaWeights = vec3(0.299, 0.587, 0.114);
    float luma = dot(c, lumaWeights);
    return luma + (c - luma) * amount;
}
vec3 hueRotateRec601V1(vec3 c, vec2 hueValue) {
    if (hueValue == vec2(1.0, 0.0)) return c;
    vec3 weights = vec3(0.299, 0.587, 0.114);
    float i = dot(c, vec3(0.596, -0.274, -0.322));
    float q = dot(c, vec3(0.211, -0.523, 0.312));
    vec3 turned = dot(c, weights) + vec3(0.956, -0.272, -1.106) * (hueValue.x * i - hueValue.y * q)
        + vec3(0.621, -0.647, 1.703) * (hueValue.y * i + hueValue.x * q);
    return turned;
}
vec4 renderPixel() {
    vec4 pixel = readPixel(previous);
    vec3 c = balance(clamp(pixel.rgb, 0.0, 1.0), autoLift, autoGamma, autoGain);
    c = balance(c, lift, gammaValue, gain);
    c = saturateRec601V1(c, saturation);
    vec3 turned = hueRotateRec601V1(c, hue);
    return vec4(clamp(turned + lightness, 0.0, 1.0), pixel.a);
}
