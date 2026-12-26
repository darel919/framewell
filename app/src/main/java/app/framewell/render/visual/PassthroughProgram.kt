package app.framewell.render.visual

import android.opengl.GLES20
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil

internal const val PASSTHROUGH_STAGE = "passthrough"

private const val PASSTHROUGH_VERTEX = """
attribute vec4 aFramePosition;
varying vec2 vTexSamplingCoord;
void main() {
    gl_Position = aFramePosition;
    vTexSamplingCoord = aFramePosition.xy * 0.5 + 0.5;
}
"""

private const val PASSTHROUGH_FRAGMENT = """
precision highp float;
uniform highp sampler2D uTexSampler;
varying vec2 vTexSamplingCoord;
void main() {
    gl_FragColor = texture2D(uTexSampler, vTexSamplingCoord);
}
"""

internal class PassthroughProgram {
    private var program: GlProgram? = null

    fun draw(inputTexId: Int) {
        val program = program ?: GlProgram(PASSTHROUGH_VERTEX, PASSTHROUGH_FRAGMENT).also { this.program = it }
        program.use()
        program.setSamplerTexIdUniform("uTexSampler", inputTexId, 0)
        program.setBufferAttribute(
            "aFramePosition",
            GlUtil.getNormalizedCoordinateBounds(),
            GlUtil.HOMOGENEOUS_COORDINATE_VECTOR_SIZE,
        )
        program.bindAttributesAndUniforms()
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4)
        GlUtil.checkGlError()
    }

    fun release() {
        program?.delete()
    }
}
