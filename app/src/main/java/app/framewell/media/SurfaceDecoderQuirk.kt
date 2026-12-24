package app.framewell.media

import android.media.MediaCodecList
import android.media.MediaFormat

private const val FRAME_DROPPING_DECODER_PREFIX = "OMX.hisi."

internal object SurfaceDecoderQuirk {
    val affectsDefaultDecoder: Boolean by lazy {
        val probe = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, 1280, 720)
        MediaCodecList(MediaCodecList.REGULAR_CODECS).findDecoderForFormat(probe)?.let(::affects) == true
    }

    fun affects(decoderName: String): Boolean = decoderName.startsWith(FRAME_DROPPING_DECODER_PREFIX)
}
