package app.framewell.render.visual

internal object GrainShaderSource {
    const val FUNCTIONS = """
uniform sampler2D uGrain;
uniform float uGrainStrength;
uniform float uGrainPixelsPerTexel;
uniform float uGrainChroma;
uniform vec3 uGrainRed;
uniform vec3 uGrainGreen;
uniform vec3 uGrainBlue;
const float GRAIN_TILE = ${GrainAtlas.TILE}.0;
const float GRAIN_LEVEL_STEPS = ${GrainAtlas.LEVELS - 1}.0;
const float GRAIN_BAND_ROWS = ${GrainAtlas.BAND_ROWS}.0;
const float GRAIN_ATLAS_ROWS = ${GrainAtlas.ATLAS_ROWS}.0;

float grainBand(vec2 tile, float band, vec3 dye) {
    vec2 coord = vec2(tile.x, band * GRAIN_BAND_ROWS + 1.0 + tile.y) / vec2(GRAIN_TILE, GRAIN_ATLAS_ROWS);
    float encoded = dot(texture2D(uGrain, coord).rgb, dye);
    return (encoded * 255.0 - 128.0) / 127.0;
}

float grainDye(vec2 pixel, vec3 layer, float density, vec3 dye) {
    vec2 tile = mod(pixel * (1.0 - 2.0 * layer.z) + layer.xy, GRAIN_TILE);
    float position = clamp(density, 0.0, 1.0) * GRAIN_LEVEL_STEPS;
    float low = min(floor(position), GRAIN_LEVEL_STEPS - 1.0);
    return mix(grainBand(tile, low, dye), grainBand(tile, low + 1.0, dye), position - low);
}

vec3 applyGrain(vec3 c) {
    vec2 pixel = gl_FragCoord.xy / uGrainPixelsPerTexel;
    vec3 layers = vec3(
        grainDye(pixel, uGrainRed, c.r, vec3(1.0, 0.0, 0.0)),
        grainDye(pixel, uGrainGreen, c.g, vec3(0.0, 1.0, 0.0)),
        grainDye(pixel, uGrainBlue, c.b, vec3(0.0, 0.0, 1.0)));
    float monochrome = (layers.r + layers.g + layers.b) * inversesqrt(3.0);
    float blend = uGrainChroma;
    vec3 field = mix(vec3(monochrome), layers, blend) * inversesqrt(pow(1.0 - blend, 2.0) + blend * blend);
    vec3 bounded = clamp(c, 0.0, 1.0);
    vec3 grained = clamp(bounded + uGrainStrength * 4.0 * bounded * (1.0 - bounded) * field, 0.0, 1.0);
    return grained + (c - bounded);
}
"""
}
