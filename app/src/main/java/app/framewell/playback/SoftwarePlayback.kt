package app.framewell.playback

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.model.TextStyle
import app.framewell.render.visual.TextBitmapRenderer
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

class SoftwareFrame internal constructor(
    val bitmap: Bitmap,
    val timeUs: Long,
    internal val project: Project? = null,
    internal val matteUnavailable: Boolean = false,
    internal val gradeUnavailable: Boolean = false,
    internal val tail: SoftwareTail? = null,
)

internal class SoftwareTail(val hdr: Int, val pixels: IntArray, val offset: Int)

@Serializable
private data class SoftwareTitle(val style: TextStyle, val alpha: Float)

@Serializable
private data class SoftwarePlan(
    val width: Int,
    val height: Int,
    val titles: List<SoftwareTitle> = emptyList(),
    val titleScale: Float = 1f,
)

internal class SoftwarePlayback(
    context: Context,
    private val scope: CoroutineScope,
    private val onFailure: (Throwable) -> Unit,
) {
    private val files = PreviewFiles(context)
    private val sources = NativeCore.openSources()
    private val renderLock = Mutex()
    private val frameState = MutableStateFlow<SoftwareFrame?>(null)
    private var project: Project? = null
    private var job: Job? = null
    private var requestedUs = 0L
    private var useProxies = false
    @Volatile private var hdrRequest = 0

    val frame: StateFlow<SoftwareFrame?> = frameState.asStateFlow()

    fun positionUs(): Long = requestedUs

    fun show(next: Project, timeUs: Long, proxies: Boolean) {
        stop()
        project = next
        requestedUs = timeUs
        useProxies = proxies
        job = scope.launch { draw(next, timeUs, proxies) }
    }

    fun play(
        next: Project,
        proxies: Boolean,
        clock: () -> Long,
        ended: () -> Boolean,
        onEnd: () -> Unit,
    ) {
        stop()
        project = next
        requestedUs = clock()
        useProxies = proxies
        job = scope.launch { follow(clock, ended, onEnd, proxies) }
    }

    fun requestHdr(request: Int) {
        if (hdrRequest == request) return
        hdrRequest = request
        if (request != 0) project?.let { show(it, requestedUs, useProxies) }
    }

    fun stop() {
        job?.cancel()
        job = null
    }

    fun clear() {
        stop()
        project = null
        requestedUs = 0L
        useProxies = false
        frameState.value = null
    }

    fun release() {
        clear()
        Thread {
            NativeCore.closeSources(sources)
            files.close()
        }.start()
    }

    fun releaseDecoders() {
        Thread {
            NativeCore.releaseSources(sources)
            files.close()
        }.start()
    }

    private suspend fun follow(
        clock: () -> Long,
        ended: () -> Boolean,
        onEnd: () -> Unit,
        proxies: Boolean,
    ) {
        var drawnUs: Long? = null
        while (true) {
            val current = project ?: return
            val timeUs = clock()
            if (ended() || timeUs >= current.durationUs) {
                requestedUs = current.durationUs
                frameState.value = null
                onEnd()
                return
            }
            requestedUs = timeUs
            if (timeUs != drawnUs && !draw(current, timeUs, proxies)) return
            drawnUs = timeUs
            delay(framePeriodMs(current))
        }
    }

    private suspend fun draw(next: Project, timeUs: Long, proxies: Boolean): Boolean {
        val rendered = try {
            withContext(Dispatchers.Default) {
                renderLock.withLock { render(next, timeUs, proxies) }
            }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            onFailure(error)
            return false
        }
        frameState.value = rendered
        return true
    }

    private fun render(next: Project, timeUs: Long, proxies: Boolean): SoftwareFrame {
        val projectJson = CoreJson.format.encodeToJsonElement(Project.serializer(), next)
        val plan = CoreJson.format.decodeFromJsonElement(
            SoftwarePlan.serializer(),
            askCore("render", "softwarePlan") {
                put("project", projectJson)
                put("timeUs", timeUs)
            },
        )
        val statusFlags = BooleanArray(2)
        val request = hdrRequest
        val argb = NativeCore.softwareFrame(
            projectJson.toString(), timeUs, proxies, sources, files, statusFlags, request,
        )
        val bitmap = Bitmap.createBitmap(plan.width, plan.height, Bitmap.Config.ARGB_8888)
        bitmap.setPixels(argb, 0, plan.width, 0, 0, plan.width, plan.height)
        drawTitles(bitmap, plan)
        val missingMatte = statusFlags[0]
        val gradeUnavailable = statusFlags[1]
        val tail = if (request == 0) null else softwareTail(request, plan, argb, missingMatte || gradeUnavailable)
        return SoftwareFrame(bitmap, timeUs, next, missingMatte, gradeUnavailable, tail)
    }

    private fun softwareTail(request: Int, plan: SoftwarePlan, argb: IntArray, degraded: Boolean): SoftwareTail {
        val offset = plan.width * plan.height
        return if (degraded || argb.size <= offset) SoftwareTail(request, IntArray(0), 0)
        else SoftwareTail(request, argb, offset)
    }

    private fun drawTitles(target: Bitmap, plan: SoftwarePlan) {
        val canvas = Canvas(target)
        for (title in plan.titles) {
            val text = TextBitmapRenderer.render(title.style, plan.width, plan.height, plan.titleScale)
            val paint = Paint().apply { alpha = (title.alpha * OPAQUE).toInt() }
            canvas.drawBitmap(text, 0f, 0f, paint)
            text.recycle()
        }
    }

    private fun framePeriodMs(current: Project): Long =
        (MILLIS_PER_SECOND / current.frameRate.coerceAtLeast(1f)).toLong()

    private companion object {
        const val MILLIS_PER_SECOND = 1_000f
        const val OPAQUE = 255f
    }
}
