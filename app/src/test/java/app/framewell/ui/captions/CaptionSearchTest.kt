package app.framewell.ui.captions

import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.TextStyle
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class CaptionSearchTest {
    private fun caption(text: String) = Clip(kind = ClipKind.caption, text = TextStyle(content = text))

    @Test
    fun queryIgnoresCaseAndSurroundingSpacesAcrossScripts() {
        assertTrue(matchesCaptionQuery(caption("Selamat datang"), "  DATANG "))
        assertTrue(matchesCaptionQuery(caption("欢迎来到 Jakarta 🎬"), "来到"))
        assertTrue(matchesCaptionQuery(caption("مرحبا بالعالم"), "بالعالم"))
        assertFalse(matchesCaptionQuery(caption("Halo"), "dunia"))
    }

    @Test
    fun blankQueryMatchesEveryCaptionIncludingEmptyText() {
        assertTrue(matchesCaptionQuery(caption(""), "   "))
    }
}
