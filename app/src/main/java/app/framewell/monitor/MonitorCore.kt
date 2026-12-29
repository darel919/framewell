package app.framewell.monitor

import android.view.Surface
import androidx.annotation.Keep
import app.framewell.model.Project
import app.framewell.playback.PreviewFiles
import kotlinx.serialization.Serializable

@Keep
internal object MonitorCore {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun open(off: Boolean): Long
    external fun update(handle: Long, request: String, program: Boolean): String
    external fun close(handle: Long)
    external fun drawGpu(timeUs: Long, sources: Long, origin: PreviewFiles): IntArray
    external fun openHdr(surface: Surface, hdr: Int)
    external fun presentHdr(surface: Surface, surfaceKey: Long, hdr: Int, frame: IntArray, viewport: IntArray, offset: Int, presentationTimeUs: Long): Long
    external fun presentShared(surface: Surface, token: Long, surfaceKey: Long, hdr: Int, viewport: IntArray, viewing: Int, presentationTimeUs: Long): Long
    external fun presentSoftwareSdr(surface: Surface, frame: Long, surfaceKey: Long, viewport: IntArray?, presentationTimeUs: Long): Long
    external fun presentSoftwareHdr(surface: Surface, frame: Long, surfaceKey: Long, hdr: Int, viewport: IntArray, presentationTimeUs: Long): Long
    external fun presentSlate(surface: Surface, surfaceKey: Long, hdr: Int, viewport: IntArray?, pattern: Boolean): Long
    external fun closeHdr()
    external fun openFrameQueue(): Long
    external fun submitFrame(queue: Long, revision: Long, ptsUs: Long, render: Long, planHash: Long): String
    external fun acknowledgeFrame(queue: Long, generation: Long, serial: Long, delivered: Boolean): String
    external fun resetFrames(queue: Long)
    external fun countDroppedFrame(queue: Long)
    external fun closeFrameQueue(queue: Long)
}

@Serializable
internal data class MonitorStamp(val generation: Long, val serial: Long)

@Serializable
internal data class MonitorQueued(val stamp: MonitorStamp)

@Serializable
internal data class MonitorAdmission(val frame: MonitorQueued? = null)

@Serializable
internal data class MonitorRelease(val next: MonitorQueued? = null, val dropped: Long = 0L)

@Serializable
internal data class MonitorIdentity(val revision: Long, val render: Long, val planHash: String) {
    val planHashBits: Long get() = planHash.toULong(16).toLong()
}

@Serializable
internal data class MonitorMemory(
    val surfaces: Int,
    val stagingBuffers: Int,
    val surfaceBytes: Long,
    val stagingBytesPerFrame: Long,
    val peakBytes: Long,
)

internal class MonitorGpuSink(
    val hdr: Int,
    val viewing: Int,
    private val frame: (Project, Long, IntArray, Long?) -> Unit,
) {
    fun submit(project: Project, timeUs: Long, pixels: IntArray, renderUs: Long? = null) =
        frame(project, timeUs, pixels, renderUs)
}

@Serializable
internal data class MonitorTrialSummary(val medianUs: Long, val p95Us: Long, val worstUs: Long)

@Serializable
internal data class MonitorSubmission(
    val readyUs: Long?,
    val localUs: Long?,
    val externalUs: Long?,
    val renderUs: Long?,
)

@Serializable
internal data class MonitorTicket(val project: Long, val surface: Long)

@Serializable
internal data class MonitorDisplay(
    val id: Int,
    val name: String,
    val valid: Boolean,
    val presentation: Boolean,
    val width: Int,
    val height: Int,
    val refreshMillihz: Int,
    val rotation: Int,
    val hdrTypes: List<Int>,
    val modes: List<Int> = emptyList(),
)

@Serializable
internal data class MonitorMode(
    val sourceMillihz: Int? = null,
    val targetMillihz: Int? = null,
    val cadence: String = "unknown",
    val repeats: Int = 0,
    val reason: String = "noSequenceRate",
)

@Serializable
internal data class MonitorViewport(val x: Int, val y: Int, val width: Int, val height: Int)

@Serializable
internal data class MonitorState(
    val options: List<MonitorDisplay>,
    val display: MonitorDisplay?,
    val ticket: MonitorTicket,
    val windowGeneration: Long,
    val status: String,
    val off: Boolean,
    val blackout: Boolean,
    val pattern: Boolean,
    val path: String,
    val hdrRequest: Int,
    val hdrRejected: Boolean,
    val firstSubmissionUs: Long?,
    val submissionSkewUs: Long?,
    val renderP95Us: Long?,
    val firstSubmissionTrials: MonitorTrialSummary?,
    val size: List<Int>?,
    val viewport: MonitorViewport?,
    val outputSize: List<Int>? = null,
    val dropped: Long?,
    val ptsUs: Long?,
    val show: Boolean,
    val reveal: Boolean,
    val feed: Boolean,
    val viewing: String = "reference",
    val requestedViewing: String = "reference",
    val matching: Boolean = false,
    val mode: MonitorMode = MonitorMode(),
    val graphicsKib: Long? = null,
    val audioDriftUs: Long? = null,
    val audioDriftWorstUs: Long? = null,
    val identity: MonitorIdentity? = null,
    val memory: MonitorMemory? = null,
    val source: String,
)
