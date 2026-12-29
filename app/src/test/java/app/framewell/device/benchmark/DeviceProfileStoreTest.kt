package app.framewell.device.benchmark

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class DeviceProfileStoreTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun savedProfileKeepsItsAudioBudget() {
        val store = DeviceProfileStore(folder.root.resolve("device-profile.json"))
        val profile = profileFor().copy(maxAudioTracks = 5)
        store.save(profile)
        assertEquals(profile, store.load())
    }

    @Test
    fun profileSavedBeforeTheAudioBudgetExistedIsMeasuredAgain() {
        val file = folder.newFile("device-profile.json")
        file.writeText(PROFILE_WITHOUT_AUDIO_BUDGET)
        assertNull(DeviceProfileStore(file).load())
    }

    private companion object {
        const val PROFILE_WITHOUT_AUDIO_BUDGET =
            """{"versionCode":7,"fingerprint":"os-1","maxCodecInstances":1,"supports4k":false,"h264EncodeFps":null,"h264DecodeFps":null,"fillRateMpxPerSec":null,"storageMbPerSec":1.0,"recordingLatencyUs":0,"maxPreviewHeight":540,"maxVideoTracks":1,"proxyHeight":540}"""
    }
}
