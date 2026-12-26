package app.framewell.monitor

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Rect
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
    private val paint = Paint(Paint.FILTER_BITMAP_FLAG)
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

    fun bitmap(target: Target, ptsUs: Long, bitmap: Bitmap) = picture(target, ptsUs, nowUs()) { canvas, area ->
        canvas.drawBitmap(bitmap, null, area, paint)
    }

    fun gpu(target: Target, ptsUs: Long, pixels: IntArray, renderUs: Long?) {
        val ready = nowUs()
        if (pixels.size <= MonitorCore.FRAME_HEADER) {
            main.post { if (target.valid) target.failed() }
            return
        }
        val local = ((pixels[4].toLong() shl 32) or (pixels[3].toLong() and 0xffffffffL)).takeIf { it > 0 }
        if (target.hdr != 0) {
            val area = target.viewport
            if (area == null) {
                main.post { if (target.valid) target.failed() }
                return
            }
            offer(Frame(target, ptsUs, ready, local, renderUs) {
                MonitorCore.presentHdr(pixels, intArrayOf(area.x, area.y, area.width, area.height))
            })
        } else {
            picture(target, ptsUs, ready, local, renderUs) { canvas, area -> drawGpuBitmap(canvas, area, pixels) }
        }
    }

    private fun drawGpuBitmap(canvas: Canvas, area: Rect, pixels: IntArray) {
        val width = pixels[1]
        val height = pixels[2]
        val bitmap = Bitmap.createBitmap(pixels, MonitorCore.FRAME_HEADER, width, width, height, Bitmap.Config.ARGB_8888)
        try {
            canvas.drawBitmap(bitmap, null, area, paint)
        } finally {
            bitmap.recycle()
        }
    }

    fun pattern(target: Target) = picture(target, 0, null) { canvas, area ->
        val border = Paint().apply {
            color = Color.WHITE
            style = Paint.Style.STROKE
            strokeWidth = 4f
        }
        area.inset(2, 2)
        canvas.drawRect(area, border)
        canvas.drawLine(area.left.toFloat(), area.top.toFloat(), area.right.toFloat(), area.bottom.toFloat(), border)
        canvas.drawLine(area.right.toFloat(), area.top.toFloat(), area.left.toFloat(), area.bottom.toFloat(), border)
    }

    fun black(target: Target) = picture(target, null, null) { _, _ -> }

    private fun picture(
        target: Target,
        ptsUs: Long?,
        readyUs: Long?,
        localUs: Long? = null,
        renderUs: Long? = null,
        draw: (Canvas, Rect) -> Unit,
    ) = offer(Frame(target, ptsUs, readyUs, localUs, renderUs) {
        val canvas = target.surface.lockCanvas(null)
        try {
            canvas.drawColor(Color.BLACK)
            if (target.valid) draw(canvas, viewport(canvas, target.viewport))
        } finally {
            target.surface.unlockCanvasAndPost(canvas)
        }
        nowUs()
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
            val submittedUs = frame.post().takeIf { it > 0 }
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

    private fun viewport(canvas: Canvas, area: MonitorViewport?): Rect =
        area?.let { Rect(it.x, it.y, it.x + it.width, it.y + it.height) }
            ?: Rect(0, 0, canvas.width, canvas.height)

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
        private const val REPORT_INTERVAL_MS = 1_000L
    }
}
