package app.framewell.render.audio

import androidx.media3.common.audio.AudioProcessor.AudioFormat
import androidx.media3.common.audio.AudioProcessor.StreamMetadata
import androidx.media3.common.audio.BaseAudioProcessor
import app.framewell.model.AudioEffect
import app.framewell.render.audio.ducking.DuckingGain
import java.nio.ByteBuffer

internal class ClipAudioProcessor(
    private val effects: List<AudioEffect>,
    private val shaping: AudioShaping,
    private val ducking: DuckingGain?,
    private val silenced: Boolean = false,
) : BaseAudioProcessor() {
    private val converter = StereoFloatConverter()
    private var chain: NativeAudioChain? = null
    private var framesSinceFlush = 0L
    private var framesToSkip = 0
    private var tailFrames = 0

    override fun onConfigure(inputAudioFormat: AudioFormat): AudioFormat =
        StereoFloatConverter.outputFormat(inputAudioFormat)

    override fun onFlush(streamMetadata: StreamMetadata) {
        chain?.close()
        chain = NativeAudioChain.open(effects, outputAudioFormat.sampleRate)
        framesSinceFlush = 0L
        framesToSkip = chain?.latencyFrames ?: 0
        tailFrames = framesToSkip
    }

    override fun onReset() {
        chain?.close()
        chain = null
    }

    override fun queueInput(inputBuffer: ByteBuffer) {
        val frames = converter.convert(inputBuffer, inputAudioFormat)
        if (frames == 0) return
        val samples = converter.samples
        val sampleCount = frames * 2
        shaping.apply(samples, frames, framesSinceFlush, outputAudioFormat.sampleRate)
        ducking?.apply(samples, frames, framesSinceFlush, outputAudioFormat.sampleRate)
        chain?.process(samples, sampleCount)
        if (silenced) samples.fill(0f, 0, sampleCount)
        val skipped = minOf(framesToSkip, frames)
        framesToSkip -= skipped
        writeOutput(samples, skipped * 2, sampleCount)
        framesSinceFlush += frames
    }

    override fun getOutput(): ByteBuffer {
        if (super.isEnded() && tailFrames > 0) writeTail()
        return super.getOutput()
    }

    override fun isEnded(): Boolean = super.isEnded() && tailFrames == 0

    private fun writeTail() {
        val sampleCount = tailFrames * 2
        val samples = FloatArray(sampleCount)
        chain?.process(samples, sampleCount)
        if (silenced) samples.fill(0f)
        val skipped = minOf(framesToSkip, tailFrames)
        framesToSkip -= skipped
        tailFrames = 0
        writeOutput(samples, skipped * 2, sampleCount)
    }

    private fun writeOutput(samples: FloatArray, fromSample: Int, toSample: Int) {
        val bytes = (toSample - fromSample) * Short.SIZE_BYTES
        val output = replaceOutputBuffer(bytes)
        val shorts = output.asShortBuffer()
        for (index in fromSample until toSample) {
            shorts.put((samples[index].coerceIn(-1f, 1f) * Short.MAX_VALUE).toInt().toShort())
        }
        output.limit(bytes)
    }
}
