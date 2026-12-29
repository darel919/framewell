uniform vec3 autoLift, autoGamma, autoGain;
uniform vec3 lift, gammaValue, gain;
uniform vec2 hue;
uniform float saturation, lightness;
vec4 renderPixel() {
    vec4 pixel = readPixel(previous);
    vec3 c = balance(pixel.rgb, autoLift, autoGamma, autoGain);
    c = balance(c, lift, gammaValue, gain);
    c = saturateRec709V1(c, saturation);
    vec3 turned = hueRotateRec709V1(c, hue);
    return vec4(turned + lightness, pixel.a);
}
