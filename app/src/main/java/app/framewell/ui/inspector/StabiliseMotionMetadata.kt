package app.framewell.ui.inspector

import app.framewell.device.BackgroundWork
import android.content.Context
import android.media.MediaExtractor
import android.media.MediaFormat
import android.net.Uri
import android.util.Base64
import app.framewell.model.Media
import java.nio.ByteBuffer
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val MAX_METADATA_TRACKS = 16
private const val MAX_METADATA_SAMPLES = 512
private const val MAX_SAMPLE_BYTES = 64 * 1024
private const val MAX_TOTAL_BYTES = 4 * 1024 * 1024
private const val METADATA_PADDING_US = 2_000_000L

internal suspend fun extractStabiliseMotionTracks(
    context: Context,
    media: Media,
    plan: StabilisePlan,
): JsonArray = withContext(Dispatchers.IO) {
    val sourceStartUs = plan.frames.minOfOrNull { it.sourceUs } ?: return@withContext JsonArray(emptyList())
    val sourceEndUs = plan.frames.maxOfOrNull { it.sourceUs } ?: return@withContext JsonArray(emptyList())
    readTracks(context, media, sourceStartUs, sourceEndUs)
}

private suspend fun readTracks(context: Context, media: Media, sourceStartUs: Long, sourceEndUs: Long): JsonArray {
    BackgroundWork.checkpoint(context)
    val extractor = MediaExtractor()
    return try {
        extractor.setDataSource(context, Uri.parse(media.uri), null)
        val indices = (0 until extractor.trackCount)
            .filter { index ->
                val mime = extractor.getTrackFormat(index).getString(MediaFormat.KEY_MIME).orEmpty()
                !mime.startsWith("video/") && !mime.startsWith("audio/")
            }
            .take(MAX_METADATA_TRACKS)
        var totalBytes = 0
        val tracks = indices.mapNotNull { index ->
            BackgroundWork.checkpoint(context)
            readTrack(extractor, index, sourceStartUs, sourceEndUs, totalBytes).also { result ->
                totalBytes += result?.second ?: 0
            }?.first
        }
        JsonArray(tracks)
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (_: RuntimeException) {
        JsonArray(emptyList())
    } finally {
        extractor.release()
    }
}

private fun readTrack(
    extractor: MediaExtractor,
    index: Int,
    sourceStartUs: Long,
    sourceEndUs: Long,
    previousBytes: Int,
): Pair<JsonElement, Int>? = try {
    extractor.selectTrack(index)
    val seekUs = if (sourceStartUs <= METADATA_PADDING_US) 0L else sourceStartUs - METADATA_PADDING_US
    extractor.seekTo(seekUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
    val samples = ArrayList<JsonElement>()
    val buffer = ByteBuffer.allocate(MAX_SAMPLE_BYTES)
    var totalBytes = 0
    val limitUs = sourceEndUs.saturatingAdd(METADATA_PADDING_US)
    while (samples.size <= MAX_METADATA_SAMPLES && totalBytes + previousBytes <= MAX_TOTAL_BYTES) {
        val timeUs = extractor.sampleTime
        if (timeUs < 0L || timeUs > limitUs) break
        buffer.clear()
        val size = extractor.readSampleData(buffer, 0)
        if (size < 0) break
        if (size > MAX_SAMPLE_BYTES || totalBytes + previousBytes + size > MAX_TOTAL_BYTES) return null
        val bytes = ByteArray(size)
        buffer.position(0)
        buffer.get(bytes)
        samples += buildJsonObject {
            put("timeUs", timeUs)
            put("data", Base64.encodeToString(bytes, Base64.NO_WRAP))
        }
        totalBytes += size
        if (!extractor.advance()) break
    }
    if (samples.isEmpty() || samples.size > MAX_METADATA_SAMPLES) null
    else buildJsonObject { put("samples", JsonArray(samples)) } to totalBytes
} catch (_: RuntimeException) {
    null
} finally {
    try {
        extractor.unselectTrack(index)
    } catch (_: RuntimeException) {
        Unit
    }
}

private fun Long.saturatingAdd(value: Long): Long = if (this > Long.MAX_VALUE - value) Long.MAX_VALUE else this + value
