package app.framewell.render.visual.retime

import androidx.media3.common.GlTextureInfo
import androidx.media3.common.util.GlProgram

internal class MotionInterpolator {
    private val textures = TexturePool()
    private val quad = QuadPass()
    private var motion: GlTextureInfo? = null
    private var sized: SizedLevels? = null

    fun copy(source: GlTextureInfo): GlTextureInfo {
        val target = textures.acquire(source.width, source.height)
        quad.draw(MotionShaders.COPY, target) { setSamplerTexIdUniform("uSource", source.texId, 0) }
        return target
    }

    fun estimate(from: GlTextureInfo, to: GlTextureInfo) {
        var guess: GlTextureInfo? = null
        for (level in levelsFor(from.width, from.height)) {
            val refined = search(from, to, level, guess)
            guess?.let { textures.recycle(it) }
            guess = refined
        }
        motion?.let { textures.recycle(it) }
        motion = guess?.let(::smooth)
    }

    fun interpolate(from: GlTextureInfo, to: GlTextureInfo, mix: Float): GlTextureInfo {
        val field = checkNotNull(motion) { "Motion must be estimated before interpolating" }
        val target = textures.acquire(from.width, from.height)
        quad.draw(MotionShaders.WARP, target) {
            setSamplerTexIdUniform("uFrom", from.texId, 0)
            setSamplerTexIdUniform("uTo", to.texId, 1)
            setSamplerTexIdUniform("uMotion", field.texId, 2)
            setTexel("uFullTexel", from)
            setFloatUniform("uMix", mix)
        }
        return target
    }

    fun recycle(texture: GlTextureInfo) {
        textures.recycle(texture)
    }

    fun reset(inFlight: GlTextureInfo?) {
        textures.recycleAll(inFlight)
        motion = null
    }

    fun release() {
        quad.release()
        textures.release()
        motion = null
    }

    private fun smooth(field: GlTextureInfo): GlTextureInfo {
        val target = textures.acquire(field.width, field.height)
        quad.draw(MotionShaders.MEDIAN, target) {
            setSamplerTexIdUniform("uMotion", field.texId, 0)
            setTexel("uCellTexel", field)
        }
        textures.recycle(field)
        return target
    }

    private fun levelsFor(width: Int, height: Int): List<MotionLevel> {
        val known = sized
        if (known != null && known.width == width && known.height == height) return known.levels
        val levels = motionLevels(width, height)
        sized = SizedLevels(width, height, levels)
        return levels
    }

    private fun search(
        from: GlTextureInfo,
        to: GlTextureInfo,
        level: MotionLevel,
        guess: GlTextureInfo?,
    ): GlTextureInfo {
        val small = luma(from, level)
        val other = luma(to, level)
        val target = textures.acquire(level.cellsWidth, level.cellsHeight)
        quad.draw(MotionShaders.SEARCH, target) {
            setSamplerTexIdUniform("uFrom", small.texId, 0)
            setSamplerTexIdUniform("uTo", other.texId, 1)
            setSamplerTexIdUniform("uGuess", (guess ?: small).texId, 2)
            setTexel("uFullTexel", from)
            setFloatUniform("uStep", level.step)
            setFloatUniform("uUseGuess", if (guess == null) 0f else 1f)
        }
        textures.recycle(small)
        textures.recycle(other)
        return target
    }

    private fun luma(source: GlTextureInfo, level: MotionLevel): GlTextureInfo {
        val target = textures.acquire(level.lumaWidth, level.lumaHeight)
        quad.draw(MotionShaders.LUMA, target) {
            setSamplerTexIdUniform("uSource", source.texId, 0)
            val texelStride = level.divisor / 4f
            setFloatsUniform("uSourceTexel", floatArrayOf(texelStride / source.width, texelStride / source.height))
        }
        return target
    }

    private fun GlProgram.setTexel(name: String, texture: GlTextureInfo) {
        setFloatsUniform(name, floatArrayOf(1f / texture.width, 1f / texture.height))
    }

    private class SizedLevels(val width: Int, val height: Int, val levels: List<MotionLevel>)
}
