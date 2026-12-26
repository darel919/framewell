package app.framewell.device

import kotlinx.serialization.Serializable

@Serializable
data class DeviceProfile(
    val versionCode: Long,
    val fingerprint: String,
    val maxCodecInstances: Int,
    val supports4k: Boolean,
    val h264EncodeFps: Float?,
    val h264DecodeFps: Float?,
    val fillRateMpxPerSec: Float?,
    val storageMbPerSec: Float,
    val recordingLatencyUs: Long,
    val maxPreviewHeight: Int,
    val maxVideoTracks: Int,
    val maxAudioTracks: Int,
    val proxyHeight: Int,
    val rendererProbeUs: Map<String, Long?> = emptyMap(),
)
