uniform vec2 incoming, outgoing;
vec4 applyEdge(vec4 c, vec2 edge) {
    if (edge.x == 1.0) c.rgb *= edge.y;
    if (edge.x == 2.0) c.a *= edge.y;
    if (edge.x == 3.0 && gl_FragCoord.x / resolution.x > edge.y) c.a = 0.0;
    return c;
}
vec4 renderPixel() {
    return applyEdge(applyEdge(readPixel(previous), incoming), outgoing);
}
