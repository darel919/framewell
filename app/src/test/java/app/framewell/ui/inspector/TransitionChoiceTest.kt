package app.framewell.ui.inspector

import app.framewell.model.Transition
import app.framewell.model.TransitionKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class TransitionChoiceTest {
    @Test
    fun dissolveAndWipeKeepTheirShaderKindAndDuration() {
        val clipUs = 4_000_000L
        val oneSecond = Transition(TransitionKind.fadeFromBlack, 1_000_000L)
        val zeroLength = Transition(TransitionKind.wipe, 0L)
        assertEquals(
            Transition(TransitionKind.crossDissolve, 1_000_000L),
            TransitionChoice.CrossDissolve.build(oneSecond, clipUs),
        )
        assertEquals(Transition(TransitionKind.wipe, 1_000_000L), TransitionChoice.Wipe.build(oneSecond, clipUs))
        assertEquals(Transition(TransitionKind.wipe, 500_000L), TransitionChoice.Wipe.build(null, clipUs))
        assertEquals(Transition(TransitionKind.wipe, 500_000L), TransitionChoice.Wipe.build(zeroLength, clipUs))
        assertNull(TransitionChoice.None.build(oneSecond, clipUs))
    }

    @Test
    fun aTransitionLongerThanItsClipIsClampedSoItsMidpointFallsAtTheClipMiddle() {
        val clipUs = 2_000_000L
        val tooLong = Transition(TransitionKind.fadeFromBlack, 9_000_000L)
        listOf(
            TransitionChoice.CrossDissolve to TransitionKind.crossDissolve,
            TransitionChoice.Wipe to TransitionKind.wipe,
        ).forEach { (choice, kind) ->
            val built = requireNotNull(choice.build(tooLong, clipUs))
            assertEquals(Transition(kind, clipUs), built)
            assertEquals(clipUs / 2, built.durationUs / 2)
        }
    }
}
