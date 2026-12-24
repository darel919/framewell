package app.framewell.device.benchmark

import android.opengl.GLES20
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer

internal object GlFillRate {
    fun measure(): Float = EglOffscreen(TestClip.WIDTH, TestClip.HEIGHT).use {
        val program = GlProgram.create(VERTEX_SHADER, FRAGMENT_SHADER)
        setUpDraw(program)
        drawPasses(WARMUP_PASSES)
        val startNanos = System.nanoTime()
        drawPasses(PASSES)
        val seconds = (System.nanoTime() - startNanos) / NANOS_PER_SECOND
        checkNoError()
        PASSES.toFloat() * TestClip.PIXELS / MEGA / seconds
    }

    private fun setUpDraw(program: Int) {
        val buffers = IntArray(1)
        GLES20.glGenBuffers(1, buffers, 0)
        GLES20.glBindBuffer(GLES20.GL_ARRAY_BUFFER, buffers[0])
        GLES20.glBufferData(
            GLES20.GL_ARRAY_BUFFER,
            QUAD_VERTICES.size * FLOAT_BYTES,
            fullscreenQuad(),
            GLES20.GL_STATIC_DRAW,
        )
        val position = GLES20.glGetAttribLocation(program, "aPosition")
        GLES20.glUseProgram(program)
        GLES20.glEnableVertexAttribArray(position)
        GLES20.glVertexAttribPointer(position, 2, GLES20.GL_FLOAT, false, 0, 0)
        GLES20.glViewport(0, 0, TestClip.WIDTH, TestClip.HEIGHT)
        GLES20.glEnable(GLES20.GL_BLEND)
        GLES20.glBlendFunc(GLES20.GL_SRC_ALPHA, GLES20.GL_ONE_MINUS_SRC_ALPHA)
    }

    private fun drawPasses(count: Int) {
        repeat(count) { GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, VERTEX_COUNT) }
        GLES20.glFinish()
    }

    private fun fullscreenQuad(): FloatBuffer =
        ByteBuffer.allocateDirect(QUAD_VERTICES.size * FLOAT_BYTES)
            .order(ByteOrder.nativeOrder())
            .asFloatBuffer()
            .apply {
                put(QUAD_VERTICES)
                position(0)
            }

    private fun checkNoError() {
        val error = GLES20.glGetError()
        if (error != GLES20.GL_NO_ERROR) throw BenchmarkUnavailableException("GL error $error during fill test")
    }

    private const val VERTEX_SHADER = "attribute vec2 aPosition;\n" +
        "void main() {\n" +
        "    gl_Position = vec4(aPosition, 0.0, 1.0);\n" +
        "}\n"
    private const val FRAGMENT_SHADER = "precision mediump float;\n" +
        "void main() {\n" +
        "    gl_FragColor = vec4(0.25, 0.5, 0.75, 0.5);\n" +
        "}\n"
    private val QUAD_VERTICES = floatArrayOf(-1f, -1f, 1f, -1f, -1f, 1f, 1f, 1f)
    private const val VERTEX_COUNT = 4
    private const val FLOAT_BYTES = 4
    private const val WARMUP_PASSES = 10
    private const val PASSES = 240
    private const val MEGA = 1_000_000f
    private const val NANOS_PER_SECOND = 1_000_000_000f
}
