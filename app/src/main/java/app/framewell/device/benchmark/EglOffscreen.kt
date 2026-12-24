package app.framewell.device.benchmark

import android.opengl.EGL14
import android.opengl.EGLConfig
import android.opengl.EGLContext
import android.opengl.EGLDisplay
import android.opengl.EGLSurface

internal class EglOffscreen(width: Int, height: Int) : AutoCloseable {
    private val display: EGLDisplay = EGL14.eglGetDisplay(EGL14.EGL_DEFAULT_DISPLAY)
    private var surface: EGLSurface = EGL14.EGL_NO_SURFACE
    private var context: EGLContext = EGL14.EGL_NO_CONTEXT

    init {
        try {
            if (display == EGL14.EGL_NO_DISPLAY) throw BenchmarkUnavailableException("No EGL display")
            initialize()
            val config = chooseConfig()
            surface = createSurface(config, width, height)
            context = createContext(config)
            makeCurrent()
        } catch (error: Throwable) {
            close()
            throw error
        }
    }

    override fun close() {
        EGL14.eglMakeCurrent(display, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_CONTEXT)
        if (context != EGL14.EGL_NO_CONTEXT) EGL14.eglDestroyContext(display, context)
        if (surface != EGL14.EGL_NO_SURFACE) EGL14.eglDestroySurface(display, surface)
        EGL14.eglTerminate(display)
    }

    private fun initialize() {
        if (!EGL14.eglInitialize(display, IntArray(1), 0, IntArray(1), 0)) {
            throw BenchmarkUnavailableException("EGL failed to initialize")
        }
    }

    private fun chooseConfig(): EGLConfig {
        val configs = arrayOfNulls<EGLConfig>(1)
        val count = IntArray(1)
        val found = EGL14.eglChooseConfig(display, CONFIG_ATTRIBUTES, 0, configs, 0, 1, count, 0)
        return configs[0]?.takeIf { found && count[0] > 0 }
            ?: throw BenchmarkUnavailableException("No EGL pbuffer config")
    }

    private fun createSurface(config: EGLConfig, width: Int, height: Int): EGLSurface {
        val attributes = intArrayOf(EGL14.EGL_WIDTH, width, EGL14.EGL_HEIGHT, height, EGL14.EGL_NONE)
        val created = EGL14.eglCreatePbufferSurface(display, config, attributes, 0)
        if (created == EGL14.EGL_NO_SURFACE) throw BenchmarkUnavailableException("EGL pbuffer surface failed")
        return created
    }

    private fun createContext(config: EGLConfig): EGLContext {
        val attributes = intArrayOf(EGL14.EGL_CONTEXT_CLIENT_VERSION, 2, EGL14.EGL_NONE)
        val created = EGL14.eglCreateContext(display, config, EGL14.EGL_NO_CONTEXT, attributes, 0)
        if (created == EGL14.EGL_NO_CONTEXT) throw BenchmarkUnavailableException("EGL ES2 context failed")
        return created
    }

    private fun makeCurrent() {
        if (!EGL14.eglMakeCurrent(display, surface, surface, context)) {
            throw BenchmarkUnavailableException("EGL could not make context current")
        }
    }

    private companion object {
        val CONFIG_ATTRIBUTES = intArrayOf(
            EGL14.EGL_RENDERABLE_TYPE, EGL14.EGL_OPENGL_ES2_BIT,
            EGL14.EGL_SURFACE_TYPE, EGL14.EGL_PBUFFER_BIT,
            EGL14.EGL_RED_SIZE, 8,
            EGL14.EGL_GREEN_SIZE, 8,
            EGL14.EGL_BLUE_SIZE, 8,
            EGL14.EGL_ALPHA_SIZE, 8,
            EGL14.EGL_NONE,
        )
    }
}
