vec3 balance(vec3 c, vec3 l, vec3 g, vec3 a) {
    vec3 lifted = a * (c + l * (1.0 - c));
    return sign(lifted) * pow(abs(lifted), 1.0 / max(g, vec3(0.01)));
}
vec3 gradeSaturation(vec3 c, vec3 weights, float amount) {
    float luma = dot(c, weights);
    return luma + (c - luma) * amount;
}
