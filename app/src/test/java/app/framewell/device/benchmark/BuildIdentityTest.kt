package app.framewell.device.benchmark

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
}
