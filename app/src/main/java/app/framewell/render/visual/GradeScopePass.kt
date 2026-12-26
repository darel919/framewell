package app.framewell.render.visual

import android.graphics.Bitmap
import android.opengl.GLES20
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import app.framewell.model.Transform
import app.framewell.model.SourceProfile
import java.nio.ByteBuffer
import java.util.concurrent.Executors
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.withContext

internal class GradeScopePass {
    private val executor = Executors.newSingleThreadExecutor()
    private val glThread = executor.asCoroutineDispatcher()
    private val identityMotion = Motion(Transform(), emptyMap()).valuesAt(0L)
    private var egl: OffscreenEglContext? = null
    private var program: GlProgram? = null

    suspend fun render(source: Bitmap, grade: GradeSettings, input: InputStage, profile: SourceProfile): Bitmap = withContext(glThread) {
        val scratch = GlScratch()
        try {
            draw(scratch, source, grade, input, profile)
        } finally {
            scratch.release()
        }
    }

    fun close() {
        if (executor.isShutdown) return
        executor.execute { releaseGl() }
        executor.shutdown()
    }

    private fun draw(scratch: GlScratch, source: Bitmap, grade: GradeSettings, input: InputStage, profile: SourceProfile): Bitmap {
        val width = source.width
        val height = source.height
        val shader = readyProgram()
        val framebuffer = scratch.framebuffer(width, height)
        shader.use()
        bindTextures(shader, scratch, source, grade)
        val builtIn = input == InputStage.builtIn || (input == InputStage.conversionLut && grade.lut == null)
        shader.bindInputTransform(if (builtIn) InputTransform.of(profile) else null)
        shader.bindConversionLut(input, grade.lut)
        shader.bindGeometry(identityMotion, width, height, width.toFloat() / height)
        shader.bindChromaKey(null)
        shader.bindGrade(grade)
        shader.bindGradeMask(null)
        shader.bindGrain(null, 0L)
        shader.bindTransitions(TransitionPlan(), TransitionPlan(), 0L)
        shader.setFloatUniform("uActive", 1f)
        shader.setFloatUniform("uOverlay", 0f)
        shader.setFloatUniform("uOpaque", 0f)
        shader.setFloatUniform("uStraightInput", 0f)
        shader.setBufferAttribute(
            "aFramePosition",
            GlUtil.getNormalizedCoordinateBounds(),
            GlUtil.HOMOGENEOUS_COORDINATE_VECTOR_SIZE,
        )
        shader.bindAttributesAndUniforms()
        GlUtil.focusFramebufferUsingCurrentContext(framebuffer, width, height)
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, QUAD_VERTICES)
        GlUtil.checkGlError()
        return readback(width, height)
    }

    private fun bindTextures(shader: GlProgram, scratch: GlScratch, source: Bitmap, grade: GradeSettings) {
        shader.setSamplerTexIdUniform("uTexSampler", scratch.bitmapTexture(source), 0)
        val curve = grade.curve
        shader.setSamplerTexIdUniform("uCurve", scratch.pixelTexture(curve?.rgba, CurveTable.WIDTH, 1), 1)
        val lut = grade.lut
        val lutTexture = scratch.pixelTexture(lut?.atlas, lut?.size ?: 1, lut?.let { it.size * it.size } ?: 1)
        shader.setSamplerTexIdUniform("uLut", lutTexture, 2)
        shader.setSamplerTexIdUniform("uGrain", scratch.pixelTexture(null, 1, 1), 3)
    }

    private fun readyProgram(): GlProgram {
        program?.let { return it }
        if (egl == null) egl = OffscreenEglContext()
        return GlProgram(ClipShaderSource.VERTEX, ClipShaderSource.fragment(sdrWorkingSpace())).also { program = it }
    }

    private fun readback(width: Int, height: Int): Bitmap {
        val pixels = ByteBuffer.allocateDirect(width * height * RGBA_BYTES)
        GLES20.glReadPixels(0, 0, width, height, GLES20.GL_RGBA, GLES20.GL_UNSIGNED_BYTE, pixels)
        GlUtil.checkGlError()
        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        bitmap.copyPixelsFromBuffer(pixels)
        return bitmap
    }

    private fun releaseGl() {
        program?.delete()
        program = null
        egl?.close()
        egl = null
    }

    private companion object {
        const val QUAD_VERTICES = 4
        const val RGBA_BYTES = 4
    }
}
