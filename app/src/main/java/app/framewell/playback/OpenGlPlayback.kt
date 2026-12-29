package app.framewell.playback

import android.content.Context
import android.graphics.SurfaceTexture
import android.view.Surface
import android.widget.Toast
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.monitor.MonitorCore
import app.framewell.monitor.MonitorGpuSink
import app.framewell.render.OutputFormat
import app.framewell.render.RenderOptions
import app.framewell.render.health.EffectFaults
import app.framewell.render.visual.GradeUnavailable
import app.framewell.ui.viewer.PreviewPreferences
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicReference
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.builtins.serializer
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class OpenGlPlayback(
    context: Context,
    private val scope: CoroutineScope,
    private val metrics: PlaybackMetrics,
    private val onFailure: (Throwable) -> Unit,
) {
    private class Content(val project: Project, val options: RenderOptions)
    private class Session(@Volatile var content: Content, val surface: Surface?) {
        val pending = AtomicReference<Long?>()
    }

    private val appContext = context.applicationContext
    private val preferences = PreviewPreferences(appContext)
    private val worker = Executors.newSingleThreadExecutor()
    private val files = PreviewFiles(context)
    private val sources = NativeCore.openSources()
    private val enabled = MutableStateFlow(false)
    private val zeroCopyState = MutableStateFlow(false)
    private val hdrRequested = MutableStateFlow(false)
    private val hdrPresented = MutableStateFlow(false)
    private var content: Content? = null
    private var session: Session? = null
    private var connected: Session? = null
    private var applied: Content? = null
    private var appliedZeroCopy = false
    private var appliedHdr = false
    private var warnedAboutCopy = false
    private var surface: Surface? = null
    private var positionUs = 0L
    private var released = false
    @Volatile private var monitor: MonitorGpuSink? = null

    val active = enabled.asStateFlow()
    val zeroCopyActive = zeroCopyState.asStateFlow()
    val hdrWindow: StateFlow<Boolean> = hdrRequested.asStateFlow()
    val surfaceHdr: StateFlow<Boolean> = hdrPresented.asStateFlow()

    fun requestHdr(wanted: Boolean) {
        if (hdrRequested.value == wanted) return
        hdrRequested.value = wanted
        show(positionUs)
    }

    fun load(project: Project, options: RenderOptions, timeUs: Long): Boolean {
        val next = Content(project, options)
        val kept = session?.takeIf { it.content.project == project }
        content = next
        positionUs = timeUs
        enabled.value = true
        if (kept == null) {
            connect()
        } else {
            kept.content = next
            show(timeUs)
        }
        return kept == null
    }

    fun attach(target: Surface) {
        surface = target
        connect()
    }

    fun monitor(sink: MonitorGpuSink?) {
        if (monitor === sink) return
        monitor = sink
        if (released) return
        when {
            surface == null -> if (sink == null) disconnect() else connect()
            sink != null -> show(positionUs)
        }
    }

    private fun connect() {
        val current = content ?: return
        val target = surface
        if (target == null && monitor == null) return
        session?.pending?.set(null)
        session = Session(current, target)
        show(positionUs)
    }

    fun show(timeUs: Long) {
        positionUs = timeUs
        val current = session ?: return
        if (current.pending.getAndSet(timeUs) == null) {
            worker.execute { current.pending.getAndSet(null)?.let { render(current, it) } }
        }
    }

    fun detach(target: Surface, texture: SurfaceTexture?) {
        if (surface === target) {
            surface = null
            disconnect()
            if (!released && monitor != null) connect()
        }
        val releaseSurface = Runnable {
            texture?.let {
                target.release()
                it.release()
            }
        }
        if (worker.isShutdown) releaseSurface.run() else worker.execute(releaseSurface)
        if (released && surface == null) worker.shutdown()
    }

    private fun disconnect() {
        session?.pending?.set(null)
        session = null
        zeroCopyState.value = false
        hdrPresented.value = false
        if (!worker.isShutdown) worker.execute {
            NativeCore.closeOpenGl()
            connected = null
        }
    }

    fun clear() {
        if (!enabled.value) return
        enabled.value = false
        content = null
        disconnect()
        releaseDecoders()
    }

    fun releaseDecoders() {
        if (!worker.isShutdown) {
            worker.execute {
                NativeCore.releaseSources(sources)
                files.close()
            }
        }
    }

    fun release() {
        released = true
        clear()
        if (!worker.isShutdown) {
            worker.execute {
                NativeCore.closeSources(sources)
                files.close()
            }
        }
        if (surface == null) worker.shutdown()
    }

    private fun render(current: Session, timeUs: Long) {
        try {
            val picture = current.content
            val zeroCopy = preferences.experimentalZeroCopy
            if (connected !== current || appliedZeroCopy != zeroCopy || appliedHdr != hdrRequested.value) {
                open(current, picture, zeroCopy)
            } else if (applied !== picture) {
                update(picture)
            }
            val sink = monitor
            val fault = if (sink == null) {
                current.surface != null && NativeCore.drawOpenGl(timeUs, sources, files)
            } else {
                val started = System.nanoTime()
                val frame = MonitorCore.drawGpu(timeUs, sources, files)
                sink.submit(picture.project, timeUs, frame, (System.nanoTime() - started) / 1_000)
                frame.firstOrNull() == 1
            }
            hdrPresented.value = NativeCore.openGlHdrDrawn()
            if (NativeCore.takePreviewCopyWarning() && !warnedAboutCopy) {
                warnedAboutCopy = true
                scope.launch {
                    if (session === current) {
                        Toast.makeText(appContext, R.string.renderer_zero_copy_fallback, Toast.LENGTH_LONG).show()
                    }
                }
            }
            if (fault) EffectFaults.notifyFault()
            GradeUnavailable.replaceOpenGl(openGlGrades())
            metrics.rendered()
        } catch (failure: Exception) {
            scope.launch {
                if (session === current) {
                    disconnect()
                    onFailure(failure)
                }
            }
        }
    }

    private fun openGlGrades(): Set<String> {
        val reply = NativeCore.gradeUnavailable()
        return CoreJson.format.decodeFromString(ListSerializer(String.serializer()), reply).toSet()
    }

    private fun open(next: Session, picture: Content, zeroCopy: Boolean) {
        val project = picture.project
        val options = picture.options
        val output = OutputFormat.of(project, options)
        val hdr = hdrRequested.value
        NativeCore.openGlSurface(
            next.surface,
            CoreJson.format.encodeToString(Project.serializer(), project),
            output.width,
            output.height,
            options.useProxies,
            !options.disableEffects,
            zeroCopy,
            hdr,
        )
        hdrPresented.value = false
        if (!appliedZeroCopy || !zeroCopy) warnedAboutCopy = false
        appliedZeroCopy = zeroCopy
        zeroCopyState.value = zeroCopy
        appliedHdr = hdr
        connected = next
        applied = picture
    }

    private fun update(picture: Content) {
        val project = picture.project
        val options = picture.options
        val output = OutputFormat.of(project, options)
        NativeCore.updateOpenGl(output.width, output.height, options.useProxies, !options.disableEffects)
        applied = picture
    }

    companion object {
        fun supports(project: Project): Boolean = askCore("render", "openGlPreview") {
            put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        }.jsonPrimitive.boolean
    }
}
