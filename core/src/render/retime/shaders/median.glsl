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
