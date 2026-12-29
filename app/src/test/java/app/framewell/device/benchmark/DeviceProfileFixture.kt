package app.framewell.device.benchmark

import app.framewell.device.DeviceProfile

internal fun profileFor(versionCode: Long = 7L, fingerprint: String = "os-1") = DeviceProfile(
    versionCode = versionCode,
    fingerprint = fingerprint,
    maxCodecInstances = 1,
    supports4k = false,
    h264EncodeFps = null,
    h264DecodeFps = null,
    fillRateMpxPerSec = null,
    storageMbPerSec = 1f,
    recordingLatencyUs = 0L,
    maxPreviewHeight = 540,
    maxVideoTracks = 1,
    maxAudioTracks = 1,
    proxyHeight = 540,
)
