package app.framewell.render.visual.retime

import android.opengl.GLES20
import androidx.media3.common.GlTextureInfo
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import app.framewell.render.visual.ClipShaderSource

internal class BlendPass {
    private var program: GlProgram? = null
    private val idle = ArrayDeque<GlTextureInfo>()
    private val owned = ArrayList<GlTextureInfo>()

    fun copy(source: GlTextureInfo): GlTextureInfo {
        val target = acquire(source.width, source.height)
        blend(source, source, 0f, target)
        return target
    }

    fun acquire(width: Int, height: Int): GlTextureInfo {
        val reused = idle.firstOrNull { it.width == width && it.height == height }
        if (reused != null) {
            idle.remove(reused)
            return reused
        }
        return newTexture(width, height).also { owned += it }
    }

    fun recycle(texture: GlTextureInfo) {
        idle.addLast(texture)
    }

    fun blend(from: GlTextureInfo, to: GlTextureInfo, mix: Float, target: GlTextureInfo) {
        val shader = program ?: GlProgram(ClipShaderSource.VERTEX, FRAGMENT).also { program = it }
        shader.use()
        shader.setSamplerTexIdUniform("uFrom", from.texId, 0)
        shader.setSamplerTexIdUniform("uTo", to.texId, 1)
        shader.setFloatUniform("uMix", mix)
        shader.setBufferAttribute(
            "aFramePosition",
            GlUtil.getNormalizedCoordinateBounds(),
            GlUtil.HOMOGENEOUS_COORDINATE_VECTOR_SIZE,
        )
        shader.bindAttributesAndUniforms()
        GlUtil.focusFramebufferUsingCurrentContext(target.fboId, target.width, target.height)
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4)
        GlUtil.checkGlError()
    }

    fun release() {
        program?.delete()
        program = null
        owned.forEach { it.release() }
        owned.clear()
        idle.clear()
    }

    private fun newTexture(width: Int, height: Int): GlTextureInfo {
        val texId = GlUtil.createTexture(width, height, false)
        val fboId = GlUtil.createFboForTexture(texId)
        return GlTextureInfo(texId, fboId, NO_RENDERBUFFER, width, height)
    }

    private companion object {
        const val NO_RENDERBUFFER = 0
        const val FRAGMENT = """
precision highp float;
uniform sampler2D uFrom;
uniform sampler2D uTo;
uniform float uMix;
varying vec2 vTexSamplingCoord;
void main() {
    gl_FragColor = mix(texture2D(uFrom, vTexSamplingCoord), texture2D(uTo, vTexSamplingCoord), uMix);
}
"""
    }
}
