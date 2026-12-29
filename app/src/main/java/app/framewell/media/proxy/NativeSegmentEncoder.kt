package app.framewell.media.proxy

import android.content.Context
import app.framewell.engine.CoreJson
import app.framewell.export.EncoderCatalog
import app.framewell.playback.PreviewFiles
import java.io.File
import java.io.IOException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArrayBuilder
import kotlinx.serialization.json.add
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

@Serializable
internal data class NativeReply(val status: String, val reason: String? = null)

internal class NativeSegmentEncoder(private val context: Context, private val targetHeight: Int) {
    private data class Candidate(
        val name: String,
        val formats: List<Int>,
        val bitrateLower: Int,
        val bitrateUpper: Int,
    )

    private val candidates: List<Candidate> by lazy(LazyThreadSafetyMode.NONE) {
        EncoderCatalog.hardwareEncodersFor(H264_MIME).mapNotNull { encoder ->
            try {
                val capabilities = encoder.getCapabilitiesForType(H264_MIME)
                val range = capabilities.videoCapabilities?.bitrateRange
                range?.let {
                    Candidate(encoder.name, capabilities.colorFormats.toList(), it.lower, it.upper)
                }
            } catch (_: RuntimeException) {
                null
            }
        }
    }

    @Volatile
    private var host: ProxyHost? = null

    fun progressPercent(): Int = host?.percent ?: 0

    fun codecConfiguration(): String = buildJsonArray {
        candidates.forEach { addEncoder(it) }
    }.toString()

    suspend fun encode(job: ProxyJob, segment: Segment, output: File): NativeReply = coroutineScope {
        val callHost = ProxyHost().also { host = it }
        val call = async(Dispatchers.IO) { encodeOn(job, segment, output, callHost) }
        try {
            call.await()
        } catch (error: CancellationException) {
            callHost.cancel()
            withContext(NonCancellable) { call.join() }
            throw error
        } finally {
            host = null
        }
    }

    private fun encodeOn(job: ProxyJob, segment: Segment, output: File, callHost: ProxyHost): NativeReply =
        PreviewFiles(context).use { files ->
            val source = files.open(job.sourceUri)
            if (source[0] < 0L) throw IOException("Cannot open ${job.name} for proxy encoding")
            val request = encodeRequest(source, job, segment, output)
            CoreJson.format.decodeFromString(NativeReply.serializer(), NativeProxy.encodeSegment(request, callHost))
        }

    private fun encodeRequest(source: LongArray, job: ProxyJob, segment: Segment, output: File): String =
        buildJsonObject {
            put("fd", source[0])
            put("offset", source[1])
            put("length", source[2])
            put("startUs", segment.startUs)
            put("endUs", segment.endUs)
            put("selectedVideoTrackIndex", job.selectedVideoTrackIndex)
            put("targetHeight", targetHeight)
            put("frameRate", job.frameRate)
            putJsonArray("encoders") {
                candidates.forEach { addEncoder(it) }
            }
            put("output", output.path)
        }.toString()

    private fun JsonArrayBuilder.addEncoder(encoder: Candidate) {
        addJsonObject {
            put("name", encoder.name)
            putJsonArray("formats") { encoder.formats.forEach { add(it) } }
            putJsonArray("bitrateRange") {
                add(encoder.bitrateLower)
                add(encoder.bitrateUpper)
            }
        }
    }

    private companion object {
        const val H264_MIME = "video/avc"
    }
}
