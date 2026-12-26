package app.framewell.engine

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class SubtitleWireTest {
    @Test
    fun parseEnvelopeDecodesCuesMalformedReasonsAndStyles() {
        val data = CoreJson.unwrap(
            """{"ok":true,"data":{"cues":[{"startUs":1000000,"endUs":2500000,"text":"Hello"}],""" +
                """"report":{"malformed":[{"index":1,"reason":"endNotAfterStart"}],"unsupportedStyles":["Karaoke"]}}}""",
        )
        val parse = CoreJson.format.decodeFromJsonElement(SubtitleParse.serializer(), data)
        assertEquals(listOf(SubtitleCue(1_000_000L, 2_500_000L, "Hello")), parse.cues)
        assertEquals(listOf(MalformedCue(1, SubtitleReason.endNotAfterStart)), parse.report.malformed)
        assertEquals(listOf("Karaoke"), parse.report.unsupportedStyles)
    }

    @Test
    fun errorEnvelopeRaisesTheCoreMessage() {
        val error = assertThrows(CoreException::class.java) {
            CoreJson.unwrap("""{"ok":false,"error":"Caption file is empty"}""")
        }
        assertEquals("Caption file is empty", error.message)
    }

    @Test
    fun planDecodesNewTrackTargetWithNullTrackId() {
        val data = CoreJson.unwrap(
            """{"ok":true,"data":{"existingCaptions":0,"targets":[{"trackId":null,"name":"CC1"}],""" +
                """"removeClipIds":[],"placements":[{"target":0,"startUs":0,"endUs":1000000,"text":"Hi"}]}}""",
        )
        val plan = CoreJson.format.decodeFromJsonElement(CaptionPlan.serializer(), data)
        assertEquals(listOf(CaptionTarget(trackId = null, name = "CC1")), plan.targets)
        assertEquals(listOf(CaptionPlacement(0, 0L, 1_000_000L, "Hi")), plan.placements)
    }

    @Test
    fun captionPlanRequestUsesCoreFieldNamesAndModeSpelling() {
        val request = CaptionPlanRequest(
            cues = listOf(SubtitleCue(0L, 1_000_000L, "Hi")),
            offsetUs = 500_000L,
            mode = CaptionMode.newTrack,
            tracks = listOf(
                CaptionTrackView("track-cc", "CC1", false, listOf(CaptionClipView("clip-cc", true, 0L, 1_000_000L))),
            ),
        )
        val encoded = CoreJson.format.encodeToJsonElement(CaptionPlanRequest.serializer(), request)
        val expected = Json.parseToJsonElement(
            """{"cues":[{"startUs":0,"endUs":1000000,"text":"Hi"}],"offsetUs":500000,"mode":"newTrack",""" +
                """"tracks":[{"id":"track-cc","name":"CC1","locked":false,""" +
                """"clips":[{"id":"clip-cc","caption":true,"startUs":0,"endUs":1000000}]}]}""",
        )
        assertEquals(expected, encoded)
    }

    @Test
    fun sidecarRequestSendsWebVttFormatName() {
        val request = SidecarRequest(SidecarFormat.webVtt, listOf(SubtitleCue(0L, 1_000_000L, "Hi")))
        val encoded = CoreJson.format.encodeToJsonElement(SidecarRequest.serializer(), request).jsonObject
        assertEquals("webVtt", encoded.getValue("format").jsonPrimitive.content)
    }
}
