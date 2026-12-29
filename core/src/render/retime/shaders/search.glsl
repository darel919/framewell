precision highp float;
uniform sampler2D uFrom;
uniform sampler2D uTo;
uniform sampler2D uGuess;
uniform vec2 uFullTexel;
uniform float uStep;
uniform float uUseGuess;
varying vec2 vTexSamplingCoord;
const float MAX_MOTION = 64.0;
vec2 guess() {
    if (uUseGuess < 0.5) return vec2(0.0);
    return (texture2D(uGuess, vTexSamplingCoord).rg - 0.5) * 2.0 * MAX_MOTION;
}
float cost(vec2 motion) {
    float total = 0.0;
    for (int y = -2; y <= 2; y++) {
        for (int x = -2; x <= 2; x++) {
            vec2 at = vTexSamplingCoord + vec2(float(x), float(y)) * uStep * uFullTexel;
            vec2 half_ = 0.5 * motion * uFullTexel;
            total += abs(texture2D(uFrom, at - half_).r - texture2D(uTo, at + half_).r);
        }
    }
    return total;
}
void main() {
    vec2 start = guess();
    vec2 best = start;
    float bestCost = cost(start);
    for (int y = -2; y <= 2; y++) {
        for (int x = -2; x <= 2; x++) {
            vec2 candidate = clamp(start + vec2(float(x), float(y)) * uStep, -MAX_MOTION, MAX_MOTION);
            float value = cost(candidate) + 0.002 * length(candidate - start);
            if (value < bestCost) {
                bestCost = value;
                best = candidate;
            }
        }
    }
    float stillCost = cost(vec2(0.0));
    if (stillCost <= bestCost + 0.02) best = vec2(0.0);
    gl_FragColor = vec4(best / (2.0 * MAX_MOTION) + 0.5, 0.0, 1.0);
}
