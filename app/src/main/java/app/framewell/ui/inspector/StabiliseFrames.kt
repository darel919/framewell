package app.framewell.ui.inspector

import app.framewell.device.BackgroundWork
import android.content.Context
import android.graphics.Bitmap
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.util.Base64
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
    val retriever = MediaMetadataRetriever()
    try {
        withContext(Dispatchers.IO) { retriever.setDataSource(context, Uri.parse(media.uri)) }
        val frames = ArrayList<JsonElement>(plan.frames.size)
        for ((index, frame) in plan.frames.withIndex()) {
            BackgroundWork.checkpoint(context)
            val bitmap = withContext(Dispatchers.IO) { scaledFrame(retriever, plan, frame) } ?: return null
            frames += withContext(Dispatchers.Default) { argbFrame(bitmap, frame.timeUs, frame.sourceUs) }
            onProgress((index + 1f) / plan.frames.size)
        }
        return JsonArray(frames)
    } finally {
        retriever.release()
    }
}

private fun scaledFrame(retriever: MediaMetadataRetriever, plan: StabilisePlan, frame: PlannedFrame): Bitmap? = try {
    retriever.getScaledFrameAtTime(frame.sourceUs, MediaMetadataRetriever.OPTION_CLOSEST, plan.width, plan.height)
} catch (error: IllegalArgumentException) {
    null
}

private fun argbFrame(bitmap: Bitmap, timeUs: Long, sourceUs: Long): JsonElement {
    val pixels = IntArray(bitmap.width * bitmap.height)
    bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
    val bytes = ByteBuffer.allocate(pixels.size * Int.SIZE_BYTES).order(ByteOrder.LITTLE_ENDIAN)
    bytes.asIntBuffer().put(pixels)
    return buildJsonObject {
        put("timeUs", timeUs)
        put("sourceUs", sourceUs)
        put("width", bitmap.width)
        put("height", bitmap.height)
        put("argb", Base64.encodeToString(bytes.array(), Base64.NO_WRAP))
    }
}
