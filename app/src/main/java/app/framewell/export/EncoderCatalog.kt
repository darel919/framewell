package app.framewell.export

import android.media.MediaCodecInfo
import android.media.MediaCodecList
import android.media.MediaFormat

internal object EncoderCatalog {
    fun filterEncodable(presets: List<ExportPreset>): List<ExportPreset> {
        val encoders = hardwareEncoders()
        return presets.filter { preset -> encoders.any { encoder -> encoder.canEncode(preset) } }
    }

    fun hardwareEncodersFor(mime: String): List<MediaCodecInfo> = hardwareEncoders().filter { mime in it.supportedTypes }

    private fun hardwareEncoders(): List<MediaCodecInfo> =
        MediaCodecList(MediaCodecList.REGULAR_CODECS).codecInfos.filter { it.isEncoder && it.isHardwareAccelerated }

    fun tenBitProfile(mime: String): Int? = when (mime) {
        MediaFormat.MIMETYPE_VIDEO_HEVC -> MediaCodecInfo.CodecProfileLevel.HEVCProfileMain10
        MediaFormat.MIMETYPE_VIDEO_AV1 -> MediaCodecInfo.CodecProfileLevel.AV1ProfileMain10
        else -> null
    }

    private fun MediaCodecInfo.canEncode(preset: ExportPreset): Boolean {
        if (preset.videoMime !in supportedTypes) return false
        val capabilities = getCapabilitiesForType(preset.videoMime)
        val video = capabilities.videoCapabilities ?: return false
        val tenBitOk = !preset.hdr || capabilities.profileLevels.any { it.profile == tenBitProfile(preset.videoMime) }
        val rateOk = video.areSizeAndRateSupported(preset.width, preset.height, preset.fps.toDouble())
        return tenBitOk && rateOk && video.bitrateRange.contains(preset.videoBitrate)
    }
}
