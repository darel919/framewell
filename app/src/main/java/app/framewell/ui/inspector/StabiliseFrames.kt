package app.framewell.ui.inspector

import app.framewell.device.BackgroundWork
import android.content.Context
import android.net.Uri
import android.util.Base64
import app.framewell.media.MediaFile
import app.framewell.media.NativeMedia
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal suspend fun decodeStabiliseFrames(
    context: Context,
    media: Media,
    plan: StabilisePlan,
    onProgress: (Float) -> Unit,
): JsonArray? {
    BackgroundWork.checkpoint(context)
    val trackIndex = media.selectedVideoTrackIndex ?: return null
    val source = withContext(Dispatchers.IO) { MediaFile.open(context, Uri.parse(media.uri)) }
    try {
        val frames = ArrayList<JsonElement>(plan.frames.size)
        for ((index, frame) in plan.frames.withIndex()) {
            BackgroundWork.checkpoint(context)
            val pixels = withContext(Dispatchers.IO) {
                NativeMedia.frame(
                    source.fd,
                    source.offset,
                    source.length,
                    trackIndex,
                    frame.sourceUs,
                    plan.width,
                    plan.height,
                )
            }
            frames += withContext(Dispatchers.Default) {
                argbFrame(pixels, plan.width, plan.height, frame.timeUs, frame.sourceUs)
            }
            onProgress((index + 1f) / plan.frames.size)
        }
        return JsonArray(frames)
    } finally {
        withContext(Dispatchers.IO) { source.close() }
    }
}

private fun argbFrame(pixels: IntArray, width: Int, height: Int, timeUs: Long, sourceUs: Long): JsonElement {
    val bytes = ByteBuffer.allocate(pixels.size * Int.SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
    bytes.asIntBuffer().put(pixels)
    return buildJsonObject {
        put("timeUs", timeUs)
        put("sourceUs", sourceUs)
        put("width", width)
        put("height", height)
        put("argb", Base64.encodeToString(bytes.array(), Base64.NO_WRAP))
    }
}
