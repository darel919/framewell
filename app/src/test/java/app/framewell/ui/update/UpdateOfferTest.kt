package app.framewell.ui.update

import app.framewell.device.UpdateChecker
import app.framewell.ui.settings.isNewerVersion
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class UpdateOfferTest {
    @Test
    fun publishedReleaseOffersItsApkToAnOlderInstall() {
        val release = UpdateChecker.parseRelease(
            """{"tag_name":"v0.1.12","html_url":"https://example.test/r",
               "assets":[{"name":"framewell-0.1.12.apk","browser_download_url":"https://example.test/a.apk"}]}""",
        )

        assertEquals("https://example.test/a.apk", release.apkUrl)
        assertTrue(isNewerVersion(release.tag, "0.1.9"))
        assertTrue(isCheckDue(lastCheckMs = 0L, nowMs = 86_400_000L))
    }

    @Test
    fun releaseWithoutApkHasNoDownloadAndRecentCheckIsSkipped() {
        val release = UpdateChecker.parseRelease("""{"tag_name":"v0.1.1","html_url":"https://example.test/r"}""")

        assertNull(release.apkUrl)
        assertFalse(isCheckDue(lastCheckMs = 1_000L, nowMs = 2_000L))
    }
}
