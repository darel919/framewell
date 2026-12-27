uniform vec4 imageRegion;
uniform vec3 imageSizeRotation;
uniform vec4 yuvR, yuvG, yuvB;
vec4 sampleSurface(ivec2 p, ivec2 requested) {
    ivec4 region = ivec4(imageRegion);
    ivec2 size = region.zw;
    int rotation = int(imageSizeRotation.z);
    ivec2 oriented = rotation == 90 || rotation == 270 ? size.yx : size;
    p = p * oriented / requested;
    if (rotation == 90) p = ivec2(p.y, size.y - 1 - p.x);
    else if (rotation == 180) p = size - 1 - p;
    else if (rotation == 270) p = ivec2(size.x - 1 - p.y, p.x);
    vec2 uv = (vec2(p + region.xy) + 0.5) / imageSizeRotation.xy;
    vec4 codes = vec4(textureLod(asset, uv, 0.0).gbr, 1.0);
    return vec4(dot(yuvR, codes), dot(yuvG, codes), dot(yuvB, codes), 1.0);
}
