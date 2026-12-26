package app.framewell.export

import android.media.MediaCodecInfo
import android.media.MediaCodecList
import android.media.MediaFormat

internal object EncoderCatalog {
    fun filterEncodable(candidates: List<Candidate>): List<ExportPreset> {
        val encoders = hardwareEncoders()
        return candidates
            .filter { candidate -> encoders.any { encoder -> encoder.canEncode(candidate.preset, candidate.output) } }
            .map { candidate -> candidate.preset }
    }

    fun supports(preset: ExportPreset, output: OutputSize): Boolean =
        hardwareEncoders().any { encoder -> encoder.canEncode(preset, output) }

    fun matching(preset: ExportPreset, output: OutputSize): List<MediaCodecInfo> =
        hardwareEncoders().filter { it.canEncode(preset, output) }

    fun hardwareEncodersFor(mime: String): List<MediaCodecInfo> =
        hardwareEncoders().filter { mime in it.supportedTypes }

    fun tenBitProfile(mime: String): Int? = when (mime) {
        MediaFormat.MIMETYPE_VIDEO_HEVC -> MediaCodecInfo.CodecProfileLevel.HEVCProfileMain10
        MediaFormat.MIMETYPE_VIDEO_AV1 -> MediaCodecInfo.CodecProfileLevel.AV1ProfileMain10
        else -> null
    }

    private fun hardwareEncoders(): List<MediaCodecInfo> =
        MediaCodecList(MediaCodecList.REGULAR_CODECS).codecInfos.filter { it.isEncoder && it.isHardwareAccelerated }

    private fun MediaCodecInfo.canEncode(preset: ExportPreset, output: OutputSize): Boolean {
        if (preset.videoMime !in supportedTypes) return false
        val capabilities = getCapabilitiesForType(preset.videoMime)
        val video = capabilities.videoCapabilities ?: return false
        val tenBitOk = !preset.hdr || capabilities.profileLevels.any { it.profile == tenBitProfile(preset.videoMime) }
        val rateOk = video.areSizeAndRateSupported(output.width, output.height, preset.frameRate.perSecond())
        return tenBitOk && rateOk && video.bitrateRange.contains(preset.videoBitrate)
    }
}
