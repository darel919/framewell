package app.framewell.export

import android.media.MediaFormat
import app.framewell.model.Project
import kotlin.math.roundToInt

object ExportPresets {
    private val frameRates = listOf(24, 25, 30, 60)
    private const val BASELINE_FPS = 30

    fun available(sequence: Project): List<ExportPreset> = EncoderCatalog.filterEncodable(candidates(), sequence)

    fun resolve(id: String): ExportPreset? =
        candidates().firstOrNull { it.id == id } ?: CustomSize.shortEdgeOf(id)?.let(CustomSize::preset)

    private fun candidates(): List<ExportPreset> = generic() + DeliveryPresets.all()

    private fun generic(): List<ExportPreset> = Codec.entries.flatMap { codec ->
        Resolution.entries.flatMap { resolution ->
            frameRates.flatMap { fps ->
                codec.hdrVariants.map { hdr -> preset(codec, resolution, fps, hdr) }
            }
        }
    }

    private fun preset(codec: Codec, resolution: Resolution, fps: Int, hdr: Boolean): ExportPreset {
        val name = if (hdr) "${codec.label} 10-bit HDR" else codec.label
        val hdrSuffix = if (hdr) "-hdr10" else ""
        return ExportPreset(
            id = "${codec.id}-${resolution.id}-$fps$hdrSuffix",
            label = "$name ${resolution.label} $fps fps",
            shortEdge = resolution.shortEdge,
            fps = fps,
            videoMime = codec.mime,
            videoBitrate = bitrate(resolution, fps, codec, hdr),
            videoBitrateRange = resolution.bitrateRange,
            hdr = hdr,
        )
    }

    private fun bitrate(resolution: Resolution, fps: Int, codec: Codec, hdr: Boolean): Int {
        val frameRateFactor = if (fps > BASELINE_FPS) 1.5 else 1.0
        val hdrFactor = if (hdr) 1.25 else 1.0
        return (resolution.baseBitrate * frameRateFactor * codec.efficiency * hdrFactor).roundToInt()
    }

    private enum class Codec(
        val id: String,
        val label: String,
        val mime: String,
        val efficiency: Double,
        val supportsTenBit: Boolean,
    ) {
        H264("h264", "H.264", MediaFormat.MIMETYPE_VIDEO_AVC, 1.0, supportsTenBit = false),
        HEVC("hevc", "HEVC", MediaFormat.MIMETYPE_VIDEO_HEVC, 0.6, supportsTenBit = true),
        AV1("av1", "AV1", MediaFormat.MIMETYPE_VIDEO_AV1, 0.5, supportsTenBit = true),
        ;

        val hdrVariants: List<Boolean>
            get() = if (supportsTenBit) listOf(false, true) else listOf(false)
    }

    private enum class Resolution(
        val id: String,
        val label: String,
        val shortEdge: Int,
        val baseBitrate: Int,
        val bitrateRange: IntRange,
    ) {
        HD720("720p", "720p", 720, 6_000_000, 1_000_000..15_000_000),
        HD1080("1080p", "1080p", 1080, 12_000_000, 2_000_000..30_000_000),
        UHD("4k", "4K", 2160, 40_000_000, 8_000_000..80_000_000),
    }
}
