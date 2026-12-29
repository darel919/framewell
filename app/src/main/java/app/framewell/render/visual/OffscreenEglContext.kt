package app.framewell.render.visual

import android.opengl.EGL14
import android.opengl.EGLContext
import android.opengl.EGLDisplay
import android.opengl.EGLSurface
import androidx.media3.common.util.GlUtil

internal class OffscreenEglContext : AutoCloseable {
    private val display: EGLDisplay = GlUtil.getDefaultEglDisplay()
    private var context: EGLContext = EGL14.EGL_NO_CONTEXT
    private var surface: EGLSurface = EGL14.EGL_NO_SURFACE

    init {
        try {
            context = GlUtil.createEglContext(display)
            surface = GlUtil.createFocusedPlaceholderEglSurface(context, display)
        } catch (error: Throwable) {
            close()
            throw error
        }
    }

    override fun close() {
        EGL14.eglMakeCurrent(display, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_CONTEXT)
        if (surface != EGL14.EGL_NO_SURFACE) GlUtil.destroyEglSurface(display, surface)
        if (context != EGL14.EGL_NO_CONTEXT) GlUtil.destroyEglContext(display, context)
        GlUtil.terminate(display)
    }
}
