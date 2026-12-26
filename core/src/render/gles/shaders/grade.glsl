uniform vec3 autoLift, autoGamma, autoGain;
uniform vec3 lift, gammaValue, gain;
uniform vec2 hue;
uniform float saturation, lightness;
vec3 balance(vec3 c, vec3 l, vec3 g, vec3 a) {
    vec3 lifted = a * (c + l * (1.0 - c));
    return pow(max(lifted, vec3(0.0)), 1.0 / max(g, vec3(0.01)));
}
vec4 renderPixel() {
    vec4 pixel = readPixel(previous);
    vec3 c = balance(clamp(pixel.rgb, 0.0, 1.0), autoLift, autoGamma, autoGain);
    c = balance(c, lift, gammaValue, gain);
    vec3 weights = vec3(0.299, 0.587, 0.114);
    float luma = dot(c, weights);
    c = luma + (c - luma) * saturation;
    float i = dot(c, vec3(0.596, -0.274, -0.322));
    float q = dot(c, vec3(0.211, -0.523, 0.312));
    vec3 turned = dot(c, weights) + vec3(0.956, -0.272, -1.106) * (hue.x * i - hue.y * q)
        + vec3(0.621, -0.647, 1.703) * (hue.y * i + hue.x * q);
    return vec4(clamp(turned + lightness, 0.0, 1.0), pixel.a);
}
