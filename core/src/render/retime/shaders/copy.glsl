precision highp float;
uniform sampler2D uSource;
varying vec2 vTexSamplingCoord;
void main() {
    gl_FragColor = texture2D(uSource, vTexSamplingCoord);
}
