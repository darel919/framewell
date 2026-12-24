package app.framewell.export

import android.content.Context
import android.opengl.GLES20
import android.os.SystemClock
import android.util.Log
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import androidx.media3.common.util.Size
import androidx.media3.effect.BaseGlShaderProgram
import androidx.media3.effect.GlEffect
import androidx.media3.effect.GlShaderProgram

internal object ExportPreviewEffect : GlEffect {
    override fun toGlShaderProgram(context: Context, useHdr: Boolean): GlShaderProgram = ExportPreviewProgram(useHdr)
}

private class ExportPreviewProgram(private val useHdr: Boolean) : BaseGlShaderProgram(useHdr, 1) {
    private val window = PreviewWindow()
    private val program = createProgram()
    private var frame = Size(1, 1)
    private var lastPresentedMs = 0L
    private var failures = 0

    override fun configure(inputWidth: Int, inputHeight: Int): Size {
        frame = Size(inputWidth, inputHeight)
        return frame
    }

    override fun drawFrame(inputTexId: Int, presentationTimeUs: Long) {
        try {
            draw(inputTexId)
        } catch (error: GlUtil.GlException) {
            throw VideoFrameProcessingException(error, presentationTimeUs)
        }
        if (!useHdr) showPreview(inputTexId)
    }

    override fun release() {
        super.release()
        try {
            window.release()
            program.delete()
        } catch (error: GlUtil.GlException) {
            throw VideoFrameProcessingException(error)
        }
    }

    private fun showPreview(inputTexId: Int) {
        val now = SystemClock.elapsedRealtime()
        if (failures >= MAX_PREVIEW_FAILURES || now - lastPresentedMs < PREVIEW_INTERVAL_MS) return
        val target = ExportPreview.current() ?: return
        lastPresentedMs = now
        try {
            window.present(target) { drawFitted(inputTexId, target) }
            failures = 0
        } catch (error: GlUtil.GlException) {
            failures++
            Log.w("ExportPreview", "Live preview frame failed", error)
            discardWindow()
        }
    }

    private fun discardWindow() {
        try {
            window.release()
        } catch (error: GlUtil.GlException) {
            Log.w("ExportPreview", "Could not release the preview surface", error)
        }
    }

    private fun drawFitted(inputTexId: Int, target: PreviewTarget) {
        val scale = minOf(target.width.toFloat() / frame.width, target.height.toFloat() / frame.height)
        val width = (frame.width * scale).toInt()
        val height = (frame.height * scale).toInt()
        GLES20.glClearColor(0f, 0f, 0f, 1f)
        GLES20.glClear(GLES20.GL_COLOR_BUFFER_BIT)
        GLES20.glViewport((target.width - width) / 2, (target.height - height) / 2, width, height)
        draw(inputTexId)
    }

    private fun draw(inputTexId: Int) {
        program.use()
        program.setSamplerTexIdUniform("uTexture", inputTexId, 0)
        program.bindAttributesAndUniforms()
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, QUAD_VERTICES)
        GlUtil.checkGlError()
    }

    private fun createProgram(): GlProgram = try {
        GlProgram(VERTEX_SHADER, FRAGMENT_SHADER).apply {
            setBufferAttribute(
                "aPosition",
                GlUtil.getNormalizedCoordinateBounds(),
                GlUtil.HOMOGENEOUS_COORDINATE_VECTOR_SIZE,
            )
        }
    } catch (error: GlUtil.GlException) {
        throw VideoFrameProcessingException(error)
    }

    private companion object {
        const val PREVIEW_INTERVAL_MS = 33L
        const val QUAD_VERTICES = 4
        const val MAX_PREVIEW_FAILURES = 5
        const val VERTEX_SHADER = """
            attribute vec4 aPosition;
            varying vec2 vTexCoord;
            void main() {
                gl_Position = aPosition;
                vTexCoord = aPosition.xy * 0.5 + 0.5;
            }
        """
        const val FRAGMENT_SHADER = """
            precision mediump float;
            uniform sampler2D uTexture;
            varying vec2 vTexCoord;
            void main() {
                gl_FragColor = texture2D(uTexture, vTexCoord);
            }
        """
    }
}
