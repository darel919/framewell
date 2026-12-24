package app.framewell.ui.sequences

import app.framewell.model.Project

data class SequenceEntry(val id: String, val name: String, val active: Boolean)

fun sequenceEntries(project: Project): List<SequenceEntry> {
    val active = SequenceEntry(project.sequenceId, project.sequenceName, active = true)
    val stored = project.sequences.map { SequenceEntry(it.id, it.name, active = false) }
    return (listOf(active) + stored).sortedWith(compareBy({ numericSuffix(it.id) }, { it.id }))
}

private fun numericSuffix(id: String): Long = id.takeLastWhile(Char::isDigit).toLongOrNull() ?: 0L
