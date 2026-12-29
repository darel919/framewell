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
import app.framewell.model.EffectDeclarations
import app.framewell.model.Project
import app.framewell.render.visual.GradeUnavailable
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.inspector.AutoColorSection
import app.framewell.ui.inspector.LutSection
import app.framewell.ui.inspector.editClip
import app.framewell.ui.viewer.PreviewViewModel
import java.io.File

@Composable
fun ColorPanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val playing by preview.playing.collectAsStateWithLifecycle()
    val playheadUs by preview.positionUs.collectAsStateWithLifecycle()
    val software by preview.softwareActive.collectAsStateWithLifecycle()
    val softwareFrame by preview.softwareFrame.collectAsStateWithLifecycle()
    val unavailableClips by GradeUnavailable.unavailableClipIds.collectAsStateWithLifecycle()
    val scopeRenderSettings by preview.scopeRenderSettings.collectAsStateWithLifecycle()
    val softwareDegraded = software && softwareFrame?.takeIf { it.project == state.view }?.let {
        it.gradeUnavailable || it.matteUnavailable
    } == true
    val previewDegraded = softwareDegraded || unavailableClips.isNotEmpty()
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
            GradeEditor(
                editor = editor,
                clip = clip,
                directory = state.directory,
                project = state.view,
                playheadUs = playheadUs,
                playing = playing,
                proxyRevision = state.proxyRevision,
                previewDegraded = previewDegraded,
                renderSettings = scopeRenderSettings,
            )
        }
    }
}

@Composable
private fun GradeEditor(
    editor: EditorViewModel,
    clip: Clip,
    directory: File?,
    project: Project,
    playheadUs: Long,
    playing: Boolean,
    proxyRevision: String,
    previewDegraded: Boolean,
    renderSettings: app.framewell.ui.viewer.ScopeRenderSettings?,
) {
    val edit: ((ColorGrade) -> ColorGrade) -> Unit = { change ->
        editor.editClip(clip.id) { it.copy(color = change(it.color)) }
    }
    val grade = clip.color
    val media = project.mediaById(clip.mediaId)
    AutoColorSection(clip = clip, media = media, editor = editor)
    ColorWheels(grade = grade, onEdit = edit)
    ToneControls(grade = grade, onEdit = edit)
    Text(stringResource(R.string.grade_curve), style = MaterialTheme.typography.labelLarge)
    ColorCurveEditor(curve = grade.curve, onCommit = { points -> edit { it.copy(curve = points) } })
    LutSection(clip = clip, directory = directory, editor = editor)
    GradeMaskSection(clip = clip, editor = editor)
    ScopesSection(
        project = renderSettings?.project ?: project,
        clipId = clip.id,
        playheadUs = playheadUs,
        playing = playing,
        proxyRevision = proxyRevision,
        previewDegraded = previewDegraded,
        renderSettings = renderSettings,
    )
    TextButton(onClick = { edit { ColorGrade() } }) {
        Text(stringResource(R.string.grade_reset_all))
    }
}

@Composable
private fun ToneControls(grade: ColorGrade, onEdit: ((ColorGrade) -> ColorGrade) -> Unit) {
    ValueSlider(EffectDeclarations.Grade.saturation, grade.saturation) { value ->
        onEdit { it.copy(saturation = value) }
    }
    ValueSlider(EffectDeclarations.Grade.hueDegrees, grade.hueDegrees) { value ->
        onEdit { it.copy(hueDegrees = value) }
    }
    ValueSlider(EffectDeclarations.Grade.lightness, grade.lightness) { value ->
        onEdit { it.copy(lightness = value) }
    }
}
