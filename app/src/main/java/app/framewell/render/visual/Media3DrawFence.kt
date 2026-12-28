package app.framewell.render.visual

import android.opengl.EGL14
import android.opengl.EGL15
import android.opengl.EGLDisplay
import android.opengl.EGLSync
import android.opengl.GLES20
import java.util.concurrent.Executors

internal object Media3DrawFence {
    private const val WAIT_NS = 100_000_000L
    private val worker = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "Framewell Media3 draw fence").apply { isDaemon = true }
    }

    fun awaitAfterDraw(): Boolean {
        val fence = create() ?: return false
        return awaitAndDestroy(fence)
    }

    fun afterDraw(complete: (Boolean) -> Unit) {
        val fence = create()
        if (fence == null) {
            enqueue { complete(false) }
            return
        }
        enqueue { complete(awaitAndDestroy(fence)) }
    }

    fun enqueue(action: () -> Unit) {
        worker.execute(action)
    }

    private fun create(): Fence? {
        val display = EGL14.eglGetCurrentDisplay()
        if (display == EGL14.EGL_NO_DISPLAY) return null
        val sync = try {
            EGL15.eglCreateSync(display, EGL15.EGL_SYNC_FENCE, longArrayOf(EGL14.EGL_NONE.toLong()), 0)
        } catch (_: RuntimeException) {
            null
        }
        if (sync == null || sync == EGL15.EGL_NO_SYNC) return null
        GLES20.glFlush()
        return Fence(display, sync)
    }

    private fun awaitAndDestroy(fence: Fence): Boolean = try {
        EGL15.eglClientWaitSync(fence.display, fence.sync, 0, WAIT_NS) ==
            EGL15.EGL_CONDITION_SATISFIED
    } catch (_: RuntimeException) {
        false
    } finally {
        try {
            EGL15.eglDestroySync(fence.display, fence.sync)
        } catch (_: RuntimeException) {
            Unit
        }
    }

    private data class Fence(val display: EGLDisplay, val sync: EGLSync)
}
