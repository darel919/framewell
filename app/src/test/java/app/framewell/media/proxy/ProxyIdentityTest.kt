package app.framewell.media.proxy

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class ProxyIdentityTest {
    @Test
    fun checkpointIdentityIncludesEveryEncodeInput() {
        val base = job()
        val identity = checkpointFingerprint(base, 720, "encoders-a")

        assertEquals(identity, checkpointFingerprint(base, 720, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base.copy(durationUs = 20_000_000), 720, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base.copy(sourceHeight = 1080), 720, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base.copy(selectedVideoTrackIndex = 1), 720, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base.copy(firstVideoTrackIndex = 1), 720, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base.copy(frameRate = 24.0), 720, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base.copy(sourceFingerprint = "changed"), 720, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base.copy(sourceUri = "content://other"), 720, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base, 540, "encoders-a"))
        assertNotEquals(identity, checkpointFingerprint(base, 720, "encoders-b"))
    }

    private fun job() = ProxyJob(
        mediaId = "m1",
        name = "clip.mp4",
        sourceUri = "content://clip",
        projectDir = "/projects/one",
        durationUs = 30_000_000,
        sourceHeight = 2160,
        selectedVideoTrackIndex = 0,
        firstVideoTrackIndex = 0,
        frameRate = 30.0,
        sourceFingerprint = "edge-a",
    )
}
