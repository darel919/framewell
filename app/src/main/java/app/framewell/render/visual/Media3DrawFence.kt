package app.framewell.render.visual

import android.opengl.EGL14
import android.opengl.EGLExt
import android.opengl.EGLDisplay
import android.opengl.EGLSyncKHR
import android.opengl.GLES20
import java.util.concurrent.Executors

internal object Media3DrawFence {
    private const val EGL_SYNC_FENCE_KHR = 0x30F9
    private const val EGL_CONDITION_SATISFIED_KHR = 0x30F6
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
            EGLExt.eglCreateSyncKHR(display, EGL_SYNC_FENCE_KHR, null, 0)
        } catch (_: RuntimeException) {
            null
        } ?: return null
        GLES20.glFlush()
        return Fence(display, sync)
    }

    private fun awaitAndDestroy(fence: Fence): Boolean = try {
        EGLExt.eglClientWaitSyncKHR(fence.display, fence.sync, 0, WAIT_NS) ==
            EGL_CONDITION_SATISFIED_KHR
    } catch (_: RuntimeException) {
        false
    } finally {
        try {
            EGLExt.eglDestroySyncKHR(fence.display, fence.sync)
        } catch (_: RuntimeException) {
            Unit
        }
    }

    private data class Fence(val display: EGLDisplay, val sync: EGLSyncKHR)
}
