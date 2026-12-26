uniform vec2 extent;
uniform vec2 offset;
uniform vec2 rotation;
uniform float scale;
vec2 sourceUv() {
    float aspect = resolution.x / resolution.y;
    vec2 point = (gl_FragCoord.xy / resolution * 2.0 - 1.0 - offset) * vec2(aspect, 1.0);
    vec2 local = vec2(dot(rotation, point), dot(vec2(-rotation.y, rotation.x), point));
    return (local / scale) / (2.0 * extent * vec2(aspect, 1.0)) + 0.5;
}
