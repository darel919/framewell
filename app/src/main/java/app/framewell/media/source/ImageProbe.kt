package app.framewell.media.source

import android.content.Context
import android.graphics.BitmapFactory
import android.net.Uri
import app.framewell.model.MediaKind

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
    )
}
