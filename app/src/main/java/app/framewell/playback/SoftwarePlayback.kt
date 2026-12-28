package app.framewell.playback

import android.content.Context
import android.graphics.Bitmap
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.engine.askCore
import app.framewell.model.Project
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
private data class SoftwarePlan(
    val width: Int,
    val height: Int,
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
    private var argbBuffer = IntArray(0)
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
            },
        )
        val statusFlags = BooleanArray(2)
        val request = hdrRequest
        val pixelCount = outputPixelCount(plan)
        val outputSize = if (request == 0) pixelCount else Math.addExact(
            Math.multiplyExact(pixelCount, 2),
            HDR_HEADER_VALUES,
        )
        if (argbBuffer.size != outputSize) argbBuffer = IntArray(outputSize)
        val argb = argbBuffer
        val written = NativeCore.softwareFrame(
            projectJson.toString(), timeUs, plan.width, plan.height, proxies, sources, files,
            argb, statusFlags, request,
        )
        if (written != pixelCount && (request == 0 || written != outputSize)) {
            throw IllegalStateException("Software preview returned an invalid frame size")
        }
        val bitmap = Bitmap.createBitmap(plan.width, plan.height, Bitmap.Config.ARGB_8888)
        bitmap.setPixels(argb, 0, plan.width, 0, 0, plan.width, plan.height)
        val missingMatte = statusFlags[0]
        val gradeUnavailable = statusFlags[1]
        val tail = if (request == 0) null else softwareTail(
            request, plan, argb, written, missingMatte || gradeUnavailable,
        )
        return SoftwareFrame(bitmap, timeUs, next, missingMatte, gradeUnavailable, tail)
    }

    private fun softwareTail(
        request: Int,
        plan: SoftwarePlan,
        argb: IntArray,
        written: Int,
        degraded: Boolean,
    ): SoftwareTail {
        val offset = outputPixelCount(plan)
        val tailStart = Math.addExact(offset, HDR_HEADER_VALUES)
        return if (degraded || written <= tailStart) {
            SoftwareTail(request, IntArray(0), 0)
        } else {
            SoftwareTail(request, argb.copyOfRange(offset, written), 0)
        }
    }

    private fun outputPixelCount(plan: SoftwarePlan): Int {
        if (plan.width <= 0 || plan.height <= 0) {
            throw IllegalStateException("Software preview has invalid dimensions")
        }
        return Math.multiplyExact(plan.width, plan.height)
    }

    private fun framePeriodMs(current: Project): Long =
        (MILLIS_PER_SECOND / current.frameRate.coerceAtLeast(1f)).toLong()

    private companion object {
        const val MILLIS_PER_SECOND = 1_000f
        const val HDR_HEADER_VALUES = 5
    }
}
