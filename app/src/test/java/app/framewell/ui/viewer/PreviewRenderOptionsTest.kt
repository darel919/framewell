package app.framewell.ui.viewer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PreviewRenderOptionsTest {
    @Test
    fun disablingEffectsChangesOnlyTheEffectsFlag() {
        val enabled = optionsFor(PreviewSettings())
        val disabled = optionsFor(PreviewSettings(effectsDisabled = true))

        assertFalse(enabled.disableEffects)
        assertTrue(disabled.disableEffects)
        assertEquals(enabled.copy(disableEffects = true), disabled)
    }

    @Test
    fun disablingEffectsLeavesAudioVolumeUnchanged() {
        val enabled = PreviewSettings(volume = 0.6f)
        val disabled = enabled.copy(effectsDisabled = true)

        assertEquals(effectiveVolume(enabled), effectiveVolume(disabled), 0f)
    }

    private fun optionsFor(settings: PreviewSettings) = previewRenderOptions(
        settings = settings,
        isPlaying = true,
        projectHeight = 1080,
        pressureScale = 1f,
        profile = null,
    )
}
