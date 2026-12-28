package app.framewell.media.source

import android.content.Context
import android.graphics.BitmapFactory
import android.net.Uri
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.MediaFile
import app.framewell.model.MediaKind
import app.framewell.model.StillEvidence
import kotlinx.serialization.builtins.nullable
import kotlinx.serialization.json.put

internal fun probeImage(context: Context, uri: Uri): ProbedMedia? {
    val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    context.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, options) }
    if (options.outWidth <= 0 || options.outHeight <= 0) return null
    return ProbedMedia(
        kind = MediaKind.image,
        durationUs = 0L,
        width = options.outWidth,
        height = options.outHeight,
        hasAudio = false,
        stillEvidence = inspectStillEvidence(context, uri),
    )
}

private fun inspectStillEvidence(context: Context, uri: Uri): StillEvidence? = runCatching {
    MediaFile.open(context, uri).use { file ->
        val result = askCore("interpretation", "inspectStill") {
            put("fd", file.fd)
            put("offset", file.offset)
            put("length", file.length)
        }
        CoreJson.format.decodeFromJsonElement(StillEvidence.serializer().nullable, result)
    }
}.getOrNull()
