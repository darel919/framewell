package app.framewell.device.benchmark

import app.framewell.device.DeviceProfile
import kotlin.math.min

internal data class BenchmarkMeasurements(
    val codec: CodecCapability,
    val h264: H264Throughput?,
    val fillRateMpxPerSec: Float?,
    val storageMbPerSec: Float,
    val recordingLatencyUs: Long,
    val audioMixCostPerTrack: Float?,
)

internal object BenchmarkRules {
    private val previewHeights = listOf(2160, 1080, 720)
    private const val UHD_HEIGHT = 2160
    private const val LOWEST_PREVIEW_HEIGHT = 540
    private const val PREVIEW_FPS = 30
    private const val SAFETY_FACTOR = 2
    private const val MAX_VIDEO_TRACKS = 4
    private const val MAX_AUDIO_TRACKS = 8
    private const val AUDIO_CPU_SHARE = 0.5f
    private const val MAX_PROXY_HEIGHT = 720
    private const val MEGA = 1_000_000f

    fun profile(identity: BuildIdentity, measurements: BenchmarkMeasurements): DeviceProfile {
        val previewHeight = maxPreviewHeight(measurements)
        return DeviceProfile(
            versionCode = identity.versionCode,
            fingerprint = identity.fingerprint,
            maxCodecInstances = measurements.codec.maxInstances,
            supports4k = measurements.codec.supports4k,
            h264EncodeFps = measurements.h264?.encodeFps,
            h264DecodeFps = measurements.h264?.decodeFps,
            fillRateMpxPerSec = measurements.fillRateMpxPerSec,
            storageMbPerSec = measurements.storageMbPerSec,
            recordingLatencyUs = measurements.recordingLatencyUs,
            maxPreviewHeight = previewHeight,
            maxVideoTracks = (measurements.codec.maxInstances - 1).coerceIn(1, MAX_VIDEO_TRACKS),
            maxAudioTracks = audioTrackBudget(measurements.audioMixCostPerTrack),
            proxyHeight = min(MAX_PROXY_HEIGHT, previewHeight),
        )
    }

    fun audioTrackBudget(costPerTrack: Float?): Int {
        if (costPerTrack == null) return 1
        return (AUDIO_CPU_SHARE / (costPerTrack * SAFETY_FACTOR)).toInt().coerceIn(1, MAX_AUDIO_TRACKS)
    }

    private fun maxPreviewHeight(measurements: BenchmarkMeasurements): Int {
        val decodeMpx = measurements.h264?.let { it.decodeFps * TestClip.PIXELS / MEGA } ?: 0f
        val fillMpx = measurements.fillRateMpxPerSec ?: 0f
        return previewHeights.firstOrNull { height ->
            (height < UHD_HEIGHT || measurements.codec.supports4k) &&
                decodeMpx >= requiredMpx(height) &&
                fillMpx >= requiredMpx(height)
        } ?: LOWEST_PREVIEW_HEIGHT
    }

    private fun requiredMpx(height: Int): Float {
        val width = height * 16 / 9
        return height.toFloat() * width * PREVIEW_FPS * SAFETY_FACTOR / MEGA
    }
}
