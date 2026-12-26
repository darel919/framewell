package app.framewell.playback

import android.content.Context
import android.graphics.Bitmap
import android.os.SystemClock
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

class SoftwareFrame(val bitmap: Bitmap, val timeUs: Long)

@Serializable
private data class SoftwarePlan(val width: Int, val height: Int, val sources: List<SoftwareSource> = emptyList())

internal class SoftwarePlayback(
    context: Context,
    private val scope: CoroutineScope,
    private val onFailure: (Throwable) -> Unit,
) {
    private val decoder = SoftwareDecoder(context)
    private val renderLock = Mutex()
    private val frameState = MutableStateFlow<SoftwareFrame?>(null)
    private var project: Project? = null
    private var job: Job? = null
    private var requestedUs = 0L

    val frame: StateFlow<SoftwareFrame?> = frameState.asStateFlow()

    fun positionUs(): Long = requestedUs

    fun show(next: Project, timeUs: Long) {
        stop()
        project = next
        requestedUs = timeUs
        job = scope.launch { draw(next, timeUs) }
    }

    fun play(next: Project, fromUs: Long, onEnd: () -> Unit) {
        stop()
        project = next
        requestedUs = fromUs
        job = scope.launch { playFrom(fromUs, onEnd) }
    }

    fun stop() {
        job?.cancel()
        job = null
    }

    fun clear() {
        stop()
        project = null
        requestedUs = 0L
        frameState.value = null
    }

    fun release() {
        clear()
        releaseDecoders()
    }

    fun releaseDecoders() {
        Thread { decoder.release() }.start()
    }

    private suspend fun playFrom(fromUs: Long, onEnd: () -> Unit) {
        val startedAt = SystemClock.elapsedRealtime()
        while (true) {
            val current = project ?: return
            val timeUs = fromUs + (SystemClock.elapsedRealtime() - startedAt) * MICROS_PER_MILLI
            if (timeUs >= current.durationUs) {
                requestedUs = current.durationUs
                frameState.value = null
                onEnd()
                return
            }
            requestedUs = timeUs
            if (!draw(current, timeUs)) return
            val deadline = startedAt + (timeUs - fromUs) / MICROS_PER_MILLI + framePeriodMs(current)
            delay((deadline - SystemClock.elapsedRealtime()).coerceAtLeast(0L))
        }
    }

    private suspend fun draw(next: Project, timeUs: Long): Boolean {
        val rendered = try {
            withContext(Dispatchers.Default) { renderLock.withLock { render(next, timeUs) } }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            onFailure(error)
            return false
        }
        frameState.value = rendered
        return true
    }

    private fun render(next: Project, timeUs: Long): SoftwareFrame {
        val projectJson = CoreJson.format.encodeToJsonElement(Project.serializer(), next)
        val plan = CoreJson.format.decodeFromJsonElement(
            SoftwarePlan.serializer(),
            askCore("render", "softwarePlan") {
                put("project", projectJson)
                put("timeUs", timeUs)
            },
        )
        val argb = NativeCore.softwareFrame(projectJson.toString(), timeUs, sourcePixels(plan.sources))
        val bitmap = Bitmap.createBitmap(plan.width, plan.height, Bitmap.Config.ARGB_8888)
        bitmap.setPixels(argb, 0, plan.width, 0, 0, plan.width, plan.height)
        return SoftwareFrame(bitmap, timeUs)
    }

    private fun sourcePixels(sources: List<SoftwareSource>): IntArray {
        val pixels = IntArray(sources.sumOf { it.width * it.height })
        var offset = 0
        for (source in sources) {
            val decoded = decoder.decode(source)
            decoded.copyInto(pixels, offset)
            offset += decoded.size
        }
        return pixels
    }

    private fun framePeriodMs(current: Project): Long =
        (MILLIS_PER_SECOND / current.frameRate.coerceAtLeast(1f)).toLong()

    private companion object {
        const val MICROS_PER_MILLI = 1_000L
        const val MILLIS_PER_SECOND = 1_000f
    }
}
