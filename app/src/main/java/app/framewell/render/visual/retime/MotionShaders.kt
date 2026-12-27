package app.framewell.render.visual.retime

internal const val MAX_MOTION_PIXELS = 64f

internal object MotionShaders {
    const val COPY = """
precision highp float;
uniform sampler2D uSource;
varying vec2 vTexSamplingCoord;
void main() {
    gl_FragColor = texture2D(uSource, vTexSamplingCoord);
}
"""

    const val LUMA = """
precision highp float;
uniform sampler2D uSource;
uniform vec2 uSourceTexel;
varying vec2 vTexSamplingCoord;
float luma(vec2 offset) {
    return dot(texture2D(uSource, vTexSamplingCoord + offset * uSourceTexel).rgb, vec3(0.2126, 0.7152, 0.0722));
}
void main() {
    float value = 0.25 * (luma(vec2(-1.0, -1.0)) + luma(vec2(1.0, -1.0)) + luma(vec2(-1.0, 1.0)) + luma(vec2(1.0, 1.0)));
    gl_FragColor = vec4(value, value, value, 1.0);
}
"""

    const val SEARCH = """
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
"""

    const val MEDIAN = """
precision highp float;
uniform sampler2D uMotion;
uniform vec2 uCellTexel;
varying vec2 vTexSamplingCoord;
void order(inout vec2 a, inout vec2 b) {
    vec2 low = min(a, b);
    b = max(a, b);
    a = low;
}
void main() {
    vec2 v[9];
    for (int y = 0; y < 3; y++) {
        for (int x = 0; x < 3; x++) {
            v[y * 3 + x] = texture2D(uMotion, vTexSamplingCoord + vec2(float(x - 1), float(y - 1)) * uCellTexel).rg;
        }
    }
    order(v[1], v[2]); order(v[4], v[5]); order(v[7], v[8]);
    order(v[0], v[1]); order(v[3], v[4]); order(v[6], v[7]);
    order(v[1], v[2]); order(v[4], v[5]); order(v[7], v[8]);
    order(v[0], v[3]); order(v[5], v[8]); order(v[4], v[7]);
    order(v[3], v[6]); order(v[1], v[4]); order(v[2], v[5]);
    order(v[4], v[7]); order(v[4], v[2]); order(v[6], v[4]);
    order(v[4], v[2]);
    gl_FragColor = vec4(v[4], 0.0, 1.0);
}
"""

    const val WARP = """
precision highp float;
uniform sampler2D uFrom;
uniform sampler2D uTo;
uniform sampler2D uMotion;
uniform vec2 uFullTexel;
uniform float uMix;
varying vec2 vTexSamplingCoord;
const float MAX_MOTION = 64.0;
void main() {
    vec2 motion = (texture2D(uMotion, vTexSamplingCoord).rg - 0.5) * 2.0 * MAX_MOTION * uFullTexel;
    vec4 before = texture2D(uFrom, vTexSamplingCoord - uMix * motion);
    vec4 after = texture2D(uTo, vTexSamplingCoord + (1.0 - uMix) * motion);
    vec4 moved = mix(before, after, uMix);
    vec4 plain = mix(texture2D(uFrom, vTexSamplingCoord), texture2D(uTo, vTexSamplingCoord), uMix);
    float mismatch = dot(abs(before.rgb - after.rgb), vec3(0.3333));
    gl_FragColor = mix(moved, plain, smoothstep(0.15, 0.4, mismatch));
}
"""
}
