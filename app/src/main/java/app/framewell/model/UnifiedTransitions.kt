package app.framewell.model

data class UnifiedTransition(
    val kind: TransitionKind,
    val durationUs: Long,
    val outgoing: Boolean = false,
)

fun Clip.unifiedTransitions(): List<UnifiedTransition> =
    listOfNotNull(fadeEdge(fadeInUs, outgoing = false)) +
        listOfNotNull(transitionIn?.let { UnifiedTransition(it.kind, it.durationUs) }) +
        listOfNotNull(transitionOut?.let { UnifiedTransition(it.kind, it.durationUs, outgoing = true) }) +
        listOfNotNull(fadeEdge(fadeOutUs, outgoing = true))

private fun fadeEdge(durationUs: Long, outgoing: Boolean): UnifiedTransition? =
    if (durationUs > 0) UnifiedTransition(TransitionKind.fadeFromBlack, durationUs, outgoing) else null
