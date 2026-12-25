package app.framewell.diagnostics

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class RedactorTest {
    @Test
    fun pathsWithSpacesAreRedactedWithoutLeavingFragments() {
        assertEquals(
            "Could not open <path> now",
            Redactor.redact("Could not open /storage/emulated/0/My Videos/clip one.mp4 now"),
        )
    }

    @Test
    fun deepPathsWithoutExtensionAreRedacted() {
        assertEquals("cache <path>", Redactor.redact("cache /data/user/0/app.framewell/files/diagnostics/logs"))
    }

    @Test
    fun contentAndFileUrisAreRedacted() {
        assertEquals(
            "<content-uri> failed, <file-uri>",
            Redactor.redact("content://media/external/video/media/42 failed, file:///sdcard/a.mp4"),
        )
    }

    @Test
    fun credentialValuesAreRedactedAndTheirKeysKept() {
        assertEquals("password: <redacted> token=<redacted>", Redactor.redact("password: hunter2 token=abc123"))
    }

    @Test
    fun bearerAndWebTokensAreRemoved() {
        val redacted = Redactor.redact("Authorization: Bearer abc.def session eyJhbGciOi.eyJzdWIiOi.c2lnbmF0dXJl")
        assertFalse(redacted.contains("abc.def"))
        assertFalse(redacted.contains("c2lnbmF0dXJl"))
    }

    @Test
    fun quotedContentIsRedacted() {
        assertEquals(
            "Unknown cue \"<text>\" in track",
            Redactor.redact("Unknown cue \"Meet me at noon\" in track"),
        )
    }

    @Test
    fun extensionlessMultiWordStoragePathsAreRedactedInFull() {
        assertEquals(
            "Could not open <path>. Retrying in 5 s",
            Redactor.redact("Could not open /storage/emulated/0/My Videos/clip one. Retrying in 5 s"),
        )
    }

    @Test
    fun storageDocumentIdsAreRedactedAndOrdinaryColonTextIsKept() {
        assertEquals("Clip <path> failed", Redactor.redact("Clip primary:DCIM/Camera roll/x.mov failed"))
        assertEquals("Track primary: 2 ready", Redactor.redact("Track primary: 2 ready"))
    }

    @Test
    fun ordinaryDiagnosticTextIsUnchanged() {
        assertEquals("Export finished in 12 s", Redactor.redact("Export finished in 12 s"))
        assertEquals("Frame 12/24 rendered", Redactor.redact("Frame 12/24 rendered"))
    }
}
