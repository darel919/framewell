package app.framewell.ui.sequences

import app.framewell.model.Project

data class SequenceEntry(val id: String, val name: String, val active: Boolean)

fun sequenceEntries(project: Project): List<SequenceEntry> = project.sequences
    .map { SequenceEntry(it.id, it.name, active = it.id == project.sequenceId) }
    .sortedWith(compareBy({ numericSuffix(it.id) }, { it.id }))

private fun numericSuffix(id: String): Long = id.takeLastWhile(Char::isDigit).toLongOrNull() ?: 0L
