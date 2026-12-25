package app.framewell.render.visual

import org.junit.Assert.assertEquals
import org.junit.Test

private const val EPSILON = 1e-6f

class TransitionProgressTest {
    @Test
    fun anOutgoingEdgeRampsDownToTheClipEndAndAnIncomingEdgeRampsUpFromTheStart() {
        val outgoing = TransitionPlan(
            mode = 2f,
            durationUs = 1_000_000L,
            rampFromUs = 2_000_000L,
            rampToUs = 1_000_000L,
        )
        val incoming = TransitionPlan(
            mode = 3f,
            durationUs = 1_000_000L,
            rampFromUs = 0L,
            rampToUs = 1_000_000L,
        )
        assertEquals(0f, outgoing.progressAt(2_000_000L), EPSILON)
        assertEquals(0.5f, outgoing.progressAt(1_500_000L), EPSILON)
        assertEquals(0.5f, incoming.progressAt(500_000L), EPSILON)
        assertEquals(1f, TransitionPlan().progressAt(750_000L), EPSILON)
    }
}
