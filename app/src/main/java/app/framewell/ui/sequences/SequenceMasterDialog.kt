package app.framewell.ui.sequences

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.engine.ProjectCommand
import app.framewell.engine.askCore
import app.framewell.model.ColourIntent
import app.framewell.model.Project
import app.framewell.model.Sequence
import app.framewell.model.SequenceColourPolicy
import app.framewell.ui.controls.ChoiceChips
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal fun masterLabel(policy: SequenceColourPolicy): Int = when {
    policy.legacy -> R.string.colour_legacy
    policy.intent != ColourIntent.automatic -> policy.intent.labelRes()
    else -> policy.automaticMaster?.let { it.labelRes() } ?: R.string.colour_provisional
}

@Composable
internal fun SequenceMasterDialog(project: Project, editor: EditorViewModel, playhead: StateFlow<Long>, onDone: () -> Unit) {
    val sequence = project.activeSequence
    val policy = sequence.colourPolicy
    val playheadUs by produceState(initialValue = 0L, playhead) { value = playhead.first() }
    var chosen by remember(sequence.id, policy) {
        mutableStateOf(policy.intent.takeUnless { policy.legacy && it == ColourIntent.automatic })
    }
    val masterChanged = chosen != policy.intent || policy.legacy
    val colour = remember(sequence) { inspectSequence(sequence, null) }
    val proposed = remember(sequence, chosen) { chosen?.let { inspectSequence(sequence, it) } }
    val whiteApplies = proposed?.masterName().let { it == "pq" || it == "hlg" }
    val white = colour?.get("hdrGraphicsWhiteNits")?.jsonPrimitive?.intOrNull
    val whitePresets = (colour?.get("graphicsWhitePresetsNits") as? JsonArray)
        ?.mapNotNull { it.jsonPrimitive.intOrNull }.orEmpty()
    var chosenWhite by remember(sequence.id, white) { mutableStateOf(white) }
    val whiteEdit = chosenWhite?.takeIf { whiteApplies && it != white }
    val name = stringResource(R.string.sequence_copy_name, sequence.name)
    AlertDialog(
        onDismissRequest = onDone,
        title = { Text(stringResource(R.string.colour_sequence_settings)) },
        text = {
            Column(
                Modifier.verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                MasterOrigin(project, policy)
                ChoiceChips(
                    options = ColourIntent.entries.filterNot { policy.legacy && it == ColourIntent.automatic },
                    selected = chosen,
                    labelOf = { stringResource(it.labelRes()) },
                    onSelect = { chosen = it },
                )
                if (whiteApplies) {
                    Text(stringResource(R.string.colour_graphics_white_hdr))
                    if (white != null && whitePresets.isNotEmpty()) {
                        ChoiceChips(
                            options = whitePresets,
                            selected = chosenWhite,
                            labelOf = { stringResource(R.string.colour_graphics_white_value, it) },
                            onSelect = { chosenWhite = it },
                        )
                    } else {
                        Text(stringResource(R.string.colour_unavailable))
                    }
                }
                if (masterChanged) {
                    chosen?.let { MasterComparison(project, sequence, it, playheadUs) }
                }
            }
        },
        confirmButton = {
            TextButton(
                modifier = Modifier.heightIn(min = 48.dp),
                enabled = chosen != null && (masterChanged || whiteEdit != null),
                onClick = {
                    val edits = buildList<Command> {
                        if (masterChanged) chosen?.let { add(Command.SetSequenceMaster(it)) }
                        whiteEdit?.let { add(Command.SetGraphicsWhite(it)) }
                    }
                    if (edits.isNotEmpty()) {
                        editor.applyTo(sequence.id, edits.singleOrNull() ?: Command.Batch(edits))
                    }
                    onDone()
                },
            ) { Text(stringResource(R.string.colour_apply)) }
        },
        dismissButton = {
            Row {
                TextButton(onClick = onDone, modifier = Modifier.heightIn(min = 48.dp)) {
                    Text(stringResource(R.string.action_cancel))
                }
                if (masterChanged) TextButton(
                    enabled = chosen != null,
                    modifier = Modifier.heightIn(min = 48.dp),
                    onClick = {
                        editor.applyProject(ProjectCommand.DuplicateSequenceWithMaster(sequence.id, name, requireNotNull(chosen), whiteEdit))
                        onDone()
                    },
                ) { Text(stringResource(R.string.sequence_duplicate)) }
            }
        },
    )
}

@Composable
private fun MasterOrigin(project: Project, policy: SequenceColourPolicy) {
    val origin = project.mediaById(policy.originMediaId)?.name ?: policy.originMediaId
    val pending = project.mediaById(policy.pendingMediaId)?.name ?: policy.pendingMediaId
    Text(stringResource(masterLabel(policy)))
    when {
        policy.legacy -> Text(stringResource(R.string.colour_legacy_note))
        policy.intent != ColourIntent.automatic -> Text(stringResource(R.string.colour_explicit_note))
        origin != null -> Text(stringResource(R.string.colour_origin, origin))
        pending != null -> Text(stringResource(R.string.colour_pending, pending))
    }
}

@Composable
private fun MasterComparison(project: Project, sequence: Sequence, chosen: ColourIntent, playheadUs: Long) {
    val current = remember(sequence) { inspectSequence(sequence, null) }
    val proposed = remember(sequence, chosen) { inspectSequence(sequence, chosen) }
    val affected = sequence.tracks.flatMap { it.clips }
    val lutDomains = affected.filter { it.lutPath != null }.map { it.lutColourSpace.name }.distinct()
    MasterComparisonPanel(
        project = project,
        chosen = chosen,
        playheadUs = playheadUs,
        beforeLabel = stringResource(R.string.colour_compare_before, stringResource(masterLabel(sequence.colourPolicy))),
        afterLabel = stringResource(R.string.colour_compare_after, stringResource(chosen.labelRes())),
    )
    Text(stringResource(R.string.colour_affected_clips, affected.size))
    if (lutDomains.isNotEmpty()) Text(stringResource(R.string.colour_lut_domains, lutDomains.joinToString()))
    if (current?.get("master") != JsonNull && current != null && proposed?.get("master") != JsonNull && proposed != null) {
        Text(stringResource(R.string.colour_white_peak,
            current.number("referenceWhiteNits"), current.number("peakNits"),
            proposed.number("referenceWhiteNits"), proposed.number("peakNits")))
    }
    MasterPresetImpactList(project, sequence, chosen)
    Text(stringResource(R.string.colour_delivery_note))
}

private fun JsonObject.number(key: String): Int = get(key)?.jsonPrimitive?.intOrNull ?: 0

private fun JsonObject.masterName(): String? = get("master")?.jsonPrimitive?.contentOrNull

private fun inspectSequence(sequence: Sequence, intent: ColourIntent?): JsonObject? = runCatching {
    askCore("interpretation", "inspectSequence") {
        put("sequence", CoreJson.format.encodeToJsonElement(Sequence.serializer(), sequence))
        intent?.let { put("intent", it.name) }
    }.jsonObject
}.getOrNull()
