package app.framewell.monitor

import android.graphics.Bitmap
import android.os.Handler
import android.os.SystemClock
import android.view.Surface
import java.util.concurrent.Executors

internal class MonitorOutput(private val main: Handler) {
    class Target(
        val surface: Surface,
        val viewport: MonitorViewport?,
        val hdr: Int,
        val surfaceReadyUs: Long,
        val submitted: (Long, Long, MonitorSubmission) -> Unit,
        val failed: () -> Unit,
    ) {
        @Volatile var valid = true
        var dropped = 0L
        var reportedAtMs: Long? = null
    }

    private class Frame(
        val target: Target,
        val ptsUs: Long?,
        val readyUs: Long?,
        val localUs: Long?,
        val renderUs: Long?,
        val post: () -> Long,
    )

    private val worker = Executors.newSingleThreadExecutor()
    private val queue = Any()
    private var pending: Frame? = null
    private var draining = false
    private var closed = false

    fun probe(surface: Surface, hdr: Int, result: (Boolean) -> Unit) {
        worker.execute {
            val ready = runCatching { MonitorCore.openHdr(surface, hdr) }.isSuccess
            main.post { result(ready) }
        }
    }

    fun closeHdr() {
        worker.execute { MonitorCore.closeHdr() }
    }

    fun bitmap(target: Target, ptsUs: Long, bitmap: Bitmap) {
        val area = target.viewport ?: return
        offer(Frame(target, ptsUs, nowUs(), null, null) {
            MonitorCore.presentBitmap(target.surface, target.surfaceReadyUs, bitmap, area.array())
        })
    }

    fun shared(target: Target, ptsUs: Long, frame: IntArray, renderUs: Long?, viewing: Int) {
        val area = target.viewport
        if (frame.size != SHARED_HEADER || frame[1] == 0 || area == null) {
            main.post { if (target.valid) target.failed() }
            return
        }
        if (frame[1] == 1) {
            synchronized(queue) { target.dropped++ }
            return
        }
        val token = wide(frame, 2)
        val local = wide(frame, 4).takeIf { it > 0 }
        offer(Frame(target, ptsUs, nowUs(), local, renderUs) {
            MonitorCore.presentShared(target.surface, token, target.surfaceReadyUs, target.hdr, area.array(), viewing)
        })
    }

    fun softwareHdr(target: Target, ptsUs: Long, frame: IntArray, offset: Int) {
        val area = target.viewport
        if (frame.size - offset <= MonitorCore.FRAME_HEADER || area == null) {
            main.post { if (target.valid) target.failed() }
            return
        }
        offer(Frame(target, ptsUs, nowUs(), null, null) {
            MonitorCore.presentHdr(target.surface, target.surfaceReadyUs, target.hdr, frame, area.array(), offset)
        })
    }

    private fun MonitorViewport.array(): IntArray = intArrayOf(x, y, width, height)

    private fun wide(frame: IntArray, offset: Int): Long =
        (frame[offset].toLong() and 0xffffffffL) or (frame[offset + 1].toLong() shl 32)

    fun pattern(target: Target) = slate(target, 0, pattern = true)

    fun black(target: Target) = slate(target, null, pattern = false)

    private fun slate(target: Target, ptsUs: Long?, pattern: Boolean) =
        offer(Frame(target, ptsUs, null, null, null) {
            MonitorCore.presentSlate(target.surface, target.surfaceReadyUs, target.hdr, target.viewport?.array(), pattern)
        })

    private fun offer(frame: Frame) {
        synchronized(queue) {
            if (closed || !frame.target.valid) return
            if (pending?.target === frame.target) frame.target.dropped++
            pending = frame
            if (!draining) {
                draining = true
                worker.execute(::drain)
            }
        }
    }

    private fun drain() {
        while (true) {
            val frame = synchronized(queue) {
                pending.also {
                    pending = null
                    if (it == null) draining = false
                }
            } ?: return
            if (frame.target.valid) submit(frame)
        }
    }

    private fun submit(frame: Frame) {
        val target = frame.target
        try {
            val submittedUs = frame.post().takeIf { it > 0 } ?: run {
                synchronized(queue) { target.dropped++ }
                return
            }
            val ptsUs = frame.ptsUs ?: return
            if (!target.valid) return
            val now = SystemClock.uptimeMillis()
            if (target.reportedAtMs?.let { now - it < REPORT_INTERVAL_MS } == true) return
            target.reportedAtMs = now
            val sample = MonitorSubmission(
                frame.readyUs?.coerceAtLeast(target.surfaceReadyUs), frame.localUs, submittedUs, frame.renderUs,
            )
            val dropped = synchronized(queue) { target.dropped }
            main.post { if (target.valid) target.submitted(ptsUs, dropped, sample) }
        } catch (_: RuntimeException) {
            main.post { if (target.valid) target.failed() }
        }
    }

    fun close() {
        synchronized(queue) {
            closed = true
            pending = null
            closeHdr()
            worker.shutdown()
        }
    }

    companion object {
        fun nowUs(): Long = System.nanoTime() / 1_000
        private const val SHARED_HEADER = 6
        private const val REPORT_INTERVAL_MS = 1_000L
    }
}
