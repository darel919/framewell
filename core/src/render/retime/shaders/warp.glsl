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
