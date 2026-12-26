package app.framewell.ui.timeline

import app.framewell.editor.commandList
import app.framewell.editor.interactionCall
import app.framewell.editor.putIds
import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.model.Clip
import app.framewell.model.Project
import kotlinx.serialization.json.put

internal fun attributePasteCommands(
    project: Project,
    selectedIds: Set<String>,
    linked: Boolean,
    source: Clip,
    groups: Set<AttributeGroup>,
): List<Command> = interactionCall("pasteAttributes", project) {
    putIds("selectedIds", selectedIds)
    put("linked", linked)
    put("source", CoreJson.format.encodeToJsonElement(Clip.serializer(), source))
    putIds("groups", groups.map { it.name })
}.commandList()
