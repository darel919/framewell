package app.framewell.device.benchmark

import app.framewell.device.DeviceProfile
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BuildIdentityTest {
    @Test
    fun profileStoredByTheSameBuildIsReused() {
        assertTrue(BuildIdentity(versionCode = 7L, fingerprint = "os-1").matches(profileFor(7L, "os-1")))
    }

    @Test
    fun appUpdateOrOsBuildChangeForcesRemeasurement() {
        val identity = BuildIdentity(versionCode = 8L, fingerprint = "os-2")
        assertFalse(identity.matches(profileFor(versionCode = 7L, fingerprint = "os-2")))
        assertFalse(identity.matches(profileFor(versionCode = 8L, fingerprint = "os-1")))
    }

    private fun profileFor(versionCode: Long, fingerprint: String) = DeviceProfile(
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
        proxyHeight = 540,
    )
}
