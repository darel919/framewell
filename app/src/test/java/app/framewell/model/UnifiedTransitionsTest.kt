package app.framewell.model

import org.junit.Assert.assertEquals
import org.junit.Test

class UnifiedTransitionsTest {
    @Test
    fun mappingMatchesRustTransitionMigrationExpectations() {
        val interview = Clip(
            id = "clip-interview",
            durationUs = 4_000_000,
            fadeInUs = 0,
            fadeOutUs = 250_000,
            transitionIn = Transition(TransitionKind.crossDissolve, 500_000),
        )
        assertEquals(
            listOf(
                UnifiedTransition(TransitionKind.crossDissolve, 500_000),
                UnifiedTransition(TransitionKind.fadeFromBlack, 250_000, outgoing = true),
            ),
            interview.unifiedTransitions(),
        )

        val music = Clip(id = "clip-music", durationUs = 9_500_000, fadeInUs = 500_000, fadeOutUs = 500_000)
        assertEquals(
            listOf(
                UnifiedTransition(TransitionKind.fadeFromBlack, 500_000),
                UnifiedTransition(TransitionKind.fadeFromBlack, 500_000, outgoing = true),
            ),
            music.unifiedTransitions(),
        )

        val newer = Clip(
            id = "clip-fade",
            fadeInUs = 500_000,
            transitionIn = Transition(TransitionKind.wipe, 750_000),
        )
        assertEquals(
            listOf(
                UnifiedTransition(TransitionKind.fadeFromBlack, 500_000),
                UnifiedTransition(TransitionKind.wipe, 750_000),
            ),
            newer.unifiedTransitions(),
        )
    }
}
