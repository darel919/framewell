package app.framewell.playback

import android.content.Context
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.Project
import java.io.Closeable
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference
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

internal class SoftwarePlayback(
    context: Context,
    private val scope: CoroutineScope,
    private val policyHandle: Long,
    private val frameSource: ProgramFrameSource,
    private val onFailure: (Throwable) -> Unit,
) {
    private val files = PreviewFiles(context)
    private val sources = NativeCore.openSources()
    private val renderLock = Mutex()
    private val frameState = MutableStateFlow<SoftwareFrame?>(null)
    private val renderGenerationState = MutableStateFlow(0L)
    private val surfaceOutput = SoftwareSurfaceOutput { error ->
        scope.launch { onFailure(error) }
    }
    private var project: Project? = null
    private var job: Job? = null
    private var requestedUs = 0L
    private var useProxies = false
    private var outputHeight: Int? = null
    private var following = false
    @Volatile private var hdrState = HdrState(0, 0L)

    val frame: StateFlow<SoftwareFrame?> = frameState.asStateFlow()
    val renderGeneration: StateFlow<Long> = renderGenerationState.asStateFlow()

    fun positionUs(): Long = requestedUs

    fun show(next: Project, timeUs: Long, proxies: Boolean, outputHeight: Int? = null) {
        stop()
        val generation = advanceGeneration()
        project = next
        requestedUs = timeUs
        useProxies = proxies
        this.outputHeight = outputHeight
        val hdr = hdrState
        job = scope.launch { draw(next, timeUs, proxies, hdr, generation, outputHeight) }
    }

    fun play(
        next: Project,
        proxies: Boolean,
        clock: () -> Long,
        ended: () -> Boolean,
        onEnd: () -> Unit,
        outputHeight: Int? = null,
    ) {
        stop()
        val generation = advanceGeneration()
        project = next
        requestedUs = clock()
        useProxies = proxies
        this.outputHeight = outputHeight
        following = true
        job = scope.launch { follow(clock, ended, onEnd, proxies, generation, outputHeight) }
    }

    fun requestHdr(request: Int) {
        val previous = hdrState
        if (previous.request == request) return
        val next = HdrState(request, Math.addExact(previous.revision, 1L))
        hdrState = next
        if (following) return
        val current = project ?: return
        job?.cancel()
        val generation = advanceGeneration()
        job = scope.launch { draw(current, requestedUs, useProxies, next, generation, outputHeight) }
    }

    fun stop() {
        job?.cancel()
        job = null
        following = false
    }

    fun clear() {
        stop()
        advanceGeneration()
        project = null
        requestedUs = 0L
        useProxies = false
        outputHeight = null
        publish(null)
    }

    fun attachSurface(surface: android.view.Surface, width: Int, height: Int) {
        surfaceOutput.attach(surface, width, height)
        frameState.value?.let(surfaceOutput::present) ?: surfaceOutput.clear()
    }

    fun detachSurface(surface: android.view.Surface) {
        surfaceOutput.detach(surface)
    }

    fun release() {
        clear()
        surfaceOutput.close()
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
        generation: Long,
        outputHeight: Int?,
    ) {
        var drawnUs: Long? = null
        var drawnHdrRevision = Long.MIN_VALUE
        while (true) {
            val current = project ?: return
            val timeUs = clock()
            if (ended() || timeUs >= current.durationUs) {
                requestedUs = current.durationUs
                following = false
                publish(null)
                onEnd()
                return
            }
            requestedUs = timeUs
            val hdr = hdrState
            if ((timeUs != drawnUs || hdr.revision != drawnHdrRevision) &&
                !draw(current, timeUs, proxies, hdr, generation, outputHeight)
            ) return
            if (timeUs != drawnUs || hdr.revision != drawnHdrRevision) {
                drawnUs = timeUs
                drawnHdrRevision = hdr.revision
            }
            delay(framePeriodMs(current))
        }
    }

    private suspend fun draw(
        next: Project,
        timeUs: Long,
        proxies: Boolean,
        hdr: HdrState,
        generation: Long,
        outputHeight: Int?,
    ): Boolean {
        val ownership = AtomicReference<SoftwareFrame?>()
        val rendered = try {
            withContext(Dispatchers.Default) {
                renderLock.withLock {
                    render(next, timeUs, proxies, hdr, generation, outputHeight).also(ownership::set)
                }
            }
        } catch (cancelled: CancellationException) {
            ownership.getAndSet(null)?.releasePublished()
            throw cancelled
        } catch (error: Exception) {
            ownership.getAndSet(null)?.releasePublished()
            if (generation == renderGenerationState.value) onFailure(error)
            return false
        }
        ownership.set(null)
        if (generation != renderGenerationState.value) {
            rendered.releasePublished()
            return false
        }
        publish(rendered)
        return true
    }

    private suspend fun render(
        next: Project,
        timeUs: Long,
        proxies: Boolean,
        hdr: HdrState,
        generation: Long,
        outputHeight: Int?,
    ): SoftwareFrame {
        val projectJson = CoreJson.format.encodeToJsonElement(Project.serializer(), next)
        val metadata = NativeCore.softwareFrame(
            projectJson.toString(), timeUs, proxies, outputHeight ?: 0, sources, files, hdr.request,
        )
        return softwareFrame(metadata, timeUs, next, generation)
    }

    private fun publish(frame: SoftwareFrame?) {
        val previous = frameState.value
        if (previous === frame) return
        frameState.value = frame
        previous?.releasePublished()
        if (frame == null) surfaceOutput.clear() else surfaceOutput.present(frame)
    }

    private fun framePeriodMs(current: Project): Long =
        (MILLIS_PER_SECOND / current.frameRate.coerceAtLeast(1f)).toLong()

    private companion object {
        const val MILLIS_PER_SECOND = 1_000f
        const val FRAME_METADATA_VALUES = 6
    }

    private fun softwareFrame(
        metadata: LongArray,
        timeUs: Long,
        project: Project,
        generation: Long,
    ): SoftwareFrame {
        if (metadata.isEmpty()) {
            throw IllegalStateException("Software preview returned invalid frame metadata")
        }
        val handle = metadata[0]
        if (handle <= 0L) throw IllegalStateException("Software preview returned an invalid frame handle")
        try {
            if (metadata.size != FRAME_METADATA_VALUES) {
                throw IllegalStateException("Software preview returned invalid frame metadata")
            }
            val width = Math.toIntExact(metadata[1])
            val height = Math.toIntExact(metadata[2])
            val missingMatte = statusFlag(metadata[3])
            val gradeUnavailable = statusFlag(metadata[4])
            val tail = Math.toIntExact(metadata[5]).takeIf { it != 0 }?.let(::SoftwareTail)
            if (width <= 0 || height <= 0) {
                throw IllegalStateException("Software preview returned invalid frame dimensions")
            }
            return SoftwareFrame(
                handle, width, height, timeUs, generation, project, missingMatte, gradeUnavailable, tail,
            )
        } catch (error: Exception) {
            NativeCore.releaseSoftwareFrame(handle)
            throw error
        }
    }

    private fun statusFlag(value: Long): Boolean = when (value) {
        0L -> false
        1L -> true
        else -> throw IllegalStateException("Software preview returned invalid status metadata")
    }

    private fun advanceGeneration(): Long {
        val next = advanceProgramFrameGeneration(policyHandle, frameSource)
        renderGenerationState.value = next
        return next
    }
}

private data class HdrState(val request: Int, val revision: Long)

class SoftwareFrame internal constructor(
    private val handle: Long,
    internal val width: Int,
    internal val height: Int,
    val timeUs: Long,
    internal val generation: Long = 0L,
    internal val project: Project? = null,
    internal val matteUnavailable: Boolean = false,
    internal val gradeUnavailable: Boolean = false,
    internal val tail: SoftwareTail? = null,
) {
    private var released = false

    @Synchronized
    internal fun acquire(): SoftwareFrameLease? {
        if (released) return null
        val retained = NativeCore.retainSoftwareFrame(handle)
        return retained.takeIf { it > 0L }?.let { SoftwareFrameLease(it, width, height) }
    }

    @Synchronized
    internal fun releasePublished() {
        if (released) return
        released = true
        NativeCore.releaseSoftwareFrame(handle)
    }
}

internal class SoftwareFrameLease(
    internal val handle: Long,
    val width: Int,
    val height: Int,
) : Closeable {
    private val released = AtomicBoolean(false)

    val pixels: IntArray get() = NativeCore.copySoftwareFrame(handle)

    override fun close() {
        if (released.compareAndSet(false, true)) NativeCore.releaseSoftwareFrame(handle)
    }
}

internal data class SoftwareTail(val hdr: Int)
