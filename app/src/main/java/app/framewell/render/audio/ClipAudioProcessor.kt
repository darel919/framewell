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

    override fun onConfigure(inputAudioFormat: AudioFormat): AudioFormat =
        StereoFloatConverter.outputFormat(inputAudioFormat)

    override fun onFlush(streamMetadata: StreamMetadata) {
        chain?.close()
        chain = NativeAudioChain.open(effects, outputAudioFormat.sampleRate)
        framesSinceFlush = 0L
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
        writeOutput(samples, sampleCount)
        framesSinceFlush += frames
    }

    private fun writeOutput(samples: FloatArray, sampleCount: Int) {
        val bytes = sampleCount * Short.SIZE_BYTES
        val output = replaceOutputBuffer(bytes)
        val shorts = output.asShortBuffer()
        for (index in 0 until sampleCount) {
            shorts.put((samples[index].coerceIn(-1f, 1f) * Short.MAX_VALUE).toInt().toShort())
        }
        output.limit(bytes)
    }
}
