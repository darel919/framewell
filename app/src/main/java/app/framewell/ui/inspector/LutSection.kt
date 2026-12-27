package app.framewell.ui.inspector

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.EffectDeclarations
import app.framewell.model.LutColourSpace
import app.framewell.model.LutKind
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.feedback.launchReporting
import java.io.File

private data class LutTarget(val sequenceId: String, val clipId: String, val kind: LutKind)

private val COLOUR_SPACES = listOf(LutColourSpace.rec709, LutColourSpace.hlg, LutColourSpace.pq)
private val KINDS = listOf(LutKind.look, LutKind.conversion)
private val IMPORT_COLOUR_SPACE = LutColourSpace.rec709

@Composable
fun LutSection(clip: Clip, directory: File?, editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var pendingTarget by remember { mutableStateOf<LutTarget?>(null) }
    var record by remember(clip.lutPath) { mutableStateOf(clip.lutPath?.let { LutRecord.readFor(it) }) }
    fun refreshRecord(path: String, space: LutColourSpace, kind: LutKind) {
        scope.launchReporting(context, editor, R.string.lut_record_failed) {
            record = LutImporter.respace(context, path, space, kind)
        }
    }
    val pickLut = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        val target = pendingTarget
        if (uri != null && target != null && directory != null) {
            scope.launchReporting(context, editor, R.string.lut_import_failed) {
                val imported = LutImporter.import(context, directory, uri, IMPORT_COLOUR_SPACE, target.kind)
                editor.editClipIn(target.sequenceId, target.clipId) {
                    it.copy(lutPath = imported.path, lutColourSpace = IMPORT_COLOUR_SPACE)
                }
            }
        }
    }
    InspectorSection(R.string.inspector_lut) {
        Text(clip.lutPath?.let { File(it).name } ?: stringResource(R.string.lut_none))
        if (clip.lutPath != null) {
            LutDetails(record = record, clip = clip)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(
                onClick = {
                    pendingTarget = LutTarget(editor.state.value.view.sequenceId, clip.id, clip.lutKind)
                    pickLut.launch(arrayOf("*/*"))
                },
                enabled = directory != null,
            ) { Text(stringResource(R.string.lut_import)) }
            if (clip.lutPath != null) {
                TextButton(onClick = { editor.editClip(clip.id) { it.copy(lutPath = null) } }) {
                    Text(stringResource(R.string.lut_remove))
                }
            }
        }
        ChoiceChips(
            options = KINDS,
            selected = clip.lutKind,
            labelOf = { kind -> stringResource(kindLabel(kind)) },
            onSelect = { kind ->
                editor.apply(Command.SetLutKind(clip.id, kind))
                clip.lutPath?.let { refreshRecord(it, clip.lutColourSpace, kind) }
            },
        )
        if (clip.lutPath != null && clip.lutKind == LutKind.look) {
            Text(stringResource(R.string.lut_colour_space))
            ChoiceChips(
                options = COLOUR_SPACES,
                selected = clip.lutColourSpace,
                labelOf = { space -> stringResource(lutColourSpaceLabel(space)) },
                onSelect = { space ->
                    editor.apply(Command.SetLutColourSpace(clip.id, space))
                    clip.lutPath?.let { refreshRecord(it, space, clip.lutKind) }
                },
            )
            ValueSlider(EffectDeclarations.Lut.lutIntensity, clip.lutIntensity) { value ->
                editor.editClip(clip.id) { it.copy(lutIntensity = value) }
            }
        }
    }
}

private fun kindLabel(kind: LutKind): Int = when (kind) {
    LutKind.look -> R.string.lut_kind_look
    LutKind.conversion -> R.string.lut_kind_conversion
}

internal fun lutColourSpaceLabel(space: LutColourSpace): Int = when (space) {
    LutColourSpace.rec709 -> R.string.lut_colour_space_rec709
    LutColourSpace.hlg -> R.string.lut_colour_space_hlg
    LutColourSpace.pq -> R.string.lut_colour_space_pq
}
