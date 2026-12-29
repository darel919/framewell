package app.framewell.ui.viewer

import app.framewell.model.Project

internal class SequencePlayheads {
    private var shown: ShownSequence? = null
    private val saved = HashMap<String, Long>()

    fun resumeAt(project: Project, positionUs: Long): Long {
        val next = ShownSequence(project.id, project.sequenceId)
        val previous = shown
        shown = next
        return when {
            previous == null || previous == next -> positionUs
            previous.projectId != next.projectId -> {
                saved.clear()
                positionUs
            }
            else -> {
                saved[previous.sequenceId] = positionUs
                saved[next.sequenceId] ?: 0L
            }
        }
    }

    private data class ShownSequence(val projectId: String, val sequenceId: String)
}
