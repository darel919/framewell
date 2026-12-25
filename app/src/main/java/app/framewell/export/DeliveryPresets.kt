package app.framewell.export

import android.media.MediaFormat
import app.framewell.model.Rate

internal object DeliveryPresets {
    private val reels = DeliveryTarget("instagram-reels-v1", "Instagram Reels v1")
    private val stories = DeliveryTarget("instagram-stories-v1", "Instagram Stories v1")
    private val tiktok = DeliveryTarget("tiktok-v1", "TikTok v1")

    private val rung1080p30 = Rung(1080, 30, 8_000_000, 12_000_000, 16_000_000)
    private val rung1080p60 = Rung(1080, 60, 12_000_000, 16_000_000, 22_000_000)
    private val rung1440p30 = Rung(1440, 30, 12_000_000, 18_000_000, 24_000_000)
    private val rung1440p60 = Rung(1440, 60, 18_000_000, 18_000_000, 24_000_000)
    private val ladder = listOf(rung1080p30, rung1080p60, rung1440p30, rung1440p60)

    private val targets = listOf(
        reels to ladder,
        stories to listOf(rung1080p30),
        tiktok to ladder,
    )

    fun all(): List<ExportPreset> = targets.flatMap { (target, rungs) ->
        rungs.map { rung -> preset(target, rung) }
    }

    private fun preset(target: DeliveryTarget, rung: Rung): ExportPreset {
        val resolution = "${rung.shortEdge}p"
        return ExportPreset(
            id = "${target.id}-$resolution-${rung.fps}",
            label = "${target.label} $resolution ${rung.fps} fps",
            shortEdge = rung.shortEdge,
            frameRate = Rate.whole(rung.fps),
            videoMime = MediaFormat.MIMETYPE_VIDEO_AVC,
            videoBitrate = rung.defaultBitrate,
            videoBitrateRange = rung.minBitrate..rung.maxBitrate,
            exact = true,
            delivery = target,
        )
    }

    private data class Rung(
        val shortEdge: Int,
        val fps: Int,
        val minBitrate: Int,
        val defaultBitrate: Int,
        val maxBitrate: Int,
    )
}
