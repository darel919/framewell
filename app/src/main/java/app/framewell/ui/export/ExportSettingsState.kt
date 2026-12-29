package app.framewell.ui.export

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import app.framewell.export.CustomCheck
import app.framewell.export.ExportPreset
import app.framewell.model.ColourIntent
import app.framewell.model.Project
import app.framewell.model.Rate

private const val DEFAULT_FPS = 30

internal class ExportSelection(
    selectedId: MutableState<String?>,
    audioOnly: MutableState<Boolean>,
    saveToFolder: MutableState<Boolean>,
    customOn: MutableState<Boolean>,
    customText: MutableState<String>,
    draft: MutableState<RangeDraft>,
    images: MutableState<Boolean>,
    deliveryTransfer: MutableState<String>,
) {
    var selectedId by selectedId
    var audioOnly by audioOnly
    var saveToFolder by saveToFolder
    var customOn by customOn
    var customText by customText
    var draft by draft
    var images by images
    var deliveryTransfer by deliveryTransfer
}

internal class ExportSettingsState(
    private val choices: ExportSelection,
    val selected: ExportPreset?,
    val customCheck: CustomCheck,
    val input: RangeInput,
    private val bitrateOverride: MutableState<Int?>,
) {
    var audioOnly by choices::audioOnly
    var saveToFolder by choices::saveToFolder
    var customOn by choices::customOn
    var customText by choices::customText
    var draft by choices::draft
    var images by choices::images
    var deliveryTransfer by choices::deliveryTransfer
    val span = (input as? RangeInput.Span)?.range
    val canStart = selected != null && input !is RangeInput.Invalid

    fun bitrateOf(preset: ExportPreset): Int = bitrateOverride.value ?: preset.videoBitrate

    fun overrideBitrate(bitrate: Int) {
        bitrateOverride.value = bitrate
    }

    fun choose(preset: ExportPreset) {
        choices.selectedId = preset.id
        choices.customOn = false
    }

    fun request(): ExportRequest.Render? = selected?.let { preset ->
        ExportRequest.Render(
            preset = preset,
            audioOnly = audioOnly,
            videoBitrate = bitrateOf(preset),
            saveToFolder = saveToFolder,
            range = span,
            hdrOverride = deliveryTransfer.takeIf { preset.hdr && !audioOnly },
        )
    }
}

@Composable
private fun rememberExportSelection(sequence: Project): ExportSelection {
    val selectedId = rememberSaveable { mutableStateOf<String?>(null) }
    val audioOnly = rememberSaveable { mutableStateOf(false) }
    val saveToFolder = rememberSaveable { mutableStateOf(false) }
    val customOn = rememberSaveable { mutableStateOf(false) }
    val customText = rememberSaveable { mutableStateOf("") }
    val draft = rememberSaveable(stateSaver = RangeDraft.saver) { mutableStateOf(RangeDraft()) }
    val images = rememberSaveable { mutableStateOf(false) }
    val policy = sequence.activeSequence.colourPolicy
    val masterTransfer = when (policy.intent) {
        ColourIntent.pq -> "pq"
        ColourIntent.hlg -> "hlg"
        ColourIntent.automatic -> when (policy.automaticMaster) {
            ColourIntent.pq -> "pq"
            ColourIntent.hlg -> "hlg"
            else -> "pq"
        }
        ColourIntent.rec709 -> "pq"
    }
    val deliveryTransfer = rememberSaveable(
        sequence.activeSequence.id,
        policy.intent,
        policy.automaticMaster,
    ) {
        mutableStateOf(masterTransfer)
    }
    return ExportSelection(selectedId, audioOnly, saveToFolder, customOn, customText, draft, images, deliveryTransfer)
}

@Composable
internal fun rememberExportSettings(starter: ExportStarter, sequence: Project): ExportSettingsState {
    val choices = rememberExportSelection(sequence)
    val customCheck by rememberCustomCheck(choices.customText, sequence)
    val listed = starter.presets?.firstOrNull { it.id == choices.selectedId } ?: starter.defaultPreset
    val selected = if (choices.customOn) (customCheck as? CustomCheck.Valid)?.preset else listed
    val rawRange = choices.draft.parse(sequence.durationUs)
    val input = if (choices.images) rawRange else rawRange.snapped(selected?.frameRate ?: Rate.whole(DEFAULT_FPS), sequence.durationUs)
    val bitrateOverride = rememberSaveable(selected?.id) { mutableStateOf<Int?>(null) }
    return ExportSettingsState(choices, selected, customCheck, input, bitrateOverride)
}
