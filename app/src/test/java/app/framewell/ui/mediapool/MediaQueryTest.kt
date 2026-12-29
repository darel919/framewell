package app.framewell.ui.mediapool

import app.framewell.model.Bin
import app.framewell.model.Media
import app.framewell.model.MediaKind
import org.junit.Assert.assertEquals
import org.junit.Test

class MediaQueryTest {
    private val interview = Media(
        id = "interview",
        name = "Interview Cam A",
        kind = MediaKind.video,
        durationUs = 9_000_000L,
        modifiedMs = 300L,
        keywords = listOf("Speaker", "Outdoor"),
        binId = "scenes",
    )
    private val score = Media(id = "score", name = "Score", kind = MediaKind.audio, durationUs = 3_000_000L, modifiedMs = 100L, binId = "audio")
    private val logo = Media(id = "logo", name = "Logo", kind = MediaKind.image, durationUs = 1_000_000L, modifiedMs = 500L, binId = "scenes")
    private val media = listOf(interview, score, logo)

    @Test
    fun searchMatchesEveryTermAgainstNameKeywordsOrKind() {
        assertEquals(listOf(interview), MediaQuery.visible(media, null, "speaker OUTDOOR", MediaSort.Name))
        assertEquals(listOf(score), MediaQuery.visible(media, null, "kind:audio", MediaSort.Name))
        assertEquals(emptyList<Media>(), MediaQuery.visible(media, null, "speaker score", MediaSort.Name))
    }

    @Test
    fun sortOrdersByNameDurationOrMostRecentChange() {
        assertEquals(listOf(interview, logo, score), MediaQuery.visible(media, null, "", MediaSort.Name))
        assertEquals(listOf(logo, score, interview), MediaQuery.visible(media, null, "", MediaSort.Duration))
        assertEquals(listOf(logo, interview, score), MediaQuery.visible(media, null, "", MediaSort.Recent))
    }

    @Test
    fun plainBinShowsMembersAndSmartBinShowsItsQueryResult() {
        val scenes = Bin(id = "scenes", name = "Scenes")
        val images = Bin(id = "images", name = "Images", smartQuery = "kind:image")

        assertEquals(listOf(interview, logo), MediaQuery.visible(media, scenes, "", MediaSort.Name))
        assertEquals(listOf(logo), MediaQuery.visible(media, images, "", MediaSort.Name))
    }
}
