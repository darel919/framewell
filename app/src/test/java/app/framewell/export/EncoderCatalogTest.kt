package app.framewell.export

import app.framewell.model.Project
import app.framewell.model.Sequence
import org.junit.Assert.assertEquals
import org.junit.Test

class EncoderCatalogTest {
    private val sequence = Project(sequences = listOf(Sequence(width = 1920, height = 1080)))

    @Test
    fun codecWithoutAnEncoderIsNotOffered() {
        val candidates = listOf(preset("hevc-1080p-30"), preset("h264-1080p-30"))
        val offered = EncoderCatalog.encodableOn(candidates, sequence) { candidate, _ -> candidate.videoMime == AVC }
        assertEquals(listOf("h264-1080p-30"), offered.map { it.id })
    }

    @Test
    fun presetThatDoesNotFitTheSequenceIsNotOfferedEvenWithAnEncoder() {
        val candidates = listOf(preset("instagram-reels-v1-1080p-30"))
        val offered = EncoderCatalog.encodableOn(candidates, sequence) { _, _ -> true }
        assertEquals(emptyList<String>(), offered.map { it.id })
    }

    private fun preset(id: String): ExportPreset = checkNotNull(ExportPresets.resolve(id))

    private companion object {
        const val AVC = "video/avc"
    }
}
