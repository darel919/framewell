package app.framewell.export

import android.opengl.EGL14
import android.opengl.EGLContext
import android.opengl.EGLDisplay
import android.opengl.EGLSurface
import android.opengl.GLES20
import android.view.Surface
import androidx.media3.common.C
import androidx.media3.common.util.GlUtil

internal class PreviewWindow {
    private var surface: Surface? = null
    private var eglSurface: EGLSurface? = null

    fun present(target: PreviewTarget, draw: () -> Unit) {
        val display = EGL14.eglGetCurrentDisplay()
        val context = EGL14.eglGetCurrentContext()
        val previous = EGL14.eglGetCurrentSurface(EGL14.EGL_DRAW)
        val framebuffer = IntArray(1)
        val viewport = IntArray(VIEWPORT_VALUES)
        GLES20.glGetIntegerv(GLES20.GL_FRAMEBUFFER_BINDING, framebuffer, 0)
        GLES20.glGetIntegerv(GLES20.GL_VIEWPORT, viewport, 0)
        try {
            drawTo(display, context, target, draw)
        } finally {
            EGL14.eglMakeCurrent(display, previous, previous, context)
            GLES20.glBindFramebuffer(GLES20.GL_FRAMEBUFFER, framebuffer[0])
            GLES20.glViewport(viewport[0], viewport[1], viewport[2], viewport[3])
        }
    }

    fun release() {
        val current = eglSurface
        eglSurface = null
        surface = null
        current?.let { GlUtil.destroyEglSurface(EGL14.eglGetCurrentDisplay(), it) }
    }

    private fun drawTo(display: EGLDisplay, context: EGLContext, target: PreviewTarget, draw: () -> Unit) {
        val window = surfaceFor(display, target.surface)
        GlUtil.focusEglSurface(display, context, window, target.width, target.height)
        EGL14.eglSwapInterval(display, 0)
        draw()
        if (!EGL14.eglSwapBuffers(display, window)) {
            throw GlUtil.GlException("Preview swap failed: ${EGL14.eglGetError()}")
        }
    }

    private fun surfaceFor(display: EGLDisplay, requested: Surface): EGLSurface {
        eglSurface?.takeIf { surface === requested }?.let { return it }
        release()
        val created = GlUtil.createEglSurface(display, requested, C.COLOR_TRANSFER_SDR, false)
        surface = requested
        eglSurface = created
        return created
    }

    private companion object {
        const val VIEWPORT_VALUES = 4
    }
}
