vec3 grade(vec3 c) {
    vec3 corrected = uAutoEnabled > 0.5 ? balance(c, uAutoLift, uAutoGamma, uAutoGain) : c;
    vec3 balanced = balance(corrected, uLift, uGamma, uGain);
    vec3 saturated = saturateRec709V1(balanced, uSaturation);
    return hueRotateRec709V1(saturated, vec2(cos(uHue), sin(uHue))) + uLightness;
}

float curveChannel(float c) {
    float bounded = clamp(c, 0.0, 1.0);
    float position = bounded * 255.0;
    float lo = floor(position);
    float hi = min(lo + 1.0, 255.0);
    float a = texture2D(uCurve, vec2((lo + 0.5) / 256.0, 0.5)).r;
    float b = texture2D(uCurve, vec2((hi + 0.5) / 256.0, 0.5)).r;
    return mix(a, b, fract(position)) + (c - bounded);
}

vec3 applyCurve(vec3 c) {
    return vec3(curveChannel(c.r), curveChannel(c.g), curveChannel(c.b));
}
