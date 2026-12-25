package app.framewell.export

import android.media.MediaCodecInfo
import android.media.MediaCodecList
import android.media.MediaFormat
import app.framewell.model.Project

internal object EncoderCatalog {
    fun filterEncodable(candidates: List<ExportPreset>, sequence: Project): List<ExportPreset> {
        val encoders = hardwareEncoders()
        return encodableOn(candidates, sequence) { preset, output ->
            encoders.any { encoder -> encoder.canEncode(preset, output) }
        }
    }

    fun encodableOn(
        candidates: List<ExportPreset>,
        sequence: Project,
        canEncode: (ExportPreset, OutputSize) -> Boolean,
    ): List<ExportPreset> = candidates.filter { preset ->
        val output = preset.outputFor(sequence) ?: return@filter false
        canEncode(preset, output)
    }

    fun supports(preset: ExportPreset, output: OutputSize): Boolean =
        hardwareEncoders().any { encoder -> encoder.canEncode(preset, output) }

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
