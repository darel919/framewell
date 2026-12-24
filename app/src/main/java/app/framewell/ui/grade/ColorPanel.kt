package app.framewell.ui.grade

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.ColorGrade
import app.framewell.model.Media
import app.framewell.ui.inspector.AutoColorSection
import app.framewell.ui.inspector.LutSection
import app.framewell.ui.inspector.editClip
import app.framewell.ui.viewer.ParamSlider
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.covers
import app.framewell.ui.viewer.formatDecimal
import app.framewell.ui.viewer.sourceTimeAt
import java.io.File

private const val MAX_SATURATION = 2f
private const val MAX_LIGHTNESS = 0.5f
private const val MAX_HUE = 180f

@Composable
fun ColorPanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val playing by preview.playing.collectAsStateWithLifecycle()
    val playheadUs by preview.positionUs.collectAsStateWithLifecycle()
    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(8.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        val clip = state.selectedClip
        if (clip == null) {
            Text(stringResource(R.string.grade_no_clip), style = MaterialTheme.typography.bodyMedium)
        } else {
            val sourceUs = if (clip.covers(playheadUs)) clip.sourceTimeAt(playheadUs) else clip.sourceInUs
            GradeEditor(
                editor = editor,
                clip = clip,
                directory = state.directory,
                media = state.view.mediaById(clip.mediaId),
                sourceUs = sourceUs,
                playing = playing,
            )
        }
    }
}

@Composable
private fun GradeEditor(
    editor: EditorViewModel,
    clip: Clip,
    directory: File?,
    media: Media?,
    sourceUs: Long,
    playing: Boolean,
) {
    val edit: ((ColorGrade) -> ColorGrade) -> Unit = { change ->
        editor.editClip(clip.id) { it.copy(color = change(it.color)) }
    }
    val grade = clip.color
    AutoColorSection(clip = clip, media = media, editor = editor)
    ColorWheels(grade = grade, onEdit = edit)
    ToneControls(grade = grade, onEdit = edit)
    Text(stringResource(R.string.grade_curve), style = MaterialTheme.typography.labelLarge)
    ColorCurveEditor(curve = grade.curve, onCommit = { points -> edit { it.copy(curve = points) } })
    LutSection(clip = clip, directory = directory, editor = editor)
    GradeMaskSection(clip = clip, editor = editor)
    ScopesSection(clip = clip, media = media, sourceUs = sourceUs, playing = playing)
    TextButton(onClick = { edit { ColorGrade() } }) {
        Text(stringResource(R.string.grade_reset_all))
    }
}

@Composable
private fun ToneControls(grade: ColorGrade, onEdit: ((ColorGrade) -> ColorGrade) -> Unit) {
    ParamSlider(
        label = stringResource(R.string.grade_saturation),
        value = grade.saturation,
        range = 0f..MAX_SATURATION,
        format = ::formatDecimal,
        onCommit = { value -> onEdit { it.copy(saturation = value) } },
    )
    ParamSlider(
        label = stringResource(R.string.grade_hue),
        value = grade.hueDegrees,
        range = -MAX_HUE..MAX_HUE,
        format = { value -> "%.0f".format(value) },
        onCommit = { value -> onEdit { it.copy(hueDegrees = value) } },
    )
    ParamSlider(
        label = stringResource(R.string.grade_lightness),
        value = grade.lightness,
        range = -MAX_LIGHTNESS..MAX_LIGHTNESS,
        format = ::formatDecimal,
        onCommit = { value -> onEdit { it.copy(lightness = value) } },
    )
}
