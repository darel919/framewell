package app.framewell.ui.timeline

import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.ColorGrade
import app.framewell.model.Keyframe
import app.framewell.model.Transform
import app.framewell.ui.timeline.keyframes.keyframeGroups
import org.junit.Assert.assertEquals
import org.junit.Test

class AttributePasteTest {
    @Test
    fun pastesSelectedGroupsOntoEveryTargetClip() {
        val source = Clip(
            id = "src",
            transform = Transform(x = 0.25f),
            color = ColorGrade(saturation = 0.5f),
            keyframes = mapOf("x" to listOf(Keyframe(timeUs = 0L, value = 0.1f))),
        )
        val target = Clip(id = "dst", durationUs = 2_000_000L)
        val groups = setOf(AttributeGroup.Color, AttributeGroup.Keyframes(keyframeGroups.first()))

        val commands = attributePasteCommands(listOf(target), source, groups)

        assertEquals(
            listOf(
                Command.UpdateClip(
                    target.copy(
                        transform = Transform(x = 0.25f),
                        color = ColorGrade(saturation = 0.5f),
                        keyframes = mapOf("x" to listOf(Keyframe(timeUs = 0L, value = 0.1f))),
                    ),
                ),
            ),
            commands,
        )
    }

    @Test
    fun speedPastesOnlyOntoRealtimeMediaClips() {
        val source = Clip(id = "src", speed = 2f)
        val media = Clip(id = "media", durationUs = 4_000_000L)
        val title = Clip(id = "title", kind = ClipKind.title, durationUs = 4_000_000L)

        val commands = attributePasteCommands(listOf(media, title), source, setOf(AttributeGroup.Speed))

        assertEquals(listOf(Command.SetSpeed("media", 2f)), commands)
    }
}
