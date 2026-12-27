package app.framewell.monitor

import android.graphics.Bitmap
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
    external fun presentHdr(surface: Surface, surfaceKey: Long, hdr: Int, frame: IntArray, viewport: IntArray, offset: Int): Long
    external fun presentShared(surface: Surface, token: Long, surfaceKey: Long, hdr: Int, viewport: IntArray, viewing: Int): Long
    external fun presentBitmap(surface: Surface, surfaceKey: Long, bitmap: Bitmap, viewport: IntArray): Long
    external fun presentSlate(surface: Surface, surfaceKey: Long, hdr: Int, viewport: IntArray?, pattern: Boolean): Long
    external fun closeHdr()

    const val FRAME_HEADER = 5
}

internal class MonitorGpuSink(
    val hdr: Int,
    val viewing: Int,
    private val frame: (Project, Long, IntArray, Long?, Int) -> Unit,
) {
    fun submit(project: Project, timeUs: Long, pixels: IntArray, renderUs: Long? = null, offset: Int = 0) =
        frame(project, timeUs, pixels, renderUs, offset)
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
)
