package app.framewell.media

import android.content.Context
import android.media.MediaExtractor
import android.media.MediaFormat
import android.net.Uri
import app.framewell.media.decode.PcmStream

object PcmDecoder {
    fun decode(
        context: Context,
        uri: Uri,
        targetRate: Int,
        startUs: Long = 0L,
        onOrigin: (Long) -> Unit = {},
        onChunk: (FloatArray) -> Unit,
    ) {
        val extractor = MediaExtractor()
        try {
            extractor.setDataSource(context, uri, null)
            val track = audioTrack(extractor) ?: return
            PcmStream(extractor, track, targetRate, onChunk).decode(startUs, onOrigin)
        } finally {
            extractor.release()
        }
    }

    private fun audioTrack(extractor: MediaExtractor): Int? =
        (0 until extractor.trackCount).firstOrNull { index ->
            extractor.getTrackFormat(index).getString(MediaFormat.KEY_MIME)?.startsWith("audio/") == true
        }
}
