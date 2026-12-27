package app.framewell.ui.inspector

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.TextButton
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.engine.ProjectCommand
import app.framewell.model.Clip
import app.framewell.model.ColourIntent
import app.framewell.model.HeldValue
import app.framewell.model.InputOverride
import app.framewell.model.Media
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.sequences.labelRes
import app.framewell.ui.viewer.proxyWarningLabel
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.intOrNull

private const val CONSISTENT = "consistent"
private const val UNRESOLVED = "unresolved"

private enum class FactField(@StringRes val labelRes: Int) {
    Primaries(R.string.source_input_primaries),
    Transfer(R.string.source_input_transfer),
    Matrix(R.string.source_input_matrix),
    Range(R.string.source_input_range),
}

@Composable
fun SourceInputSection(clip: Clip, media: Media, editor: EditorViewModel) {
    val report = remember(clip, media) { loadInputReport(media, clip) }
    val effective = report?.effective
    InspectorSection(R.string.source_input_title) {
        if (report == null || effective == null) {
            Text(stringResource(R.string.source_input_unavailable), style = MaterialTheme.typography.bodySmall)
        } else {
            InputSummary(report, effective)
            InputChoices(report, effective, clip, media, editor)
            val state by editor.state.collectAsStateWithLifecycle()
            val policy = state.view.activeSequence.colourPolicy
            if (policy.intent == ColourIntent.automatic && policy.pendingMediaId == media.id &&
                !policy.legacy && report.master != null
            ) {
                TextButton(
                    modifier = Modifier.heightIn(min = 48.dp),
                    onClick = { editor.apply(Command.ConfirmAutomaticMaster(clip.id)) },
                ) { Text(stringResource(R.string.colour_use_for_master)) }
            }
            PreMappingSliders(clip, editor)
            HeldValueNotes(clip, media, state.view.held)
            Text(stringResource(R.string.source_input_note), style = MaterialTheme.typography.bodySmall)
            if (report.dynamicMetadataUnsupported) {
                Text(stringResource(R.string.mixed_range_dynamic_metadata), style = MaterialTheme.typography.bodySmall)
            }
            MetadataLimitationNotes(report.metadataLimitations)
            if (media.offline && media.proxyPath != null) {
                Text(stringResource(R.string.mixed_range_offline_proxy), style = MaterialTheme.typography.bodySmall)
            }
            if (media.offline && media.proxyPath == null) {
                proxyWarningLabel(state.proxyWarnings.media[media.id])?.let { label ->
                    Text(stringResource(label), style = MaterialTheme.typography.bodySmall)
                }
            }
            if (media.proxyPath != null && effective.signal?.transfer in setOf(16, 18)) {
                Text(stringResource(R.string.mixed_range_proxy_highlights), style = MaterialTheme.typography.bodySmall)
            }
        }
    }
}

@Composable
fun StillInputSection(clip: Clip, media: Media) {
    val limitations = remember(clip, media) { loadInputReport(media, clip)?.metadataLimitations.orEmpty() }
    if (limitations.isEmpty()) return
    InspectorSection(R.string.source_input_title) {
        MetadataLimitationNotes(limitations)
    }
}

@Composable
private fun MetadataLimitationNotes(limitations: List<String>) {
    if ("iccProfile" in limitations) {
        Text(stringResource(R.string.source_input_icc_unverified), style = MaterialTheme.typography.bodySmall)
    }
    if ("gainMap" in limitations) {
        Text(stringResource(R.string.source_input_gain_map_base_layer), style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun InputSummary(report: InputReport, effective: EffectiveReport) {
    val facts = effective.facts
    FactRow(FactField.Primaries, facts.primaries)
    FactRow(FactField.Transfer, facts.transfer)
    FactRow(FactField.Matrix, facts.matrix)
    FactRow(FactField.Range, facts.fullRange)
    effective.signal?.let { signal ->
        Text(stringResource(R.string.colour_effective, listOfNotNull(
            signal.primaries?.let { stringResource(R.string.colour_primaries) + " " + it },
            signal.transfer?.let { stringResource(R.string.colour_transfer) + " " + it },
            signal.matrix?.let { stringResource(R.string.colour_matrix) + " " + it },
            signal.fullRange?.let { full ->
                stringResource(if (full) R.string.source_input_range_full else R.string.source_input_range_limited)
            },
        ).joinToString(" · ").ifEmpty { stringResource(R.string.colour_unavailable) }))
    }
    val master = report.master
    val applied = if (master == null) {
        stringResource(R.string.source_input_applied_none)
    } else {
        stringResource(R.string.source_input_applied, stringResource(master.labelRes()))
    }
    Text(applied, style = MaterialTheme.typography.bodyMedium)
    Text(stringResource(R.string.colour_transform_unavailable), style = MaterialTheme.typography.bodySmall)
    Text(
        stringResource(R.string.source_input_source, stringResource(confidenceLabel(effective.confidence))),
        style = MaterialTheme.typography.bodySmall,
    )
    effective.decoder?.let { DecoderOutput(it) }
}

@Composable
private fun DecoderOutput(decoder: DecoderReport) {
    val signal = decoder.output.signal
    val details = listOfNotNull(
        signal?.primaries?.let {
            stringResource(
                R.string.source_input_fact,
                stringResource(FactField.Primaries.labelRes),
                valueText(FactField.Primaries, JsonPrimitive(it)),
            )
        },
        signal?.transfer?.let {
            stringResource(
                R.string.source_input_fact,
                stringResource(FactField.Transfer.labelRes),
                valueText(FactField.Transfer, JsonPrimitive(it)),
            )
        },
        signal?.matrix?.let {
            stringResource(
                R.string.source_input_fact,
                stringResource(FactField.Matrix.labelRes),
                valueText(FactField.Matrix, JsonPrimitive(it)),
            )
        },
        signal?.fullRange?.let {
            stringResource(
                R.string.source_input_fact,
                stringResource(FactField.Range.labelRes),
                valueText(FactField.Range, JsonPrimitive(it)),
            )
        },
    ).joinToString(" · ").ifEmpty { stringResource(R.string.source_input_status_missing) }
    val depth = decoder.output.bitDepth?.let {
        stringResource(R.string.source_input_decoder_depth, it)
    } ?: stringResource(R.string.source_input_decoder_depth_unknown)
    val transforms = when {
        decoder.transformations == null -> stringResource(R.string.source_input_decoder_transforms_unreported)
        decoder.transformations.isEmpty() -> stringResource(R.string.source_input_decoder_transforms_none)
        else -> stringResource(
            R.string.source_input_decoder_transforms_list,
            decoder.transformations.joinToString(),
        )
    }
    Text(
        stringResource(R.string.source_input_decoder_output, details),
        style = MaterialTheme.typography.bodyMedium,
    )
    Text(
        stringResource(R.string.source_input_decoder_format, depth, decoder.pixelFormat),
        style = MaterialTheme.typography.bodySmall,
    )
    Text(
        stringResource(R.string.source_input_decoder_transforms, transforms),
        style = MaterialTheme.typography.bodySmall,
    )
}

@Composable
private fun FactRow(field: FactField, fact: FactReport) {
    Text(
        stringResource(R.string.source_input_fact, stringResource(field.labelRes), factValueText(field, fact)),
        style = MaterialTheme.typography.bodyMedium,
    )
    if (fact.observations.isNotEmpty()) {
        val observations = fact.observations.map { observationText(field, it) }
        Text(observations.joinToString(), style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun observationText(field: FactField, observation: List<JsonElement>): String {
    val provenance = stringResource(provenanceLabel((observation.getOrNull(0) as? JsonPrimitive)?.content))
    val value = observation.getOrNull(1) as? JsonPrimitive
        ?: return stringResource(R.string.source_input_observation, provenance, stringResource(R.string.source_input_status_missing))
    return stringResource(R.string.source_input_observation, provenance, valueText(field, value))
}

@StringRes
private fun provenanceLabel(provenance: String?): Int = when (provenance) {
    "container" -> R.string.source_input_provenance_container
    "codec" -> R.string.source_input_provenance_codec
    "androidFormat" -> R.string.source_input_provenance_android
    else -> R.string.source_input_provenance_other
}

@Composable
private fun factValueText(field: FactField, fact: FactReport): String {
    if (fact.status != CONSISTENT) return stringResource(statusLabel(fact.status))
    val primitive = fact.value as? JsonPrimitive ?: return stringResource(R.string.source_input_status_missing)
    return valueText(field, primitive)
}

@Composable
private fun valueText(field: FactField, primitive: JsonPrimitive): String {
    if (field == FactField.Range) {
        val full = primitive.booleanOrNull ?: return stringResource(R.string.source_input_status_unsupported)
        return stringResource(if (full) R.string.source_input_range_full else R.string.source_input_range_limited)
    }
    val code = primitive.intOrNull ?: return stringResource(R.string.source_input_status_unsupported)
    val label = codeLabel(field, code) ?: return stringResource(R.string.source_input_code, code)
    return stringResource(label)
}

private fun statusLabel(status: String): Int = when (status) {
    "unspecified" -> R.string.source_input_status_unspecified
    "unsupported" -> R.string.source_input_status_unsupported
    "contradictory" -> R.string.source_input_status_contradictory
    else -> R.string.source_input_status_missing
}

@StringRes
private fun codeLabel(field: FactField, code: Int): Int? = when (field) {
    FactField.Primaries -> when (code) {
        1 -> R.string.source_input_bt709
        5, 6 -> R.string.source_input_bt601
        9 -> R.string.source_input_bt2020
        12 -> R.string.source_input_display_p3
        else -> null
    }
    FactField.Transfer -> when (code) {
        1 -> R.string.source_input_bt709
        13 -> R.string.source_input_srgb
        16 -> R.string.source_profile_pq
        18 -> R.string.source_profile_hlg
        else -> null
    }
    FactField.Matrix -> when (code) {
        0 -> R.string.source_input_rgb
        1 -> R.string.source_input_bt709
        5, 6 -> R.string.source_input_bt601
        9 -> R.string.source_input_bt2020
        else -> null
    }
    FactField.Range -> null
}

@Composable
private fun HeldValueNotes(clip: Clip, media: Media, held: List<HeldValue>) {
    held.filter { it.owner == clip.id || it.owner == media.id }.forEach { entry ->
        Text(
            stringResource(R.string.source_input_held, stringResource(heldFieldLabel(entry.field)), entry.raw),
            style = MaterialTheme.typography.bodySmall,
        )
    }
}

@StringRes
private fun heldFieldLabel(field: String): Int = when (field) {
    "sourceProfile" -> R.string.source_input_held_source_profile
    "lutKind" -> R.string.source_input_held_lut_kind
    "lutColourSpace" -> R.string.source_input_held_lut_space
    "dynamicHdr" -> R.string.source_input_held_hdr
    else -> R.string.source_input_held_other
}

@StringRes
private fun confidenceLabel(confidence: String): Int = when (confidence) {
    "clipOverride" -> R.string.source_input_confidence_clip
    "assetOverride" -> R.string.source_input_confidence_asset
    "detected" -> R.string.source_input_confidence_detected
    "acceptedAssumption" -> R.string.source_input_confidence_assumed
    else -> R.string.source_input_confidence_unresolved
}

@Composable
private fun InputChoices(
    report: InputReport,
    effective: EffectiveReport,
    clip: Clip,
    media: Media,
    editor: EditorViewModel,
) {
    var encoding by remember(clip.id, effective.signal) {
        mutableStateOf(encodingOf(report.encoding))
    }
    ChoiceChips(InputEncoding.entries, encoding, { stringResource(it.label) }, { encoding = it })
    ChoiceRow(R.string.source_input_clip_row, choiceOf(clip.inputOverride, report.clipChoice)) { choice ->
        choose(choice, encoding) { input -> editor.apply(Command.SetClipInput(clip.id, input)) }
    }
    ChoiceRow(R.string.source_input_asset_row, choiceOf(media.inputOverride, report.assetChoice)) { choice ->
        choose(choice, encoding) { input -> editor.applyProject(ProjectCommand.SetAssetInput(media.id, false, input)) }
    }
    if (effective.confidence == UNRESOLVED || media.acceptedInput != null) {
        ChoiceRow(R.string.source_input_assume_row, choiceOf(media.acceptedInput, report.assumedChoice)) { choice ->
            choose(choice, encoding) { input ->
                editor.applyProject(ProjectCommand.SetAssetInput(media.id, true, input))
            }
        }
    }
}

@Composable
private fun ChoiceRow(@StringRes label: Int, selected: InputChoice?, onPick: (InputChoice) -> Unit) {
    Text(stringResource(label), style = MaterialTheme.typography.bodySmall)
    ChoiceChips(
        options = InputChoice.entries,
        selected = selected,
        labelOf = { stringResource(it.labelRes) },
        onSelect = onPick,
    )
}

private enum class InputEncoding(val label: Int) {
    Limited(R.string.colour_limited),
    Full(R.string.colour_full),
    Rgb(R.string.colour_rgb),
}

private fun encodingOf(name: String?): InputEncoding = when (name) {
    "rgb" -> InputEncoding.Rgb
    "fullYcbcr" -> InputEncoding.Full
    else -> InputEncoding.Limited
}

private fun choose(choice: InputChoice, encoding: InputEncoding, write: (InputOverride?) -> Unit) {
    val intent = choice.intent
    if (intent == null) {
        write(null)
    } else {
        loadInputPreset(intent, encoding != InputEncoding.Limited, encoding == InputEncoding.Rgb)?.let { write(it) }
    }
}

@Composable
private fun PreMappingSliders(clip: Clip, editor: EditorViewModel) {
    val mapping = clip.preMapping
    ValueSlider(
        label = stringResource(R.string.source_input_exposure),
        value = mapping.exposureStops,
        range = -8f..8f,
        decimals = 2,
    ) { stops ->
        editor.apply(Command.SetPreMapping(clip.id, mapping.copy(exposureStops = stops)))
    }
    ValueSlider(
        label = stringResource(R.string.source_input_highlights),
        value = mapping.highlightRecovery,
        range = 0f..1f,
        decimals = 2,
    ) { recovery ->
        editor.apply(Command.SetPreMapping(clip.id, mapping.copy(highlightRecovery = recovery)))
    }
}
