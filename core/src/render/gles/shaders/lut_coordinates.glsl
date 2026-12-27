vec3 lutCoordinates(vec3 signal, vec3 lower, vec3 upper, float top) {
    return clamp((signal - lower) / (upper - lower), 0.0, 1.0) * top;
}
