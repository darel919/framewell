package app.framewell.render.visual.retime

import android.opengl.GLES20
import androidx.media3.common.GlTextureInfo
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import app.framewell.render.visual.ClipShaderSource

internal class QuadPass {
    private val programs = HashMap<String, GlProgram>()

    fun draw(fragment: String, target: GlTextureInfo, bind: GlProgram.() -> Unit) {
        val program = programs.getOrPut(fragment) { GlProgram(ClipShaderSource.VERTEX, fragment) }
        program.use()
        program.bind()
        program.setBufferAttribute(
            "aFramePosition",
            GlUtil.getNormalizedCoordinateBounds(),
            GlUtil.HOMOGENEOUS_COORDINATE_VECTOR_SIZE,
        )
        program.bindAttributesAndUniforms()
        GlUtil.focusFramebufferUsingCurrentContext(target.fboId, target.width, target.height)
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, QUAD_VERTICES)
        GlUtil.checkGlError()
    }

    fun release() {
        programs.values.forEach { it.delete() }
        programs.clear()
    }

    private companion object {
        const val QUAD_VERTICES = 4
    }
}
