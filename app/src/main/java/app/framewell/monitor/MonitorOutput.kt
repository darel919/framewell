package app.framewell.monitor

import android.os.Handler
import android.os.SystemClock
import android.view.Surface
import app.framewell.engine.CoreJson
import app.framewell.playback.SoftwareFrame
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.Executors

internal class MonitorOutput(private val main: Handler, private val currentIdentity: () -> MonitorIdentity?) {
    class Target(
        val surface: Surface,
        val viewport: MonitorViewport?,
        val hdr: Int,
        val surfaceReadyUs: Long,
        val submitted: (Long, Long, MonitorSubmission) -> Unit,
        val failed: () -> Unit,
    ) {
        @Volatile var valid = true
        var reportedAtMs: Long? = null
        val area: IntArray? = viewport?.let { intArrayOf(it.x, it.y, it.width, it.height) }
    }

    private class Frame(
        val target: Target,
        val ptsUs: Long?,
        val readyUs: Long?,
        val localUs: Long?,
        val renderUs: Long?,
        private val releasePayload: () -> Unit = {},
        val post: () -> Long,
    ) {
        private val released = AtomicBoolean(false)

        fun release() {
            if (released.compareAndSet(false, true)) releasePayload()
        }
    }

    private class Admitted(val frame: Frame, val stamp: MonitorStamp)

    private val worker = Executors.newSingleThreadExecutor()
    private val lock = Any()
    private val queue = MonitorCore.openFrameQueue()
    private var pending: Frame? = null
    private var starting: Admitted? = null
    private var scheduled = false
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

    fun software(target: Target, frame: SoftwareFrame) {
        val lease = frame.acquire() ?: return
        val area = target.area
        if (area == null) {
            lease.close()
            return
        }
        val readyUs = nowUs()
        offer(Frame(target, frame.timeUs, readyUs, null, null, lease::close) {
            MonitorCore.presentSoftwareSdr(
                target.surface,
                lease.handle,
                target.surfaceReadyUs,
                area,
                readyUs,
            )
        })
    }

    fun shared(target: Target, ptsUs: Long, frame: IntArray, renderUs: Long?, viewing: Int) {
        val area = target.area
        if (frame.size != SHARED_HEADER || frame[1] == 0 || area == null) {
            main.post { if (target.valid) target.failed() }
            return
        }
        if (frame[1] == 1) {
            countDropped()
            return
        }
        val token = wide(frame, 2)
        val local = wide(frame, 4).takeIf { it > 0 }
        val readyUs = nowUs()
        val presentationUs = local?.takeIf { it > 0 } ?: readyUs
        offer(Frame(target, ptsUs, readyUs, local, renderUs) {
            MonitorCore.presentShared(
                target.surface,
                token,
                target.surfaceReadyUs,
                target.hdr,
                area,
                viewing,
                presentationUs,
            )
        })
    }

    fun softwareHdr(target: Target, ptsUs: Long, frame: SoftwareFrame) {
        val lease = frame.acquire() ?: return
        val area = target.area
        if (area == null) {
            lease.close()
            main.post { if (target.valid) target.failed() }
            return
        }
        val readyUs = nowUs()
        offer(Frame(target, ptsUs, readyUs, null, null, lease::close) {
            MonitorCore.presentSoftwareHdr(
                target.surface,
                lease.handle,
                target.surfaceReadyUs,
                target.hdr,
                area,
                readyUs,
            )
        })
    }

    private fun wide(frame: IntArray, offset: Int): Long =
        (frame[offset].toLong() and 0xffffffffL) or (frame[offset + 1].toLong() shl 32)

    fun pattern(target: Target) = slate(target, 0, pattern = true)

    fun black(target: Target) = slate(target, null, pattern = false)

    private fun slate(target: Target, ptsUs: Long?, pattern: Boolean) =
        offer(Frame(target, ptsUs, null, null, null) {
            MonitorCore.presentSlate(target.surface, target.surfaceReadyUs, target.hdr, target.area, pattern)
        })

    fun reset() {
        synchronized(lock) {
            if (closed) return
            pending?.release()
            starting?.frame?.release()
            pending = null
            starting = null
            MonitorCore.resetFrames(queue)
        }
    }

    private fun offer(frame: Frame) {
        var accepted = false
        try {
            synchronized(lock) {
                if (!closed && frame.target.valid) {
                    val identity = currentIdentity()
                    if (identity != null) {
                        val admission = CoreJson.format.decodeFromString(
                            MonitorAdmission.serializer(),
                            MonitorCore.submitFrame(
                                queue,
                                identity.revision,
                                frame.ptsUs ?: 0L,
                                identity.render,
                                identity.planHashBits,
                            ),
                        )
                        val stamp = admission.frame?.stamp
                        if (stamp == null) {
                            pending?.release()
                            pending = frame
                        } else {
                            starting?.frame?.release()
                            starting = Admitted(frame, stamp)
                            schedule()
                        }
                        accepted = true
                    }
                }
            }
        } catch (_: Exception) {
            frame.release()
            main.post { if (frame.target.valid) frame.target.failed() }
            return
        }
        if (!accepted) frame.release()
    }

    private fun schedule() {
        if (scheduled) return
        scheduled = true
        worker.execute(::drain)
    }

    private fun countDropped() {
        synchronized(lock) {
            if (!closed) MonitorCore.countDroppedFrame(queue)
        }
    }

    private fun drain() {
        while (true) {
            val current = takeStarting() ?: return
            val frame = current.frame
            try {
                val submittedUs = if (frame.target.valid) draw(frame) else null
                val dropped = release(current.stamp, submittedUs != null)
                if (submittedUs != null) report(frame, submittedUs, dropped)
            } catch (_: Exception) {
                main.post { if (frame.target.valid) frame.target.failed() }
            } finally {
                frame.release()
            }
        }
    }

    private fun takeStarting(): Admitted? =
        synchronized(lock) {
            val next = starting
            starting = null
            if (next == null) scheduled = false
            next
        }

    private fun draw(frame: Frame): Long? = try {
        val submittedUs = frame.post()
        if (submittedUs > 0L) submittedUs else {
            fail(frame)
            null
        }
    } catch (_: RuntimeException) {
        fail(frame)
        null
    }

    private fun fail(frame: Frame) {
        main.post {
            if (frame.target.valid) frame.target.failed()
        }
    }

    private fun release(stamp: MonitorStamp, delivered: Boolean): Long =
        synchronized(lock) {
            if (closed) return@synchronized 0L
            val release = CoreJson.format.decodeFromString(
                MonitorRelease.serializer(),
                MonitorCore.acknowledgeFrame(queue, stamp.generation, stamp.serial, delivered),
            )
            promote(release.next)
            release.dropped
        }

    private fun promote(next: MonitorQueued?) {
        if (next == null) return
        val payload = pending ?: return
        pending = null
        starting = Admitted(payload, next.stamp)
    }

    private fun report(frame: Frame, submittedUs: Long, dropped: Long) {
        val target = frame.target
        val ptsUs = frame.ptsUs ?: return
        if (!target.valid) return
        val now = SystemClock.uptimeMillis()
        if (target.reportedAtMs?.let { now - it < REPORT_INTERVAL_MS } == true) return
        target.reportedAtMs = now
        val sample = MonitorSubmission(
            frame.readyUs?.coerceAtLeast(target.surfaceReadyUs), frame.localUs, submittedUs, frame.renderUs,
        )
        main.post { if (target.valid) target.submitted(ptsUs, dropped, sample) }
    }

    fun close() {
        synchronized(lock) {
            if (closed) return
            closed = true
            pending?.release()
            starting?.frame?.release()
            pending = null
            starting = null
            closeHdr()
            worker.shutdown()
            MonitorCore.closeFrameQueue(queue)
        }
    }

    companion object {
        fun nowUs(): Long = System.nanoTime() / 1_000
        private const val SHARED_HEADER = 6
        private const val REPORT_INTERVAL_MS = 1_000L
    }
}
