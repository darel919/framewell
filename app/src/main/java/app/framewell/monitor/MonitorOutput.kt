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
        val submitted: (Long, Long) -> Unit,
        val failed: () -> Unit,
    ) {
        @Volatile var valid = true
        var dropped = 0L
        var reportedAtMs: Long? = null
    }

    private class Frame(val target: Target, val ptsUs: Long?, val draw: (Canvas, Rect) -> Unit)

    private val worker = Executors.newSingleThreadExecutor()
    private val queue = Any()
    private val paint = Paint(Paint.FILTER_BITMAP_FLAG)
    private var pending: Frame? = null
    private var draining = false
    private var closed = false

    fun bitmap(target: Target, ptsUs: Long, bitmap: Bitmap) = offer(target, ptsUs) { canvas, area ->
        canvas.drawBitmap(bitmap, null, area, paint)
    }

    fun gpu(target: Target, ptsUs: Long, pixels: IntArray) {
        if (pixels.size <= GPU_HEADER) {
            main.post { if (target.valid) target.failed() }
            return
        }
        offer(target, ptsUs) { canvas, area ->
            val width = pixels[1]
            val height = pixels[2]
            val bitmap = Bitmap.createBitmap(pixels, GPU_HEADER, width, width, height, Bitmap.Config.ARGB_8888)
            try {
                canvas.drawBitmap(bitmap, null, area, paint)
            } finally {
                bitmap.recycle()
            }
        }
    }

    fun pattern(target: Target) = offer(target, 0) { canvas, area ->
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

    fun black(target: Target) = offer(target, null) { _, _ -> }

    private fun offer(target: Target, ptsUs: Long?, draw: (Canvas, Rect) -> Unit) {
        synchronized(queue) {
            if (closed || !target.valid) return
            if (pending?.target === target) target.dropped++
            pending = Frame(target, ptsUs, draw)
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
            val canvas = target.surface.lockCanvas(null)
            try {
                canvas.drawColor(Color.BLACK)
                if (target.valid) frame.draw(canvas, viewport(canvas, target.viewport))
            } finally {
                target.surface.unlockCanvasAndPost(canvas)
            }
            val ptsUs = frame.ptsUs ?: return
            val now = SystemClock.uptimeMillis()
            if (target.reportedAtMs?.let { now - it < REPORT_INTERVAL_MS } != true) {
                target.reportedAtMs = now
                val dropped = synchronized(queue) { target.dropped }
                main.post { if (target.valid) target.submitted(ptsUs, dropped) }
            }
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
            worker.shutdown()
        }
    }

    private companion object {
        const val GPU_HEADER = 3
        const val REPORT_INTERVAL_MS = 1_000L
    }
}
