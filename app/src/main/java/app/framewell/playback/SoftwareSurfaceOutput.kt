package app.framewell.playback

import android.view.Surface
import app.framewell.monitor.MonitorCore
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong

internal class SoftwareSurfaceOutput(private val onFailure: (Throwable) -> Unit) {
    private class Target(
        val surface: Surface,
        val width: Int,
        val height: Int,
        val key: Long,
    ) {
        @Volatile var valid = true
    }

    private class Pending(
        val target: Target,
        val lease: SoftwareFrameLease?,
    ) {
        private val released = AtomicBoolean(false)

        fun release() {
            if (released.compareAndSet(false, true)) lease?.close()
        }
    }

    private val worker = Executors.newSingleThreadExecutor()
    private val lock = Any()
    private val nextKey = AtomicLong(System.nanoTime().coerceAtLeast(1L))
    @Volatile private var target: Target? = null
    private var pending: Pending? = null
    private var scheduled = false
    private var closed = false

    fun attach(surface: Surface, width: Int, height: Int) {
        if (!surface.isValid || width <= 0 || height <= 0) return
        synchronized(lock) {
            if (closed) return
            val current = target
            if (current != null && current.surface === surface && current.width == width && current.height == height) return
            current?.valid = false
            if (current != null && pending?.target === current) {
                pending?.release()
                pending = null
            }
            target = Target(surface, width, height, nextKey.incrementAndGet())
        }
    }

    fun present(frame: SoftwareFrame) {
        val current = target?.takeIf { it.valid } ?: return
        val lease = frame.acquire() ?: return
        enqueue(Pending(current, lease))
    }

    fun clear() {
        val current = target?.takeIf { it.valid } ?: return
        enqueue(Pending(current, null))
    }

    fun detach(surface: Surface) {
        synchronized(lock) {
            val current = target ?: return
            if (current.surface !== surface) return
            current.valid = false
            target = null
            if (pending?.target === current) {
                pending?.release()
                pending = null
            }
            worker.execute {
                if (target == null) MonitorCore.closeHdr()
            }
        }
    }

    private fun enqueue(frame: Pending) {
        synchronized(lock) {
            if (closed || !frame.target.valid || target !== frame.target) {
                frame.release()
                return
            }
            pending?.release()
            pending = frame
            if (!scheduled) {
                scheduled = true
                worker.execute(::drain)
            }
        }
    }

    private fun drain() {
        while (true) {
            val frame = synchronized(lock) {
                val next = pending
                pending = null
                if (next == null) scheduled = false
                next
            } ?: return
            try {
                if (frame.target.valid && target === frame.target && frame.target.surface.isValid) {
                    val presentationUs = System.nanoTime() / 1_000
                    val submitted = if (frame.lease == null) {
                        MonitorCore.presentSlate(
                            frame.target.surface, frame.target.key, 0, null, false,
                        )
                    } else {
                        MonitorCore.presentSoftwareSdr(
                            frame.target.surface,
                            frame.lease.handle,
                            frame.target.key,
                            null,
                            presentationUs,
                        )
                    }
                    if (submitted <= 0L) throw IllegalStateException("Software preview surface did not accept a frame")
                }
            } catch (failure: Exception) {
                if (frame.target.valid && target === frame.target && frame.target.surface.isValid) onFailure(failure)
            } finally {
                frame.release()
            }
        }
    }

    fun close() {
        synchronized(lock) {
            if (closed) return
            closed = true
            target?.valid = false
            target = null
            pending?.release()
            pending = null
            worker.execute { MonitorCore.closeHdr() }
            worker.shutdown()
        }
    }
}
