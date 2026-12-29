uniform vec4 transfer;
uniform vec3 thresholds;
uniform vec3 row0, row1, row2;
float decodeLog(float code) {
    if (code >= thresholds.y) return exp2((code - thresholds.x) / transfer.w) - transfer.z;
    return sqrt(max(code, 0.0) / transfer.y) + transfer.x;
}
float encode709(float x) {
    float shoulder = thresholds.z;
    if (x > shoulder) {
        float excess = (x - shoulder) / (1.0 - shoulder);
        x = shoulder + (1.0 - shoulder) * excess / (1.0 + excess);
    }
    return x < 0.018 ? 4.5 * max(x, 0.0) : 1.099 * pow(x, 0.45) - 0.099;
}
vec4 renderPixel() {
    vec4 p = readPixel(previous);
    vec3 c = vec3(decodeLog(p.r), decodeLog(p.g), decodeLog(p.b));
    return vec4(encode709(dot(c, row0)), encode709(dot(c, row1)), encode709(dot(c, row2)), p.a);
}
