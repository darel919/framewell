package app.framewell.monitor

import androidx.annotation.Keep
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
}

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
    val size: List<Int>?,
    val viewport: MonitorViewport?,
    val dropped: Long?,
    val ptsUs: Long?,
    val show: Boolean,
    val reveal: Boolean,
    val feed: Boolean,
)
