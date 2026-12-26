package app.framewell.device.benchmark

import android.media.MediaCodecInfo
import android.media.MediaCodecList
import android.media.MediaFormat
import kotlinx.serialization.Serializable

@Serializable
internal data class CodecCapability(val maxInstances: Int, val supports4k: Boolean)

internal object CodecProbe {
    fun probe(): CodecCapability {
        val decoder = avcDecoders().firstOrNull() ?: return CodecCapability(maxInstances = 0, supports4k = false)
        val capabilities = decoder.getCapabilitiesForType(MediaFormat.MIMETYPE_VIDEO_AVC)
        return CodecCapability(
            maxInstances = capabilities.maxSupportedInstances,
            supports4k = capabilities.videoCapabilities?.isSizeSupported(UHD_WIDTH, UHD_HEIGHT) == true,
        )
    }

    private fun avcDecoders(): List<MediaCodecInfo> =
        MediaCodecList(MediaCodecList.REGULAR_CODECS).codecInfos
            .filter { !it.isEncoder && MediaFormat.MIMETYPE_VIDEO_AVC in it.supportedTypes }
            .sortedByDescending { it.isHardwareAccelerated }

    private const val UHD_WIDTH = 3840
    private const val UHD_HEIGHT = 2160
}
