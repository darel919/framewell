package app.framewell.device.benchmark

import android.media.MediaCodec
import java.nio.ByteBuffer

internal class PumpInput(val ptsUs: Long, val flags: Int, val write: (ByteBuffer) -> Int)

internal class CodecPump(
    private val codec: MediaCodec,
    private val inputs: Iterator<PumpInput>,
    private val onOutput: (ByteBuffer, MediaCodec.BufferInfo) -> Unit,
) {
    private val info = MediaCodec.BufferInfo()
    private var inputDone = false
    private var outputDone = false
    private var lastProgressNanos = System.nanoTime()

    fun run() {
        while (!outputDone) {
            if (System.nanoTime() - lastProgressNanos > STALL_NANOS) {
                throw BenchmarkUnavailableException("H.264 codec stopped making progress")
            }
            if (!inputDone) queueInput()
            drainOutput()
        }
    }

    private fun queueInput() {
        val index = codec.dequeueInputBuffer(WAIT_US)
        if (index < 0) return
        lastProgressNanos = System.nanoTime()
        if (!inputs.hasNext()) {
            codec.queueInputBuffer(index, 0, 0, 0L, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
            inputDone = true
            return
        }
        val input = inputs.next()
        val buffer = codec.getInputBuffer(index)
            ?: throw BenchmarkUnavailableException("H.264 codec returned no input buffer")
        buffer.clear()
        val size = input.write(buffer)
        codec.queueInputBuffer(index, 0, size, input.ptsUs, input.flags)
    }

    private fun drainOutput() {
        val index = codec.dequeueOutputBuffer(info, WAIT_US)
        if (index < 0) return
        lastProgressNanos = System.nanoTime()
        val buffer = codec.getOutputBuffer(index)
            ?: throw BenchmarkUnavailableException("H.264 codec returned no output buffer")
        if (info.size > 0) onOutput(buffer, info)
        codec.releaseOutputBuffer(index, false)
        outputDone = (info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0
    }

    private companion object {
        const val WAIT_US = 10_000L
        const val STALL_NANOS = 5_000_000_000L
    }
}
