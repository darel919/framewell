package app.framewell.render.visual

internal object ClipShaderSource {
    const val VERTEX = """
attribute vec4 aFramePosition;
varying vec2 vTexSamplingCoord;
void main() {
    gl_Position = aFramePosition;
    vTexSamplingCoord = aFramePosition.xy * 0.5 + 0.5;
}
"""

    fun fragment(workingSpace: String): String = """
precision highp float;
uniform highp sampler2D uTexSampler;
uniform highp sampler2D uCurve;
uniform highp sampler2D uLut;
uniform vec2 uInputSize;
uniform float uOutputAspect;
uniform vec2 uPosition;
uniform float uScale;
uniform float uRotation;
uniform vec4 uCrop;
uniform float uOpacity;
uniform float uKeyEnabled;
uniform vec3 uKeyColor;
uniform vec3 uKeyParams;
uniform vec3 uLift;
uniform vec3 uGamma;
uniform vec3 uGain;
uniform float uAutoEnabled;
uniform vec3 uAutoLift;
uniform vec3 uAutoGamma;
uniform vec3 uAutoGain;
uniform float uSaturation;
uniform float uHue;
uniform float uLightness;
uniform float uCurveEnabled;
uniform float uLutMix;
uniform float uOverlay;
uniform float uLutSize;
uniform float uLutColumns;
uniform float uLutWidth;
uniform float uLutHeight;
uniform vec3 uLutDomainMin;
uniform vec3 uLutDomainMax;
uniform float uMaskEnabled;
uniform vec2 uMaskCenter;
uniform vec2 uMaskSize;
uniform float uMaskRotation;
uniform float uMaskFeather;
uniform float uMaskEllipse;
uniform float uMaskInvert;
uniform float uTransitionMode;
uniform float uTransitionProgress;
uniform float uTransitionOutMode;
uniform float uTransitionOutProgress;
uniform float uActive;
uniform float uOpaque;
uniform float uStraightInput;
uniform float uLogEnabled;
uniform float uInputLut;
uniform vec4 uLogCurve;
uniform vec3 uLogToe;
uniform vec3 uLogRed;
uniform vec3 uLogGreen;
uniform vec3 uLogBlue;
varying vec2 vTexSamplingCoord;
$workingSpace
vec3 decodeLog(vec3 code) {
    vec3 curved = exp2((code - uLogCurve.y) / uLogCurve.x) - uLogCurve.z;
    vec3 toe = sqrt(max(code, vec3(0.0)) / uLogToe.x) + uLogToe.y;
    return mix(toe, curved, step(uLogCurve.w, code));
}

vec3 rollOff(vec3 linear) {
    float start = uLogToe.z;
    vec3 excess = max(linear - start, vec3(0.0)) / (1.0 - start);
    vec3 shoulder = start + (1.0 - start) * excess / (1.0 + excess);
    return mix(linear, shoulder, step(start, linear));
}

vec3 rec709Oetf(vec3 linear) {
    vec3 power = 1.099 * pow(linear, vec3(0.45)) - 0.099;
    return mix(4.5 * linear, power, step(0.018, linear));
}

vec3 logToRec709(vec3 code) {
    vec3 camera = decodeLog(code);
    vec3 linear = vec3(dot(uLogRed, camera), dot(uLogGreen, camera), dot(uLogBlue, camera));
    return rec709Oetf(rollOff(max(linear, vec3(0.0))));
}

vec3 suppressSpill(vec3 rgb, vec3 keyColor, float spill) {
    float peak = max(keyColor.r, max(keyColor.g, keyColor.b));
    vec3 mask = step(0.999 * peak, keyColor);
    vec3 others = 1.0 - mask;
    if (dot(others, vec3(1.0)) < 0.5) return rgb;
    float dominant = dot(rgb, mask) / max(dot(mask, vec3(1.0)), 1.0);
    float average = dot(rgb, others) / max(dot(others, vec3(1.0)), 1.0);
    float limited = min(dominant, mix(dominant, average, spill));
    return rgb + mask * (limited - dominant);
}

vec3 liftGammaGain(vec3 c, vec3 lift, vec3 gamma, vec3 gain) {
    vec3 lifted = gain * (c + lift * (1.0 - c));
    return pow(max(lifted, vec3(0.0)), 1.0 / max(gamma, vec3(0.01)));
}

vec3 grade(vec3 c) {
    vec3 corrected = uAutoEnabled > 0.5 ? liftGammaGain(c, uAutoLift, uAutoGamma, uAutoGain) : c;
    vec3 balanced = liftGammaGain(corrected, uLift, uGamma, uGain);
    float luma = dot(balanced, LUMA);
    vec3 saturated = mix(vec3(luma), balanced, uSaturation);
    return hueRotate(saturated, uHue) + uLightness;
}

vec3 applyCurve(vec3 c) {
    return vec3(
        texture2D(uCurve, vec2((c.r * 255.0 + 0.5) / 256.0, 0.5)).r,
        texture2D(uCurve, vec2((c.g * 255.0 + 0.5) / 256.0, 0.5)).g,
        texture2D(uCurve, vec2((c.b * 255.0 + 0.5) / 256.0, 0.5)).b
    );
}

vec3 lutFetch(float r, float g, float b) {
    float n = uLutSize;
    float column = mod(b, uLutColumns);
    float row = floor(b / uLutColumns);
    vec2 texel = vec2(column * n + r + 0.5, row * n + g + 0.5);
    return texture2D(uLut, texel / vec2(uLutWidth, uLutHeight)).rgb;
}

vec3 applyLut(vec3 c) {
    float top = uLutSize - 1.0;
    vec3 p = lutCoordinates(c, uLutDomainMin, uLutDomainMax, top);
    vec3 f = fract(p);
    vec3 lo = floor(p);
    vec3 hi = min(lo + 1.0, vec3(top));
    vec3 c00 = mix(lutFetch(lo.r, lo.g, lo.b), lutFetch(hi.r, lo.g, lo.b), f.r);
    vec3 c10 = mix(lutFetch(lo.r, hi.g, lo.b), lutFetch(hi.r, hi.g, lo.b), f.r);
    vec3 c01 = mix(lutFetch(lo.r, lo.g, hi.b), lutFetch(hi.r, lo.g, hi.b), f.r);
    vec3 c11 = mix(lutFetch(lo.r, hi.g, hi.b), lutFetch(hi.r, hi.g, hi.b), f.r);
    return mix(mix(c00, c10, f.g), mix(c01, c11, f.g), f.b);
}

${GrainShaderSource.FUNCTIONS}
float maskCoverage(vec2 uv, float aspect) {
    vec2 offset = (uv - uMaskCenter) * vec2(aspect, 1.0);
    float ca = cos(uMaskRotation);
    float sa = sin(uMaskRotation);
    vec2 local = vec2(ca * offset.x + sa * offset.y, -sa * offset.x + ca * offset.y);
    vec2 extent = uMaskSize * 0.5 * vec2(aspect, 1.0);
    vec2 scaled = abs(local) / extent;
    float shape = mix(max(scaled.x, scaled.y), length(scaled), uMaskEllipse);
    float band = max(uMaskFeather, 0.0001) * 0.5;
    float coverage = 1.0 - smoothstep(1.0 - band, 1.0 + band, shape);
    return mix(coverage, 1.0 - coverage, uMaskInvert);
}

float isMode(float edgeMode, float mode) {
    return clamp(1.0 - abs(edgeMode - mode), 0.0, 1.0);
}

void applyEdge(float edgeMode, float progress, inout vec3 color, inout float alpha) {
    color *= mix(1.0, progress, isMode(edgeMode, 1.0));
    alpha *= mix(1.0, progress, isMode(edgeMode, 2.0));
    alpha *= mix(1.0, step(vTexSamplingCoord.x, progress), isMode(edgeMode, 3.0));
}

void main() {
    vec2 ndc = vTexSamplingCoord * 2.0 - 1.0;
    vec2 point = vec2(ndc.x * uOutputAspect, ndc.y);
    vec2 center = vec2(uPosition.x * uOutputAspect, uPosition.y);
    vec2 offset = point - center;
    float ca = cos(uRotation);
    float sa = sin(uRotation);
    vec2 local = vec2(ca * offset.x + sa * offset.y, -sa * offset.x + ca * offset.y) / uScale;
    float inputAspect = uInputSize.x / uInputSize.y;
    vec2 halfSize = inputAspect > uOutputAspect
        ? vec2(uOutputAspect, uOutputAspect / inputAspect)
        : vec2(inputAspect, 1.0);
    vec2 uv = local / (2.0 * halfSize) + 0.5;
    vec2 cropLo = vec2(uCrop.x, uCrop.z);
    vec2 cropHi = vec2(1.0 - uCrop.y, 1.0 - uCrop.w);
    vec2 inside = step(cropLo, uv) * step(uv, cropHi);

    vec4 texel = texture2D(uTexSampler, clamp(uv, 0.0, 1.0));
    vec3 unpremultiplied = texel.a > 0.0 ? texel.rgb / texel.a : vec3(0.0);
    vec3 source = toWorking(mix(unpremultiplied, texel.rgb, uStraightInput));
    if (uLogEnabled > 0.5) source = logToRec709(source);
    if (uInputLut > 0.5) source = lutConvert(applyLut(lutDomain(source)));
    vec3 rgb = source;
    float alpha = texel.a * inside.x * inside.y;

    vec3 keyColor = keyWorking(uKeyColor);
    float keyDistance = distance(chromaOf(rgb), chromaOf(keyColor));
    float keyAlpha = clamp((keyDistance - uKeyParams.x) / max(uKeyParams.y, 0.0001), 0.0, 1.0);
    alpha *= mix(1.0, keyAlpha, uKeyEnabled);
    rgb = mix(rgb, suppressSpill(rgb, keyColor, uKeyParams.z), uKeyEnabled);

    vec3 ungraded = clamp(rgb, 0.0, 1.0);
    vec3 graded = clamp(grade(ungraded), 0.0, 1.0);
    graded = mix(graded, applyCurve(graded), uCurveEnabled);
    if (uLutMix > 0.0) {
        vec3 lutInput = lutDomain(graded);
        graded = mix(graded, lutResult(graded, lutInput, applyLut(lutInput)), uLutMix);
    }
    float gradeCoverage = 1.0;
    if (uMaskEnabled > 0.5) gradeCoverage = maskCoverage(uv, inputAspect);
    vec3 c = restoreHighlights(rgb, mix(ungraded, graded, gradeCoverage));
    if (uGrainStrength > 0.0) c = applyGrain(c);
    c = mix(source, c, mix(1.0, uOpacity, uOverlay));
    c *= step(0.00001, texel.a);

    applyEdge(uTransitionMode, clamp(uTransitionProgress, 0.0, 1.0), c, alpha);
    applyEdge(uTransitionOutMode, clamp(uTransitionOutProgress, 0.0, 1.0), c, alpha);
    alpha *= mix(uOpacity, 1.0, uOverlay);

    vec4 processed = vec4(fromWorking(c), alpha);
    vec4 original = vec4(fromWorking(source), texel.a);
    vec4 result = mix(original, processed, uActive);
    gl_FragColor = mix(result, vec4(result.rgb * result.a, 1.0), uOpaque);
}
"""
}
