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
