package app.framewell.render.visual

import android.opengl.GLES20
import android.opengl.GLES30
import app.framewell.device.Reading

internal class GpuFrameTimer {
    private val free = ArrayDeque<Int>()
    private val inFlight = ArrayDeque<Int>()
    private var enabled = false

    fun start() {
        enabled = openGlEs3() && timerExtensionSupported() && timerQueriesWork()
        if (!enabled) {
            report(Reading.Unavailable(UNSUPPORTED_REASON))
            return
        }
        val ids = IntArray(QUERY_POOL_SIZE)
        GLES30.glGenQueries(QUERY_POOL_SIZE, ids, 0)
        free.addAll(ids.toList())
    }

    fun measure(draw: () -> Unit) {
        val id = if (enabled) free.removeFirstOrNull() else null
        if (id == null) return draw()
        GLES30.glBeginQuery(TIME_ELAPSED, id)
        draw()
        GLES30.glEndQuery(TIME_ELAPSED)
        inFlight.addLast(id)
    }

    fun collect() {
        while (true) {
            val id = inFlight.firstOrNull() ?: return
            if (!resultAvailable(id)) return
            inFlight.removeFirst()
            free.addLast(id)
            publish(id)
        }
    }

    fun release() {
        if (!enabled) return
        val ids = (free + inFlight).toIntArray()
        GLES30.glDeleteQueries(ids.size, ids, 0)
        free.clear()
        inFlight.clear()
        enabled = false
    }

    private fun resultAvailable(id: Int): Boolean {
        val available = IntArray(1)
        GLES30.glGetQueryObjectuiv(id, GLES30.GL_QUERY_RESULT_AVAILABLE, available, 0)
        return available[0] != GLES20.GL_FALSE
    }

    private fun publish(id: Int) {
        val elapsedNs = IntArray(1)
        GLES30.glGetQueryObjectuiv(id, GLES30.GL_QUERY_RESULT, elapsedNs, 0)
        if (!disjointSinceLastCheck()) {
            report(Reading.Available(elapsedNs[0].toLong() and UINT32_MASK))
        }
    }

    private fun openGlEs3(): Boolean = GLES20.glGetString(GLES20.GL_VERSION).orEmpty().contains(GLES3_VERSION_PREFIX)

    private fun disjointSinceLastCheck(): Boolean {
        val flag = IntArray(1)
        GLES20.glGetIntegerv(GPU_DISJOINT, flag, 0)
        return flag[0] != 0
    }

    private fun timerExtensionSupported(): Boolean =
        GLES20.glGetString(GLES20.GL_EXTENSIONS).orEmpty().contains(TIMER_EXTENSION)

    private fun timerQueriesWork(): Boolean {
        val probe = IntArray(1)
        GLES30.glGenQueries(1, probe, 0)
        GLES30.glBeginQuery(TIME_ELAPSED, probe[0])
        GLES30.glEndQuery(TIME_ELAPSED)
        val error = GLES20.glGetError()
        GLES30.glDeleteQueries(1, probe, 0)
        return error == GLES20.GL_NO_ERROR
    }

    companion object {
        @Volatile
        private var current: Reading<Long>? = null

        fun latest(): Reading<Long>? = current

        private fun report(sample: Reading<Long>) {
            current = sample
        }

        private const val GLES3_VERSION_PREFIX = "OpenGL ES 3"
        private const val QUERY_POOL_SIZE = 8
        private const val TIME_ELAPSED = 0x88BF
        private const val GPU_DISJOINT = 0x8FBB
        private const val UINT32_MASK = 0xFFFFFFFFL
        private const val TIMER_EXTENSION = "GL_EXT_disjoint_timer_query"
        private const val UNSUPPORTED_REASON = "GPU timer queries need OpenGL ES 3 with GL_EXT_disjoint_timer_query"
    }
}
