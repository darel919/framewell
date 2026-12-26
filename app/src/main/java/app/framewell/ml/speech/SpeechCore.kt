package app.framewell.ml.speech

import app.framewell.engine.CoreJson
import app.framewell.engine.SubtitleCue
import app.framewell.engine.askCore
import app.framewell.model.Keyframe
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.Base64
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.put

@Serializable
internal data class SpeechClip(
    val startUs: Long,
    val sourceInUs: Long,
    val durationUs: Long,
    val speed: Double,
    val speedKeys: List<Keyframe> = emptyList(),
)

@Serializable
internal data class SpeechFile(val name: String, val url: String, val bytes: Long, val ready: Boolean)

@Serializable
internal data class SpeechModelStatus(val model: String, val files: List<SpeechFile>)

@Serializable
internal data class SpeechHandle(val handle: Long)

@Serializable
internal data class SpeechPush(val processedUs: Long, val complete: Boolean, val fraction: Float)

@Serializable
internal data class SpeechWindow(val ready: Boolean, val mel: String? = null)

@Serializable
internal data class SpeechDecoderState(val tokens: List<Int>, val position: Int)

@Serializable
internal data class SpeechDecodeStep(val done: Boolean, val tokens: List<Int> = emptyList(), val position: Int = 0)

@Serializable
internal data class SpeechClosed(
    val cues: List<SubtitleCue>,
    val languages: List<String>,
    val windows: Long,
    val silentWindows: Long,
)

internal object SpeechCore {
    fun modelStatus(directory: String): SpeechModelStatus =
        decode(askCore(OP_TYPE, "modelStatus") { put("directory", directory) })

    fun verifyFile(name: String, path: String) {
        askCore(OP_TYPE, "verifyFile") {
            put("name", name)
            put("path", path)
        }
    }

    fun open(directory: String, clip: SpeechClip): Long = decode<SpeechHandle>(
        askCore(OP_TYPE, "open") {
            put("directory", directory)
            put("clip", CoreJson.format.encodeToJsonElement(SpeechClip.serializer(), clip))
        },
    ).handle

    fun origin(handle: Long, originUs: Long) {
        askCore(OP_TYPE, "origin") {
            put("handle", handle)
            put("originUs", originUs)
        }
    }

    fun push(handle: Long, interleavedStereo: FloatArray): SpeechPush = decode(
        askCore(OP_TYPE, "push") {
            put("handle", handle)
            put("samples", encodeFloats(interleavedStereo))
        },
    )

    fun window(handle: Long, flush: Boolean): SpeechWindow = decode(
        askCore(OP_TYPE, "window") {
            put("handle", handle)
            put("flush", flush)
        },
    )

    fun decodeStart(handle: Long, length: Int): SpeechDecoderState = decode(
        askCore(OP_TYPE, "decodeStart") {
            put("handle", handle)
            put("length", length)
        },
    )

    fun decodeStep(handle: Long, logits: FloatArray): SpeechDecodeStep = decode(
        askCore(OP_TYPE, "decodeStep") {
            put("handle", handle)
            put("logits", encodeFloats(logits))
        },
    )

    fun close(handle: Long): SpeechClosed = decode(
        askCore(OP_TYPE, "close") { put("handle", handle) },
    )

    fun melValues(encoded: String): FloatArray {
        val bytes = Base64.getDecoder().decode(encoded)
        val values = FloatArray(bytes.size / Float.SIZE_BYTES)
        ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).asFloatBuffer().get(values)
        return values
    }

    private inline fun <reified T> decode(element: JsonElement): T =
        CoreJson.format.decodeFromJsonElement(element)

    private fun encodeFloats(values: FloatArray): String {
        val bytes = ByteBuffer.allocate(values.size * Float.SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
        bytes.asFloatBuffer().put(values)
        return Base64.getEncoder().encodeToString(bytes.array())
    }

    private const val OP_TYPE = "speech"
}
