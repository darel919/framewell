package app.framewell.render.visual.retime

import androidx.media3.common.GlTextureInfo
import androidx.media3.common.util.GlProgram

private val PYRAMID_DIVISORS = intArrayOf(16, 8, 4, 4)
private val SEARCH_STEPS = floatArrayOf(16f, 6f, 3f, 1f)
private const val FLOW_BLOCK = 2

internal class MotionInterpolator {
    private val textures = TexturePool()
    private val quad = QuadPass()
    private var motion: GlTextureInfo? = null

    fun copy(source: GlTextureInfo): GlTextureInfo {
        val target = textures.acquire(source.width, source.height)
        quad.draw(MotionShaders.COPY, target) { setSamplerTexIdUniform("uSource", source.texId, 0) }
        return target
    }

    fun estimate(from: GlTextureInfo, to: GlTextureInfo) {
        var guess: GlTextureInfo? = null
        PYRAMID_DIVISORS.forEachIndexed { level, divisor ->
            val refined = search(from, to, divisor, SEARCH_STEPS[level], guess)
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

    fun reset() {
        textures.recycleAll()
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

    private fun search(
        from: GlTextureInfo,
        to: GlTextureInfo,
        divisor: Int,
        step: Float,
        guess: GlTextureInfo?,
    ): GlTextureInfo {
        val small = luma(from, divisor)
        val other = luma(to, divisor)
        val target = textures.acquire(cells(from.width, divisor), cells(from.height, divisor))
        quad.draw(MotionShaders.SEARCH, target) {
            setSamplerTexIdUniform("uFrom", small.texId, 0)
            setSamplerTexIdUniform("uTo", other.texId, 1)
            setSamplerTexIdUniform("uGuess", (guess ?: small).texId, 2)
            setTexel("uFullTexel", from)
            setFloatUniform("uStep", step)
            setFloatUniform("uUseGuess", if (guess == null) 0f else 1f)
        }
        textures.recycle(small)
        textures.recycle(other)
        return target
    }

    private fun luma(source: GlTextureInfo, divisor: Int): GlTextureInfo {
        val target = textures.acquire((source.width / divisor).coerceAtLeast(1), (source.height / divisor).coerceAtLeast(1))
        quad.draw(MotionShaders.LUMA, target) {
            setSamplerTexIdUniform("uSource", source.texId, 0)
            setFloatsUniform("uSourceTexel", floatArrayOf(divisor / 4f / source.width, divisor / 4f / source.height))
        }
        return target
    }

    private fun cells(size: Int, divisor: Int): Int = (size / (divisor * FLOW_BLOCK)).coerceAtLeast(1)

    private fun GlProgram.setTexel(name: String, texture: GlTextureInfo) {
        setFloatsUniform(name, floatArrayOf(1f / texture.width, 1f / texture.height))
    }
}
