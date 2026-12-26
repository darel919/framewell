package app.framewell.export

import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import app.framewell.engine.askCore
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.add
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

private const val VIDEO_PREFIX = "video/"
private const val AUDIO_PREFIX = "audio/"
private const val INITIAL_CAPACITY = 1024

internal object OutputProbe {
    suspend fun ofFile(file: File, videoExpected: Boolean, encoder: JsonElement?, faults: JsonArray): OutputTimeline {
        val extractor = MediaExtractor()
        try {
            extractor.setDataSource(file.path)
            val fileEvidence = if (videoExpected) askCore("export", "inspectDeliveryFile") {
                put("path", file.path)
            } else JsonNull
            return readSamples(file, extractor, fileEvidence, encoder, faults)
        } finally {
            extractor.release()
        }
    }

    private suspend fun readSamples(
        file: File,
        extractor: MediaExtractor,
        fileEvidence: JsonElement,
        encoder: JsonElement?,
        faults: JsonArray,
    ): OutputTimeline {
        val video = extractor.trackOfMime(VIDEO_PREFIX)
        val audio = extractor.trackOfMime(AUDIO_PREFIX)
        listOfNotNull(video, audio).forEach(extractor::selectTrack)
        val videoTimes = TimeList()
        val audioTimes = TimeList()
        while (extractor.sampleTrackIndex >= 0) {
            currentCoroutineContext().ensureActive()
            val track = extractor.sampleTrackIndex
            if (track == video) videoTimes.add(extractor.sampleTime)
            if (track == audio) audioTimes.add(extractor.sampleTime)
            extractor.advance()
        }
        val videoFormat = video?.let(extractor::getTrackFormat)
        val audioFormat = audio?.let(extractor::getTrackFormat)
        val decode = if (video != null && fileEvidence != JsonNull) OutputDecode.inspect(file, video) else JsonNull
        return OutputTimeline(
            videoUs = videoTimes.toArray(),
            audioUs = audioTimes.toArray(),
            audioSampleRate = audioFormat?.getInteger(MediaFormat.KEY_SAMPLE_RATE, 0) ?: 0,
            audioChannels = audioFormat?.getInteger(MediaFormat.KEY_CHANNEL_COUNT, 0) ?: 0,
            raster = OutputSize(
                width = videoFormat?.getInteger(MediaFormat.KEY_WIDTH, 0) ?: 0,
                height = videoFormat?.getInteger(MediaFormat.KEY_HEIGHT, 0) ?: 0,
            ),
            evidence = buildJsonObject {
                put("file", fileEvidence)
                put("android", videoFormat?.outputTags() ?: JsonNull)
                put("decode", decode)
                put("encoder", encoder ?: JsonNull)
                put("faults", faults)
            },
        )
    }
}

internal fun MediaExtractor.trackOfMime(prefix: String): Int? = (0 until trackCount).firstOrNull { index ->
    getTrackFormat(index).getString(MediaFormat.KEY_MIME)?.startsWith(prefix) == true
}

private class TimeList {
    private var values = LongArray(INITIAL_CAPACITY)
    private var size = 0

    fun add(value: Long) {
        if (size == values.size) values = values.copyOf(size * 2)
        values[size++] = value
    }

    fun toArray(): LongArray = values.copyOf(size)
}

private const val WAIT_US = 10_000L
private const val MAX_IDLE_POLLS = 500

private object OutputDecode {
    suspend fun inspect(file: File, track: Int): JsonObject {
        val extractor = MediaExtractor()
        val result = DecodedSamples()
        try {
            extractor.setDataSource(file.path)
            extractor.selectTrack(track)
            val format = extractor.getTrackFormat(track)
            val codec = MediaCodec.createDecoderByType(checkNotNull(format.getString(MediaFormat.KEY_MIME)))
            try {
                codec.configure(format, null, null, 0)
                codec.start()
                drain(codec, extractor, result)
            } finally {
                codec.release()
            }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            result.failure = failure.message ?: failure.javaClass.simpleName
        } finally {
            extractor.release()
        }
        return result.evidence()
    }

    private suspend fun drain(codec: MediaCodec, extractor: MediaExtractor, result: DecodedSamples) {
        val info = MediaCodec.BufferInfo()
        var waiting = 0
        var inputEnded = false
        while (true) {
            currentCoroutineContext().ensureActive()
            if (!inputEnded) inputEnded = queueInput(codec, extractor)
            when (val index = codec.dequeueOutputBuffer(info, WAIT_US)) {
                MediaCodec.INFO_TRY_AGAIN_LATER -> {
                    waiting++
                    check(waiting < MAX_IDLE_POLLS) { "Decoder stalled while checking the rendered file." }
                }
                MediaCodec.INFO_OUTPUT_FORMAT_CHANGED -> result.formats.add(codec.outputFormat.outputTags())
                else -> if (index >= 0) {
                    waiting = 0
                    val end = info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0
                    if (info.size > 0 && info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG == 0) {
                        result.add(info.presentationTimeUs)
                    }
                    codec.releaseOutputBuffer(index, false)
                    if (end) return
                }
            }
        }
    }

    private fun queueInput(codec: MediaCodec, extractor: MediaExtractor): Boolean {
        val index = codec.dequeueInputBuffer(WAIT_US)
        if (index < 0) return false
        val input = checkNotNull(codec.getInputBuffer(index))
        input.clear()
        val size = extractor.readSampleData(input, 0)
        if (size < 0) {
            codec.queueInputBuffer(index, 0, 0, 0, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
            return true
        }
        codec.queueInputBuffer(index, 0, size, extractor.sampleTime, 0)
        extractor.advance()
        return false
    }
}

private class DecodedSamples {
    private val times = ArrayList<Long>()
    val formats = mutableListOf<JsonObject>()
    var failure: String? = null

    fun add(pts: Long) {
        times.add(pts)
    }

    fun evidence(): JsonObject = buildJsonObject {
        put("samples", times.size)
        put("firstUs", times.minOrNull())
        put("lastUs", times.maxOrNull())
        put("failure", failure)
        putJsonArray("formatChanges") { formats.forEach { add(it) } }
        putJsonArray("timestampsUs") { times.forEach { add(it) } }
    }
}
